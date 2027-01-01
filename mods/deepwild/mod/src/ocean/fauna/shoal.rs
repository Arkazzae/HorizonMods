//! Small fish in schools. Blind Fish feel every move in the water and part before a swimmer. Glass Fish let the current
//! carry them to the sea.
use super::{KEPT, nearest, swim};
use crate::{
    mobs::{self, Point, distance},
    ocean::{noise::swirl, pull},
    storm::herd::Crowd,
};
use mod_api::*;
use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

pub const BLIND: &str = "deepwild:blind_fish";
pub const GLASS: &str = "deepwild:glass_fish";
/// From here on nobody sees how smoothly they swim, and from there on they are gone after a while.
const SMOOTH: f64 = 44.;
const GONE: f64 = 84.;
/// Ticks between two thoughts.
const THINKS: i64 = 6;

#[derive(Clone, Copy, Default)]
struct Fish {
    glass: bool,
    awake: bool,
    kept: bool,
    level: Option<LevelRef>,
    pos: Point,
    v: Point,
    goal: Point,
    flees: i64,
    health: f32,
}
static FISH: Mutex<BTreeMap<u32, Fish>> = Mutex::new(BTreeMap::new());
fn all() -> MutexGuard<'static, BTreeMap<u32, Fish>> {
    FISH.lock().unwrap_or_else(PoisonError::into_inner)
}
pub fn join(id: u32, kind: &str) {
    if kind == BLIND || kind == GLASS {
        all().insert(id, Fish { glass: kind == GLASS, ..Fish::default() });
    }
}
pub fn leave(id: u32) {
    all().remove(&id);
}
pub fn clear() {
    all().clear();
}
/// How many fish are near a place.
pub fn count(at: Point, far: f64) -> usize {
    all().values().filter(|fish| fish.awake && distance(fish.pos, at) < far).count()
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef, now: i64, crowd: &mut Crowd) {
    let fish = all().clone();
    for (&id, fish) in &fish {
        if fish.level.is_some_and(|level| level != l) {
            continue;
        }
        let players = crowd.get(h);
        let far = nearest(players, fish.pos).map_or(f64::MAX, |(_, far)| far);
        let thinks = (now + i64::from(id)) % THINKS == 0;
        if fish.awake && far > SMOOTH && !thinks {
            continue;
        }
        let Some(e) = h.entity(id).filter(|e| e.level(h) == Some(l) && e.is_alive(h) == Some(true)) else { continue };
        let mut next = *fish;
        next.level = Some(l);
        if step(h, l, e, &mut next, now, thinks, far, players).is_some() {
            if let Some(kept) = all().get_mut(&id) {
                *kept = next;
            }
        }
    }
}

fn step(h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, fish: &mut Fish, now: i64, thinks: bool, far: f64, players: &[mobs::Player]) -> Option<()> {
    let pos = e.position(h)?;
    fish.pos = pos;
    if !fish.awake {
        swim::wake(h, e);
        fish.awake = true;
        fish.kept = e.tags(h)?.iter().any(|tag| tag == KEPT);
        fish.health = LivingRef::new(e).health(h)?;
    }
    if !swim::is_afloat(h, e) {
        // Out of the water it flops and dies, as fish do.
        if thinks && e.on_ground(h) == Some(true) {
            let luck = mobs::mix(e, now);
            e.set_velocity(h, [f64::from(luck & 15) / 90. - 0.08, 0.32, f64::from(luck >> 4 & 15) / 90. - 0.08]);
            if now % 20 < THINKS {
                e.hurt(h, "minecraft:dry_out", 1., None, None);
            }
        }
        return Some(());
    }
    if thinks {
        if far > GONE && !fish.kept && mobs::mix(e, now).is_multiple_of(50) {
            e.discard(h);
            return None;
        }
        think(h, l, e, fish, now, players);
    }
    let turn = if now < fish.flees { 0.3 } else { 0.1 };
    let (goal, mut v) = (fish.goal, fish.v);
    swim::drive(h, l, e, pos, &mut v, goal, turn);
    fish.v = v;
    Some(())
}

fn think(h: &dyn ServerHost, l: LevelRef, e: EntityRef, fish: &mut Fish, now: i64, players: &[mobs::Player]) {
    let (pos, id) = (fish.pos, e.id());
    let health = LivingRef::new(e).health(h).unwrap_or(fish.health);
    let hurt = health < std::mem::replace(&mut fish.health, health);
    // They all follow the same slow noise, which keeps a school together without a leader.
    let spot = [pos[0] / 17., pos[1] / 13., pos[2] / 17. + now as f64 / 260.].map(|v| v as f32);
    let drift = |salt: u32| f64::from(swirl(salt + u32::from(fish.glass) * 9, spot));
    let mut way = [drift(1) * 2., drift(2) * 0.7, drift(3) * 2.];
    let (mut middle, mut count) = ([0.; 3], 0.);
    for (_, other) in all().iter().filter(|(other, _)| **other != id) {
        let off = swim::add(pos, other.pos, -1.);
        let apart = swim::length(off);
        if other.glass != fish.glass || apart > 7. {
            continue;
        }
        (middle, count) = (swim::add(middle, other.pos, 1.), count + 1.);
        way = swim::add(way, other.v, 2.2);
        if apart < 0.9 {
            way = swim::add(way, off, 0.9 / apart.max(0.1));
        }
    }
    if count > 0. {
        way = swim::add(way, swim::add(middle.map(|v| v / count), pos, -1.), 0.16);
    }
    let long = swim::length(way).max(0.01);
    let mut speed = 0.03 + 0.05 * (long / 2.).min(1.);
    if let Some((player, far)) = nearest(players, pos)
        && (far < 3.4 && !player.quiet || hurt)
    {
        way = swim::way(player.pos, pos);
        way[1] *= 0.4;
        speed = 0.26;
        fish.flees = now + 16;
    }
    let long = swim::length(way).max(0.01);
    way = way.map(|v| v / long);
    way[1] = way[1].clamp(-0.5, 0.5);
    let flow = pull::flow([pos[0], pos[1] + 0.2, pos[2]]).map(|flow| flow.map(|v| f64::from(v) / 20.));
    if let (true, Some(flow)) = (fish.glass && now >= fish.flees, flow) {
        // It hardly swims where the water does it all.
        fish.goal = swim::add(flow.map(|v| v * 0.8), way, 0.02);
        return;
    }
    let free = swim::clear_way(h, l, [pos[0], pos[1] + 0.2, pos[2]], way, if now < fish.flees { 2. } else { 1.6 }, id);
    fish.goal = free.map_or([0., 0.02, 0.], |way| way.map(|v| v * speed));
}
