//! What a voice has to do for the achievements of the mod.

use crate::packet::Effort;

/// Frames of 20 ms. A click of the microphone is no conversation.
const ENOUGH: u8 = 50;
/// Blocks between the two for a shout to count.
const FAR: f64 = 60.0;

/// What of a player's voice reached somebody else.
#[derive(Debug, Default)]
pub struct Deeds {
    frames: [u8; 3],
    /// Achievements that wait for the game's thread.
    pub done: Vec<&'static str>,
}

impl Deeds {
    /// One frame reached a listener, the farthest of them `blocks` away.
    pub fn heard(&mut self, effort: Effort, blocks: f64) {
        let counts = [
            ("voxtrail:talk", true),
            ("voxtrail:whisper", effort == Effort::Whisper),
            ("voxtrail:shout", effort == Effort::Shout && blocks >= FAR),
        ];
        for (frames, (id, counts)) in self.frames.iter_mut().zip(counts) {
            if counts && *frames < ENOUGH {
                *frames += 1;
                if *frames == ENOUGH {
                    self.done.push(id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(frames: usize, effort: Effort, blocks: f64) -> Vec<&'static str> {
        let mut deeds = Deeds::default();
        (0..frames).for_each(|_| deeds.heard(effort, blocks));
        deeds.done
    }

    #[test]
    fn a_second_of_voice_counts_once() {
        assert!(after(49, Effort::Talk, 3.0).is_empty());
        assert_eq!(after(500, Effort::Talk, 3.0), ["voxtrail:talk"]);
        assert_eq!(after(50, Effort::Whisper, 3.0), ["voxtrail:talk", "voxtrail:whisper"]);
    }

    #[test]
    fn only_a_shout_from_far_away_counts() {
        assert_eq!(after(50, Effort::Shout, 59.0), ["voxtrail:talk"]);
        assert_eq!(after(50, Effort::Shout, 60.0), ["voxtrail:talk", "voxtrail:shout"]);
        assert_eq!(after(50, Effort::Talk, 70.0), ["voxtrail:talk"]);
    }
}
