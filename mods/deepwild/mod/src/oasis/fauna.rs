//! The animals of the oasis. What they have in common is here, and what each of them has on its mind in a file of its own.
mod antlion;
mod jerboa;
mod lacewing;
mod sandgrouse;

use crate::{
    Pos, mob_models,
    mobs::{self, Player, Point, Settler, animate, distance},
};
use antlion::Antlion;
use jerboa::Jerboa;
use lacewing::Lacewing;
use mod_api::*;
use sandgrouse::Sandgrouse;
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
};

pub const SANDGROUSE: &str = Sandgrouse::SETTLER.id;
pub const JERBOA: &str = Jerboa::SETTLER.id;
pub const ANTLION: &str = Antlion::SETTLER.id;
pub const LACEWING: &str = Lacewing::SETTLER.id;
const ALL: [&str; 4] = [SANDGROUSE, JERBOA, ANTLION, LACEWING];

/// Water that drips, pollen, and grains of the block that goes with them.
static DUST: OnceLock<[ParticleKey; 3]> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = DUST.set(["falling_water", "happy_villager", "block"].map(|name| r.particle_key(&format!("minecraft:{name}"))));
}
#[derive(Clone, Copy)]
enum Dust {
    Drops,
    Pollen,
    Sand,
}

/// What an animal keeps between two steps, and its health at the last one.
#[derive(Clone, Copy, Default)]
struct Life<A> {
    mind: A,
    health: f32,
    /// Fell into the water, and swims to this shore.
    swims: Option<Point>,
}
type Herd<A> = Mutex<BTreeMap<u32, Life<A>>>;

trait Animal: Copy + Default + Send + 'static {
    const SETTLER: Settler;
    fn herd() -> &'static Herd<Self>;
    /// Whether it has to be looked at in every tick. The others wait for their turn.
    fn busy(&self) -> bool;
    fn step(&mut self, h: &mut dyn ServerHost, body: &Body, players: &[Player]) -> Option<()>;
    /// It is in the water, where it can't go on with what it did. `false` if it flies out by itself.
    fn splash(&mut self, h: &mut dyn ServerHost, body: &Body) -> bool;
    /// The place for one in an open column, from its floor to its ceiling.
    fn seat(h: &dyn ServerHost, l: LevelRef, floor: Pos, ceiling: i32) -> Option<Point>;
}

/// An animal in this moment.
struct Body {
    e: EntityRef,
    mob: MobRef,
    l: LevelRef,
    now: i64,
    pos: Point,
    /// Somebody hurt it since the last step.
    hit: bool,
    /// Dice, others every step.
    mix: u32,
}
impl Body {
    fn says(&self, h: &mut dyn ServerHost, what: &str, volume: f32) {
        self.e.play_sound(h, &format!("deepwild:entity.{what}"), volume, 0.92 + (self.mix >> 5 & 15) as f32 / 90.);
    }
    fn dusts(&self, h: &mut dyn ServerHost, dust: Dust, at: Point, spread: f64, count: i32) {
        let Some(keys) = DUST.get() else { return };
        let state = if matches!(dust, Dust::Sand) { h.block_state_id("minecraft:sand") } else { None };
        let speed = if state.is_some() { 0.2 } else { 0. };
        self.l.send_particles(h, &ParticleOptions::simple(keys[dust as usize]), state, at, [spread, spread * 0.6, spread], speed, count);
    }
    fn shows(&self, h: &mut dyn ServerHost, clip: &str) {
        animate(h, self.e, clip, self.now);
    }
    fn faces(&self, h: &mut dyn ServerHost, to: Point) {
        mobs::face(h, self.e, self.pos, to);
    }
    /// Nothing but its own plans moves it. One in `rare` wears the second look.
    fn wakes(&self, h: &mut dyn ServerHost, second: &str, rare: u128) {
        self.mob.set_no_ai(h, true);
        self.mob.set_navigation_ticks(h, true);
        let second = if self.e.uuid(h).unwrap_or_default().is_multiple_of(rare) { second } else { "" };
        let _ = mob_models::look(h, self.e, |look| {
            look.skin = second.into();
            look.clip.clear();
        });
    }
    /// The closest player it is afraid of. Whoever sneaks may come close.
    fn threat<'a>(&self, players: &'a [Player], shy: f64) -> Option<&'a Player> {
        let near = players.iter().filter(|p| distance(p.pos, self.pos) < if p.quiet { shy * 0.3 } else { shy });
        near.min_by(|a, b| distance(a.pos, self.pos).total_cmp(&distance(b.pos, self.pos)))
    }
    /// A point some blocks away. `from` is what it moves away from.
    fn away(&self, from: Option<Point>, far: f64) -> Point {
        let turn = f64::from(self.mix >> 8 & 1023) / 1024.;
        let angle = match from {
            Some(from) => (self.pos[2] - from[2]).atan2(self.pos[0] - from[0]) + (turn - 0.5) * 1.6,
            None => turn * std::f64::consts::TAU,
        };
        [self.pos[0] + angle.cos() * far, self.pos[1], self.pos[2] + angle.sin() * far]
    }
    /// The same on foot, where it stays dry if it can.
    fn stroll(&self, h: &dyn ServerHost, from: Option<Point>, far: f64) -> Point {
        let tries = (0..4).map(|i| Body { mix: self.mix.rotate_left(i * 5), ..*self }.away(from, far));
        let mut dry = tries.filter_map(|to| ground(h, self.l, block(to), 4)).filter(|(_, soil)| soil != "minecraft:water");
        dry.next().map_or_else(|| self.away(from, far), |(at, _)| middle(at))
    }
    /// One tick of flight. `true` once it is there.
    fn flies(&self, h: &mut dyn ServerHost, to: Point, speed: f64) -> bool {
        let far = distance(self.pos, to);
        if far < 0.6 {
            return true;
        }
        let was = self.e.velocity(h).unwrap_or_default();
        let mut next = steer(was, self.pos, to, speed);
        // Over what is in its way.
        if self.e.horizontal_collision(h) == Some(true) {
            next[1] = speed * 0.8;
        }
        self.e.set_velocity(h, next);
        self.e.set_fall_distance(h, 0.);
        if next[0].hypot(next[2]) > 0.03 {
            self.faces(h, [self.pos[0] + next[0], self.pos[1], self.pos[2] + next[2]]);
        }
        false
    }
    /// One tick of swimming.
    fn swims(&self, h: &mut dyn ServerHost, shore: Point) {
        let was = self.e.velocity(h).unwrap_or_default();
        let [x, z] = [shore[0] - self.pos[0], shore[2] - self.pos[2]];
        let far = x.hypot(z).max(1e-3);
        // Up to the air, and over the edge once it is there.
        let up = if self.e.horizontal_collision(h) == Some(true) { 0.3 } else { (was[1] + 0.05).min(0.12) };
        self.e.set_velocity(h, [was[0] * 0.5 + x / far * 0.06, up, was[2] * 0.5 + z / far * 0.06]);
        self.faces(h, shore);
    }
}
/// A bird can't turn at once.
fn steer(was: Point, from: Point, to: Point, speed: f64) -> Point {
    let far = distance(from, to).max(1e-3);
    let speed = speed.min(far * 0.3);
    std::array::from_fn(|i| was[i] * 0.75 + (to[i] - from[i]) / far * speed * 0.25)
}

