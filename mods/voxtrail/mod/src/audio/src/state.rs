//! What happens to a speaker's body and what that does to the voice.
//!
//! The server knows the [`Condition`] and sends it with every frame, each listener makes the sound of it from
//! [`tone_of`]. A new mechanic is one bit here and one row of the table.

/// Bits of what is going on with a speaker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Condition(pub u16);

impl Condition {
    pub const NONE: Self = Self(0);
    pub const UNDER_WATER: Self = Self(1);
    pub const RADIO: Self = Self(2);

    pub fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    #[must_use]
    pub fn with(self, other: Self, on: bool) -> Self {
        Self(if on { self.0 | other.0 } else { self.0 & !other.0 })
    }
}

/// How a voice sounds. The neutral one changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    /// Loudness, 1 unchanged.
    pub gain: f32,
    /// Cutoffs in hertz: what lies above the first and below the second is taken away.
    pub lowpass: f32,
    pub highpass: f32,
    /// 0 to 1: crackle and squeeze of a cheap radio.
    pub radio: f32,
    /// 0 to 1: bubbles.
    pub bubbles: f32,
    /// Multiplies what goes into the reverb of the room; 0 for a voice that isn't in the room, like a radio.
    pub room: f32,
}

impl Tone {
    pub const PLAIN: Self = Self { gain: 1.0, lowpass: 20_000.0, highpass: 0.0, radio: 0.0, bubbles: 0.0, room: 1.0 };

    /// This much of it: 0 is a plain voice, 1 the tone as it is, more is more of it.
    #[must_use]
    pub fn by(self, strength: f32) -> Self {
        if strength <= 0.0 || strength == 1.0 {
            return if strength == 1.0 { self } else { Self::PLAIN };
        }
        // Hertz are heard in octaves. Roll off more slowly above 1 to keep speech intelligible.
        let far = strength.clamp(0.0, 1.0) + (strength - 1.0).max(0.0) * MORE;
        let octaves = |from: f32, to: f32| from * (to / from).powf(far);
        let share = |v: f32| (v * strength).clamp(0.0, 1.0);
        Self {
            gain: self.gain.powf(far),
            lowpass: octaves(Self::PLAIN.lowpass, self.lowpass),
            highpass: if self.highpass > 0.0 { octaves(LOWEST_NOTE, self.highpass) } else { 0.0 },
            radio: share(self.radio),
            bubbles: share(self.bubbles),
            // A radio has no room at all, however weak it is: it isn't there.
            room: if self.room == 0.0 { 0.0 } else { (1.0 + (self.room - 1.0) * far).max(0.0) },
        }
    }

    /// Both at once: the stronger filter wins, gains multiply.
    #[must_use]
    pub fn and(self, o: Self) -> Self {
        Self {
            gain: self.gain * o.gain,
            lowpass: self.lowpass.min(o.lowpass),
            highpass: self.highpass.max(o.highpass),
            radio: self.radio.max(o.radio),
            bubbles: self.bubbles.max(o.bubbles),
            room: self.room * o.room,
        }
    }
}

/// How much of a step above 1 [`Tone::by`] takes.
const MORE: f32 = 0.25;
/// Nothing in a voice is lower, in hertz.
const LOWEST_NOTE: f32 = 40.0;

/// The sound of everything that is going on with a speaker, as strong as the listener wants it.
pub fn tone_of(condition: Condition, strength: f32) -> Tone {
    crate::tuning::TONES
        .iter()
        .filter(|(bit, _)| condition.has(*bit))
        .map(|(_, tone)| tone.by(strength))
        .fold(Tone::PLAIN, Tone::and)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_listener_sets_how_much_of_a_tone_there_is() {
        for (bit, tone) in crate::tuning::TONES {
            assert_eq!(tone.by(0.0), Tone::PLAIN, "{bit:?}");
            let same = tone.by(1.0);
            assert!((same.lowpass - tone.lowpass).abs() < 1.0 && (same.highpass - tone.highpass).abs() < 1.0);
            assert_eq!((same.gain, same.room), (tone.gain, tone.room), "{bit:?}");
            let most = tone.by(2.0);
            assert!(most.lowpass <= tone.lowpass && most.lowpass > 150.0, "{bit:?}: {}", most.lowpass);
            assert!(most.highpass < 1200.0, "{bit:?}");
            assert!((0.0..=1.0).contains(&most.bubbles) && most.room >= 0.0, "{bit:?}");
        }
    }

    #[test]
    fn underwater_filter_is_optional() {
        let c = Condition::NONE.with(Condition::UNDER_WATER, true);
        assert_eq!(tone_of(c, 0.0), Tone::PLAIN);
        assert!(tone_of(c, 1.0).lowpass < 500.0);
        assert_eq!(c.with(Condition::UNDER_WATER, false), Condition::NONE);
    }
}
