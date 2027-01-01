//! The whale: big, slow and calm. It looks for a long way through the open sea, comes up for air with a spout that can be
//! seen from afar, and shows its tail when it goes down again. Calves keep to the nearest adult, and adults to one of them.
use crate::{
    haunts, mob_models,
    mob_rates::Rates,
    mobs::{self, Player, Point, animate, distance},
    place::Dice,
    storm::herd::{Beast, Crowd, Herd},
};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

pub const ID: &str = "deepwild:whale";
/// Where nature brings them, and the heights at which it looks for room.
const SEAS: [&str; 3] = ["minecraft:deep_ocean", "minecraft:deep_cold_ocean", "minecraft:deep_lukewarm_ocean"];
const HEIGHTS: [i32; 3] = [52, 47, 42];
/// Ticks between two looks for a place, and how many of them come to something in the right sea.
const EVERY: i64 = 60;
const LUCK: f64 = 0.04;
/// Width and height of its box.
const SIZE: [f64; 2] = [3.6, 2.9];
static WHALES: Herd<Swim> = Herd::new();
/// Whales and the displays that draw them (`mob_models::LONG`).
static BODIES: Mutex<Vec<(EntityRef, EntityRef)>> = Mutex::new(Vec::new());
/// The box of a display holds the whole whale in any pose, even when the whale is a few ticks ahead of it.
const ROOM: f64 = 22.;
const MINUTE: i64 = 1200;
const DAY: i64 = 24000;
/// Tags: when nature brought it here, and when a calf is grown.
const WILD: &str = "deepwild_wild_";
const GROWN: &str = "deepwild_grown_";
/// How far away it is still sent to players.
const SEEN: f64 = 160.;
/// From its belly to its back. Half a block of the back shows when it breathes.
const TALL: f64 = 2.8;
const SHOWN: f64 = 0.5;
/// How far its nose is from its middle.
const NOSE: f64 = 7.;
/// Where pods were met, how far apart they are and how long a place stays empty.
static MET: haunts::Store = haunts::store("whales");
const APART: f64 = 224.;
const AGAIN: i64 = 2 * DAY;

struct Drops {
    mist: ParticleKey,
    splash: ParticleKey,
    bubble: ParticleKey,
}
static DROPS: OnceLock<Drops> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut key = |id| r.particle_key(id);
    let _ = DROPS.set(Drops { mist: key("minecraft:cloud"), splash: key("minecraft:splash"), bubble: key("minecraft:bubble") });
}

pub fn join(id: u32, kind: &str) {
    WHALES.join(id, kind);
}
pub fn leave(id: u32) {
    WHALES.leave(id);
}
pub fn clear() {
    WHALES.clear();
    BODIES.lock().unwrap().clear();
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let mut crowd = Crowd::new(l);
    WHALES.tick(h, l, now, &mut crowd);
    sweep(h, l);
    if now % EVERY == 0 && l.dimension().id(h).is_some_and(|id| id == "minecraft:overworld") {
        let players = crowd.get(h);
        settle(h, l, now, players);
    }
}
/// A whale leaves nothing behind.
pub fn drops(event: &mut LivingDropsEvent<'_>) {
    if event.kind == ID {
        event.drops.clear();
    }
}

/// Takes away the displays of whales that are gone from this level.
fn sweep(h: &mut dyn ServerHost, l: LevelRef) {
    let gone = |(whale, body): &mut (EntityRef, EntityRef)| match body.level(h) {
        Some(level) => level == l && whale.kind(h).is_none(),
        None => true,
    };
    let gone: Vec<_> = BODIES.lock().unwrap().extract_if(.., gone).collect();
    for (_, body) in gone {
        body.discard(h);
    }
}

/// What it is busy with. Each starts at `Swim::since`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Cruise,
    /// On its way up for air.
    Rise,
    /// At the surface, where it blows a few times.
    Breathe,
    /// Head down, tail up.
    Dive,
    Feed,
    /// Down, to take a run for a leap.
    Aim,
    /// Up and out of the water.
    Leap,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Swim {
    awake: bool,
    /// Which way it swims, which way it turns to and which way it would like to go, in degrees.
    yaw: f32,
    course: f32,
    want: f32,
    speed: f64,
    climb: f64,
    /// The height it keeps.
    level: f64,
    act: Act,
    since: i64,
    /// When it changes its mind, when it needs air, when it eats and when it sings.
    turns: i64,
    breath: i64,
    meal: i64,
    song: i64,
    blown: i64,
    mate: Option<u32>,
    /// Others close to it, and how it gives way to them, in blocks a tick.
    near: [Option<u32>; 4],
    body: Option<EntityRef>,
    aside: Point,
    health: f32,
    scared: i64,
    flying: bool,
}