fn block(at: Point) -> Pos {
    at.map(|v| (v + 0.01).floor() as i32)
}
fn middle([x, y, z]: Pos) -> Point {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}
fn is_sand(name: &str) -> bool {
    matches!(
        name,
        "minecraft:sand" | "minecraft:red_sand" | "deepwild:wet_sand" | "deepwild:sprouting_sand" | "deepwild:loose_sand"
    )
}
/// The light under fulgurite is no obstacle for anybody.
fn free(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    mobs::name(h, l, at).is_some_and(|name| matches!(&*name, "minecraft:air" | "minecraft:cave_air" | "deepwild:shaft"))
}
/// The first free block over the ground, from some blocks above a point down to some below it, and what the ground is.
fn ground(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos, reach: i32) -> Option<(Pos, String)> {
    if !l.is_loaded(h, [x, y, z]) {
        return None;
    }
    let mut open = false;
    for y in (y - reach..=y + reach).rev() {
        let name = mobs::name(h, l, [x, y, z])?;
        let air = matches!(&*name, "minecraft:air" | "minecraft:cave_air" | "deepwild:shaft");
        if !air && open {
            return Some(([x, y + 1, z], name));
        }
        open = air;
    }
    None
}
/// A place on sand to land on or to walk to.
fn sand(h: &dyn ServerHost, l: LevelRef, near: Point, reach: i32) -> Option<Pos> {
    let (at, soil) = ground(h, l, block(near), reach)?;
    let [x, y, z] = at;
    (is_sand(&soil) && free(h, l, [x, y + 1, z])).then_some(at)
}
/// Points around, farther and farther away. The golden angle spreads them evenly.
fn around(from: Point, mix: u32) -> impl Iterator<Item = Point> {
    (0..36).map(move |i| {
        let (angle, far) = (f64::from(mix % 64 + i) * 2.399963, 2. + f64::from(i) * 0.8);
        [from[0] + angle.cos() * far, from[1], from[2] + angle.sin() * far]
    })
}
/// The closest of some points around that has open water, seen from above.
fn water(h: &dyn ServerHost, l: LevelRef, from: Point, mix: u32) -> Option<Pos> {
    around(from, mix).find_map(|at| {
        let (at, name) = ground(h, l, block(at), 24)?;
        (name == "minecraft:water").then_some(at)
    })
}
/// The closest of them that is dry.
fn shore(h: &dyn ServerHost, l: LevelRef, from: Point, mix: u32) -> Option<Point> {
    around(from, mix).find_map(|at| {
        let (at, name) = ground(h, l, block(at), 8)?;
        (name != "minecraft:water").then(|| middle(at))
    })
}

