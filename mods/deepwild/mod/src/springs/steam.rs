//! White steam that rises, spreads and fades, and the water that a geyser throws up.
use mod_api::*;
use std::sync::{Arc, OnceLock};

const IDS: [&str; 3] = ["deepwild:steam", "deepwild:plume", "deepwild:spout"];
static KEYS: OnceLock<[ParticleKey; 3]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(IDS.map(|id| r.particle_key(id)));
}
pub fn providers(providers: &mut dyn ParticleProviders) {
    let [steam, plume, spout] = IDS.map(String::from);
    providers.register(steam, Arc::new(Steam));
    providers.register(plume, Arc::new(Steam));
    providers.register(spout, Arc::new(Spout));
}
fn options(kind: usize) -> Option<ParticleOptions> {
    KEYS.get().map(|keys| ParticleOptions::simple(keys[kind]))
}
pub fn puff() -> Option<ParticleOptions> {
    options(0)
}
/// The big steam and the water of a geyser.
pub fn jet() -> Option<[ParticleOptions; 2]> {
    Some([options(1)?, options(2)?])
}

/// A number from 0 to 1 that depends on where a particle started.
fn luck(p: &ModParticle) -> f64 {
    (p.position[0] * 91.7 + p.position[1] * 37.1 + p.position[2] * 53.3).rem_euclid(1.)
}

/// Shoots up, slows down and thins out. It doesn't matter how it was sent.
struct Spout;

impl ParticleProvider for Spout {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            let luck = luck(p);
            p.velocity = [0., 0.75 + 0.55 * luck, 0.];
            p.lifetime = 12 + (luck * 9.) as i32;
            p.frame = (luck * 31.) as u32 % 3;
        }
        p.position[1] += p.velocity[1];
        p.velocity[1] -= 0.045;
        let part = (f64::from(p.age) / f64::from(p.lifetime.max(1))).min(1.);
        p.size *= 1.02;
        p.rgba[3] = (0.9 * (1. - part * part)) as f32;
    }
}

struct Steam;

impl ParticleProvider for Steam {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            // Its size when it was new, and where it is in its sway.
            p.state[0] = f64::from(p.size);
            p.state[1] = (p.position[0] * 7.3 + p.position[2] * 3.1).rem_euclid(6.283);
        }
        let age = f64::from(p.age);
        let part = (age / f64::from(p.lifetime.max(1))).min(1.);
        let sway = 0.004 * (age * 0.09 + p.state[1]).sin();
        for (i, slows) in [0.95, 0.965, 0.95].into_iter().enumerate() {
            p.position[i] += p.velocity[i];
            p.velocity[i] *= slows;
        }
        // It never stops rising, however fast it started.
        p.velocity[1] = p.velocity[1].max(0.012);
        p.position[0] += sway;
        p.position[2] += 0.004 * (age * 0.07 + 2. * p.state[1]).cos();
        p.size = (p.state[0] * (1. + 1.6 * part)) as f32;
        p.frame = (part * 3.99) as u32;
        p.rgba[3] = (0.45 * (age / 8.).min(1.) * (1. - part).powf(1.3)) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_rises_and_is_gone_at_the_end() {
        let mut p = ModParticle {
            position: [0.; 3],
            previous: [0.; 3],
            velocity: [0., 0.03, 0.],
            age: 0,
            lifetime: 100,
            size: 0.4,
            rgba: [1.; 4],
            frame: 0,
            removed: false,
            state: [0.; 4],
        };
        for age in 1..=100 {
            p.age = age;
            Steam.tick(&mut p);
            assert!(p.rgba[3] <= 0.45 && p.position.iter().all(|v| v.is_finite()));
        }
        assert!(p.position[1] > 1. && p.position[1] < 4., "{:?}", p.position);
        assert!(p.rgba[3] < 0.01 && p.frame == 3 && p.size > 0.9);
    }
}
