//! What the eye sees of voices: a level that doesn't flicker and a list of speakers that doesn't jump.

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
pub struct Line {
    pub speaker: u32,
    pub needle: Needle,
    left: u32,
}

/// Those who talk, in the order they began. Who only takes a breath stays, and nobody changes places.
#[derive(Clone, Debug, Default)]
pub struct Roll(pub Vec<Line>);

impl Roll {
    /// Once per tick with everybody who can be heard now.
    pub fn tick(&mut self, talking: impl IntoIterator<Item = (u32, f32)>) {
        for line in &mut self.0 {
            line.left = line.left.saturating_sub(1);
        }
        let mut quiet: Vec<u32> = self.0.iter().map(|l| l.speaker).collect();
        for (speaker, level) in talking {
            quiet.retain(|s| *s != speaker);
            let known = self.0.iter().position(|l| l.speaker == speaker);
            let i = known.unwrap_or_else(|| {
                self.0.push(Line { speaker, needle: Needle::default(), left: 0 });
                self.0.len() - 1
            });
            self.0[i].left = LINGER_TICKS;
            self.0[i].needle.tick(level);
        }
        for line in self.0.iter_mut().filter(|l| quiet.contains(&l.speaker)) {
            line.needle.tick(0.0);
        }
        self.0.retain(|l| l.left > 0);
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
        roll.tick([(7, 0.5)]);
        roll.tick([(3, 0.5), (7, 0.5)]);
        (1..LINGER_TICKS).for_each(|_| roll.tick([(3, 0.5)]));
        assert_eq!(roll.0.iter().map(|l| l.speaker).collect::<Vec<_>>(), [7, 3]);
        roll.tick([(3, 0.5)]);
        assert!(!roll.has(7) && roll.has(3));
    }
}
