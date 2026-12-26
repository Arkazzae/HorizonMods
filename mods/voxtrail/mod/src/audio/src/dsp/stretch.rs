//! Plays decoded frames a little faster or slower, to keep the queue at its length and two sound cards together.

use super::curve;
use crate::RATE;
use crate::tuning::{LEAP, LEAP_ALIKE};

const SIZE: usize = 8192;
/// Samples of a leap at least and at most, those compared before and after it, and those over which one goes into the
/// other.
const SHORTEST: usize = (LEAP[0] * RATE as f32 / 1000.0) as usize;
const LONGEST: usize = (LEAP[1] * RATE as f32 / 1000.0) as usize;
const COMPARED: usize = RATE as usize / 100;
const MIXED: usize = RATE as usize / 200;
/// The first search looks at every so many samples together.
const STEP: usize = 4;
/// Below -42 dB there is nothing that would have to fit together.
const QUIET: f32 = 0.008;

/// Decoded samples waiting to be played.
pub struct Stretch {
    samples: [f32; SIZE],
    write: usize,
    read: usize,
    /// Between `read` and the sample after it, 0 to 1.
    part: f32,
    speed: f32,
}

impl Default for Stretch {
    fn default() -> Self {
        Self::new()
    }
}

impl Stretch {
    pub fn new() -> Self {
        Self { samples: [0.0; SIZE], write: 0, read: 0, part: 0.0, speed: 1.0 }
    }

    /// How many samples lie here.
    pub fn len(&self) -> usize {
        self.write - self.read
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether `count` samples can be taken at this speed.
    pub fn ready(&self, count: usize, speed: f32) -> bool {
        self.len() as f32 >= count as f32 * speed.max(self.speed) + 4.0
    }

    /// Adds samples; what doesn't fit is dropped.
    pub fn push(&mut self, samples: &[f32]) {
        let room = SIZE - 1 - self.len();
        for s in &samples[..samples.len().min(room)] {
            self.samples[self.write % SIZE] = *s;
            self.write += 1;
        }
    }

    /// Fills the block, the speed glides to the wanted one. Silence where nothing is left.
    pub fn pull(&mut self, block: &mut [f32], speed: f32) {
        let step = (speed - self.speed) / block.len() as f32;
        for s in block {
            self.speed += step;
            if self.len() < 4 {
                *s = 0.0;
                continue;
            }
            let at = |i: usize| self.samples[(self.read + i) % SIZE];
            // the curve lies between the second and the third
            *s = if self.part == 0.0 { at(1) } else { curve(at(0), at(1), at(2), at(3), self.part) };
            self.part += self.speed;
            self.read += self.part as usize;
            self.part = self.part.fract();
        }
        self.speed = speed;
    }

    /// Samples [`Self::leap`] has to see.
    pub const VIEW: usize = LONGEST + COMPARED + STEP;

    /// Leaves out one period of the voice or a bit of silence, so that everything after it comes earlier at the same
    /// pitch. Says how many samples that were; 0 when nothing here fits together.
    pub fn leap(&mut self) -> usize {
        if self.len() < Self::VIEW {
            return 0;
        }
        let at = |i: usize| self.samples[(self.read + i) % SIZE];
        let mut low = [0.0f32; (LONGEST + COMPARED) / STEP];
        for (i, s) in low.iter_mut().enumerate() {
            *s = (0..STEP).map(|k| at(i * STEP + k)).sum::<f32>() / STEP as f32;
        }
        let quiet = low.iter().all(|s| s.abs() < QUIET);
        let lag = if quiet {
            LONGEST
        } else {
            let window = COMPARED / STEP;
            let mut same = [0.0f32; LONGEST / STEP + 1];
            for (lag, same) in same.iter_mut().enumerate().skip(SHORTEST / STEP) {
                *same = alike((0..window).map(|i| (low[i], low[lag + i])));
            }
            let best = same.iter().copied().fold(0.0, f32::max);
            if best < LEAP_ALIKE {
                return 0;
            }
            // Two periods fit as well as one, and then half as many leaps are enough. But only right on a period.
            let peak = |lag: &usize| same[*lag] >= same[lag - 1] && same.get(lag + 1).is_none_or(|s| same[*lag] >= *s);
            let fits = |lag: &usize| same[*lag] >= best - 0.03;
            let Some(rough) = (SHORTEST / STEP..same.len()).rev().find(|lag| fits(lag) && peak(lag)) else { return 0 };
            let near = (rough * STEP).saturating_sub(STEP).max(SHORTEST)..=(rough * STEP + STEP).min(LONGEST);
            let same = |lag: &usize| alike((0..COMPARED).map(|i| (at(i), at(lag + i))));
            near.max_by(|a, b| same(a).total_cmp(&same(b))).unwrap_or(LONGEST)
        };
        for i in 0..MIXED {
            let t = i as f32 / MIXED as f32;
            let t = t * t * (3.0 - 2.0 * t);
            let (before, after) = ((self.read + i) % SIZE, (self.read + lag + i) % SIZE);
            self.samples[after] = self.samples[before] * (1.0 - t) + self.samples[after] * t;
        }
        self.read += lag;
        lag
    }

    pub fn clear(&mut self) {
        (self.read, self.write, self.part, self.speed) = (0, 0, 0.0, 1.0);
    }
}

/// 1 for two pieces of the same shape, 0 for two that have nothing to do with each other.
fn alike(pairs: impl Iterator<Item = (f32, f32)>) -> f32 {
    let (ab, aa, bb) = pairs.fold((0.0, 0.0, 0.0), |(ab, aa, bb), (a, b)| (ab + a * b, aa + a * a, bb + b * b));
    ab / (aa * bb).sqrt().max(1e-9)
}

#[cfg(test)]
mod tests {
    use super::super::BLOCK;
    use super::super::test::*;
    use super::*;

