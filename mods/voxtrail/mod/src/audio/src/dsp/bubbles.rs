//! Talking under water: the voice gurgles and bubbles rise from the mouth.

use std::f32::consts::TAU;

use super::{Follow, Glide, Noise, RATE, Wander};

const POOL: usize = 6;
/// Bubbles per second out of a loud mouth at full strength.
const MANY: f32 = 26.0;
const LOUD: f32 = 0.5;
const GURGLE: f32 = 0.6;

/// One bubble rings like a small bell whose tone rises, the smaller the higher.
#[derive(Clone, Copy, Debug, Default)]
struct Bubble {
    phase: f32,
    hz: f32,
    rise: f32,
    height: f32,
    fade: f32,
    age: f32,
}

pub struct Bubbles {
    amount: Glide,
    pool: [Bubble; POOL],
    loud: Follow,
    gurgle: Wander,
    noise: Noise,
}

impl Bubbles {
    pub fn new(seed: u32) -> Self {
        Self {
            amount: Glide::new(0.0, 0.05),
            pool: [Bubble::default(); POOL],
            loud: Follow::new(0.01, 0.12),
            gurgle: Wander::new(0.025, 0.07),
            noise: Noise::new(seed),
        }
    }

    pub fn run(&mut self, block: &mut [f32], amount: f32) {
        if self.amount.resting(amount) {
            return;
        }
        for s in block {
            let amount = self.amount.step(amount);
            let loud = self.loud.step(*s);
            *s *= 1.0 - amount * GURGLE * self.gurgle.step(&mut self.noise);
            if self.noise.unit() < amount * MANY * (loud * 6.0).min(1.0) / RATE {
                self.blow(loud * LOUD);
            }
            for bubble in self.pool.iter_mut().filter(|b| b.height > super::SILENCE) {
                bubble.age += 1.0 / RATE;
                bubble.phase = (bubble.phase + bubble.hz / RATE).fract();
                bubble.hz *= bubble.rise;
                bubble.height *= bubble.fade;
                *s += (bubble.phase * TAU).sin() * bubble.height * (bubble.age / 0.004).min(1.0) * amount;
            }
        }
    }

    fn blow(&mut self, loud: f32) {
        let Some(free) = self.pool.iter_mut().find(|b| b.height <= super::SILENCE) else { return };
        let hz = 280.0 * (4.0f32).powf(self.noise.unit());
        let seconds = 0.03 + 12.0 / hz;
        *free = Bubble {
            phase: 0.0,
            hz,
            rise: (self.noise.range(0.4, 1.0) / (seconds * RATE)).exp(),
            height: loud * self.noise.range(0.5, 1.6),
            fade: (-4.0 / (seconds * RATE)).exp(),
            age: 0.0,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::super::test::*;
    use super::*;

    #[test]
    fn bubbles_come_with_the_voice_and_not_without() {
        let mut bubbles = Bubbles::new(5);
        let mut quiet = vec![0.0; 48_000];
        blocks(&mut quiet, |_, b| bubbles.run(b, 0.8));
        assert!(quiet.iter().all(|s| *s == 0.0));
        // a low voice, bubbles above it
        let mut signal: Vec<f32> = tone(110.0, 96_000).iter().map(|s| s * 0.5).collect();
        blocks(&mut signal, |_, b| bubbles.run(b, 0.8));
        let mut above = super::super::filter::Highpass::new(0.707);
        blocks(&mut signal, |_, b| above.run(b, 500.0));
        let level = in_db(rms(&signal[4800..]) / 0.177);
        assert!((-32.0..-8.0).contains(&level), "{level} dB below the voice");
    }
}