/// The water over a whale: the height of the surface, and whether there is air over it.
#[derive(Clone, Copy, Debug)]
struct Top {
    y: f64,
    open: bool,
}

fn block(p: Point) -> [i32; 3] {
    p.map(|v| v.floor() as i32)
}
fn water(h: &dyn Host, l: LevelRef, p: Point) -> bool {
    let at = block(p);
    l.is_loaded(h, at) && l.block(h, at).is_some_and(|b| {
        let id = b.id(h);
        id == "minecraft:water" || id == "minecraft:seagrass" || id == "minecraft:tall_seagrass" || id == "minecraft:kelp" || id == "minecraft:kelp_plant"
    })
}
/// The way ahead for a yaw: x and z.
fn ahead(yaw: f32) -> [f64; 2] {
    let a = f64::from(yaw).to_radians();
    [-a.sin(), a.cos()]
}
fn towards([x, z]: [f64; 2]) -> f32 {
    (-x).atan2(z).to_degrees() as f32
}
fn turn(from: f32, to: f32) -> f32 {
    (to - from + 180.).rem_euclid(360.) - 180.
}
/// `x` to the left, `y` up and `z` ahead of a place.
fn beside([x, y, z]: Point, yaw: f32, [left, up, on]: Point) -> Point {
    let [fx, fz] = ahead(yaw);
    [x + fx * on + fz * left, y + up, z + fz * on - fx * left]
}

/// A whale in the water: where it is, which way it swims and its size.
type Shape = (Point, f32, f64);

/// How far apart two whales are, from the spine of one to that of the other, and the way from the second to the first.
fn gap(one: Shape, other: Shape) -> (f64, Point) {
    let spine = |(at, yaw, size): Shape| (-4..=3).map(move |i| beside(at, yaw, [0., 1.3 * size, f64::from(i * 2 + 1) * size]));
    let mut best = (f64::MAX, [0.; 3]);
    for a in spine(one) {
        for b in spine(other) {
            let far = distance(a, b);
            if far < best.0 {
                best = (far, [0, 1, 2].map(|i| (a[i] - b[i]) / far.max(0.01)));
            }
        }
    }
    best
}
/// How a whale gives way to another one, in blocks a tick. The smaller one gives way more.
fn avoid(one: Shape, other: Shape) -> Point {
    let (far, way) = gap(one, other);
    let room = 2.3 * (one.2 + other.2) + 0.6;
    let by = ((room - far) * 0.03).clamp(0., 0.08) * if one.2 > other.2 { 0.3 } else { 1. };
    way.map(|v| v * by)
}

fn top(h: &dyn Host, l: LevelRef, [x, y, z]: Point) -> Option<Top> {
    let up = (1..56).find(|i| !water(h, l, [x, y + f64::from(*i), z]))?;
    let at = block([x, y + f64::from(up), z]);
    let open = l.block(h, at).is_some_and(|b| b.id(h) == "minecraft:air");
    Some(Top { y: f64::from(at[1]) - if open { 0.11 } else { 0. }, open })
}
/// How deep the water under a place is, up to `most`.
fn depth(h: &dyn Host, l: LevelRef, [x, y, z]: Point, most: i32) -> f64 {
    f64::from((1..=most).find(|i| !water(h, l, [x, y - f64::from(*i), z])).unwrap_or(most + 1) - 1)
}
/// How far it gets in one direction before something is in its way, up to `far`.
fn reach(h: &dyn Host, l: LevelRef, at: Point, yaw: f32, far: f64) -> f64 {
    let steps = (far / 3.) as i32;
    let blocked = |i: &i32| {
        let on = f64::from(*i) * 3.;
        [[0., 0.4, on], [0., 2.4, on], [-2.6, 1.2, on], [2.6, 1.2, on]].iter().any(|by| !water(h, l, beside(at, yaw, *by)))
    };
    (1..=steps).find(blocked).map_or(far, |i| f64::from(i - 1) * 3.)
}
/// Whether there is room for a whole whale.
fn room(h: &dyn Host, l: LevelRef, at: Point) -> bool {
    (0..8).all(|i| reach(h, l, at, i as f32 * 45., 9.) >= 9.) && depth(h, l, at, 6) >= 4. && top(h, l, at).is_some_and(|t| t.open)
}
/// What one of a pod is saved with. The second one is a calf.
fn born(index: usize, now: i64) -> Compound {
    let mut data = Compound::from(["NoAI", "NoGravity", "PersistenceRequired"].map(|key| (key.into(), Tag::Byte(1))));
    data.insert("Tags".into(), Tag::List(vec![Tag::String(format!("{WILD}{now}").as_str().into())]));
    if index == 1 {
        data.insert("IsBaby".into(), Tag::Byte(1));
    }
    data
}

