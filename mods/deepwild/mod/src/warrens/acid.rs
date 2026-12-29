//! Acid. The game swims only in water and lava, so how it carries whoever is in it is written here, with the numbers of
//! water. It hurts through armour, eats the armour, and dissolves gizzard stones.
use super::scent;
use crate::{Pos, meals, mobs::stack};
use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub const ID: &str = "deepwild:acid";
const FLOWING: &str = "deepwild:flowing_acid";
const DAMAGE: &str = "deepwild:acid";
pub const STONE: &str = "deepwild:gizzard_stone";
const PLAYER: &str = "minecraft:player";
/// Ticks between two hits, and how much one takes from the body and from every piece of armour.
const EVERY: i64 = 20;
const BITE: f32 = 2.;
const WEAR: i32 = 3;
/// A mob takes the next hit as soon as it has got over the last one, after half a second.
const MOB_BITE: f32 = 1.;
const ARMOR: [EquipmentSlot; 4] = [EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet];
/// What water does in a tick: it slows, lets sink, and carries up whoever holds jump.
const DRAG: f64 = 0.8;
const SINK: f64 = 0.005;
const STROKE: f64 = 0.04;
/// Close to the surface it throws up whoever holds jump, high enough for the edge of a pool.
const SHALLOW: f64 = 0.3;
const LEAP: f64 = 0.24;
/// What the air has done to a velocity before the acid sees it.
const GRAVITY: f64 = 0.08;
const AIR: [f64; 2] = [0.98, 0.91];

const MURK: [f32; 3] = [0.42, 0.47, 0.09];

/// What the player at this computer does.
static JUMPS: AtomicBool = AtomicBool::new(false);
static SNEAKS: AtomicBool = AtomicBool::new(false);
static FLIES: AtomicBool = AtomicBool::new(false);

pub fn register(r: &mut dyn Registrar) {
    let acid = r.block_key(ID);
    r.block_part(acid, Acid);
}

pub fn looks(e: &mut RegisterFluidModelsEvent<'_>) {
    let mut acid = FluidModel::default();
    acid.fluid = ID.into();
    acid.flowing = Some("deepwild:block/acid_flow".into());
    e.models.push(acid);
}

pub fn steer(host: &dyn ClientHost, e: &MovementInputEvent) {
    JUMPS.store(e.jump, Relaxed);
    SNEAKS.store(e.sneak, Relaxed);
    FLIES.store(host.local_is_flying(), Relaxed);
}

/// Colours what somebody sees whose eyes are in acid, and how far they see.
pub fn murk(host: &dyn ClientHost, e: &mut RenderFogEvent<'_>) {
    let level = host.local_player().and_then(|who| who.entity().level(host));
    if level.is_some_and(|l| inside(host, l, e.camera)) {
        let [r, g, b] = MURK;
        e.fog.color = [r, g, b, e.fog.color[3]];
        (e.fog.environmental_start, e.fog.environmental_end) = (-2., 11.);
    }
}

struct Acid;
#[mod_api::horizon_part]
impl BlockPart for Acid {
    fn entity_inside(&self, h: &mut dyn LevelRandomHost, e: &mut EntityInsideEvent<'_>) {
        let Some(body) = h.swept_entity() else { return };
        let level = h.state_property(e.state, "level").and_then(|level| level.parse().ok()).unwrap_or(0);
        let under = f64::from(e.pos.y) + surface(level) - body.position[1];
        if under <= 0. {
            return;
        }
        let player = e.kind == PLAYER;
        if player && h.is_client_side() && FLIES.load(Relaxed) {
            return;
        }
        let up = if player {
            f64::from(i8::from(JUMPS.load(Relaxed)) - i8::from(SNEAKS.load(Relaxed)))
        } else {
            // Mobs and things drift to the surface.
            f64::from(i8::from(under > 0.4))
        };
        e.effects.run_after(InsideEffect::Extinguish, EntityWrite::SetMovement(swim(body.velocity, up, under)));
        e.effects.run_after(InsideEffect::Extinguish, EntityWrite::ResetFallDistance);
        if body.living && !player && !super::bug(e.kind) {
            e.effects.run_after(InsideEffect::Extinguish, EntityWrite::Hurt { source: None, amount: MOB_BITE });
        }
    }
}

/// How high acid stands in its block.
fn surface(level: u8) -> f64 {
    match level {
        0..8 => f64::from(8 - level) / 9.,
        _ => 1.,
    }
}

/// The velocity after a tick in acid instead of one in the air. The next move is made with it, before the air slows it.
/// `under` is how far the surface lies above the feet.
fn swim([x, y, z]: [f64; 3], up: f64, under: f64) -> [f64; 3] {
    let before = y / AIR[0] + GRAVITY;
    let side = DRAG / AIR[1];
    let rise = before * DRAG - SINK + up * STROKE;
    let rise = if up > 0. && under < SHALLOW { rise.max(LEAP) } else { rise };
    [x * side, rise, z * side]
}

/// What acid does to armour.
pub fn eat(h: &mut dyn ServerHost, who: LivingRef) {
    for slot in ARMOR {
        who.hurt_and_break(h, slot, WEAR);
    }
}

