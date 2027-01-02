use crate::{mobs, ore_sight};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

pub const LISTEN: &str = "deepwild:tea";
const GRIP: &str = "deepwild:grip";
const FAN: &str = "deepwild:soft_landing";
/// The mobs of Fern Gardens hear whoever has it as if they sneaked.
pub const QUIET: &str = "deepwild:quiet_step";
/// A Vine Snatcher takes whoever has it for a plant.
pub const DISGUISE: &str = "deepwild:disguise";
/// Spores do nothing to whoever has it.
pub const FILTER: &str = "deepwild:spore_filter";
/// Whoever hits a player who has it gets a cloud of ink in the face.
const INK: &str = "deepwild:ink_cloud";
/// One cloud in so many ticks, and how long it holds the attacker back.
const INK_REST: &str = "deepwild:ink_rest";
const INK_RESTS: i32 = 30;
const INKED: i32 = 80;
/// Whoever has it takes on only half of the scent of a brood nest.
pub const FAINT: &str = "deepwild:faint_scent";
/// Acid doesn't hurt whoever has it.
pub const ACIDPROOF: &str = "deepwild:acidproof";
/// How far a stuffed cap reaches, and for how many ticks mobs glow.
const LIGHTS_UP: f64 = 24.;
const GLOWS: i32 = 200;

// The damage callback has no player host. Keep only the current entity IDs
// for players with these bonuses, refreshed from the server cooldown.
static GUARDED: Mutex<BTreeMap<(&str, u128), u32>> = Mutex::new(BTreeMap::new());
/// Entity IDs of players with ink and of those who hit them, until the next tick of the player.
static HITS: Mutex<Vec<[u32; 2]>> = Mutex::new(Vec::new());
static CLOUD: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = CLOUD.set(r.particle_key("minecraft:squid_ink"));
}
pub fn clear(who: Option<u128>) {
    HITS.lock().unwrap().clear();
    GUARDED.lock().unwrap().retain(|(_, id), _| who.is_some_and(|who| *id != who));
}
fn guarded(bonus: &str, entity: i32) -> bool {
    GUARDED.lock().unwrap().iter().any(|((has, _), id)| *has == bonus && *id == entity as u32)
}

pub fn finish(h: &mut dyn ServerHost, e: &LivingEntityUseItemFinishEvent<'_>) {
    if e.entity.is_some() {
        return;
    }
    // A drink from a flask does the same as one from a mug.
    let meal = crate::sips::sip(h, e.stack).map_or_else(|| e.stack.item().id(h).to_string(), |drink| drink.id);
    let (key, ticks) = match meal.as_str() {
        "foodandfestivities:echo_blossom_tea" => (LISTEN, 2400),
        "foodandfestivities:ice_pancakes" => (GRIP, 1800),
        "foodandfestivities:candied_fan" => (FAN, 900),
        "foodandfestivities:fern_rolls" => (QUIET, 2400),
        "foodandfestivities:snatcher_juice" => (DISGUISE, 2400),
        "foodandfestivities:foragers_soup" => (FILTER, 3600),
        "foodandfestivities:ink_pasta" => (INK, 2400),
        "foodandfestivities:crispy_larvae" => (FAINT, 2400),
        "foodandfestivities:sour_jelly" => (ACIDPROOF, 600),
        "foodandfestivities:stuffed_cap" => {
            light_up(h);
            return;
        }
        "foodandfestivities:geode_cookie" => {
            if let Some(p) = h.players().acting_player() {
                ore_sight::give(h, p);
            }
            return;
        }
        _ => return,
    };
    if let Some(p) = h.players().acting_player() {
        p.set_item_cooldown(h, key, ticks);
    }
}

