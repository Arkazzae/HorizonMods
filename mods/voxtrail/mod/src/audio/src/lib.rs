//! The rules of voice chat: who hears whom, how a packet looks, what a room does to a sound.
//!
//! No game, no sockets, no threads and no sound card in here: those are in the main mod. Everything that runs once per
//! frame of sound allocates nothing after it was made.

pub mod acoustics;
pub mod deeds;
pub mod detector;
pub mod dsp;
mod hiss;
pub mod jitter;
pub mod line;
pub mod mimic;
pub mod packet;
pub mod reach;
pub mod recent;
#[cfg(test)]
mod rng;
pub mod screen;
pub mod settings;
pub mod state;
pub mod tuning;

/// Samples per second, everywhere: microphone, codec and mixer.
pub const RATE: u32 = 48_000;
/// Samples in one frame: 20 ms.
pub const FRAME: usize = 960;
/// Length of a frame in milliseconds.
pub const FRAME_MS: u32 = 20;
/// Samples of one frame, mono, -1 to 1.
pub type Frame = [f32; FRAME];
