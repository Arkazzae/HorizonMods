//! Who lives in the Gravity Caves. None of them falls: each one moves by itself, with the game's own mind switched off.
pub mod keeper;
pub mod shardling;
pub mod tardigrade;

use super::{
    RING, field,
    ways::{self, Cell, V},
};
use crate::{
    Pos,
    mob_rates::Rates,
    mobs::{self, Home, Player, Settler, players},
    place::Dice,
};
use keeper::Keeper;
use mod_api::*;
use shardling::Shardling;
use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
};
use tardigrade::Tardigrade;

const KINDS: [&str; 3] = [keeper::ID, shardling::ID, tardigrade::ID];
/// What can't hurt somebody who floats between the rocks.
const HARMLESS: [&str; 4] = ["minecraft:in_wall", "minecraft:fall", "minecraft:cramming", "minecraft:fly_into_wall"];
/// What can't hurt rock.
const HEAT: [&str; 4] = ["minecraft:lava", "minecraft:in_fire", "minecraft:on_fire", "minecraft:hot_floor"];
const SETTLERS: [Settler; 2] = [
    Settler { id: tardigrade::ID, home: Home::Biome(super::ID), size: [0.9, 0.8], apart: 64., most: 4, above: super::layout::ROOF + 2 },
    Settler { id: shardling::ID, home: Home::Biome(super::ID), size: [0.8, 0.9], apart: 64., most: 3, above: super::layout::ROOF + 2 },
];
/// How near a player has to come before the Ring gets its keeper.
const WAKES: f64 = 56.;

/// Caves whose Ring has had its keeper. Nobody comes back once it is dead.
static GUARDED: AttachmentType<Vec<Pos>> = AttachmentType {
    namespace: crate::ID,
    name: "guarded_rings",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |all| {
            let numbers = all.iter().flatten().map(|n| Tag::Int(*n)).collect();
            Ok(Compound::from([("rings".into(), Tag::List(numbers))]))
        },
        decode: |data| {
            let Some(Tag::List(all)) = data.get(&"rings".into()) else { return Err(AttachmentError::Decode) };
            let ring = |at: &[Tag]| if let [Tag::Int(x), Tag::Int(y), Tag::Int(z)] = at { Ok([*x, *y, *z]) } else { Err(AttachmentError::Decode) };
            all.chunks(3).map(ring).collect()
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Somebody with a mind of their own.
trait Beast: Clone + Default {
    const ID: &'static str;
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()>;
}
struct Herd<T>(Mutex<BTreeMap<u32, T>>);
impl<T: Beast> Herd<T> {
    const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }
    fn all(&self) -> MutexGuard<'_, BTreeMap<u32, T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn join(&self, id: u32, kind: &str) {
        if kind == T::ID {
            self.all().insert(id, T::default());
        }
    }
    fn tick(&self, h: &mut dyn ServerHost, l: LevelRef, now: i64, players: &[Player]) {
        // No lock spans a call into the host.
        let all = self.all().clone();
        for (id, mut state) in all {
            let Some(e) = h.entity(id) else { continue };
            if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
                continue;
            }
            if T::ID != tardigrade::ID && e.is_on_fire(h) == Some(true) {
                e.clear_fire(h);
            }
            state.step(h, e, l, now, players);
            if let Some(kept) = self.all().get_mut(&id) {
                *kept = state;
            }
        }
    }
}
static KEEPERS: Herd<Keeper> = Herd::new();
static SHARDLINGS: Herd<Shardling> = Herd::new();
static TARDIGRADES: Herd<Tardigrade> = Herd::new();

pub fn is_own(kind: &str) -> bool {
    KINDS.contains(&kind)
}
pub fn join(id: u32, kind: &str) {
    KEEPERS.join(id, kind);
    SHARDLINGS.join(id, kind);
    TARDIGRADES.join(id, kind);
}
pub fn leave(id: u32) {
    KEEPERS.all().remove(&id);
    SHARDLINGS.all().remove(&id);
    TARDIGRADES.all().remove(&id);
}
pub fn clear() {
    KEEPERS.all().clear();
    SHARDLINGS.all().clear();
    TARDIGRADES.all().clear();
}

