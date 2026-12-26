//! A cheap radio: an overdriven amplifier, hiss behind the voice, a short burst of noise when the key is let go.
//! The narrow band is not made here, that is the filter's work ([`super::throat`]).

use super::filter::Band;
use super::{Follow, Glide, Noise, RATE};

/// How far a voice is driven into the amplifier at full strength.
const DRIVE: f32 = 7.0;
/// Hiss while somebody talks, and the burst at the end.
const HISS: f32 = 0.026;
const BURST: f32 = 0.22;
const BURST_SECONDS: f32 = 0.085;

pub struct Radio {
    amount: Glide,
    noise: Noise,
    band: [Band; 2],
    loud: Follow,
    /// The carrier: there while a frame comes in, whether loud or not.
    open: Glide,
    burst: f32,
}

impl Radio {
    pub fn new(seed: u32) -> Self {
        Self {
            amount: Glide::new(0.0, 0.01),
            noise: Noise::new(seed),
            band: [Band::new(1500.0, 0.6), Band::new(1500.0, 0.6)],
            loud: Follow::new(0.004, 0.09),
            open: Glide::new(0.0, 0.004),
            burst: 0.0,
        }
    }

    /// The key is let go.
    pub fn end(&mut self) {
        self.burst = 1.0;
    }

    pub fn run(&mut self, block: &mut [f32], amount: f32, open: bool) {
        if self.amount.resting(amount) {
            (self.burst, self.open.now) = (0.0, 0.0);
            return;
        }
        let open = if open { 1.0 } else { 0.0 };
        for s in block {
            let amount = self.amount.step(amount);
            let loud = self.loud.step(*s);
            let drive = 1.0 + DRIVE * amount;
            // as loud as before for a usual voice, only its tops are squeezed
            let driven = soft(*s * drive) / drive.powf(0.55);
            // the hiss breathes with the voice, as with every bad compressor
            let hiss = HISS * self.open.step(open) * (1.0 - (loud * 3.0).min(0.6));
            let burst = if self.burst > 0.0 { BURST * self.burst.sqrt() } else { 0.0 };
            self.burst = (self.burst - 1.0 / (BURST_SECONDS * RATE)).max(0.0);
            let noise = self.band[0].step(self.noise.sample());
            *s = driven + self.band[1].step(noise) * (hiss + burst) * amount;
        }
        self.band.iter_mut().for_each(Band::rest);
    }

    /// Nothing more to hear.
    pub fn done(&self) -> bool {
        self.burst == 0.0 && self.open.now < super::SILENCE
    }
}

/// Bends smoothly to 1 (a cheap cousin of tanh).
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

#[cfg(test)]
mod tests {
    use super::super::test::*;
    use super::*;

    #[test]
    fn it_hisses_while_open_and_ends_with_a_burst() {
        let mut radio = Radio::new(1);
        let mut signal = vec![0.0; 48_000];
        blocks(&mut signal, |i, b| {
            if i == 50 {
                radio.end();
            }
            radio.run(b, 0.7, i < 50);
        });
        let (hiss, burst, after) = (rms(&signal[10_000..24_000]), rms(&signal[24_000..26_000]), rms(&signal[31_000..]));
        assert!((-60.0..-38.0).contains(&in_db(hiss)), "{}", in_db(hiss));
        assert!(burst > hiss * 4.0, "{burst} after {hiss}");
        assert!(after < 1e-6 && radio.done(), "{after}");
    }

    #[test]
    fn a_usual_voice_stays_about_as_loud() {
        let voice = speech(120.0, 48_000);
        let mut signal = voice.clone();
        let mut radio = Radio::new(1);
        blocks(&mut signal, |_, b| radio.run(b, 0.7, true));
        let change = in_db(rms(&signal) / rms(&voice));
        assert!((-3.0..9.0).contains(&change), "{change} dB");
        assert!(super::super::peak(&signal) < 1.0);
    }
}
