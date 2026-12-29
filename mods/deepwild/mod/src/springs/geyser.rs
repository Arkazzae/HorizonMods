//! The geyser under the spring. It erupts every three quarters of a minute, or when redstone tells it to, and throws
//! whoever swims above it out of the chimney, towards where they look. Someone who sneaks stays in the water.
use super::{plants::HORSETAIL, steam};
use crate::{
    Pos,
    achievements::earn,
    mobs::{Point, name, players},
};
use mod_api::*;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Mutex, OnceLock},
};

pub const ID: &str = "deepwild:geyser";
/// The lizard of the springs is at home here and stays.
const HOME: &str = "friendsandfoes:springback";
const WHISTLE: &str = "deepwild:block.horsetail.whistle";
const ERUPT: &str = "deepwild:block.geyser.erupt";
/// Ticks from one eruption to the next, how long one lasts, and how long before it the horsetails whistle.
const EVERY: i64 = 900;
const LASTS: i64 = 80;
const WARNS: i64 = 100;
/// The warning after a redstone signal.
const HURRIES: i64 = 30;
/// How high a geyser can reach, and how high it throws at least and under a closed roof.
const REACH: i32 = 80;
const LEAST: f64 = 14.;
const CLOSED: f64 = 40.;
/// Ticks in which someone it threw is safe from their fall.
const SOFT: i64 = 200;

type Place = (LevelRef, Pos);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vent {
    /// The start of the eruption that is running or comes next.
    start: i64,
    powered: bool,
    warned: bool,
    /// How high this eruption throws.
    top: f64,
}
static VENTS: Mutex<Option<HashMap<Place, (Vent, i64)>>> = Mutex::new(None);
/// Who was thrown, and until when their fall is soft.
static THROWN: Mutex<BTreeMap<u32, i64>> = Mutex::new(BTreeMap::new());

/// Splashes, and the drops that rain out of the jet.
static DROPS: OnceLock<[ParticleKey; 2]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = DROPS.set(["minecraft:splash", "minecraft:falling_water"].map(|name| r.particle_key(name)));
    let kind = r.block_entity_type("geyser").blocks(&[ID]).build();
    r.block_entity_part(&kind, Geyser).expect("a geyser that ticks");
}
/// What the game keeps of a geyser that generates with its cave.
pub fn saved() -> Compound {
    Compound::from([("id".into(), Tag::String(ID.into()))])
}
pub fn clear() {
    *VENTS.lock().unwrap() = None;
    THROWN.lock().unwrap().clear();
}
/// Whether a geyser is close enough to heat the water at a place.
pub fn heats(l: LevelRef, [x, y, z]: Pos, now: i64) -> bool {
    VENTS.lock().unwrap().iter().flatten().any(|((level, [a, b, c]), (_, seen))| {
        *level == l && now - seen < 40 && (x - a).abs().max((z - c).abs()) <= 5 && (0..=8).contains(&(y - b))
    })
}
/// Takes the harm out of the fall after an eruption.
pub fn soft_landing(event: &LivingIncomingDamageEvent<'_>) -> bool {
    event.source.damage_type == "minecraft:fall"
        && THROWN.lock().unwrap().remove(&(event.entity as u32)).is_some()
}

impl Vent {
    /// The first eruption of its own rhythm that still leaves time for a warning.
    fn next(now: i64, [x, y, z]: Pos) -> Self {
        let own = i64::from(x).wrapping_mul(341) ^ i64::from(z).wrapping_mul(577) ^ i64::from(y);
        let soon = now + WARNS;
        Vent { start: soon + (own - soon).rem_euclid(EVERY), powered: false, warned: false, top: 0. }
    }
    /// Redstone starts an eruption of its own, unless one is close.
    fn signal(&mut self, now: i64, on: bool) {
        if on && !self.powered && !(-HURRIES..LASTS).contains(&(now - self.start)) {
            self.start = now + HURRIES;
            self.warned = false;
        }
        self.powered = on;
    }
}