fn join<A: Animal>(id: u32, kind: &str) {
    if kind == A::SETTLER.id {
        A::herd().lock().unwrap().insert(id, Life::default());
    }
}
fn tick_of<A: Animal>(h: &mut dyn ServerHost, l: LevelRef, now: i64, players: &mut Option<Vec<Player>>, sample: bool) {
    let due = |(id, life): &(&u32, &Life<A>)| life.mind.busy() || life.swims.is_some() || (now + i64::from(**id)) % 5 == 0;
    let jobs: Vec<_> = A::herd().lock().unwrap().iter().filter(due).map(|(&id, &life)| (id, life)).collect();
    if jobs.is_empty() && !sample {
        return;
    }
    let players = players.get_or_insert_with(|| mobs::players(h, l));
    if sample {
        mobs::settle(h, l, now, players, &A::SETTLER, |h, floor, ceiling| A::seat(h, l, floor, ceiling));
    }
    // No lock spans a call into the host.
    for (id, mut life) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        let (Some(pos), Some(mob), Some(health)) = (e.position(h), h.mob(e), LivingRef::new(e).health(h)) else {
            continue;
        };
        let hit = health < std::mem::replace(&mut life.health, health);
        let body = Body { e, mob, l, now, pos, hit, mix: mobs::mix(e, now) };
        if e.is_in_water(h) == Some(true) && (life.swims.is_some() || life.mind.splash(h, &body)) {
            let to = life.swims.or_else(|| shore(h, l, pos, body.mix)).unwrap_or(pos);
            body.swims(h, to);
            // Once in a while it looks for a better way.
            life.swims = (body.mix % 64 != 0).then_some(to);
        } else {
            life.swims = None;
            life.mind.step(h, &body, players);
        }
        if let Some(kept) = A::herd().lock().unwrap().get_mut(&id) {
            *kept = life;
        }
    }
}

pub fn is_own(kind: &str) -> bool {
    ALL.contains(&kind)
}
pub fn joined(id: u32, kind: &str) {
    join::<Sandgrouse>(id, kind);
    join::<Jerboa>(id, kind);
    join::<Antlion>(id, kind);
    join::<Lacewing>(id, kind);
}
pub fn left(id: u32) {
    Sandgrouse::herd().lock().unwrap().remove(&id);
    Jerboa::herd().lock().unwrap().remove(&id);
    Antlion::herd().lock().unwrap().remove(&id);
    Lacewing::herd().lock().unwrap().remove(&id);
}
pub fn clear() {
    Sandgrouse::herd().lock().unwrap().clear();
    Jerboa::herd().lock().unwrap().clear();
    Antlion::herd().lock().unwrap().clear();
    Lacewing::herd().lock().unwrap().clear();
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let mut players = None;
    // Each kind looks for new places in a tick of its own.
    tick_of::<Sandgrouse>(h, l, now, &mut players, now % 80 == 10);
    tick_of::<Jerboa>(h, l, now, &mut players, now % 80 == 30);
    tick_of::<Antlion>(h, l, now, &mut players, now % 80 == 50);
    tick_of::<Lacewing>(h, l, now, &mut players, now % 80 == 70);
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if !is_own(event.kind) {
        return;
    }
    event.drops.clear();
    let table = event.kind.replace(':', ":entities/");
    let Some(e) = h.entity(event.entity).filter(|_| event.kind != LACEWING) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let loot = level.roll_loot(h, &table, pos, None, None);
    let drop = |stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10);
    event.drops.extend(loot.ok().flatten().unwrap_or_default().into_iter().map(drop));
}
/// What flies never falls.
pub fn floats(kind: &str, damage: &str) -> bool {
    damage == "minecraft:fall" && matches!(kind, SANDGROUSE | LACEWING | JERBOA)
}
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    jerboa::fed(h, event)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flight_comes_to_its_goal() {
        let (mut at, mut speed, to) = ([0., 0., 0.], [0.; 3], [9., 4., -6.]);
        for _ in 0..200 {
            speed = steer(speed, at, to, 0.3);
            at = std::array::from_fn(|i| at[i] + speed[i]);
            assert!(speed.iter().all(|v| v.abs() <= 0.3));
        }
        assert!(distance(at, to) < 0.6, "{at:?}");
    }

    #[test]
    fn every_animal_belongs_to_the_oasis() {
        let settlers = [Sandgrouse::SETTLER, Jerboa::SETTLER, Antlion::SETTLER, Lacewing::SETTLER];
        for settler in settlers {
            assert_eq!(settler.biome, super::super::ID);
            assert!(is_own(settler.id));
        }
        assert!(!is_own("minecraft:wolf"));
    }
}
