//! What the things from the nest do. Shears cut a membrane from its walls, royal jelly raises a larva from an egg, and the
//! scythe of the mother cuts everything around whoever swings it, and ripe crops.
use super::{bugs, scent};
use crate::{
    Pos,
    mobs::{self, distance},
};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

const SCYTHE: &str = "deepwild:mother_scythe";
const SHIELD: &str = "deepwild:chitin_shield";
const WALLS: [&str; 3] = ["deepwild:brood_flesh", "deepwild:brood_bumps", "deepwild:brood_flesh_vein"];
/// Tagged as crops, but they stay when they are ripe, or are more than one block.
const STAND: [&str; 4] = ["minecraft:melon_stem", "minecraft:pumpkin_stem", "minecraft:torchflower_crop", "minecraft:pitcher_crop"];
/// How far around its owner the scythe cuts, how hard, and how it pushes.
const SWEEPS: f64 = 3.4;
const CUTS: f32 = 6.;
const PUSH: f64 = 0.4;
/// What a lump of acid costs a shield that is not of chitin.
const EATEN: i32 = 24;

/// Who struck whom with a scythe that was swung with full strength. The game asks about the sweep right after.
static BLOW: Mutex<Option<(u128, u32)>> = Mutex::new(None);

static SWISH: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = SWISH.set(r.particle_key("minecraft:sweep_attack"));
}

fn holds(h: &dyn Host, who: PlayerRef, hand: Hand, id: &str) -> bool {
    LivingRef::new(who.entity()).hand_item(h, hand).is_some_and(|stack| stack.item().id(h) == id)
}

pub fn strike(h: &mut dyn ServerHost, e: &AttackEntityEvent<'_>) -> Option<()> {
    let who = h.players().acting_player()?;
    let full = holds(h, who, Hand::Main, SCYTHE) && who.attack_strength_scale(h, 0.5)? > 0.9;
    *BLOW.lock().unwrap() = full.then_some((who.uuid(), e.entity as u32));
    Some(())
}

/// Cuts everybody around except for whoever was struck already, players and what is tame.
pub fn sweep(h: &mut dyn ServerHost) -> Option<()> {
    let (by, target) = BLOW.lock().unwrap().take()?;
    let who = h.players().acting_player().filter(|who| who.uuid() == by)?;
    let me = who.entity();
    let l = me.level(h)?;
    let at = me.position(h)?;
    let reach = [SWEEPS, 1.5, SWEEPS];
    let [low, high] = [-1., 1.].map(|way| std::array::from_fn(|i| at[i] + way * reach[i]));
    for e in l.entities_in(h, low, high)? {
        let living = LivingRef::new(e);
        let kind = e.kind(h).map(|kind| kind.id(h).to_string()).unwrap_or_default();
        let spared = [target, me.id()].contains(&e.id())
            || matches!(&*kind, "minecraft:player" | "minecraft:armor_stand")
            || kind == bugs::Kind::Pet.id()
            || living.is_tamed(h) == Some(true);
        let Some(pos) = e.position(h) else { continue };
        if spared || e.is_alive(h) != Some(true) || living.health(h).is_none() || distance([pos[0], at[1], pos[2]], at) > SWEEPS {
            continue;
        }
        if e.hurt(h, "minecraft:player_attack", CUTS, Some(me), Some(me)) == Some(true) {
            let [x, z] = [pos[0] - at[0], pos[2] - at[2]];
            let far = x.hypot(z).max(0.1);
            e.push(h, [x / far * PUSH, 0.2, z / far * PUSH]);
        }
    }
    swish(h, l, me, at);
    Some(())
}
fn swish(h: &mut dyn ServerHost, l: LevelRef, me: EntityRef, [x, y, z]: [f64; 3]) {
    if let Some(&key) = SWISH.get() {
        let around = [0., 0.25, 0.5, 0.75].map(|turn| turn * std::f64::consts::TAU);
        let around = around.map(|way: f64| [x + way.cos() * 1.7, y + 0.9, z + way.sin() * 1.7]);
        l.send_particles_at(h, &ParticleOptions::simple(key), None, &around, [0.; 3], 0., 1);
    }
    me.play_sound(h, "minecraft:entity.player.attack.sweep", 1., 0.75);
}

/// A click on a block. Whether it was for one of these things.
pub fn click(h: &mut dyn ServerHost, e: &BlockClick<'_>) -> Option<()> {
    let id = e.stack?.item().id(h).to_string();
    let who = h.players().acting_player().filter(|who| who.uuid() == e.player)?;
    if who.is_spectator(h)? || !who.may_build(h)? {
        return None;
    }
    let l = who.entity().level(h)?;
    match &*id {
        "minecraft:shears" => cut(h, l, who, e),
        "deepwild:royal_jelly" => feed(h, l, who, e),
        SCYTHE => reap(h, l, who, e),
        _ => None,
    }
}

