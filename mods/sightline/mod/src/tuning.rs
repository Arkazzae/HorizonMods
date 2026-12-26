//! Times are in seconds.

/// How long the crosshair has to rest on a thing before its plaque comes. Long enough to stay quiet while walking.
pub const LOOK: f32 = 0.25;
/// How long the plaque stays after the crosshair slipped off, so that a shaking hand doesn't make it flicker.
pub const LINGER: f32 = 0.35;
pub const FADE_IN: f32 = 0.15;
pub const FADE_OUT: f32 = 0.25;
/// How long a name that has just been learned is drawn as new.
pub const LEARNED: f32 = 1.6;

/// A thing in weaker light than this shows nothing: whoever can't see it shouldn't learn from the plaque that it's
/// there. The open sky at night gives 4.
pub const DARK: u8 = 3;
