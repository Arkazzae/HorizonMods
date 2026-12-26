//! Tells a voice from other sounds by its pitch.
//!
//! Chewing, breath and a keyboard are as loud as speech and last as long, but none of them repeats itself 60 to 400
//! times a second. A vowel does, so it matches its own past one period ago. Consonants like "s" don't; they never
//! travel alone, and the detector stays open across them.

use super::frame::sound;
use crate::RATE;

/// The search runs on a copy of the sound at 8 kHz: six times fewer samples for a pitch below 400 Hz.
const THIN: usize = 6;
const SLOW_RATE: usize = RATE as usize / THIN;
/// 30 ms: nearly two periods of the deepest voice. Noise reaches 0.3 in it, a ringing thing about 0.55.
const WINDOW: usize = SLOW_RATE * 30 / 1000;
const LAG_MIN: usize = SLOW_RATE / 400;
const LAG_MAX: usize = SLOW_RATE / 60;
const SIZE: usize = WINDOW + LAG_MAX;
const LOWPASS_HZ: f32 = 3200.0;
/// Energy of a window under which a pitch means nothing, about -95 dBFS.
const EMPTY: f32 = 1e-9;

#[derive(Clone, Copy)]
struct Lowpass {
    b0: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Lowpass {
    fn new(q: f32) -> Self {
        let (sin, cos) = (std::f32::consts::TAU * LOWPASS_HZ / RATE as f32).sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self { b0: (1.0 - cos) / 2.0 / a0, a1: -2.0 * cos / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    fn step(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = 2.0 * self.b0 * x - self.a1 * y + self.z2;
        self.z2 = self.b0 * x - self.a2 * y;
        y
    }
}

pub struct Voicing {
    ring: [f32; SIZE],
    at: usize,
    filled: usize,
    phase: usize,
    stages: [Lowpass; 2],
}

impl Default for Voicing {
    fn default() -> Self {
        // A Butterworth filter of the fourth order in two halves.
        Self { ring: [0.0; SIZE], at: 0, filled: 0, phase: 0, stages: [Lowpass::new(0.5412), Lowpass::new(1.3066)] }
    }
}

impl Voicing {
    /// Takes in the next samples. Cheap: call it for all of them, so that [`Self::peak`] knows the past.
    pub fn push(&mut self, samples: &[f32]) {
        for &sample in samples {
            let once = self.stages[0].step(sound(sample));
            let filtered = self.stages[1].step(once);
            if self.phase == 0 {
                self.ring[self.at] = filtered;
                self.at = (self.at + 1) % SIZE;
                self.filled = (self.filled + 1).min(SIZE);
            }
            self.phase = (self.phase + 1) % THIN;
        }
    }

    /// How well the last 30 ms match their own past, 0 to 1: 1 is a pure vowel, near 0 is noise.
    pub fn peak(&self) -> f32 {
        if self.filled < SIZE {
            return 0.0;
        }
        let mut x = [0.0; SIZE];
        let (new, old) = self.ring.split_at(self.at);
        x[..old.len()].copy_from_slice(old);
        x[old.len()..].copy_from_slice(new);

        // f64: over hundreds of squares f32 drifts enough to make a quiet window's energy negative.
        let mut sums = [0.0_f64; SIZE + 1];
        for (i, &v) in x.iter().enumerate() {
            sums[i + 1] = sums[i] + f64::from(v) * f64::from(v);
        }
        let energy = |from: usize| (sums[from + WINDOW] - sums[from]) as f32;
        let start = SIZE - WINDOW;
        let newest = &x[start..];
        let own = energy(start);
        if own < EMPTY {
            return 0.0;
        }
        let mut best = 0.0_f32;
        for from in start - LAG_MAX..=start - LAG_MIN {
            let past = energy(from);
            if past >= EMPTY {
                best = best.max(dot(newest, &x[from..from + WINDOW]) / (own * past).sqrt());
            }
        }
        best.min(1.0)
    }
}

/// Eight sums side by side, so the compiler can use vector instructions.
pub(super) fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sums = [0.0_f32; 8];
    let (a, a_rest) = a.as_chunks::<8>();
    let (b, b_rest) = b.as_chunks::<8>();
    for (a, b) in a.iter().zip(b) {
        for i in 0..8 {
            sums[i] += a[i] * b[i];
        }
    }
    sums.iter().sum::<f32>() + a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum::<f32>()
}

#[cfg(test)]
mod tests {
    use super::super::signals::{click, noise, tone};
    use super::super::vad::PART;
    use super::*;
    use crate::tuning::VAD;

    #[test]
    fn hears_a_pitch_in_a_tone_and_none_in_noise_clicks_or_silence() {
        assert_eq!((LAG_MIN, LAG_MAX), (20, 133));
        let mut voiced = Voicing::default();
        voiced.push(&tone(140.0, 0.3, 8 * PART));
        assert!(voiced.peak() > 0.9);

        let mut noisy = Voicing::default();
        let mut worst = 0.0_f32;
        for i in 0..40 {
            noisy.push(&noise(0.3, PART, i + 1));
            if i > 5 {
                worst = worst.max(noisy.peak());
            }
        }
        assert!(worst < VAD.voicing_on, "{worst}");

        let mut clicky = Voicing::default();
        for i in 0..8 {
            clicky.push(&if i % 2 == 0 { click(0.8) } else { noise(0.01, PART, i) });
        }
        assert!(clicky.peak() < VAD.voicing_on);

        let mut silent = Voicing::default();
        silent.push(&[0.0; 8 * PART]);
        assert_eq!(silent.peak(), 0.0);
    }

    #[test]
    fn hears_the_pitch_through_noise_of_the_same_strength() {
        let mut voicing = Voicing::default();
        let mut mixed = tone(180.0, 0.3, 8 * PART);
        for (sample, noise) in mixed.iter_mut().zip(noise(0.3 * std::f32::consts::FRAC_1_SQRT_2, 8 * PART, 11)) {
            *sample += noise;
        }
        voicing.push(&mixed);
        assert!(voicing.peak() > VAD.voicing_on);
    }
}