/// Where one of a pod fits in a column of the sea: enough water, and nothing in it.
fn berth(h: &dyn ServerHost, l: LevelRef, [x, y, z]: [i32; 3]) -> Option<Point> {
    let is_sea = l.is_loaded(h, [x, y, z]) && l.biome_at(h, [x, y, z]).is_some_and(|id| SEAS.contains(&id.as_str()));
    let at = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
    let half = SIZE[0] / 2.;
    let body = [at[0] - half, at[1], at[2] - half, at[0] + half, at[1] + SIZE[1], at[2] + half];
    let wet = |up: i32| l.block(h, [x, y + up, z]) == h.block_key("minecraft:water");
    (is_sea && (0..3).all(wet) && l.has_collisions(h, body) == Some(false)).then_some(at)
}
/// Brings a pod to a deep sea now and then, far enough away that nobody sees it appear.
fn settle(h: &mut dyn ServerHost, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
    if !mobs::may_settle(h, l) {
        return None;
    }
    let dimension = l.dimension().id(h)?.to_string();
    let tries = Rates::read(h, crate::ID).tries(ID, now);
    for player in players {
        let mut rng = rng_of(player.entity, now);
        for _ in 0..2 * tries {
            let (angle, away) = (rng.range(0., std::f64::consts::TAU), rng.range(58., 94.));
            let [x, _, z] = player.pos;
            let spot = [x + angle.cos() * away, z + angle.sin() * away].map(|v| v.floor() as i32);
            if rng.unit() >= LUCK {
                continue;
            }
            let Some(pod) = pod(h, l, spot, players, &mut rng) else { continue };
            if haunts::claim(h, &MET, pod[0], now, APART, AGAIN) {
                for (i, at) in pod.into_iter().enumerate() {
                    h.summon(&dimension, ID, at, born(i, now));
                }
            }
            break;
        }
    }
    Some(())
}
/// The places of one to three whales around a spot.
fn pod(h: &dyn ServerHost, l: LevelRef, [x, z]: [i32; 2], players: &[Player], rng: &mut Dice) -> Option<Vec<Point>> {
    let safe = |at: &Point| players.iter().all(|p| distance(p.pos, *at) > 24.);
    let first = HEIGHTS.iter().find_map(|&y| berth(h, l, [x, y, z]).filter(|at| safe(at) && room(h, l, *at)))?;
    let near = l.entities_in(h, first.map(|v| v - 48.), first.map(|v| v + 48.))?;
    if near.iter().any(|e| e.kind(h).is_some_and(|kind| kind.id(h) == ID)) {
        return None;
    }
    let size = rng.roll(1, 3) as usize;
    let around = [(8, 0), (-8, 0), (0, 8), (0, -8), (8, 8), (-8, 8), (-8, -8), (8, -8), (12, 4), (-12, -4), (4, -12), (-4, 12)];
    let start = rng.roll(0, around.len() as i32 - 1) as usize;
    let [x, y, z] = block(first);
    let others = around.iter().cycle().skip(start).take(around.len()).filter_map(|(dx, dz)| {
        (-2..=2).rev().find_map(|dy| berth(h, l, [x + dx, y + dy, z + dz]).filter(safe))
    });
    Some(std::iter::once(first).chain(others).take(size).collect())
}

fn spray(h: &mut dyn ServerHost, l: LevelRef, key: ParticleKey, at: Point, spread: Point, speed: f64, count: i32) {
    l.send_particles_forced(h, &ParticleOptions::simple(key), None, at, spread, speed, count);
}

