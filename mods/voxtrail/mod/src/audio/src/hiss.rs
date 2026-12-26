//! A hiss nobody can hear, about -145 dBFS, in front of everything that filters sound.
//!
//! In dead silence, from a microphone with a switch or in the pauses of a voice from the line, filters and echoes fade
//! towards zero and get stuck in numbers so small that a processor takes many times as long for them.

#[derive(Clone, Copy, Debug)]
pub struct Hiss(u32);

impl Hiss {
    /// Far below the last bit of a sound card.
    const LOUD: f32 = 1e-7;

    pub const fn new() -> Self {
        Self(1)
    }

    pub fn add(&mut self, sound: &mut [f32]) {
        for sample in sound {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *sample += (self.0 >> 8) as f32 * (2.0 * Self::LOUD / 16_777_216.0) - Self::LOUD;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_silence_alive_and_silent() {
        let (mut hiss, mut sound) = (Hiss::new(), [0.0; 9600]);
        hiss.add(&mut sound);
        assert!(sound.iter().all(|s| s.abs() <= Hiss::LOUD && !s.is_subnormal()));
        let energy = sound.iter().map(|s| s * s).sum::<f32>() / 9600.0;
        assert!(energy.sqrt() > Hiss::LOUD * 0.5, "it goes on");
        let mean = sound.iter().sum::<f32>() / 9600.0;
        assert!(mean.abs() < Hiss::LOUD * 0.05, "and leans to no side");
    }
}