/// Switches off what the game would do with a beast.
fn settle_in(h: &mut dyn ServerHost, e: EntityRef) {
    if let Some(mob) = h.mob(e) {
        mob.set_no_ai(h, true);
        mob.set_navigation_ticks(h, true);
    }
    e.remove_tag(h, field::LIGHT);
    e.set_no_gravity(h, true);
}

/// Whether this does no harm to a beast.
pub fn unharmed(e: &LivingIncomingDamageEvent<'_>) -> bool {
    let by = &*e.source.damage_type;
    is_own(e.kind) && (HARMLESS.contains(&by) || e.kind != tardigrade::ID && HEAT.contains(&by))
}
pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    if e.kind == tardigrade::ID
        && let Some(beast) = TARDIGRADES.all().get(&(e.entity as u32))
    {
        e.container.set_new_damage(e.container.new_damage() * beast.skin());
    }
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if !is_own(event.kind) {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let name = event.kind.trim_start_matches("deepwild:");
    let mut left = level.roll_loot(h, &format!("deepwild:entities/{name}"), pos, None, None).ok().flatten().unwrap_or_default();
    if event.kind == shardling::ID {
        left.extend([Hand::Main, Hand::Off].into_iter().filter_map(|hand| LivingRef::new(e).hand_item(h, hand)));
    }
    event.drops.extend(left.into_iter().map(|stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10)));
}

pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != shardling::ID {
        return None;
    }
    shardling::interact(h, event)
}

/// Whoever takes the Ring apart wakes its keeper.
pub fn broke(h: &mut dyn ServerHost, e: &PlayerDestroyedBlockEvent) -> Option<()> {
    let name = e.state.block().id(h).to_string();
    if !name.ends_with("umbrite") && name != "deepwild:ring_heart" {
        return None;
    }
    let who = h.players().acting_player()?;
    let now = who.entity().level(h)?.game_time(h)?;
    if who.is_creative(h)? {
        return None;
    }
    for keeper in KEEPERS.all().values_mut() {
        keeper.disturb(e.pos.map(f64::from), who.entity().id(), now);
    }
    Some(())
}

/// Gives each Ring one keeper, when somebody comes near for the first time.
fn guard(h: &mut dyn ServerHost, l: LevelRef, players: &[Player]) -> Option<()> {
    if l.dimension().id(h)?.to_string() != "minecraft:overworld" || l.difficulty(h) == Some("peaceful") {
        return None;
    }
    for place in field::places() {
        let ring = place.world(RING);
        let middle: V = ring.map(|n| f64::from(n) + 0.5);
        if !players.iter().any(|player| mobs::distance(player.pos, middle) < WAKES) {
            continue;
        }
        let corners = [[-12, 0, -12], [12, 0, -12], [-12, 0, 12], [12, 0, 12]].map(|by| ways::step(ring, by));
        let mut guarded = GUARDED.get_existing(h, Holder::Level).ok()?.unwrap_or_default();
        if guarded.contains(&ring) || !corners.iter().all(|at| l.is_loaded(h, *at)) {
            continue;
        }
        guarded.push(ring);
        GUARDED.set(h, Holder::Level, guarded).ok()?;
        if Rates::read(h, "deepwild").tries(keeper::ID, ring) == 0 {
            continue;
        }
        let mut dice = Dice(ring.iter().fold(7, |sum, n| sum * 31 + *n as u64));
        let spot = (0..24).find_map(|_| {
            let by = [dice.unit() * 16. - 8., dice.unit() * 12. - 6., dice.unit() * 16. - 8.];
            let at = ways::nearest(&mut keeper::rock(h, l), ways::add(middle, by, 1.), 3)?;
            let pos = ways::add(ways::ground(at), ways::up(at), keeper::HIGH);
            (!players.iter().any(|player| mobs::distance(player.pos, pos) < 12.)).then_some(pos)
        });
        if let Some([x, y, z]) = spot
            && let Some(id) = h.summon("minecraft:overworld", keeper::ID, [x, y - keeper::MIDDLE, z], Compound::new())
            && let Some(mob) = h.entity(id).and_then(|e| h.mob(e))
        {
            mob.set_persistence_required(h);
        }
    }
    Some(())
}