/// Hurts a player who stands in acid, and dissolves stones that lie in it nearby.
pub fn burn(h: &mut dyn ServerHost, who: PlayerRef) -> Option<()> {
    let e = who.entity();
    let l = e.level(h)?;
    let now = l.game_time(h)?;
    if now % EVERY != 0 {
        return None;
    }
    let pos = e.position(h)?;
    let safe = who.has_item_cooldown(h, meals::ACIDPROOF) == Some(true);
    if e.is_alive(h) == Some(true) && inside(h, l, pos) && (safe || e.hurt(h, DAMAGE, BITE, None, None) == Some(true)) {
        if !safe {
            eat(h, LivingRef::new(e));
            e.play_sound(h, "minecraft:block.fire.extinguish", 0.4, 1.8);
        }
        scent::wash(h, e);
    }
    dissolve(h, l, pos, now)
}

/// How much acid a block holds, from 1 to 8.
fn acid_in(h: &dyn Host, l: LevelRef, block: Pos) -> Option<u8> {
    let found = l.fluid_state(h, block)?;
    [ID, FLOWING].contains(&&*found.fluid.id(h).to_string()).then_some(found.amount)
}
fn inside(h: &dyn Host, l: LevelRef, [x, y, z]: [f64; 3]) -> bool {
    let block = [x, y, z].map(|v| v.floor() as i32);
    acid_in(h, l, block).is_some() && y < f64::from(block[1]) + 0.9
}

/// Whether the player at this computer has acid at `pos`, and how high its surface is if no acid lies on it.
pub fn seen(host: &dyn ClientHost, pos: Pos) -> Option<Option<f64>> {
    let level = host.local_player()?.entity().level(host)?;
    let amount = |pos| acid_in(host, level, pos);
    let [x, y, z] = pos;
    let here = amount(pos)?;
    Some(amount([x, y + 1, z]).is_none().then(|| f64::from(y) + f64::from(here) / 9.))
}
pub fn surface_at(host: &dyn ClientHost, pos: Pos) -> Option<f64> {
    seen(host, pos).flatten()
}

/// What is left of a gizzard stone, with the share of each and how many of it. More than a pickaxe gets out of it.
const ORES: [(&str, u32, [u32; 2]); 6] = [
    ("minecraft:raw_iron", 30, [3, 6]),
    ("minecraft:raw_copper", 25, [6, 12]),
    ("minecraft:raw_gold", 20, [3, 6]),
    ("minecraft:redstone", 12, [8, 14]),
    ("minecraft:lapis_lazuli", 8, [8, 14]),
    ("minecraft:diamond", 5, [1, 2]),
];

fn dissolve(h: &mut dyn ServerHost, l: LevelRef, near: [f64; 3], now: i64) -> Option<()> {
    for e in l.entities_in(h, near.map(|n| n - 16.), near.map(|n| n + 16.))? {
        let Some(item) = h.item_entity(e) else { continue };
        let (Some(stone), Some(pos)) = (item.stack(h), e.position(h)) else { continue };
        if stone.item().id(h) != STONE || !inside(h, l, [pos[0], pos[1] - 0.2, pos[2]]) {
            continue;
        }
        // Every stone has its own id, and the clock moves on for the rest of a stack.
        let luck = u64::from(e.id()).wrapping_add(now as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32;
        let mut pick = luck as u32 % 100;
        let (id, _, [min, max]) = ORES.into_iter().find(|(_, share, _)| {
            let found = pick < *share;
            pick = pick.saturating_sub(*share);
            found
        })?;
        let count = min + (luck >> 8) as u32 % (max - min + 1);
        let ore = stack(h, id, count)?;
        let [x, y, z] = pos;
        if !matches!(l.spawn_item(h, x, y + 0.3, z, ore, 10), Ok(Some(_))) {
            continue;
        }
        match stone.shrink(1) {
            Some(rest) => {
                let _ = item.set_stack(h, rest);
            }
            None => {
                e.discard(h);
            }
        }
        l.play_sound(h, "minecraft:block.fire.extinguish", pos, SoundSource::Blocks, 0.5, 1.5);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Swims in a pool whose surface is at 0 and returns the velocity and the height of the feet after every tick.
    fn dive(up: f64, from: f64) -> Vec<[f64; 2]> {
        let (mut speed, mut feet) = (0., from);
        (0..200)
            .map(|_| {
                feet += speed;
                speed = (speed - GRAVITY) * AIR[0];
                if feet < 0. {
                    speed = swim([0., speed, 0.], up, -feet)[1];
                }
                [speed, feet]
            })
            .collect()
    }

    #[test]
    fn acid_carries_like_water() {
        assert!((dive(0., -50.)[100][0] + 0.025).abs() < 1e-6);
        assert!((dive(1., -50.)[100][0] - 0.175).abs() < 1e-6);
        assert!(dive(-1., -50.)[50][0] < -0.2);
    }

    #[test]
    fn a_swimmer_gets_over_the_edge_of_a_pool() {
        let edge = 1. - surface(0);
        // Not only with the speed of a long way up, but again and again.
        for leap in dive(1., -3.)[80..].chunks(30) {
            assert!(leap.iter().any(|[_, feet]| *feet > edge + 0.05), "{leap:?}");
        }
    }

    #[test]
    fn the_shares_of_ore_add_up() {
        assert_eq!(ORES.iter().map(|(_, share, _)| share).sum::<u32>(), 100);
        assert!(ORES.iter().all(|(_, _, [min, max])| min < max));
    }
}
