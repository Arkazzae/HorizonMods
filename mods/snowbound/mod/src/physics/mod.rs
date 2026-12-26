//!
//! Positions are in blocks with Y up, as in the game, and speeds in blocks per second. A heading is in radians:
//! 0 faces +Z and it grows to the left, so the game's yaw is its opposite in degrees, see [`game_yaw`].

pub mod blocks;
mod fx;
mod guard;
pub(crate) mod maths;
mod ride;
mod terrain;
mod tracks;
pub mod tuning;
mod view;

pub use blocks::{Block, Blocks, Patch};
pub use fx::*;
pub use guard::*;
pub use ride::*;
pub use terrain::*;
pub use tracks::*;
pub use view::*;

/// Length of a game tick in seconds.
pub const TICK: f64 = 1.0 / 20.0;

/// The game's yaw in degrees for one of our headings.
pub fn game_yaw(heading: f64) -> f32 {
    -heading.to_degrees() as f32
}

/// Our heading for the game's yaw in degrees.
pub fn heading_of(yaw: f32) -> f64 {
    -f64::from(yaw).to_radians()
}
#[cfg(test)]
mod tests;