    fn play(signal: &[f32], speed: f32) -> Vec<f32> {
        let mut stretch = Stretch::new();
        let mut out = Vec::new();
        let mut frames = signal.chunks(crate::FRAME);
        let mut block = [0.0; BLOCK];
        loop {
            while !stretch.ready(BLOCK, speed) {
                let Some(frame) = frames.next() else { return out };
                stretch.push(frame);
            }
            stretch.pull(&mut block, speed);
            out.extend(block);
        }
    }

    #[test]
    fn at_normal_speed_nothing_changes() {
        let signal = noise(48_000);
        let out = play(&signal, 1.0);
        assert!(out.len() > 45_000);
        assert_eq!(out[..], signal[1..=out.len()]);
    }

    /// Plays with a leap every 50 ms.
    fn hurry(signal: &[f32]) -> (Vec<f32>, usize) {
        let (mut stretch, mut out, mut left_out) = (Stretch::new(), Vec::new(), 0);
        let (mut frames, mut block) = (signal.chunks(crate::FRAME), [0.0; BLOCK]);
        for i in 0.. {
            while stretch.len() < Stretch::VIEW + BLOCK {
                let Some(frame) = frames.next() else { return (out, left_out) };
                stretch.push(frame);
            }
            if i % 5 == 0 {
                left_out += stretch.leap();
            }
            stretch.pull(&mut block, 1.0);
            out.extend(block);
        }
        unreachable!()
    }

    #[test]
    fn a_leap_saves_time_and_keeps_the_pitch() {
        for hz in [95.0, 140.0, 240.0, 440.0] {
            let signal = tone(hz, 96_000);
            let (out, left_out) = hurry(&signal);
            assert!((12_000..25_000).contains(&left_out), "{left_out} of 96 000 at {hz} Hz");
            assert!(in_db(at_hz(&out[..48_000], hz) / 0.5).abs() < 0.5, "{hz} Hz");
            assert!(roughest(&out) < roughest(&signal) * 1.5 + 1e-3, "no clicks at {hz} Hz");
        }
        let voice = speech(120.0, 96_000);
        let (out, left_out) = hurry(&voice);
        assert!(left_out > 9000, "{left_out} of a voice");
        assert!(roughest(&out) <= roughest(&voice) * 1.05);
        assert!(in_db(rms(&out) / rms(&voice)).abs() < 1.0);
    }

    #[test]
    fn nothing_is_left_out_of_a_hiss() {
        assert_eq!(hurry(&noise(48_000)).1, 0, "no two pieces of it are alike");
        let mut empty = Stretch::new();
        empty.push(&[0.3; 960]);
        assert_eq!((empty.leap(), empty.len()), (0, 960), "too little to look at");
    }

    #[test]
    fn faster_is_shorter_and_clean() {
        let signal = tone(440.0, 96_000);
        for speed in [0.985f32, 1.01] {
            let out = play(&signal, speed);
            let expected = 96_000.0 / speed;
            assert!((out.len() as f32 - expected).abs() < 1500.0, "{} at {speed}", out.len());
            let part = &out[4800..52_800];
            assert!(in_db(at_hz(part, 440.0 * speed) / 0.5).abs() < 0.1);
            assert!(roughest(part) < roughest(&signal) + 1e-4);
        }
    }
}
