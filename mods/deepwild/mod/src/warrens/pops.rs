//! The game takes every fluid that isn't water for lava: sparks with smoke jump out of it, and lava drips through the
//! roof under it. Here they wait until the end of the tick. Those of acid turn into its bubbles and drops, the others go on.
use super::{acid, spray};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

/// Marks what has been looked at. Neither of the two particles reads its scale.
const SEEN: f32 = 1.5;

struct Keys {
    spark: ParticleKey,
    drip: ParticleKey,
}
static KEYS: OnceLock<Keys> = OnceLock::new();
type Waiting = (ParticleOptions, [f64; 3], [f64; 3]);
static WAITING: Mutex<Vec<Waiting>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        spark: r.particle_key("minecraft:lava"),
        drip: r.particle_key("minecraft:dripping_lava"),
    });
}

/// The blocks that a spark or a drop at `at` may come from.
fn sources([x, y, z]: [f64; 3], drips: bool) -> [[i32; 3]; 2] {
    let at = |y: f64| [x.floor() as i32, y.floor() as i32, z.floor() as i32];
    if drips { [at(y + 0.06), at(y + 1.06)] } else { [at(y - 0.01); 2] }
}

pub fn hold(e: &mut ClientParticleAddedEvent<'_>) -> Flow {
    let Some(keys) = KEYS.get() else { return Flow::Continue };
    if ![keys.spark, keys.drip].contains(&e.options.ty) || e.options.scale == SEEN {
        return Flow::Continue;
    }
    WAITING.lock().unwrap().push((e.options.clone(), e.position, e.velocity));
    Flow::Cancel
}

pub fn release(host: &mut dyn ClientHost) {
    let waiting = std::mem::take(&mut *WAITING.lock().unwrap());
    let Some(keys) = KEYS.get() else { return };
    for (mut options, at, velocity) in waiting {
        let drips = options.ty == keys.drip;
        let Some(surface) = sources(at, drips).into_iter().find_map(|pos| acid::seen(host, pos)) else {
            options.scale = SEEN;
            host.add_particle(&options, at, velocity);
            continue;
        };
        if drips {
            spray::drop(host, at);
        } else if let Some(surface) = surface {
            spray::bubble(host, [at[0], surface + 0.04, at[2]]);
        }
    }
}

#[test]
fn finds_the_fluid_a_particle_comes_from() {
    // Acid at y = 10: a spark on top of it, a drop right under it, and drops under one block of roof, whole or half.
    assert_eq!(sources([0.5, 11., -0.5], false)[0], [0, 10, -1]);
    for y in [9.95, 9.45, 8.95] {
        assert!(sources([0.5, y, -0.5], true).contains(&[0, 10, -1]), "{y}");
    }
}
