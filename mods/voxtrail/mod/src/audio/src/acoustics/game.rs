//! What the walls, the air, the water and the echo make of one of the game's own sounds.

use super::{Echo, Heard};
use crate::tuning::{
    AIR_HALF, AIR_WORTH, BODY, FULL_ECHO_AT, GAME_ECHO, NEAR_ECHO, SOURCE_AT, UNDER_WATER_GAIN, UNDER_WATER_HZ,
};

/// The knobs that the game has for a sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Treatment {
    /// How much of the sound itself is left, 0 to 1, and which of its high notes.
    pub direct: f32,
    pub lowpass: f32,
    /// What goes into the three echoes of the game, and with which high notes.
    pub sends: [f32; 3],
    pub echo_lowpass: f32,
}

/// Whether a sound comes from the listener's own body: their steps and what they do to themselves. No wall is in
/// between, not even when they stand half inside a step.
pub fn own_body(ear: [f64; 3], place: [f64; 3]) -> bool {
    let [x, y, z]: [f64; 3] = std::array::from_fn(|i| place[i] - ear[i]);
    let [wide, down, up] = BODY;
    x.hypot(z) <= wide && (-down..=up).contains(&y)
}

/// `strength` is how much echo the listener wants, 0 to 1. `None` when there is nothing worth hearing: the game's plain
/// way is cheaper, and only there its 3D sound for headphones works.
pub fn treat(
    echo: &Echo,
    source: Option<Echo>,
    heard: &Heard,
    far: f32,
    under_water: bool,
    strength: f32,
) -> Option<Treatment> {
    // Near sounds stay clear, far ones drown in the echo.
    let distance = NEAR_ECHO + (1.0 - NEAR_ECHO) * (far / FULL_ECHO_AT).min(1.0);
    // Mix energy rather than decay times: a cave heard from outdoors keeps its long tail. When both
    // positions are in the same room, that room is heard only once.
    let there = source.unwrap_or(*echo);
    let share = 0.5 * (far / SOURCE_AT).clamp(0.0, 1.0);
    let here_power = echo.wet.powi(2) * (1.0 - share);
    let there_power = there.wet.powi(2) * share;
    let power = here_power + there_power;
    let wet = GAME_ECHO * strength.clamp(0.0, 1.0) * distance;
    let bright = if power > 0.0 { (echo.bright * here_power + there.bright * there_power) / power } else { 20_000.0 };
    let air = air(far);
    if heard.gain > 0.98 && heard.lowpass > 17_000.0 && wet * power.sqrt() < 0.01 && air > AIR_WORTH && !under_water {
        return None;
    }
    let (water, loud) = if under_water { (UNDER_WATER_HZ, UNDER_WATER_GAIN) } else { (20_000.0, 1.0) };
    let lowpass = heard.lowpass.min(air).min(water);
    let (a, b) = (echo.mix(), there.mix());
    let sends = std::array::from_fn(|i| {
        let level = wet * (a[i].powi(2) * here_power + b[i].powi(2) * there_power).sqrt();
        level.min(1.0) * heard.echo * loud
    });
    Some(Treatment { direct: heard.gain * loud, lowpass, sends, echo_lowpass: bright.min(1.5 * lowpass) })
}

/// The highest notes that get through so many blocks of air.
pub fn air(far: f32) -> f32 {
    20_000.0 / (1.0 + far / AIR_HALF)
}
