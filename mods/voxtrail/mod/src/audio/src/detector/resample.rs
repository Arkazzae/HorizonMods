//! Brings a microphone of any rate to [`RATE`].

use super::voicing::dot;
use crate::RATE;

/// Samples of the input behind one of the output, at a rate below ours. More for a faster microphone, where the
/// highest tones have to go first.
const TAPS: usize = 48;
/// Positions between two samples that the filter is known for; in between it is a straight line.
const PHASES: usize = 256;
/// Shape of the window: what must go is 80 dB quieter.
const BETA: f64 = 8.0;

pub struct Resampler {
    rate: u32,
    taps: usize,
    /// One filter after the other, one more than [`PHASES`].
    filters: Vec<f32>,
    /// Input that is still needed.
    past: Vec<f32>,
    /// Next place in `past`, and how far behind it in parts of [`RATE`].
    at: usize,
    part: u32,
}

/// The Bessel function I0, for the Kaiser window.
fn bessel(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for n in 1..40 {
        term *= (x / 2.0 / f64::from(n)).powi(2);
        sum += term;
    }
    sum
}

impl Resampler {
    pub fn new(rate: u32) -> Self {
        let rate = rate.clamp(4_000, 768_000);
        if rate == RATE {
            return Self { rate, taps: 0, filters: Vec::new(), past: Vec::new(), at: 0, part: 0 };
        }
        let slower = f64::from(RATE.min(rate)) / f64::from(rate);
        let taps = ((TAPS as f64 / slower / 8.0).ceil() as usize) * 8;
        // The edge of the filter is as wide as the window allows; it ends at half the lower rate.
        let edge = (80.0 - 8.0) / (2.285 * std::f64::consts::TAU * taps as f64);
        let cutoff = 0.5 * slower - edge / 2.0;
        let mut filters = Vec::with_capacity((PHASES + 1) * taps);
        for phase in 0..=PHASES {
            let middle = (taps / 2 - 1) as f64 + phase as f64 / PHASES as f64;
            let first = filters.len();
            filters.extend((0..taps).map(|i| {
                let x = i as f64 - middle;
                let angle = std::f64::consts::TAU * cutoff * x;
                let sinc = if x == 0.0 { 1.0 } else { angle.sin() / angle };
                let along = (x / (taps / 2) as f64).clamp(-1.0, 1.0);
                (sinc * bessel(BETA * (1.0 - along * along).sqrt())) as f32
            }));
            // Exactly as loud at every phase.
            let sum: f32 = filters[first..].iter().sum();
            filters[first..].iter_mut().for_each(|f| *f /= sum);
        }
        Self { rate, taps, filters, past: vec![0.0; taps / 2], at: 0, part: 0 }
    }

    /// Appends the input at [`RATE`] to `out`.
    pub fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        if self.taps == 0 {
            out.extend_from_slice(input);
            return;
        }
        self.past.extend_from_slice(input);
        while let Some(window) = self.past.get(self.at..self.at + self.taps) {
            let phase = f64::from(self.part) / f64::from(RATE) * PHASES as f64;
            let (whole, between) = (phase as usize, phase.fract() as f32);
            let filter = |n: usize| &self.filters[n * self.taps..(n + 1) * self.taps];
            let (a, b) = (dot(window, filter(whole)), dot(window, filter(whole + 1)));
            out.push(a + (b - a) * between);
            self.part += self.rate;
            self.at += (self.part / RATE) as usize;
            self.part %= RATE;
        }
        let used = self.at.min(self.past.len());
        self.past.drain(..used);
        self.at -= used;
    }
}

#[cfg(test)]
mod tests {
    use super::super::frame::{dbfs, measure};
    use super::*;

    fn sine(rate: u32, hz: f64, seconds: f64) -> Vec<f32> {
        let step = std::f64::consts::TAU * hz / f64::from(rate);
        (0..(f64::from(rate) * seconds) as usize).map(|i| 0.5 * (step * i as f64).sin() as f32).collect()
    }

    fn convert(rate: u32, input: &[f32], block: usize) -> Vec<f32> {
        let (mut resampler, mut out) = (Resampler::new(rate), Vec::new());
        input.chunks(block).for_each(|part| resampler.push(part, &mut out));
        out
    }

    /// What is left after the best sine of this pitch is taken away, in decibels below it.
    fn dirt(samples: &[f32], hz: f64) -> f32 {
        let step = std::f64::consts::TAU * hz / f64::from(RATE);
        let (mut s, mut c) = (0.0, 0.0);
        for (i, &x) in samples.iter().enumerate() {
            let (sin, cos) = (step * i as f64).sin_cos();
            s += f64::from(x) * sin;
            c += f64::from(x) * cos;
        }
        let scale = 2.0 / samples.len() as f64;
        let rest: Vec<f32> = samples
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                let (sin, cos) = (step * i as f64).sin_cos();
                x - (scale * (s * sin + c * cos)) as f32
            })
            .collect();
        dbfs(measure(&rest).0) - dbfs(measure(samples).0)
    }

    #[test]
    fn a_tone_stays_the_same_tone_at_every_rate() {
        for rate in [8_000, 16_000, 22_050, 32_000, 44_100, 48_000, 96_000, 192_000] {
            let out = convert(rate, &sine(rate, 1000.0, 1.0), 441);
            assert!(out.len().abs_diff(RATE as usize) < 400, "{rate}: {}", out.len());
            // A whole number of periods, away from the beginning.
            let steady = &out[4800..4800 + 38_400];
            let dirt = dirt(steady, 1000.0);
            assert!(dirt < -70.0, "{rate}: {dirt}");
            assert!((measure(steady).0.sqrt() - 0.5 / 2.0_f32.sqrt()).abs() < 0.004, "{rate}: as loud as before");
        }
    }

    #[test]
    fn tones_we_cannot_hold_are_taken_away() {
        let out = convert(96_000, &sine(96_000, 30_000.0, 0.5), 960);
        let level = dbfs(measure(&out[4800..]).0);
        assert!(level < -75.0, "{level}");
    }

    #[test]
    fn the_size_of_the_blocks_changes_nothing() {
        let input = sine(44_100, 440.0, 0.3);
        let whole = convert(44_100, &input, input.len());
        for block in [1, 7, 441, 1024] {
            assert_eq!(convert(44_100, &input, block), whole);
        }
    }

    #[test]
    fn it_never_drifts() {
        let mut resampler = Resampler::new(44_100);
        let (mut out, mut count) = (Vec::new(), 0);
        for _ in 0..60 * 100 {
            out.clear();
            resampler.push(&[0.0; 441], &mut out);
            count += out.len();
        }
        assert!(count.abs_diff(60 * RATE as usize) < 60, "{count}");
        assert!(resampler.past.len() < 100 && resampler.past.capacity() < 2000);
    }
}