struct Geyser;
#[mod_api::horizon_part]
impl BlockPart for Geyser {}
#[mod_api::horizon_part]
impl BlockEntityPart for Geyser {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks |= event.block == ID;
    }
    fn block_entity_tick(&self, h: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        if let Some(level) = h.level(h.dimension()) {
            step(h, level, event.pos);
        }
    }
}

fn water(h: &dyn ServerHost, l: LevelRef, pos: Pos) -> bool {
    l.fluid_state(h, pos).is_some_and(|f| f.fluid.id(h) == "minecraft:water")
}

fn step(h: &mut dyn ServerHost, l: LevelRef, pos: Pos) -> Option<()> {
    let now = l.game_time(h)?;
    let known = VENTS.lock().unwrap().get_or_insert_default().get(&(l, pos)).copied();
    // One that was away starts over.
    let mut vent = known.filter(|(_, seen)| now - seen < 40).map_or_else(|| Vent::next(now, pos), |(vent, _)| vent);
    vent.signal(now, l.has_neighbor_signal(h, pos));
    let [x, y, z] = pos;
    let deep = (1..=12).take_while(|i| water(h, l, [x, y + i, z])).count() as i32;
    let surface = [f64::from(x) + 0.5, f64::from(y + 1 + deep), f64::from(z) + 0.5];
    let age = now - vent.start;
    if age >= LASTS {
        vent = Vent { powered: vent.powered, ..Vent::next(now, pos) };
    } else if deep > 0 && age >= -WARNS {
        if !vent.warned {
            vent.warned = true;
            whistle(h, l, pos);
        }
        if age < 0 {
            simmer(h, l, surface, age);
        } else {
            if age == 0 || vent.top == 0. {
                vent.top = top(h, l, pos, deep);
                l.play_sound(h, ERUPT, surface, SoundSource::Blocks, 2., 1.);
            }
            spout(h, l, surface, vent.top, age);
            throw(h, l, pos, vent.top, now);
        }
    }
    VENTS.lock().unwrap().get_or_insert_default().insert((l, pos), (vent, now));
    if now % 100 == 0 {
        THROWN.lock().unwrap().retain(|_, until| *until > now);
    }
    Some(())
}

/// The nearest horsetails call out before an eruption.
fn whistle(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: Pos) {
    let mut found = Vec::new();
    for dy in -4..=6 {
        for dx in -14i32..=14 {
            for dz in -14i32..=14 {
                let at = [x + dx, y + dy, z + dz];
                let reed = |at| name(h, l, at).as_deref() == Some(HORSETAIL);
                // A tall one whistles once, from its top.
                if l.is_loaded(h, at) && reed(at) && !reed([at[0], at[1] + 1, at[2]]) {
                    found.push((dx * dx + dz * dz, at));
                }
            }
        }
    }
    found.sort_unstable();
    // Not all of them, or they would drown each other out.
    let step = (found.len() / 4).max(1);
    for (i, (_, [x, y, z])) in found.iter().step_by(step).take(4).enumerate() {
        let at = [f64::from(*x) + 0.5, f64::from(*y) + 0.95, f64::from(*z) + 0.5];
        l.play_sound(h, WHISTLE, at, SoundSource::Blocks, 0.7, 0.94 + 0.05 * i as f32);
    }
    if let Some(puff) = steam::puff() {
        for (_, [x, y, z]) in found.iter().take(24) {
            let at = [f64::from(*x) + 0.5, f64::from(*y) + 1., f64::from(*z) + 0.5];
            l.send_particles(h, &puff, None, at, [0., 1., 0.], 0.07, 0);
        }
    }
}

