//! Streams are planned for a whole watershed at once, before any chunk of it exists. Every later step asks the plan and
//! the raw land, never what a neighbouring chunk has placed, so the order of generation cannot change a river.
//!
//! The land is divided into plates, as in "Plate-Local River Generation" (M. K. Davis III, 2026, arXiv:2610.00301,
//! CC BY 4.0). Inside a plate the streams grow inland from the water they end in, by priority flood (Barnes, Lehman and
//! Mulla, 2014), and the land that drains through a place decides how wide the stream is there.
mod carve;
mod plan;
mod plates;

pub use carve::Column;
pub use plan::{Fall, Plan};
pub use plates::{PLATE, plate_of};

/// The land before any stream was cut into it.
pub trait Land {
    /// Height of the highest solid block.
    fn ground(&self, x: i32, z: i32) -> f32;
    /// Height of the top block of a sea or river a stream may end in.
    fn water(&self, x: i32, z: i32) -> Option<i32>;
    /// How much rain falls here, 1 in a temperate climate.
    fn rain(&self, x: i32, z: i32) -> f32;
}

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A random number that belongs to a place of this world.
fn dice(seed: i64, x: i32, z: i32, salt: u64) -> u64 {
    let place = (x as u32 as u64) << 32 | z as u32 as u64;
    mix(mix(seed as u64 ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_add(place))
}

fn share(roll: u64) -> f32 {
    (roll >> 40) as f32 / (1u64 << 24) as f32
}

#[cfg(test)]
mod tests;