impl Beast for Swim {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        true
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        if !self.awake {
            self.awake = true;
            self.wake(h, e, pos, now, &mut rng_of(e, now));
        }
        self.swim(h, l, e, pos, now, players)
    }
}
impl Swim {
    fn start(&mut self, act: Act, now: i64) {
        (self.act, self.since) = (act, now);
    }

    /// The first look at the world, after it was born or loaded.
    fn wake(&mut self, h: &mut dyn ServerHost, e: EntityRef, pos: Point, now: i64, rng: &mut Dice) {
        self.yaw = e.rotation(h).map_or(0., |[yaw, _]| yaw);
        (self.course, self.want, self.level) = (self.yaw, self.yaw, pos[1]);
        self.speed = 0.06;
        self.breath = now + MINUTE / 4 + i64::from(rng.roll(0, 900));
        self.meal = now + MINUTE + i64::from(rng.roll(0, 2400));
        self.song = now + 200 + i64::from(rng.roll(0, 900));
        self.health = LivingRef::new(e).health(h).unwrap_or_default();
        e.set_tracking_range(h, Some(SEEN));
        e.set_no_gravity(h, true);
        if let Some(mob) = h.mob(e) {
            mob.set_no_ai(h, true);
            mob.set_navigation_ticks(h, true);
            mob.set_persistence_required(h);
        }
        let calf = LivingRef::new(e).baby(h) == Some(true);
        if calf && e.tags(h).is_some_and(|tags| mobs::read(&tags, GROWN) == 0) {
            mobs::write(h, e, GROWN, now + 3 * DAY);
        }
        let _ = mob_models::look(h, e, |look| look.skin = if calf { "calf" } else { "default" }.into());
    }

    /// Brings along the display that draws it, or makes one. It is never saved.
    fn embody(&mut self, h: &mut dyn ServerHost, e: EntityRef, [x, y, z]: Point) {
        let at = [x, y + 1.3 - ROOM / 2., z];
        if self.body.is_some_and(|body| body.teleport_to(h, at, None)) {
            return;
        }
        let dim = h.dimension().to_owned();
        let Some(body) = h.summon(&dim, "minecraft:item_display", at, Compound::new()).and_then(|id| h.entity(id)) else { return };
        let ready = body.set_saved(h, false)
            && h.display(body).is_some_and(|display| {
                display.set_width(h, ROOM as f32) && display.set_height(h, ROOM as f32) && display.set_view_range(h, 4.) && display.set_teleport_duration(h, 3)
            })
            && mob_models::look(h, body, |look| look.draws = Some(e.id())).is_ok();
        if ready {
            self.body = Some(body);
            BODIES.lock().unwrap().push((e, body));
        } else {
            body.discard(h);
        }
    }

    /// Whom it keeps to: a calf to the nearest adult, an adult to the one that was there first.
    fn seek(&mut self, h: &dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, calf: bool) {
        let all = l.entities_in(h, pos.map(|v| v - 44.), pos.map(|v| v + 44.)).unwrap_or_default();
        let is_other = |other: &EntityRef| *other != e && other.kind(h).is_some_and(|k| k.id(h) == ID) && other.is_alive(h) == Some(true);
        let others: Vec<_> = all.into_iter().filter(is_other).collect();
        let mut close: Vec<_> = others.iter().filter_map(|o| Some((distance(o.position(h)?, pos), o.id()))).collect();
        close.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.near = std::array::from_fn(|i| close.get(i).filter(|(far, _)| *far < 30.).map(|(_, id)| *id));
        let adults = others.into_iter().filter(|other| {
            LivingRef::new(*other).baby(h) == Some(false)
                && (calf || other.id() < e.id())
        });
        let order = |other: &EntityRef| {
            let far = other.position(h).map_or(f64::MAX, |p| distance(p, pos));
            if calf { far } else { f64::from(other.id()) }
        };
        self.mate = adults.min_by(|a, b| order(a).total_cmp(&order(b))).map(|mate| mate.id());
    }

