//! Opens and closes the voice without a click.

use crate::RATE;
use crate::tuning::Timing;

/// Follows open and closed with a smooth gain.
pub struct Gate {
    timing: Timing,
    gain: f32,
    pub open: bool,
}

/// Part of the way to the target that one sample goes.
fn pace(ms: f32) -> f32 {
    let samples = ms * RATE as f32 / 1000.0;
    if samples < 1.0 { 1.0 } else { 1.0 - (-1.0 / samples).exp() }
}

impl Gate {
    pub fn new(timing: Timing) -> Self {
        Self { timing, gain: 0.0, open: false }
    }

    pub fn timing(&self) -> Timing {
        self.timing
    }

    /// 0 closed, 1 open.
    pub fn gain(&self) -> f32 {
        self.gain
    }

    /// Closed at once, for a tail that nobody hears any more.
    pub fn shut(&mut self) {
        self.open = false;
        self.gain = 0.0;
    }

    pub fn step(&mut self, samples: &mut [f32]) {
        let target = if self.open { 1.0 } else { 0.0 };
        let pace = pace(if target > self.gain { self.timing.attack_ms } else { self.timing.release_ms });
        for sample in samples {
            self.gain += (target - self.gain) * pace;
            *sample *= self.gain;
        }
        if (target - self.gain).abs() < 1e-4 {
            self.gain = target;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_within_the_attack_and_closes_within_the_release() {
        let mut gate = Gate::new(Timing { attack_ms: 5.0, release_ms: 50.0 });
        gate.step(&mut [1.0; 480]);
        assert_eq!(gate.gain(), 0.0, "starts closed");
        gate.open = true;
        let mut out = [1.0; 128];
        gate.step(&mut out);
        assert!(out[0] > 0.0 && out[0] < 0.1, "moves, but doesn't click");
        gate.step(&mut [1.0; 2400]);
        assert_eq!(gate.gain(), 1.0);
        let mut out = [0.5; 96];
        gate.step(&mut out);
        assert_eq!(out, [0.5; 96], "an open gate changes nothing");

        gate.open = false;
        let mut out = [1.0; 128];
        gate.step(&mut out);
        assert!(out[127] < 1.0 && out[127] > 0.5);
        gate.step(&mut [1.0; 24_000]);
        assert_eq!(gate.gain(), 0.0);
    }
}
