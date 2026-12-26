//! The little maths the renderer needs next to the clips.

/// Seconds in which one clip turns into the next.
pub const BLEND_SECONDS: f32 = 0.3;

/// How much of the new clip shows this long after the change, 0 to 1.
pub fn blend(seconds: f32) -> f32 {
    let t = (seconds / BLEND_SECONDS).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Whether a small light is on. Every light has its own rhythm, as in the prototype.
pub fn blinks(light: usize, seconds: f32) -> bool {
    let beat = (seconds * 2.2 + light as f32 * 1.7).floor();
    ((beat * 12.9898).sin() * 43758.547).rem_euclid(1.0) >= 0.35
}