    /// Where it would like to go: beside its mate, away from whoever hurt it, or wherever it pleases.
    fn wish(&mut self, h: &dyn ServerHost, e: EntityRef, pos: Point, calf: bool, threat: Option<Point>, now: i64, rng: &mut Dice) {
        if now < self.scared {
            if let Some(p) = threat {
                self.want = towards([pos[0] - p[0], pos[2] - p[2]]);
            }
            return;
        }
        let mate = self.mate.and_then(|id| h.entity(id));
        if let Some((at, [yaw, _])) = mate.and_then(|m| m.position(h).zip(m.rotation(h))) {
            let side = if e.id() % 2 == 0 { 1. } else { -1. };
            let slot = beside(at, yaw, if calf { [side * 4., 0.7, -1.] } else { [side * 9., -0.8, -6.] });
            let far = (slot[0] - pos[0]).hypot(slot[2] - pos[2]);
            let goal = beside(slot, yaw, [0., 0., 14.]);
            self.want = towards([goal[0] - pos[0], goal[2] - pos[2]]);
            // How far it has fallen behind.
            let [fx, fz] = ahead(yaw);
            let behind = (slot[0] - pos[0]) * fx + (slot[2] - pos[2]) * fz;
            self.speed = (0.11 + behind * 0.012 + (far - 12.).max(0.) * 0.002).clamp(0.05, 0.24);
            if matches!(self.act, Act::Cruise | Act::Feed) {
                self.level = slot[1];
            }
        } else if now >= self.turns {
            self.turns = now + 240 + i64::from(rng.roll(0, 360));
            self.want = self.yaw + rng.range(-75., 75.) as f32;
            self.level += rng.range(-5., 5.);
        }
    }

    /// Gives way to the others, so that no two swim through each other.
    fn yields(&mut self, h: &dyn ServerHost, pos: Point, size: f64) {
        self.aside = [0.; 3];
        for other in self.near.into_iter().flatten().filter_map(|id| h.entity(id)) {
            if let Some((at, [yaw, _])) = other.position(h).zip(other.rotation(h)) {
                let its = if LivingRef::new(other).baby(h) == Some(true) { 0.5 } else { 1. };
                let by = avoid((pos, self.yaw, size), (at, yaw, its));
                self.aside = [0, 1, 2].map(|i| self.aside[i] + by[i]);
            }
        }
    }

    /// The way closest to the one it wants that leads through open water.
    fn steer(&mut self, h: &dyn ServerHost, l: LevelRef, pos: Point) -> f64 {
        let mut best = (-1., self.want);
        for off in [0., 24., -24., 50., -50., 80., -80., 115., -115., 150., -150., 180.] {
            let free = reach(h, l, pos, self.want + off, 27.);
            if free > best.0 {
                best = (free, self.want + off);
            }
            if free >= 18. {
                break;
            }
        }
        self.course = best.1;
        reach(h, l, pos, self.yaw, 15.)
    }

    /// Keeps it between the ground and the surface.
    fn bound(&mut self, h: &dyn ServerHost, l: LevelRef, pos: Point, over: Option<Top>, size: f64) {
        let nose = beside(pos, self.yaw, [0., 0., NOSE * size + 2.]);
        let low = [pos, nose].map(|p| p[1] - depth(h, l, p, 9) + 2.).into_iter().fold(f64::MIN, f64::max);
        let high = match over {
            Some(Top { y, open: true }) => y - (TALL - SHOWN) * size,
            Some(Top { y, .. }) => y - TALL * size - 0.6,
            None => f64::MAX,
        };
        let calm = if matches!(self.act, Act::Rise | Act::Breathe) || self.mate.is_some() { high } else { high - 3. };
        self.level = self.level.max(low).min(calm);
    }