/// Belongs to `level_tick_post` on the server, before the field pulls at anybody.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let beats = now % 80 == 40;
    if !beats && KEEPERS.all().is_empty() && SHARDLINGS.all().is_empty() && TARDIGRADES.all().is_empty() {
        return;
    }
    let players = players(h, l);
    if beats {
        guard(h, l, &players);
        for (i, settler) in SETTLERS.iter().enumerate() {
            mobs::settle(h, l, now, &players, settler, |h, at, top| {
                // The biome also reaches into common caves above.
                if !field::inside(h, l, at) {
                    return None;
                }
                let [x, y, z] = at.map(f64::from);
                // One swims in the middle of the air, the other one stays near the ground.
                let high = f64::from(top - at[1]);
                (high > 4.).then_some([x + 0.5, if i == 0 { y + high * 0.5 } else { y + 0.2 }, z + 0.5])
            });
        }
    }
    KEEPERS.tick(h, l, now, &players);
    SHARDLINGS.tick(h, l, now, &players);
    TARDIGRADES.tick(h, l, now, &players);
}

/// The speed of somebody who flies. The game forgets slow ones, so it is kept here.
#[derive(Clone, Default)]
struct Wings(V);
impl Wings {
    /// Steers towards a place. Gives back how far it still is.
    fn fly(&mut self, h: &mut dyn ServerHost, e: EntityRef, at: V, to: V, speed: f64, turns: f64) -> f64 {
        let way = ways::sub(to, at);
        let far = ways::long(way);
        self.beat(h, e, ways::unit(way).map(|n| n * speed.min(far * 0.2)), turns);
        if far > 0.6 && way[0].hypot(way[2]) > 0.3 {
            mobs::face(h, e, at, to);
        }
        far
    }
    fn beat(&mut self, h: &mut dyn ServerHost, e: EntityRef, want: V, turns: f64) {
        self.0 = ways::mix(self.0, want, turns);
        e.set_velocity(h, self.0);
    }
    fn rest(&mut self, h: &mut dyn ServerHost, e: EntityRef) {
        self.beat(h, e, [0.; 3], 0.12);
    }
    /// Somebody else gave it this speed.
    fn pushed(&mut self, h: &dyn Host, e: EntityRef) {
        self.0 = e.velocity(h).unwrap_or_default();
    }
}
/// A free place around a point, with nothing but air and threads between.
fn air(h: &dyn ServerHost, l: LevelRef, at: V, by: V) -> Option<V> {
    let to = ways::add(at, by, 1.);
    let steps = (ways::long(by) * 2.) as i32 + 1;
    let mut look = keeper::rock(h, l);
    let clear = (1..=steps).all(|i| look(ways::mix(at, to, f64::from(i) / f64::from(steps)).map(|n| n.floor() as i32)) == Cell::Free);
    clear.then_some(to)
}
/// The first free place of a few that the dice name.
fn somewhere(h: &dyn ServerHost, l: LevelRef, at: V, dice: u32, wide: f64, high: f64) -> Option<V> {
    (0..8).find_map(|i| air(h, l, at, {
        let near = 1. - f64::from(i) * 0.1;
        around(dice.rotate_left(i * 5).wrapping_mul(0x9E37_79B1), wide * near, high * near)
    }))
}
/// Dice of a beast as a step to somewhere around it.
fn around(dice: u32, wide: f64, high: f64) -> V {
    let part = |shift: u32| f64::from(dice >> shift & 255) / 127.5 - 1.;
    [part(0) * wide, part(8) * high, part(16) * wide]
}
