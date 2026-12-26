//! What a [`Tone`] does to a voice, all of it in one row. Changing from one tone to another is always a slide.

use super::bubbles::Bubbles;
use super::filter::{Highpass, Lowpass};
use super::radio::Radio;
use super::{BLOCK, Glide, SILENCE, peak};
use crate::state::Tone;

pub struct Throat {
    high: Highpass,
    /// Two of them: 24 dB per octave.
    low: [Lowpass; 2],
    radio: Radio,
    bubbles: Bubbles,
    gain: Glide,
    /// Samples since the last sound.
    quiet: usize,
    was: Option<Tone>,
}

impl Throat {
    /// The seed makes two voices bubble differently.
    pub fn new(seed: u32) -> Self {
        Self {
            high: Highpass::new(0.707),
            low: [Lowpass::new(0.541), Lowpass::new(1.307)],
            radio: Radio::new(seed ^ 0x55),
            bubbles: Bubbles::new(seed ^ 0xAAA),
            gain: Glide::new(1.0, 0.03),
            quiet: usize::MAX / 2,
            was: None,
        }
    }

    /// The voice stops here; some things have an ending of their own.
    pub fn end(&mut self) {
        self.radio.end();
    }

    /// `talking` while frames come in.
    pub fn run(&mut self, block: &mut [f32], tone: &Tone, talking: bool) {
        if self.done() && self.was.is_some_and(|was| was != *tone) {
            // nobody hears a slide in silence, and a word shouldn't start with the tone of the one before
            self.slide_unheard(tone);
        }
        self.was = Some(*tone);
        self.high.run(block, tone.highpass);
        self.low[0].run(block, tone.lowpass);
        self.radio.run(block, tone.radio, talking);
        self.low[1].run(block, tone.lowpass);
        self.bubbles.run(block, tone.bubbles);
        block.iter_mut().for_each(|s| *s *= self.gain.step(tone.gain));
        self.quiet = if talking || peak(block) > SILENCE { 0 } else { self.quiet.saturating_add(block.len()) };
    }

    fn slide_unheard(&mut self, tone: &Tone) {
        for _ in 0..10 {
            let mut nothing = [0.0; BLOCK];
            self.high.run(&mut nothing, tone.highpass);
            self.low.iter_mut().for_each(|l| l.run(&mut nothing, tone.lowpass));
        }
        self.gain.now = tone.gain;
    }

    /// Nothing more will come out until somebody talks.
    pub fn done(&self) -> bool {
        self.quiet > 4800 && self.radio.done()
    }
}

#[cfg(test)]
mod tests {
    use super::super::test::*;
    use super::*;
    use crate::state::{Condition, tone_of};

    fn say(voice: &[f32], tone: impl Fn(usize) -> Tone) -> Vec<f32> {
        let mut signal = voice.to_vec();
        let mut throat = Throat::new(1);
        blocks(&mut signal, |i, b| throat.run(b, &tone(i), true));
        signal
    }

    const ALL: [Condition; 2] = [Condition::UNDER_WATER, Condition::RADIO];

    #[test]
    fn a_plain_voice_stays_itself() {
        let voice = speech(120.0, 96_000);
        let out = say(&voice, |_| Tone::PLAIN);
        assert!(in_db(rms(&out) / rms(&voice)).abs() < 0.3);
        for hz in [120.0, 600.0, 1320.0, 2640.0] {
            assert!(in_db(at_hz(&out, hz) / at_hz(&voice, hz)).abs() < 0.6, "{hz}");
        }
    }

    #[test]
    fn water_leaves_no_high_notes() {
        let voice = noise(96_000);
        let above = |signal: &[f32]| {
            let mut signal = signal.to_vec();
            let mut high = Highpass::new(0.707);
            blocks(&mut signal, |_, b| {
                high.run(b, 3500.0);
            });
            in_db(rms(&signal[9600..]) / rms(&voice))
        };
        {
            let condition = Condition::UNDER_WATER;
            let out = say(&voice, |_| Tone { bubbles: 0.0, ..tone_of(condition, 1.0) });
            assert!(above(&out) < -40.0, "{condition:?}: {} dB", above(&out));
        }
    }

    #[test]
    fn going_from_one_trouble_to_the_next_does_not_click() {
        // a pure tone; noise and bubbles are left out, because they are rough by themselves
        let signal = tone(250.0, 4 * 48_000);
        let calm = roughest(&signal);
        let clean = |c: Condition| Tone { radio: 0.0, bubbles: 0.0, ..tone_of(c, 1.0) };
        let out = say(&signal, |i| if (i / 15) % 2 == 0 { Tone::PLAIN } else { clean(ALL[(i / 30) % ALL.len()]) });
        let rough = roughest(&out[480..]);
        assert!(rough < calm * 4.0 + 1e-3, "{rough} after {calm}");
    }

    #[test]
    fn nothing_is_ever_too_loud_or_broken() {
        let voice: Vec<f32> = noise(48_000).iter().map(|s| s * 2.0).collect();
        for bits in 0..4u16 {
            let tone = tone_of(Condition(bits), 1.0);
            let out = say(&voice[..9600], |_| tone);
            assert!(out.iter().all(|s| s.is_finite() && s.abs() < 4.0), "{bits}: {}", peak(&out));
        }
    }

    #[test]
    fn every_tone_ends() {
        for condition in ALL {
            let mut throat = Throat::new(1);
            let tone = tone_of(condition, 1.0);
            let mut voice = speech(150.0, 24_000);
            blocks(&mut voice, |_, b| throat.run(b, &tone, true));
            throat.end();
            let mut tail = 0;
            while !throat.done() {
                throat.run(&mut [0.0; BLOCK], &tone, false);
                tail += 1;
                assert!(tail < 200, "{condition:?} still sounds after 2 s");
            }
        }
    }
}
