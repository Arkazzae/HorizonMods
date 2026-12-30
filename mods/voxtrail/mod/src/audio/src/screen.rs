//! What the eye sees of voices: a level that doesn't flicker and a list of speakers that doesn't jump.

use crate::dsp::ear::{Arrival, Head};
use crate::tuning::{LEVEL_FALL, LEVEL_RISE, LINGER_TICKS};

/// Steps of the level on an icon.
pub const STEPS: u8 = 6;

/// A level in whole steps: up almost at once, down slowly, and never to and fro between two of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Needle {
    level: f32,
    step: u8,
}

impl Needle {
    /// Once per tick.
    pub fn tick(&mut self, level: f32) {
        let level = if level.is_finite() { level.clamp(0.0, 1.0) } else { 0.0 };
        self.level += (level - self.level) * if level > self.level { LEVEL_RISE } else { LEVEL_FALL };
        let exact = self.level * f32::from(STEPS);
        if (exact - f32::from(self.step)).abs() > 0.7 {
            self.step = exact.round() as u8;
        }
    }

    /// 0 to [`STEPS`].
    pub fn step(self) -> u8 {
        self.step
    }

    /// 0 to 1, for a wide meter.
    pub fn level(self) -> f32 {
        self.level
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Talking {
    pub speaker: u32,
    pub level: f32,
    /// False while the mixer still tracks a speaker whose voice has faded out.
    pub audible: bool,
    /// Last mixed mouth and voice range, absent for non-spatial sound.
    pub air: Option<([f64; 3], f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub speaker: u32,
    pub needle: Needle,
    air: Option<([f64; 3], f32)>,
    left: u32,
}

/// Those who talk, in the order they began. Who only takes a breath stays, and nobody changes places.
#[derive(Clone, Debug, Default)]
pub struct Roll(pub Vec<Line>);

impl Roll {
    /// Keep a row through short pauses only while the voice could still reach the listener.
    pub fn tick(&mut self, talking: &[Talking], head: &Head, seen: impl Fn(u32) -> Option<[f64; 3]>) {
        for &Talking { speaker, level, air, .. } in talking.iter().filter(|t| t.audible) {
            let i = self.0.iter().position(|l| l.speaker == speaker).unwrap_or_else(|| {
                self.0.push(Line { speaker, needle: Needle::default(), air, left: 0 });
                self.0.len() - 1
            });
            self.0[i].air = air;
            self.0[i].left = LINGER_TICKS;
            self.0[i].needle.tick(level);
        }
        // The mixer smooths movement and may still be playing an earlier frame.
        // Check the current positions even for rows added on this tick.
        self.0.retain_mut(|line| {
            if let Some((at, reach)) = line.air {
                let mouth = seen(line.speaker).unwrap_or(at);
                if Arrival::air(head, mouth, reach, 1.0, 20_000.0, mouth).gain <= 0.0 {
                    return false;
                }
            }
            if let Some(talk) = talking.iter().find(|t| t.speaker == line.speaker) {
                return talk.audible;
            }
            line.needle.tick(0.0);
            line.left = line.left.saturating_sub(1);
            line.left > 0
        });
    }

    pub fn has(&self, speaker: u32) -> bool {
        self.0.iter().any(|l| l.speaker == speaker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_needle_rests_when_the_voice_wavers() {
        let mut needle = Needle::default();
        for i in 0..40 {
            needle.tick(0.5 + if i % 2 == 0 { 0.03 } else { -0.03 });
        }
        let step = needle.step();
        for i in 0..40 {
            needle.tick(0.5 + if i % 2 == 0 { 0.03 } else { -0.03 });
            assert_eq!(needle.step(), step);
        }
    }

    #[test]
    fn the_needle_reaches_both_ends() {
        let mut needle = Needle::default();
        (0..6).for_each(|_| needle.tick(1.0));
        assert_eq!(needle.step(), STEPS);
        (0..60).for_each(|_| needle.tick(0.0));
        assert_eq!(needle.step(), 0);
        needle.tick(f32::NAN);
        assert_eq!(needle.step(), 0);
    }

    #[test]
    fn a_breath_neither_removes_nor_moves_anybody() {
        let mut roll = Roll::default();
        let talk = |speaker| Talking { speaker, level: 0.5, audible: true, air: None };
        let head = Head::default();
        roll.tick(&[talk(7)], &head, |_| None);
        roll.tick(&[talk(3), talk(7)], &head, |_| None);
        (1..LINGER_TICKS).for_each(|_| roll.tick(&[talk(3)], &head, |_| None));
        assert_eq!(roll.0.iter().map(|l| l.speaker).collect::<Vec<_>>(), [7, 3]);
        roll.tick(&[talk(3)], &head, |_| None);
        assert!(!roll.has(7) && roll.has(3));
    }

    #[test]
    fn a_speaker_disappears_at_the_edge_even_between_packets() {
        let mut roll = Roll::default();
        let mouth = [0.0; 3];
        let voice = Talking { speaker: 7, level: 0.5, audible: true, air: Some((mouth, 40.0)) };
        let head = |x| Head { at: [x, 0.0, 0.0], ..Head::default() };
        for x in [39.0, 40.0, 41.0, 39.0] {
            let audible = Arrival::air(&head(x), mouth, 40.0, 1.0, 20_000.0, mouth).gain > 0.0;
            roll.tick(&[Talking { audible, ..voice }], &head(x), |_| None);
            assert_eq!(roll.has(7), x < 40.0);
        }
        roll.tick(&[], &head(40.0), |_| None);
        assert!(!roll.has(7));
        roll.tick(&[voice], &head(39.0), |_| None);
        roll.tick(&[], &head(39.0), |_| Some([-2.0, 0.0, 0.0]));
        assert!(!roll.has(7));
    }

    #[test]
    fn a_buffered_voice_cannot_keep_or_restore_a_row_out_of_range() {
        let mut roll = Roll::default();
        let head = Head { at: [3000.0, 75.15, 0.0], ..Head::default() };
        let mouth = |distance| [3000.0 + distance, 75.0, 0.0];
        let buffered = Talking { speaker: 7, level: 0.5, audible: true, air: Some((mouth(39.0), 40.0)) };
        for distance in [39.0, 40.0, 41.0, 93.0, 39.0] {
            roll.tick(&[buffered], &head, |_| Some(mouth(distance)));
            assert_eq!(roll.has(7), distance < 40.0, "distance {distance}");
        }
        let farther = Head { at: [2998.0, 75.15, 0.0], ..head };
        roll.tick(&[buffered], &farther, |_| None);
        assert!(!roll.has(7));
    }
}