/// Skins a wall. The rock behind is left.
fn cut(h: &mut dyn ServerHost, l: LevelRef, who: PlayerRef, e: &BlockClick<'_>) -> Option<()> {
    let name = mobs::name(h, l, e.pos)?;
    if !WALLS.contains(&&*name) {
        return None;
    }
    let rock = h.block_state_id("minecraft:deepslate")?;
    let skin = mobs::stack(h, "deepwild:brood_membrane", 1)?;
    l.set_block(h, e.pos, rock, BlockUpdateFlags::CLIENTS).ok()?;
    let [x, y, z] = std::array::from_fn(|i| e.hit.point[i] + f64::from(e.hit.face[i]) * 0.2);
    let _ = l.spawn_item(h, x, y - 0.1, z, skin, 5);
    who.entity().play_sound(h, "minecraft:entity.sheep.shear", 0.9, 0.8);
    mobs::wear(h, who, e.hand);
    Some(())
}

/// Royal jelly for a clutch: one larva comes out, and it is tame.
fn feed(h: &mut dyn ServerHost, l: LevelRef, who: PlayerRef, e: &BlockClick<'_>) -> Option<()> {
    if mobs::name(h, l, e.pos)? != scent::EGGS || l.block_property(h, e.pos, "eggs")? == "empty" {
        return None;
    }
    let empty = h.block_state_id("deepwild:brood_eggs[eggs=empty]")?;
    l.set_block(h, e.pos, empty, BlockUpdateFlags::CLIENTS).ok()?;
    let [x, y, z] = e.pos.map(f64::from);
    bugs::raise(h, l, [x + 0.5, y + 0.1, z + 0.5], who.uuid());
    if !who.is_creative(h)? {
        let _ = LivingRef::new(who.entity()).set_hand_item(h, e.hand, e.stack?.clone().shrink(1));
    }
    Some(())
}

/// The same crop just planted, if the one at `pos` is ripe.
fn ripe(h: &dyn ServerHost, l: LevelRef, pos: Pos) -> Option<BlockState> {
    let name = mobs::name(h, l, pos)?;
    let crop = name == "minecraft:nether_wart" || h.block_in_tag(l.block(h, pos)?, "minecraft:crops")? && !STAND.contains(&&*name);
    if !crop {
        return None;
    }
    let state = h.block_state_string(l.block_state(h, pos)?)?;
    let age: u32 = l.block_property(h, pos, "age")?.parse().ok()?;
    let aged = |next: u32| h.block_state_id(&state.replace(&format!("age={age}"), &format!("age={next}")));
    if aged(age + 1).is_some() { None } else { aged(0) }
}

/// Harvests the ripe ones of nine crops and plants them again.
fn reap(h: &mut dyn ServerHost, l: LevelRef, who: PlayerRef, e: &BlockClick<'_>) -> Option<()> {
    let [x, y, z] = e.pos;
    let field = (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| [x + dx, y, z + dz]));
    let ripe: Vec<_> = field.filter_map(|pos| Some((pos, ripe(h, l, pos)?))).collect();
    if ripe.is_empty() {
        return None;
    }
    let me = who.entity();
    for (pos, young) in ripe {
        let crop = l.block_drops(h, pos, e.stack, Some(me)).ok().flatten().unwrap_or_default();
        if l.set_block(h, pos, young, BlockUpdateFlags::CLIENTS).is_err() {
            continue;
        }
        for stack in crop {
            let _ = l.pop_resource(h, pos, stack);
        }
    }
    let at = e.pos.map(|v| f64::from(v) + 0.5);
    l.play_sound(h, "minecraft:block.crop.break", at, SoundSource::Blocks, 1., 0.9);
    me.play_sound(h, "minecraft:entity.player.attack.sweep", 0.7, 0.75);
    mobs::wear(h, who, e.hand);
    Some(())
}

/// Acid eats a shield that catches it, but not one of chitin.
pub fn corrode(h: &mut dyn ServerHost, who: LivingRef) {
    for (hand, slot) in [(Hand::Main, EquipmentSlot::MainHand), (Hand::Off, EquipmentSlot::OffHand)] {
        let id = who.hand_item(h, hand).map(|stack| stack.item().id(h).to_string()).unwrap_or_default();
        if id.ends_with("shield") && id != SHIELD {
            who.hurt_and_break(h, slot, EATEN);
        }
    }
}
