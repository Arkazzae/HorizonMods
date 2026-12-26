//! Sounds for the tests, always the same.

use super::vad::PART;
use crate::RATE;

pub fn noise(amplitude: f32, samples: usize, seed: usize) -> Vec<f32> {
    let mut state = seed as u64;
    (0..samples)
        .map(|_| {
            state = (state * 1_103_515_245 + 12_345) % (1 << 31);
            (state as f32 / (1_u32 << 31) as f32 * 2.0 - 1.0) * amplitude
        })
        .collect()
}

pub fn tone(hz: f32, amplitude: f32, samples: usize) -> Vec<f32> {
    let step = std::f64::consts::TAU * f64::from(hz) / f64::from(RATE);
    (0..samples).map(|i| (step * i as f64).sin() as f32 * amplitude).collect()
}

/// 10 ms with a key or a switch in it.
pub fn click(amplitude: f32) -> Vec<f32> {
    let knock = |i: usize| amplitude * (-(i as f32) / 18.0).exp() * if i.is_multiple_of(2) { 1.0 } else { -0.72 };
    (0..PART).map(|i| if i < 72 { knock(i) } else { 0.0 }).collect()
}

/// Syllables of 130 ms with gaps of 70 ms: a hiss, then a vowel with overtones that glides and swells.
pub fn speech(amplitude: f32, seconds: f32) -> Vec<f32> {
    let (syllable, hiss, vowel) = (RATE as usize / 5, RATE as usize * 3 / 100, RATE as usize / 10);
    let hissing = noise(amplitude * 0.25, hiss, 77);
    let mut phase = 0.0_f32;
    (0..(seconds * RATE as f32) as usize)
        .map(|i| {
            let (count, at) = (i / syllable, i % syllable);
            if at < hiss {
                return hissing[at];
            }
            let along = (at - hiss) as f32 / vowel as f32;
            if along >= 1.0 {
                return 0.0;
            }
            let hz = 110.0 + (count % 5) as f32 * 14.0 + 20.0 * along;
            phase = (phase + hz / RATE as f32).fract();
            let wave: f32 = (1..=8).map(|n| (std::f32::consts::TAU * phase * n as f32).sin() / n as f32).sum();
            let stress = [1.0, 0.7, 0.85, 0.6][count % 4];
            wave * 0.6 * amplitude * stress * (std::f32::consts::PI * along).sin()
        })
        .collect()
}