    /// Decides what comes next. `high` is where its back shows.
    fn act(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, over: Option<Top>, size: f64, now: i64, rng: &mut Dice) {
        let age = now - self.since;
        let high = over.filter(|t| t.open).map(|t| t.y - (TALL - SHOWN) * size);
        let calf = size < 1.;
        match self.act {
            Act::Cruise if now >= self.breath => {
                // Under ice there is no air. It tries again a little later.
                let Some(high) = high else {
                    self.breath = now + 100;
                    return;
                };
                let deep = high - pos[1] + depth(h, l, pos, 14);
                if !calf && deep > 13. && rng.unit() < 0.16 {
                    self.start(Act::Aim, now);
                    self.level = (high - 11.).max(pos[1] - depth(h, l, pos, 14) + 2.);
                } else {
                    self.start(Act::Rise, now);
                }
            }
            Act::Cruise if now >= self.meal && !calf => {
                self.start(Act::Feed, now);
                self.meal = now + 2 * MINUTE + i64::from(rng.roll(0, 3600));
                animate(h, e, "feed", now);
            }
            Act::Feed if age >= 120 => self.start(Act::Cruise, now),
            Act::Rise => match high {
                Some(high) => {
                    self.level = high;
                    if pos[1] > high - 0.35 {
                        self.start(Act::Breathe, now);
                        self.blown = 0;
                    } else if age > 900 {
                        self.start(Act::Cruise, now);
                        self.breath = now + 200;
                    }
                }
                None => {
                    self.start(Act::Cruise, now);
                    self.breath = now + 100;
                }
            },
            Act::Breathe => {
                if let Some(high) = high {
                    self.level = high;
                }
                if now >= self.blown + 75 {
                    self.blown = now;
                    self.blow(h, l, e, pos, size);
                }
                if age > 230 {
                    self.start(Act::Dive, now);
                    self.breath = now + MINUTE + i64::from(rng.roll(0, 1500));
                    self.level = pos[1] - rng.range(9., 17.) * size.max(0.7);
                    if !calf {
                        animate(h, e, "dive", now);
                    }
                }
            }
            Act::Dive if age >= 100 => self.start(Act::Cruise, now),
            Act::Aim if pos[1] <= self.level + 1. || age > 260 => {
                self.start(Act::Leap, now);
                animate(h, e, "breach", now);
            }
            _ => {}
        }
    }

    /// Air and water from its blowhole.
    fn blow(&self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, size: f64) {
        e.play_sound(h, "deepwild:entity.whale.blow", if size < 1. { 1.5 } else { 3. }, if size < 1. { 1.4 } else { 1. });
        let Some(drops) = DROPS.get() else { return };
        let hole = beside(pos, self.yaw, [0., 2.9 * size, 2.7 * size]);
        for i in 0..30 {
            // Two jets that lean away from each other and come apart on the way.
            let side = [0.17, -0.17, 0.08, -0.08, 0.13, -0.13][i % 6];
            let [x, _, z] = beside([0.; 3], self.yaw, [side, 0., [-0.05, 0.03, -0.11][i / 2 % 3]]);
            spray(h, l, drops.mist, hole, [x, 1., z], (0.16 + 0.017 * i as f64) * size, 0);
        }
        spray(h, l, drops.splash, hole, [0.5 * size, 0.3, 0.5 * size], 0.2, 24);
    }

    /// Water thrown up all around it, at the height of the surface.
    fn splash(&self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, surface: f64, big: f64) {
        e.play_sound(h, "deepwild:entity.whale.splash", 1. + big as f32 * 2., 1.);
        let Some(drops) = DROPS.get() else { return };
        let middle = [pos[0], surface + 0.1, pos[2]];
        for i in 0..(30. + 60. * big) as i32 {
            let (sin, cos) = (f64::from(i) * 2.4).sin_cos();
            let side = [sin * 2.4, 0., cos * 6. * big + 1.];
            let out = beside([0.; 3], self.yaw, [sin * 0.45, 0.8 + 0.25 * f64::from(i % 4), cos * 0.3]);
            spray(h, l, drops.mist, beside(middle, self.yaw, side), out, (0.16 + 0.05 * f64::from(i % 5)) * (0.5 + big * 0.6), 0);
        }
        for on in [-5., -2., 1., 4., 7.] {
            spray(h, l, drops.splash, beside(middle, self.yaw, [0., 0., on * big]), [1.9, 0.2, 1.6], 0.3, (70. * big) as i32);
        }
    }

