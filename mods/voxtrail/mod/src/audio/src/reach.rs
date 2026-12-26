use crate::packet::{Effort, Facing, Way};
use crate::state::Condition;
use crate::tuning::*;

/// One end of a conversation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Person {
    pub at: [f64; 3],
    pub facing: Facing,
    pub dimension: &'static str,
    pub condition: Condition,
    pub spectator: bool,
}

/// How a voice gets to somebody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub way: Way,
    /// Blocks at which it fades out.
    pub reach: f32,
    pub condition: Condition,
}

pub fn reach(effort: Effort, range: f32) -> f32 {
    let free = match effort {
        Effort::Whisper => WHISPER_REACH,
        Effort::Talk => TALK_REACH,
        Effort::Shout => SHOUT_REACH,
    };
    free * range
}

/// Whether `listener` hears `speaker` at all, and how. Spectators hear everybody and only spectators hear them.
pub fn hears(listener: &Person, speaker: &Person, effort: Effort, range: f32) -> Option<Contact> {
    if listener.dimension != speaker.dimension || speaker.spectator && !listener.spectator {
        return None;
    }
    let condition = speaker.condition;
    let reach = reach(effort, range);
    let far: f64 = (0..3).map(|i| (listener.at[i] - speaker.at[i]).powi(2)).sum();
    (far <= f64::from(reach).powi(2)).then_some(Contact { way: Way::Air, reach, condition })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As far as in a new world.
    fn hears(listener: &Person, speaker: &Person, effort: Effort) -> Option<Contact> {
        super::hears(listener, speaker, effort, 1.0)
    }

    const HERE: Person = Person {
        at: [100.0, 64.0, -20.0],
        facing: Facing::SOUTH,
        dimension: "minecraft:overworld",
        condition: Condition::NONE,
        spectator: false,
    };

    fn away(blocks: f64) -> Person {
        Person { at: [100.0 + blocks, 64.0, -20.0], ..HERE }
    }

    /// How far a voice is heard, in whole blocks.
    fn heard_to(effort: Effort, speaker: Condition, listener: Condition) -> u32 {
        let speaker = Person { condition: speaker, ..HERE };
        (0..200)
            .rev()
            .find(|&n| hears(&Person { condition: listener, ..away(f64::from(n)) }, &speaker, effort).is_some())
            .unwrap()
    }

    #[test]
    fn effort_decides_how_far_a_voice_goes() {
        let free = Condition::NONE;
        assert_eq!(heard_to(Effort::Whisper, free, free), 8);
        assert_eq!(heard_to(Effort::Talk, free, free), 40);
        assert_eq!(heard_to(Effort::Shout, free, free), 72);
    }

    #[test]
    fn range_follows_the_host_setting() {
        assert_eq!(reach(Effort::Talk, 1.5), 60.0);
        assert_eq!(reach(Effort::Whisper, 0.5), 4.0);
        assert!(reach(Effort::Shout, RANGE[1]) <= f32::from(u8::MAX));
    }

    #[test]
    fn height_counts_as_distance() {
        let below = Person { at: [100.0, 64.0 - 41.0, -20.0], ..HERE };
        assert!(hears(&below, &HERE, Effort::Talk).is_none() && hears(&below, &HERE, Effort::Shout).is_some());
    }

    #[test]
    fn nothing_crosses_dimensions() {
        let elsewhere = Person { dimension: "nether", ..HERE };
        assert!(hears(&elsewhere, &HERE, Effort::Shout).is_none());
    }

    #[test]
    fn the_living_do_not_hear_spectators() {
        let ghost = Person { spectator: true, ..away(3.0) };
        assert!(hears(&ghost, &HERE, Effort::Talk).is_some());
        assert!(hears(&HERE, &ghost, Effort::Talk).is_none());
        assert!(hears(&Person { spectator: true, ..HERE }, &ghost, Effort::Talk).is_some());
    }

    #[test]
    fn a_place_that_is_no_number_is_heard_by_nobody() {
        assert!(hears(&away(f64::NAN), &HERE, Effort::Shout).is_none());
    }
}