/// Shows every mob around the player through the walls.
fn light_up(h: &mut dyn ServerHost) -> Option<()> {
    let e = h.players().acting_player()?.entity();
    let at = e.position(h)?;
    let near = e
        .level(h)?
        .entities_in(h, at.map(|n| n - LIGHTS_UP), at.map(|n| n + LIGHTS_UP))?;
    for mob in near {
        if h.mob(mob).is_some() {
            mobs::effect(h, mob, "minecraft:glowing", GLOWS);
        }
    }
    Some(())
}

/// A cloud of ink around the head of whoever hit the player: it slows them down and hides the player for a moment.
fn squirt(h: &mut dyn ServerHost, p: PlayerRef, from: u32) -> Option<()> {
    let e = h.entity(from).filter(|e| e.is_alive(h) == Some(true))?;
    if e == p.entity() || p.has_item_cooldown(h, INK_REST) == Some(true) {
        return None;
    }
    p.set_item_cooldown(h, INK_REST, INK_RESTS);
    let l = e.level(h)?;
    let [x, y, z] = e.position(h)?;
    let head = [x, y + 1., z];
    if let Some(cloud) = CLOUD.get() {
        l.send_particles(h, &ParticleOptions::simple(*cloud), None, head, [0.25; 3], 0.04, 12);
    }
    l.play_sound(h, "minecraft:entity.squid.squirt", head, SoundSource::Players, 1., 1.);
    if let Some(mob) = h.mob(e) {
        mob.set_target(h, None);
    } else {
        mobs::effect(h, e, "minecraft:blindness", INKED);
    }
    let slowness = h.effect_key("minecraft:slowness")?;
    LivingRef::new(e).add_effect(h, &ActiveEffect::new(slowness, INKED, 2, false, true, true));
    Some(())
}

pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    if e.kind != "minecraft:player" {
        return;
    }
    if e.source.damage_type == "minecraft:fall" && guarded(FAN, e.entity) {
        e.container.set_new_damage(e.container.new_damage() * 0.5);
    }
    if e.source.causing > 0 && guarded(INK, e.entity) {
        HITS.lock().unwrap().push([e.entity, e.source.causing].map(|id| id as u32));
    }
}
pub fn tick(h: &mut dyn ServerHost, p: PlayerRef) {
    let e = p.entity();
    for bonus in [FAN, INK] {
        let has = p.has_item_cooldown(h, bonus) == Some(true);
        let mut guarded = GUARDED.lock().unwrap();
        if has {
            guarded.insert((bonus, p.uuid()), e.id());
        } else {
            guarded.remove(&(bonus, p.uuid()));
        }
    }
    let mut hits = Vec::new();
    HITS.lock().unwrap().retain(|[who, from]| {
        let own = *who == e.id();
        if own {
            hits.push(*from);
        }
        !own
    });
    for from in hits {
        squirt(h, p, from);
    }
    let living = LivingRef::new(e);
    let id = Identifier::parse(GRIP).unwrap();
    let attr = "minecraft:friction_modifier";
    let active = p.has_item_cooldown(h, GRIP) == Some(true)
        && e.is_passenger(h) == Some(false)
        && e.on_ground(h) == Some(true)
        && !living
            .equipment(h, EquipmentSlot::Feet)
            .is_some_and(|s| s.item().id(h) == "toysandgadgets:ice_skates")
        && e.position(h).is_some_and(|[x, y, z]| {
            let at = [x, y - 0.06, z].map(|v| v.floor() as i32);
            e.level(h)
                .and_then(|l| l.block(h, at))
                .is_some_and(|b| h.block_in_tag(b, "minecraft:ice") == Some(true))
        });
    let applied = living
        .attribute_modifiers(h, attr)
        .is_some_and(|mods| mods.iter().any(|m| m.id == id));
    if active == applied {
        return;
    }
    if active {
        // Horizon uses 1 - (1 - block friction) * modifier.
        // On packed ice, multiplying the modifier by five lowers 0.98 to 0.90.
        let change = AttributeModifier::new(id, 4.0, AttributeOperation::AddMultipliedTotal);
        living.replace_attribute_modifier(h, attr, change, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(h, attr, &id);
    }
}