    /// The last strokes, the flight and the fall of a leap. True while nothing else steers it.
    fn leap(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, wet: bool, over: Option<Top>, now: i64) -> bool {
        if self.flying {
            e.set_no_gravity(h, wet);
            if !wet || e.velocity(h).is_some_and(|v| v[1] > 0.05) {
                return true;
            }
            self.flying = false;
            self.splash(h, l, e, pos, over.map_or(pos[1] + 1., |t| t.y), 1.);
            self.climb = -0.22;
            self.level = pos[1] - 9.;
            self.breath = now + MINUTE + i64::from(rng_of(e, now).roll(0, 1500));
            self.start(Act::Cruise, now);
            animate(h, e, "", now);
            return false;
        }
        if self.act != Act::Leap {
            return false;
        }
        let Some(Top { y, open: true }) = over else {
            self.climb = self.climb.min(0.1);
            self.start(Act::Cruise, now);
            animate(h, e, "", now);
            return false;
        };
        self.climb = (self.climb.max(0.) + 0.055).min(0.98);
        self.speed = (self.speed + 0.008).min(0.24);
        if pos[1] + TALL > y {
            self.flying = true;
            self.splash(h, l, e, pos, y, 0.5);
        }
        false
    }

    fn feel(&mut self, h: &mut dyn ServerHost, e: EntityRef, pos: Point, now: i64) {
        let health = LivingRef::new(e).health(h).unwrap_or_default();
        if health < self.health {
            self.scared = now + 400;
            self.level = pos[1] - 12.;
            if self.act != Act::Leap {
                self.start(Act::Cruise, now);
            }
            self.breath = self.breath.max(now + 500);
        }
        self.health = health;
    }

    /// What it does in one tick.
    fn swim(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, now: i64, players: &[Player]) -> Option<()> {
        let calf = LivingRef::new(e).baby(h) == Some(true);
        let size = if calf { 0.5 } else { 1. };
        let mut rng = rng_of(e, now);
        let beat = now + i64::from(e.id());
        let wet = e.is_in_water(h) == Some(true);
        if beat % 100 == 0 && self.leaves(h, e, pos, calf, now, players) {
            return Some(());
        }
        if beat % 3 == 0 {
            self.embody(h, e, pos);
        }
        self.feel(h, e, pos, now);
        if !wet && !self.flying {
            // Stranded. It may still slide back.
            e.set_no_gravity(h, false);
            if now % 40 == 0 {
                e.hurt(h, "minecraft:dry_out", 1., None, None);
            }
            return Some(());
        }
        let over = top(h, l, pos);
        if self.leap(h, l, e, pos, wet, over, now) {
            return Some(());
        }
        e.set_no_gravity(h, true);
        if beat % 40 == 0 {
            self.seek(h, l, e, pos, calf);
        }
        if beat % 10 == 0 {
            let near = players.iter().map(|p| p.pos).min_by(|a, b| distance(*a, pos).total_cmp(&distance(*b, pos)));
            self.wish(h, e, pos, calf, near, now, &mut rng);
            let free = self.steer(h, l, pos);
            if now < self.scared || self.mate.is_none() && self.act != Act::Leap {
                let calm = match self.act {
                    Act::Feed => 0.06,
                    Act::Breathe => 0.07,
                    _ => 0.11,
                };
                self.speed += (if now < self.scared { 0.26 } else { calm } - self.speed).clamp(-0.03, 0.03);
            }
            if free < 6. && self.act != Act::Leap {
                self.speed = self.speed.min(0.04);
            }
            self.bound(h, l, pos, over, size);
        }
        if self.act != Act::Leap {
            self.act(h, l, e, pos, over, size, now, &mut rng);
            let hurry = now < self.scared || matches!(self.act, Act::Rise | Act::Dive | Act::Aim);
            let most = if hurry { 0.13 } else { 0.07 };
            let climb = ((self.level - pos[1]) * 0.035).clamp(-most, most);
            self.climb += (climb - self.climb).clamp(-0.012, 0.012);
        }
        if beat % 4 == 0 {
            self.yields(h, pos, size);
        }
        let nimble = if now < self.scared || calf { 1.7 } else { 0.75 };
        self.yaw += turn(self.yaw, self.course).clamp(-nimble, nimble);
        let [x, z] = ahead(self.yaw);
        e.set_rotation(h, self.yaw, 0.);
        let _ = e.set_body_yaw(h, self.yaw);
        e.set_head_yaw(h, self.yaw);
        let [east, up, south] = self.aside;
        // Under the surface it makes way only to the side.
        let shown = over.is_some_and(|t| pos[1] + up + (TALL - SHOWN) * size > t.y);
        let up = if shown { up.min(0.) } else { up };
        e.set_velocity(h, [x * self.speed + east, self.climb + up, z * self.speed + south]);
        if beat % 5 == 0 {
            self.seem(h, l, e, pos, calf, now, &mut rng);
        }
        Some(())
    }

