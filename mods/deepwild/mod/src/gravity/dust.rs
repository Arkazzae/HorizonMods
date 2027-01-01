//! The dust in the air of the caves. It falls the way everything falls, so it tells where that is.
use super::field;
use crate::place::Dice;
use mod_api::*;
use std::sync::{Arc, OnceLock};

const IDS: [&str; 3] = ["deepwild:dust_down", "deepwild:dust_still", "deepwild:dust_up"];
/// How far from the player dust appears, and how many grains may each tick.
const AROUND: [i32; 3] = [15, 10, 15];
const GRAINS: u64 = 4;

struct Keys {
    dust: [ParticleKey; 3],
    heart: BlockKey,
    lift: BlockKey,
}
static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        dust: IDS.map(|id| r.particle_key(id)),
        heart: r.block_key("deepwild:ring_heart"),
        lift: r.block_key("deepwild:gravity_lift"),
    });
}
pub fn providers(providers: &mut dyn ParticleProviders) {
    for (id, falls) in IDS.into_iter().zip([-0.022, 0., 0.022]) {
        providers.register(id.into(), Arc::new(Dust(falls)));
    }
}
fn number(way: &str) -> usize {
    ["down", "still", "up"].iter().position(|name| *name == way).unwrap_or_default()
}

/// Belongs to `client_tick_post`.
pub fn client_tick(h: &mut dyn ClientHost) {
    let (Some(keys), Some(me)) = (KEYS.get(), h.local_player().map(PlayerRef::entity)) else { return };
    let (Some(level), Some(at)) = (me.level(h), me.block_position(h)) else { return };
    let Some(now) = level.game_time(h) else { return };
    // Most of the world is none of these caves.
    if at[1] > -10 {
        return;
    }
    let dust = ParticleOptions::simple(keys.dust[number(field::way(field::tide(now)))]);
    for grain in 0..GRAINS {
        let mut dice = Dice((now as u64).wrapping_mul(GRAINS).wrapping_add(grain));
        let pos: [i32; 3] = std::array::from_fn(|i| at[i] + dice.roll(-AROUND[i], AROUND[i]));
        let free = level.block_state(h, pos).and_then(|state| h.block_state_string(state));
        if free.is_some_and(|name| name.ends_with("air")) && level.client_biome(h, pos).as_deref() == Some(super::ID) {
            let at = std::array::from_fn(|i| f64::from(pos[i]) + dice.unit());
            h.add_particle(&dust, at, [0.; 3]);
        }
    }
}

/// Belongs to `block_animate_tick`.
pub fn animate(h: &mut dyn ClientHost, e: &mut BlockAnimateTickEvent<'_>) {
    let Some(keys) = KEYS.get() else { return };
    let block = e.state.block();
    if block != keys.heart && block != keys.lift {
        return;
    }
    let Some(state) = h.block_state_string(e.state) else { return };
    let way = ["down", "still", "up"].into_iter().find(|way| state.contains(&format!("way={way}"))).unwrap_or("still");
    let mut roll = || f64::from(e.random.next_float());
    let middle = e.pos.map(f64::from);
    for _ in 0..4 {
        let part = [roll(), roll(), roll()];
        // A lift fills its column, a Heart has dust all around.
        let at = if block == keys.lift {
            [middle[0] + part[0], middle[1] + 1. + part[1] * 6., middle[2] + part[2]]
        } else {
            std::array::from_fn(|i| middle[i] + part[i] * 7. - 3.)
        };
        h.add_particle(&ParticleOptions::simple(keys.dust[number(way)]), at, [0.; 3]);
    }
}

/// Falls steadily, one way or the other, and sways a little.
struct Dust(f64);

impl ParticleProvider for Dust {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            p.state[0] = (p.position[0] * 7.3 + p.position[2] * 3.1).rem_euclid(std::f64::consts::TAU);
            p.frame = (p.state[0] * 10.) as u32 % 3;
        }
        let age = f64::from(p.age);
        let part = (age / f64::from(p.lifetime.max(1))).min(1.);
        p.position[0] += 0.003 * (age * 0.05 + p.state[0]).sin();
        p.position[1] += self.0 * (0.7 + 0.1 * p.state[0]);
        p.position[2] += 0.003 * (age * 0.04 + 2. * p.state[0]).cos();
        p.rgba[3] = ((age / 20.).min(1.) * ((1. - part) * 4.).min(1.)) as f32;
    }
}
