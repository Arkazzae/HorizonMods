//! Streams are planned for a whole watershed at once, before any chunk of it exists. Every later step asks the plan and
//! the raw land, never what a neighbouring chunk has placed, so the order of generation cannot change a river.
//!
//! The land is divided into plates, as in "Plate-Local River Generation" (M. K. Davis III, 2026, arXiv:2610.00301,
//! CC BY 4.0). Inside a plate the streams grow inland from the water they end in, by priority flood (Barnes, Lehman and
//! Mulla, 2014), and the land that drains through a place decides how wide the stream is there.
mod carve;
mod current;
pub mod guests;
mod plan;
mod plates;
mod water;
mod world;

pub use carve::{Column, Shape};
pub use current::{Map, WORDS};
pub use plan::{Fall, Plan};
pub use plates::{PLATE, plate_of};
pub use water::{Cell, Water, around, cells, column, fed, walls};
pub use world::{Patch, Survey, belongs, close, flow, know, open, shapes, swift, want};

/// The land before any stream was cut into it.
pub trait Land {
    /// Height of the highest solid block.
    fn ground(&self, x: i32, z: i32) -> f32;
    /// Height of the top block of a sea or river a stream may end in.
    fn water(&self, x: i32, z: i32) -> Option<i32>;
    /// How much rain falls here, 1 in a temperate climate.
    fn rain(&self, x: i32, z: i32) -> f32;
    /// Ground, water and rain at `side` by `side` places that lie `step` blocks apart. Near the surface this may be less
    /// exact than asking for each of them.
    fn grid(&self, [x, z]: [i32; 2], step: i32, side: usize) -> Vec<Spot> {
        let side = side as i32;
        (0..side * side)
            .map(|i| {
                let (x, z) = (x + i % side * step, z + i / side * step);
                Spot { ground: self.ground(x, z), water: self.water(x, z), rain: self.rain(x, z) }
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub ground: f32,
    pub water: Option<i32>,
    pub rain: f32,
}

/// Blocks that a swimmer drifts in a tick where the current is 1.
pub const DRIFT: f64 = 0.07;
/// What running water adds to the speed of an item or an orb in a tick, the same in any current.
const PUSH: f64 = 0.014;

/// The speed with which an item or an orb in the water of a river goes into its next tick. Vanilla pushes them with all its
/// strength, and in water hardly anything slows them down. Its streams end after eight blocks, but on a river they would
/// race ahead of the water. `pushed` is whether the water has pushed it since it last moved.
pub fn drift([x, y, z]: [f64; 3], speed: [f64; 2], pushed: bool) -> Option<[f64; 2]> {
    let [x, y, z] = [x, y, z].map(|v| v.floor() as i32);
    Some(carry(speed, flow(x, y, z)?, pushed))
}

fn carry(speed: [f64; 2], flow: [f32; 2], pushed: bool) -> [f64; 2] {
    let strength = flow[0].hypot(flow[1]).max(1e-6);
    std::array::from_fn(|i| {
        let push = f64::from(flow[i] / strength) * PUSH;
        let now = if pushed { speed[i] - push } else { speed[i] };
        // The water pushes once more before it moves.
        now + (f64::from(flow[i]) * DRIFT - now) * 0.25 - push
    })
}

/// How much rain a biome gets, 1 in a temperate one. Dry land has few streams and thin ones.
pub fn rain_in(biome: &str) -> f32 {
    let biome = biome.rsplit(':').next().unwrap_or(biome);
    let known = [
        ("desert", 0.12),
        ("badlands", 0.2),
        ("savanna", 0.5),
        ("snowy", 0.7),
        ("ice", 0.5),
        ("frozen", 0.7),
        ("jungle", 1.6),
        ("bamboo", 1.6),
        ("swamp", 1.3),
        ("peaks", 1.5),
        ("slopes", 1.5),
        ("grove", 1.4),
        ("meadow", 1.3),
        ("windswept", 1.2),
        ("old_growth", 1.2),
        ("dark_forest", 1.2),
    ];
    known.iter().find(|(part, _)| biome.contains(part)).map_or(1., |&(_, rain)| rain)
}

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A random number that belongs to a place of this world.
pub fn dice(seed: i64, x: i32, z: i32, salt: u64) -> u64 {
    let place = (x as u32 as u64) << 32 | z as u32 as u64;
    mix(mix(seed as u64 ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_add(place))
}

pub fn share(roll: u64) -> f32 {
    (roll >> 40) as f32 / (1u64 << 24) as f32
}

#[cfg(test)]
mod tests;