    /// Clips, bubbles and its song.
    fn seem(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, calf: bool, now: i64, rng: &mut Dice) {
        let clip = match self.act {
            _ if now < self.scared => "flee",
            Act::Cruise if self.speed < 0.085 => "idle",
            Act::Cruise | Act::Rise | Act::Breathe | Act::Aim => "",
            // Those show their clip once, at the start.
            Act::Dive | Act::Feed | Act::Leap => return self.bubbles(h, l, pos, now),
        };
        animate(h, e, clip, now);
        if now >= self.song && !calf {
            self.song = now + 500 + i64::from(rng.roll(0, 1100));
            if self.act == Act::Cruise {
                e.play_sound(h, "deepwild:entity.whale.song", 4., rng.range(0.9, 1.1) as f32);
            }
        }
    }
    fn bubbles(&self, h: &mut dyn ServerHost, l: LevelRef, pos: Point, now: i64) {
        if self.act == Act::Feed
            && (15..75).contains(&(now - self.since))
            && let Some(drops) = DROPS.get()
        {
            let mouth = beside(pos, self.yaw, [0., 1.2, NOSE - 1.]);
            l.send_particles(h, &ParticleOptions::simple(drops.bubble), None, mouth, [1.1, 0.5, 1.1], 0.1, 10);
        }
    }

    /// A calf grows up. A wild whale moves on after a day when nobody is around.
    fn leaves(&mut self, h: &mut dyn ServerHost, e: EntityRef, pos: Point, calf: bool, now: i64, players: &[Player]) -> bool {
        let Some(tags) = e.tags(h) else { return false };
        if calf && now >= mobs::read(&tags, GROWN) {
            mobs::write(h, e, GROWN, 0);
            if let Some(mob) = h.mob(e) {
                mob.set_baby(h, false);
            }
            let _ = mob_models::look(h, e, |look| look.skin = "default".into());
        }
        let came = mobs::read(&tags, WILD);
        let alone = players.iter().all(|p| distance(p.pos, pos) > SEEN);
        let named = e.custom_name(h).is_ok_and(|name| name.is_some());
        came > 0 && now - came > DAY && alone && !named && e.discard(h)
    }
}

fn rng_of(e: EntityRef, now: i64) -> Dice {
    Dice(now as u64 ^ u64::from(e.id()).rotate_left(29))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_agree_with_each_other() {
        for yaw in [-170., -90., -30., 0., 45., 120.] {
            assert!(turn(yaw, towards(ahead(yaw))).abs() < 0.01);
            let [x, _, z] = beside([0.; 3], yaw, [0., 0., 2.]);
            assert!(turn(yaw, towards([x, z])).abs() < 0.01);
        }
        // Facing south, its left is east.
        let [x, _, z] = beside([0.; 3], 0., [1., 0., 0.]);
        assert!((x - 1.).abs() < 1e-9 && z.abs() < 1e-9);
        assert_eq!(turn(170., -170.), 20.);
    }

    #[test]
    fn they_give_way_to_each_other() {
        let mother = ([0., 50., 0.], 0., 1.);
        // A calf in her side goes away from her, and she hardly moves.
        let calf = ([1.5, 50.8, -2.], 10., 0.5);
        let ([x, ..], [back, ..]) = (avoid(calf, mother), avoid(mother, calf));
        assert!(x > 0.03 && back < 0. && back > -0.03, "{x} {back}");
        assert_eq!(avoid(([6., 50., 0.], 0., 1.), mother), [0.; 3]);
        // Nose to tail is close enough as well.
        assert!(gap(([0., 50., 15.], 0., 1.), mother).0 < 2.);
    }

    #[test]
    fn one_calf_in_a_pod() {
        let calf = |index| born(index, 70).get(&"IsBaby".into()).is_some();
        assert_eq!([0, 1, 2].map(calf), [false, true, false]);
    }

    #[test]
    fn its_clips_are_there() {
        let model = crate::models::MODELS.iter().find(|m| ID.ends_with(m.id)).unwrap();
        for clip in ["idle", "swim", "flee", "feed", "dive", "breach"] {
            assert!(model.clip(clip).is_some(), "{clip}");
        }
        assert!(model.skin("calf").is_some());
    }
}