/// The water stirs more and more.
fn simmer(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: Point, age: i64) {
    if age % 4 != 0 {
        return;
    }
    let near = 1. + age as f64 / WARNS as f64;
    if let Some([splash, _]) = DROPS.get() {
        let count = 4 + (20. * near) as i32;
        l.send_particles(h, &ParticleOptions::simple(*splash), None, [x, y + 0.05, z], [0.9, 0., 0.9], 0.1, count);
    }
    if age % 12 == 0 {
        let pitch = 0.5 + 0.5 * near as f32;
        l.play_sound(h, "minecraft:block.bubble_column.upwards_ambient", [x, y, z], SoundSource::Blocks, 1.2, pitch);
    }
}

fn spout(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: Point, top: f64, age: i64) {
    // The jet climbs in the first half second, and sinks back in the last one.
    let high = (top - y) * (age as f64 / 10.).min((LASTS - age) as f64 / 14.).min(1.);
    if let Some([plume, spout]) = steam::jet() {
        // Particles only reach those within 32 blocks, so a long jet goes out in parts.
        let parts = (high / 12.).ceil().max(1.);
        for part in 0..parts as i32 {
            let middle = y + high * (f64::from(part) + 0.4) / parts;
            let long = high / parts * 0.3;
            l.send_particles(h, &spout, None, [x, middle, z], [0.3, long, 0.3], 0., 12);
            l.send_particles(h, &plume, None, [x, middle, z], [0.5, long, 0.5], 0.02, 2);
        }
        if age > 8 {
            l.send_particles(h, &plume, None, [x, y + high + 0.5, z], [0.9, 0.7, 0.9], 0.06, 5);
        }
    }
    for (key, count) in DROPS.get().into_iter().flatten().zip([14, 5]) {
        let at = [x, y + high * 0.5, z];
        l.send_particles(h, &ParticleOptions::simple(*key), None, at, [0.45, high * 0.28, 0.45], 0.2, count);
    }
}

/// How high an eruption reaches: over the ground around its chimney, but never into a roof.
fn top(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos, deep: i32) -> f64 {
    let free = |up: i32| {
        let [a, b, c] = [x, y + up, z].map(f64::from);
        l.collision_boxes(h, [a + 0.2, b + 0.01, c + 0.2, a + 0.8, b + 0.99, c + 0.8]).is_some_and(|boxes| boxes.is_empty())
    };
    let roof = (deep + 1..=REACH).take_while(|&up| free(up)).last().unwrap_or(deep);
    let ground = [[8, 0], [6, 6], [0, 8], [-6, 6], [-8, 0], [-6, -6], [0, -8], [6, -6]]
        .into_iter()
        .filter_map(|[a, b]| {
            let sky = |up: i32| l.can_see_sky(h, [x + a, y + up, z + b]) == Some(true);
            // Everything above the first place with a sky has one too.
            let (mut low, mut high) = (0, REACH);
            if !sky(high) {
                return None;
            }
            while low < high {
                let middle = (low + high) / 2;
                if sky(middle) { high = middle } else { low = middle + 1 }
            }
            Some(high)
        })
        .max();
    f64::from(y) + reach(ground, roof)
}
fn reach(ground: Option<i32>, roof: i32) -> f64 {
    ground.map_or(CLOSED, |up| f64::from(up + 4)).max(LEAST).min(f64::from(roof) - 1.5)
}

