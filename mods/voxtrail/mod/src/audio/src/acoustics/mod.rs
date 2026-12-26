//! What the blocks around do to a sound: rays, walls in the way and the length of the echo.
//!
//! ```text
//! material ─► grid ─► echo   how long and how strongly the place around the ear rings
//!                │        └──► rooms   the same around those who speak
//!                └──► ways ─► path   what is left of a sound from somewhere, and where it seems to come from
//!                               ├──► follow   how that changes over time for a voice
//!                               └──► game     what it means for one of the game's own sounds
//! ```
//!
//! Everything works on a [`Grid`]: one byte per block, around the ear. What isn't known yet neither rings nor blocks.

mod echo;
mod follow;
mod game;
mod grid;
mod material;
mod path;
mod rooms;
#[cfg(test)]
mod tests;
mod ways;

pub use echo::{Echo, buses, echo, source_echo};
pub use follow::Trail;
pub use game::{Treatment, air, own_body, treat};
pub use grid::{BRICK, Cells, Grid, Window};
pub use material::{Material, Shape, Surface, material};
pub use path::{Heard, heard};
pub use rooms::Rooms;
pub use ways::Ways;
