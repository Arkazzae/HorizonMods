//! What flies in the air of the halls: spores over ripe mold, light that falls from the gills of giant glowcaps and ink
//! that drips from inkcaps. Whoever breathes spores also sees mold creep over the edges of the screen.
use super::mold::MOLD;
use mod_api::*;
use std::{
    sync::{Arc, Mutex, OnceLock, PoisonError},
    time::Instant,
};

pub const EFFECT: &str = "deepwild:spores";
const LAYER: &str = "deepwild:spores";
/// The picture of the edges, in pixels.
const PICTURE: [f32; 2] = [256., 144.];
/// Ticks in which the edges close in and open again.
const FADES: f32 = 25.;

const IDS: [&str; 3] = ["deepwild:spore", "deepwild:gleam", "deepwild:ink_drop"];
struct Air {
    particles: [ParticleKey; 3],
    mold: BlockKey,
    gills: BlockKey,
    hem: BlockKey,
}
static AIR: OnceLock<Air> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = AIR.set(Air {
        particles: IDS.map(|id| r.particle_key(id)),
        mold: r.block_key(MOLD),
        gills: r.block_key("deepwild:glowcap_gills"),
        hem: r.block_key("deepwild:inkcap_hem"),
    });
}
pub fn providers(providers: &mut dyn ParticleProviders) {
    let [spore, gleam, ink] = IDS.map(String::from);
    providers.register(spore, Arc::new(Drift { rises: 0.006, sways: 0.006 }));
    providers.register(gleam, Arc::new(Drift { rises: -0.012, sways: 0.004 }));
    providers.register(ink, Arc::new(Ink));
}

/// Belongs to `block_animate_tick`.
pub fn animate(host: &mut dyn ClientHost, e: &mut BlockAnimateTickEvent<'_>) {
    let Some(air) = AIR.get() else { return };
    let block = e.state.block();
    let (kind, chance, y) = if block == air.mold {
        // Only the ripe heads let some go by themselves.
        let ripe = host.block_state_string(e.state).is_some_and(|state| state.contains("age=2"));
        (0, if ripe { 0.3 } else { 0. }, 0.7)
    } else if block == air.gills {
        (1, 0.12, -0.05)
    } else if block == air.hem {
        (2, 0.03, -0.05)
    } else {
        return;
    };
    let mut roll = || f64::from(e.random.next_float());
    let (luck, x, z) = (roll(), roll(), roll());
    if luck < chance {
        let at = [f64::from(e.pos[0]) + x, f64::from(e.pos[1]) + y, f64::from(e.pos[2]) + z];
        host.add_particle(&ParticleOptions::simple(air.particles[kind]), at, [0.; 3]);
    }
}

/// The puff of one burst head.
pub fn cloud(h: &mut dyn ServerHost, l: LevelRef, at: [f64; 3]) {
    if let Some(air) = AIR.get() {
        let spore = ParticleOptions::simple(air.particles[0]);
        l.send_particles(h, &spore, None, at, [0.45, 0.3, 0.45], 0.05, 14);
    }
}

/// Floats up or down and swings from side to side.
struct Drift {
    rises: f64,
    sways: f64,
}

impl ParticleProvider for Drift {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            p.state[0] = (p.position[0] * 7.3 + p.position[2] * 3.1).rem_euclid(std::f64::consts::TAU);
            p.frame = (p.state[0] * 10.) as u32 % 3;
        }
        let age = f64::from(p.age);
        let part = (age / f64::from(p.lifetime.max(1))).min(1.);
        for i in 0..3 {
            p.position[i] += p.velocity[i];
            p.velocity[i] *= 0.9;
        }
        p.position[0] += self.sways * (age * 0.08 + p.state[0]).sin();
        p.position[1] += self.rises;
        p.position[2] += self.sways * (age * 0.06 + 2. * p.state[0]).cos();
        p.rgba[3] = ((age / 6.).min(1.) * (1. - part).sqrt()) as f32;
    }
}

/// Hangs for a moment and falls.
struct Ink;

impl ParticleProvider for Ink {
    fn tick(&self, p: &mut ModParticle) {
        if p.age > 12 {
            p.velocity[1] = (p.velocity[1] - 0.04).max(-0.9);
            p.position[1] += p.velocity[1];
        }
    }
}

/// How far the edges have closed in, 0 to 1, a tick ago and now, and when that was.
static EDGES: Mutex<Option<([f32; 2], Instant)>> = Mutex::new(None);

/// Belongs to `client_tick_post`.
pub fn client_tick(host: &dyn ClientHost) {
    let ill = || {
        let key = host.effect_key(EFFECT)?;
        let effects = LivingRef::new(host.local_player()?.entity()).effects(host)?;
        Some(effects.iter().any(|e| e.id == key))
    };
    let ill = ill() == Some(true);
    let mut edges = EDGES.lock().unwrap_or_else(PoisonError::into_inner);
    let old = edges.map_or(0., |(both, _)| both[1]);
    let step = if ill { 1. } else { -1. };
    let new = (old + step / FADES).clamp(0., 1.);
    *edges = (old + new > 0.).then(|| ([old, new], Instant::now()));
}
/// Belongs to `client_player_logging_out`.
pub fn reset() {
    *EDGES.lock().unwrap_or_else(PoisonError::into_inner) = None;
}
pub fn layers(layers: &mut Vec<GuiLayer>) {
    layers.push(GuiLayer { id: LAYER.into(), placement: GuiLayerPlacement::BelowAll });
}
pub fn draw(layer: &str, draw: &mut dyn DrawContext) {
    if layer != LAYER {
        return;
    }
    let Some(([old, new], since)) = *EDGES.lock().unwrap_or_else(PoisonError::into_inner) else { return };
    let closed = old + (new - old) * (since.elapsed().as_secs_f32() * 20.).min(1.);
    let closed = closed * closed * (3. - 2. * closed);
    let size @ [w, h] = draw.size();
    // It creeps in from outside, so the picture is larger than the screen at first.
    let scale = (w / PICTURE[0]).max(h / PICTURE[1]) * (1.35 - 0.3 * closed);
    let [wide, high] = PICTURE.map(|side| side * scale);
    let at = [(size[0] - wide) / 2., (size[1] - high) / 2., wide, high];
    let tint = ((closed * 235.) as u32) << 24 | 0xff_ffff;
    draw.sprite("deepwild:spores/edge", [0., 0., PICTURE[0], PICTURE[1]], at, Some(tint));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spores_rise_gleams_fall_and_both_fade() {
        for (rises, up) in [(0.006, true), (-0.012, false)] {
            let mut p = ModParticle {
                position: [0.3, 0., 0.7],
                previous: [0.; 3],
                velocity: [0.; 3],
                age: 0,
                lifetime: 80,
                size: 0.1,
                rgba: [1.; 4],
                frame: 0,
                removed: false,
                state: [0.; 4],
            };
            for age in 1..=80 {
                p.age = age;
                Drift { rises, sways: 0.005 }.tick(&mut p);
            }
            assert_eq!(p.position[1] > 0., up);
            assert!(p.rgba[3] < 0.01 && p.position.iter().all(|v| v.abs() < 2.));
        }
    }
}