fn throw(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: Pos, top: f64, now: i64) {
    let [a, b, c] = [x, y, z].map(f64::from);
    let people = players(h, l);
    let Some(near) = l.entities_in(h, [a - 1.5, b + 1., c - 1.5], [a + 2.5, top + 1., c + 2.5]) else {
        return;
    };
    for e in near {
        let who = people.iter().find(|p| p.entity.id() == e.id()).map(|p| p.who);
        let stays = match who {
            Some(_) => e.is_crouching(h) == Some(true),
            // Things that lie in the water go on cooking.
            None => h.mob(e).is_none() || e.kind(h).is_none_or(|kind| kind.id(h) == HOME),
        };
        let Some(pos) = e.position(h).filter(|_| !stays) else { continue };
        let look = e.view_vector(h).unwrap_or([1., 0., 0.]);
        let speed = push(pos, [a + 0.5, c + 0.5], top, look);
        match who {
            Some(who) => who.set_velocity(h, speed),
            None => e.set_velocity(h, speed),
        };
        e.set_fall_distance(h, 0.);
        let first = THROWN.lock().unwrap().insert(e.id(), now + SOFT).is_none();
        if let Some(who) = who.filter(|_| first) {
            earn(h, who, "deepwild:geyser");
        }
    }
}
/// The speed someone gets: up along the middle of the jet, and at its top away over the edge.
fn push([x, y, z]: Point, middle: [f64; 2], top: f64, look: Point) -> Point {
    let left = top - y;
    if left > 1.2 {
        let centre = [middle[0] - x, middle[1] - z].map(|d| (d * 0.18).clamp(-0.25, 0.25));
        return [centre[0], (0.4 + left * 0.1).min(1.3), centre[1]];
    }
    let flat = look[0].hypot(look[2]);
    let [dx, dz] = if flat < 0.05 { [1., 0.] } else { [look[0] / flat, look[2] / flat] };
    [dx * 0.95, 0.5, dz * 0.95]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eruptions_keep_their_rhythm() {
        let pos = [1032, 27, 696];
        for now in [0, 1, 777, 123_456] {
            let vent = Vent::next(now, pos);
            let wait = vent.start - now;
            assert!((WARNS..WARNS + EVERY).contains(&wait), "{wait}");
            // The next one comes after a full round.
            assert_eq!(Vent::next(vent.start + LASTS, pos).start, vent.start + EVERY);
        }
    }

    #[test]
    fn redstone_starts_one_and_only_on_its_edge() {
        let mut vent = Vent { start: 1000, powered: false, warned: false, top: 0. };
        vent.signal(100, true);
        assert_eq!(vent.start, 100 + HURRIES);
        vent.signal(300, true);
        assert_eq!(vent.start, 100 + HURRIES);
        // Not while one is running or about to.
        let mut vent = Vent { start: 1000, powered: false, warned: true, top: 0. };
        vent.signal(1040, true);
        assert_eq!(vent.start, 1000);
    }

    #[test]
    fn a_jet_clears_the_ground_and_stops_below_a_roof() {
        assert_eq!(reach(Some(44), 80), 48.);
        assert_eq!(reach(Some(0), 80), LEAST);
        assert_eq!(reach(None, 80), CLOSED);
        assert_eq!(reach(None, 20), 18.5);
    }

    /// Flies someone up the chimney with the drag and gravity of the game.
    #[test]
    fn a_throw_ends_beside_the_chimney() {
        let (ground, top, middle) = (75., 79., [0.5, 0.5]);
        let mut pos = [1.4, 31., -0.6];
        let mut speed = [0.; 3];
        let mut out = false;
        for age in 0..LASTS * 2 {
            let inside = (pos[0] - 0.5f64).abs() < 2. && (pos[2] - 0.5f64).abs() < 2. && pos[1] < top + 1.;
            if age < LASTS && inside {
                speed = push(pos, middle, top, [0.6, -0.4, 0.8]);
            }
            for i in 0..3 {
                pos[i] += speed[i];
            }
            speed = [speed[0] * 0.91, (speed[1] - 0.08) * 0.98, speed[2] * 0.91];
            let away = (pos[0] - 0.5).hypot(pos[2] - 0.5);
            // From above the ground it can only come down on it, from below only hit the wall.
            if out && pos[1] <= ground {
                assert!(away > 5.5, "falls back in at {pos:?}");
                return;
            }
            out |= pos[1] > ground;
            assert!(out || away < 3., "hits the wall at {pos:?}");
        }
        panic!("never lands: {pos:?}");
    }
}
