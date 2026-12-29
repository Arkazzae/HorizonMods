//! A bubble that swells on acid and bursts, a drop that falls and splashes where it lands, and flecks that fly around.
use mod_api::*;
use std::sync::{Arc, OnceLock};

const IDS: [&str; 3] = ["deepwild:acid_bubble", "deepwild:acid_drop", "deepwild:acid_fleck"];
static KEYS: OnceLock<[ParticleKey; 3]> = OnceLock::new();
/// The last ticks of a bubble, in which it is only splashes.
const BURSTS: i32 = 4;
/// A drop hangs so many ticks, and looks so many blocks down for a floor.
const HANGS: i32 = 8;
const FALLS: i32 = 16;

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(IDS.map(|id| r.particle_key(id)));
}
pub fn providers(providers: &mut dyn ParticleProviders) {
    let [bubble, drop, fleck] = IDS.map(String::from);
    providers.register(bubble, Arc::new(Bubble));
    providers.register(drop, Arc::new(Drop));
    providers.register(fleck, Arc::new(Fleck));
}

/// A bubble on acid, `at` its surface.
pub fn bubble(host: &mut dyn ClientHost, at: [f64; 3]) {
    if let Some([key, ..]) = KEYS.get() {
        host.add_particle(&ParticleOptions::simple(*key), at, [0.; 3]);
    }
}
/// A drop that hangs at `at` and falls on what is under it. It gets the way down as its speed.
pub fn drop(host: &mut dyn ClientHost, at: [f64; 3]) {
    let [x, y, z] = at.map(|v| v.floor() as i32);
    let floor = (1..=FALLS).map(|down| y - down).find_map(|y| {
        if let Some(surface) = super::acid::surface_at(host, [x, y, z]) {
            return Some(surface);
        }
        let tops = host.block_collision([x, y, z]).into_iter().map(|[.., top, _]| top);
        tops.reduce(f64::max).map(|top| f64::from(y) + top)
    });
    if let Some([_, key, _]) = KEYS.get() {
        let way = floor.map_or(f64::from(FALLS), |floor| at[1] - floor);
        host.add_particle(&ParticleOptions::simple(*key), at, [0., -way, 0.]);
    }
}

/// What a lump of acid leaves in the air, and what is left of it when it bursts.
pub fn trail(h: &mut dyn ServerHost, l: LevelRef, from: [f64; 3], to: [f64; 3]) {
    let Some([.., fleck]) = KEYS.get() else { return };
    for i in 0..3 {
        let at = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * f64::from(i) / 3.);
        l.send_particles(h, &ParticleOptions::simple(*fleck), None, at, [0.07; 3], 0.01, 3);
    }
}
pub fn splash(h: &mut dyn ServerHost, l: LevelRef, at: [f64; 3]) {
    let Some([bubble, _, fleck]) = KEYS.get() else { return };
    l.send_particles(h, &ParticleOptions::simple(*fleck), None, at, [0.15; 3], 0.14, 26);
    l.send_particles(h, &ParticleOptions::simple(*bubble), None, at, [0.3, 0.2, 0.3], 0., 2);
}

/// Acid spurts from the floor in rings.
pub fn quake(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: [f64; 3], reach: f64) {
    let Some([.., fleck]) = KEYS.get() else { return };
    let fleck = ParticleOptions::simple(*fleck);
    for ring in 1..=4 {
        let far = reach * f64::from(ring) / 4.;
        let count = 10 * ring;
        for i in 0..count {
            let way = f64::from(i) / f64::from(count) * std::f64::consts::TAU;
            // Without a count the spread is the way it flies.
            let at = [x + way.cos() * far, y + 0.15, z + way.sin() * far];
            for up in [0.16, 0.26, 0.36] {
                l.send_particles(h, &fleck, None, at, [way.cos() * 0.05, up, way.sin() * 0.05], 1., 0);
            }
        }
    }
}

struct Bubble;
impl ParticleProvider for Bubble {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            p.state[0] = f64::from(p.size);
        }
        let left = p.lifetime - p.age;
        let part = (f64::from(p.age) / f64::from((p.lifetime - BURSTS).max(1))).min(1.);
        p.frame = if left < BURSTS { 2 } else { u32::from(part > 0.35) };
        p.size = (p.state[0] * if left < BURSTS { 1.5 } else { 0.6 + 0.4 * part }) as f32;
        if left >= BURSTS {
            p.position[1] += 0.006;
        }
    }
}

struct Drop;
impl ParticleProvider for Drop {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            p.state[0] = p.position[1] + std::mem::take(&mut p.velocity[1]) + 0.04;
        }
        // It hangs for a moment before it lets go.
        if p.age <= HANGS || p.frame == 1 {
            return;
        }
        p.velocity[1] = (p.velocity[1] - 0.04).max(-0.7);
        p.position[1] = (p.position[1] + p.velocity[1]).max(p.state[0]);
        if p.position[1] == p.state[0] {
            (p.frame, p.lifetime) = (1, p.age + BURSTS);
        }
    }
}

struct Fleck;
impl ParticleProvider for Fleck {
    fn tick(&self, p: &mut ModParticle) {
        p.velocity[1] -= 0.035;
        for (at, speed) in p.position.iter_mut().zip(&mut p.velocity) {
            *at += *speed;
            *speed *= 0.96;
        }
        p.frame = (p.age * 3 / p.lifetime.max(1)).clamp(0, 2) as u32;
    }
}

#[test]
fn a_bubble_bursts_and_a_drop_falls() {
    let new = |lifetime| ModParticle {
        position: [0.; 3],
        previous: [0.; 3],
        velocity: [0.; 3],
        age: 0,
        lifetime,
        size: 0.1,
        rgba: [1.; 4],
        frame: 0,
        removed: false,
        state: [0.; 4],
    };
    let (mut bubble, mut drop, mut frames) = (new(26), new(60), vec![]);
    drop.velocity[1] = -5.;
    for age in 1..=26 {
        (bubble.age, drop.age) = (age, age);
        Bubble.tick(&mut bubble);
        Drop.tick(&mut drop);
        frames.push(bubble.frame);
    }
    assert!(frames.is_sorted() && frames.contains(&0) && frames.contains(&1) && frames.ends_with(&[2]));
    assert!(bubble.position[1] < 0.2);
    assert!(drop.frame == 1 && (drop.position[1] + 4.96).abs() < 1e-9 && drop.lifetime < 60, "{drop:?}");
}
