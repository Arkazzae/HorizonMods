use crate::mobs;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

pub const LISTEN: &str = "deepwild:tea";
const GRIP: &str = "deepwild:grip";
const FAN: &str = "deepwild:soft_landing";
/// The mobs of Fern Gardens hear whoever has it as if they sneaked.
pub const QUIET: &str = "deepwild:quiet_step";
/// A Vine Snatcher takes whoever has it for a plant.
pub const DISGUISE: &str = "deepwild:disguise";
/// How far a stuffed cap reaches, and for how many ticks mobs glow.
const LIGHTS_UP: f64 = 24.;
const GLOWS: i32 = 200;

// The damage callback has no player host. Keep only the current entity IDs
// for players with the landing bonus, refreshed from the server cooldown.
static LANDINGS: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());

pub fn clear(who: Option<u128>) {
    let mut ids = LANDINGS.lock().unwrap();
    if let Some(id) = who {
        ids.remove(&id);
    } else {
        ids.clear()
    }
}

pub fn finish(h: &mut dyn ServerHost, e: &LivingEntityUseItemFinishEvent<'_>) {
    if e.entity.is_some() {
        return;
    }
    let (key, ticks) = match e.stack.item().id(h).to_string().as_str() {
        "foodandfestivities:echo_blossom_tea" => (LISTEN, 2400),
        "foodandfestivities:ice_pancakes" => (GRIP, 1800),
        "foodandfestivities:candied_fan" => (FAN, 900),
        "foodandfestivities:fern_rolls" => (QUIET, 2400),
        "foodandfestivities:snatcher_juice" => (DISGUISE, 2400),
        "foodandfestivities:stuffed_cap" => {
            light_up(h);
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

pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    if e.kind == "minecraft:player"
        && e.source.damage_type == "minecraft:fall"
        && LANDINGS
            .lock()
            .unwrap()
            .values()
            .any(|&id| id == e.entity as u32)
    {
        e.container.set_new_damage(e.container.new_damage() * 0.5);
    }
}
pub fn tick(h: &mut dyn ServerHost, p: PlayerRef) {
    let e = p.entity();
    if p.has_item_cooldown(h, FAN) == Some(true) {
        LANDINGS.lock().unwrap().insert(p.uuid(), e.id());
    } else {
        clear(Some(p.uuid()))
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
