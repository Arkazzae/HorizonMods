//! Lumps of acid that a spitter shoots. They fly in an arc and burst on whatever they meet.
use super::{acid, bugs::Foe, gear, spray};
use crate::mobs::{Point, distance};
use mod_api::*;
use std::sync::Mutex;

const PULL: f64 = 0.04;
/// Blocks a tick, and the damage of a hit before armour.
const SPEED: f64 = 0.75;
const DAMAGE: f32 = 4.;
/// How close to the middle of a player a lump has to come.
const WIDE: f64 = 0.55;

struct Lump {
    from: EntityRef,
    level: LevelRef,
    at: Point,
    speed: Point,
    left: i32,
}
static LUMPS: Mutex<Vec<Lump>> = Mutex::new(Vec::new());

pub fn clear() {
    LUMPS.lock().unwrap().clear();
}
pub fn flying() -> bool {
    !LUMPS.lock().unwrap().is_empty()
}

/// The speed with which something falls on `to`.
fn aim(from: Point, to: Point) -> Point {
    let ticks = (distance(from, to) / SPEED).max(1.);
    let [x, y, z] = std::array::from_fn(|i| (to[i] - from[i]) / ticks);
    [x, y + PULL * (ticks + 1.) / 2., z]
}

pub fn shoot(level: LevelRef, from: EntityRef, at: Point, to: Point) {
    LUMPS.lock().unwrap().push(Lump { from, level, at, speed: aim(at, to), left: 60 });
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef, foes: &[Foe]) {
    let mut lumps = Vec::new();
    LUMPS.lock().unwrap().retain_mut(|lump| {
        let here = lump.level == l;
        if here {
            lumps.push(Lump { ..*lump });
        }
        !here
    });
    for mut lump in lumps {
        let before = lump.at;
        lump.speed[1] -= PULL;
        lump.at = std::array::from_fn(|i| before[i] + lump.speed[i]);
        lump.left -= 1;
        let hit = foes.iter().find(|foe| foe.player.prey && meets(before, lump.at, foe.player.pos));
        if let Some(foe) = hit {
            let shooter = Some(lump.from).filter(|e| e.is_alive(h) == Some(true));
            if foe.player.entity.hurt(h, "minecraft:mob_projectile", DAMAGE, shooter, shooter) == Some(true) {
                acid::eat(h, LivingRef::new(foe.player.entity));
            } else if LivingRef::new(foe.player.entity).is_blocking(h) == Some(true) {
                gear::corrode(h, LivingRef::new(foe.player.entity));
            }
        }
        if hit.is_some() || lump.left <= 0 || l.line_of_sight(h, before, lump.at) != Some(true) {
            spray::splash(h, l, before);
            l.play_sound(h, "deepwild:entity.brood_spitter.splash", before, SoundSource::Hostile, 0.8, 1.);
            continue;
        }
        spray::trail(h, l, before, lump.at);
        LUMPS.lock().unwrap().push(lump);
    }
}

/// Whether a way of one tick touches a player who stands at `feet`.
fn meets(from: Point, to: Point, feet: Point) -> bool {
    (0..=4).any(|i| {
        let [x, y, z]: Point = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * f64::from(i) / 4. - feet[k]);
        x.hypot(z) < WIDE && (-0.2..2.).contains(&y)
    })
}

#[test]
fn a_lump_falls_where_it_is_aimed() {
    for to in [[8., 0., 0.], [3., 4., -9.], [14., -6., 5.]] {
        let (mut at, mut speed, mut best) = ([0.; 3], aim([0.; 3], to), f64::MAX);
        for _ in 0..60 {
            let before = at;
            speed[1] -= PULL;
            at = std::array::from_fn(|i| at[i] + speed[i]);
            best = best.min(distance(at, to));
            if meets(before, at, [to[0], to[1] - 1., to[2]]) {
                best = 0.;
            }
        }
        assert!(best == 0., "{to:?} {best}");
    }
}
