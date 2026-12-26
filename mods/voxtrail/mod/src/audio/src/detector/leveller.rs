//! Makes quiet and loud microphones equally loud.

use super::frame::gain_of;
use super::vad::Reading;
use crate::RATE;
use crate::tuning::LEVEL;

/// Learns from vowels and nothing else, so silence and chewing between two sentences never get turned up.
pub struct Leveller {
    /// f64: one sample's step is too small for f32.
    gain: f64,
    target: f64,
    /// The most that the sound of the next samples can take.
    ceiling: f64,
    speech_db: Option<f32>,
    voiced: u32,
    pub on: bool,
}

impl Leveller {
    /// `speech_db`: how loud this voice was the last time, if that is known.
    pub fn new(speech_db: Option<f32>) -> Self {
        let mut new = Self { gain: 1.0, target: 1.0, ceiling: f64::INFINITY, speech_db, voiced: 0, on: true };
        if let Some(db) = speech_db {
            new.voiced = LEVEL.voiced_first;
            new.aim(db);
            new.gain = new.target;
        }
        new
    }

    pub fn speech_db(&self) -> Option<f32> {
        self.speech_db.filter(|_| self.voiced >= LEVEL.voiced_first)
    }

    fn aim(&mut self, db: f32) {
        self.target = gain_of((LEVEL.target_db - db).clamp(-LEVEL.cut_db, LEVEL.boost_db)).into();
    }

    /// Where the gain is going.
    fn target(&self) -> f64 {
        if self.on { self.target } else { 1.0 }
    }

    /// `usual`: this is the person's usual voice, worth learning from.
    pub fn observe(&mut self, heard: &Reading, usual: bool) {
        if self.on && usual && heard.voiced {
            self.voiced = self.voiced.saturating_add(1);
            let db = self.speech_db.map_or(heard.dbfs, |db| db + (heard.dbfs - db) * LEVEL.follow);
            self.speech_db = Some(db);
            if self.voiced >= LEVEL.voiced_first {
                self.aim(db);
            }
        }
        if heard.peak > 0.0 {
            let ceiling = gain_of(-LEVEL.cut_db).max(LEVEL.ceiling / heard.peak);
            self.ceiling = self.ceiling.min(ceiling.into());
        }
    }

    pub fn step(&mut self, samples: &mut [f32]) {
        /// Within a millisecond: soon enough for the peak and too slow for a click.
        const DUCK: usize = 48;
        let target = self.target();
        let ceiling = std::mem::replace(&mut self.ceiling, f64::INFINITY);
        let down = ((self.gain - ceiling) / DUCK as f64).max(0.0);
        let per_sample = |db: f32| 10.0_f64.powf(f64::from(db) / 20.0 / f64::from(RATE));
        let (rise, fall) = (per_sample(LEVEL.rise_db), per_sample(-LEVEL.fall_db));
        for (i, sample) in samples.iter_mut().enumerate() {
            if down > 0.0 && i < DUCK {
                self.gain -= down;
            } else if self.gain < target {
                self.gain = (self.gain * rise).min(target).min(ceiling);
            } else if self.gain > target {
                self.gain = (self.gain * fall).max(target);
            }
            *sample = (*sample * self.gain as f32).clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUIET_VOWEL: Reading = Reading { dbfs: -40.0, voiced: true, peak: 0.02, ..Reading::NOTHING };
    const LOUD_VOWEL: Reading = Reading { dbfs: -5.0, voiced: true, peak: 0.8, ..Reading::NOTHING };
    const ROOM: Reading = Reading { dbfs: -12.0, voiced: false, peak: 0.4, ..Reading::NOTHING };

    fn hear(leveller: &mut Leveller, frame: &Reading, frames: u32) {
        (0..frames).for_each(|_| leveller.observe(frame, true));
    }

    fn db(gain: f64) -> f64 {
        20.0 * gain.log10()
    }

    #[test]
    fn waits_for_some_vowels_then_steers_within_its_limits() {
        let mut quiet = Leveller::new(None);
        hear(&mut quiet, &QUIET_VOWEL, LEVEL.voiced_first - 1);
        assert_eq!(quiet.target(), 1.0);
        hear(&mut quiet, &QUIET_VOWEL, 1);
        assert!((db(quiet.target()) - f64::from(LEVEL.boost_db)).abs() < 1e-4, "wants 20 dB, gets the limit");

        let mut loud = Leveller::new(None);
        hear(&mut loud, &LOUD_VOWEL, 40);
        assert!((db(loud.target()) + f64::from(LEVEL.cut_db)).abs() < 1e-4);
    }

    #[test]
    fn learns_only_from_the_usual_voice() {
        let mut leveller = Leveller::new(None);
        hear(&mut leveller, &ROOM, 200);
        assert_eq!((leveller.target(), leveller.speech_db()), (1.0, None));
        hear(&mut leveller, &QUIET_VOWEL, 40);
        let learned = leveller.target();
        hear(&mut leveller, &ROOM, 200);
        (0..200).for_each(|_| leveller.observe(&LOUD_VOWEL, false));
        assert_eq!(leveller.target(), learned);
    }

    #[test]
    fn a_known_voice_starts_at_its_own_gain() {
        let mut first = Leveller::new(None);
        hear(&mut first, &QUIET_VOWEL, 40);
        let again = Leveller::new(first.speech_db());
        assert_eq!((again.gain, again.target), (first.target, first.target));
    }

    #[test]
    fn turns_up_a_few_decibels_a_second() {
        let mut leveller = Leveller::new(None);
        hear(&mut leveller, &QUIET_VOWEL, 40);
        let mut second = vec![0.1; RATE as usize];
        leveller.step(&mut second);
        assert!((db(leveller.gain) - f64::from(LEVEL.rise_db)).abs() < 0.5);
        assert!((second[0] - 0.1).abs() < 1e-3);
        assert!((second[RATE as usize - 1] - 0.1 * leveller.gain as f32).abs() < 1e-5);
    }

    #[test]
    fn pulls_the_gain_under_a_peak_without_a_step() {
        let mut leveller = Leveller::new(None);
        hear(&mut leveller, &QUIET_VOWEL, 40);
        leveller.gain = 4.0;
        leveller.observe(&Reading { dbfs: -8.0, peak: 0.5, ..Reading::NOTHING }, true);
        let mut out = [0.1; 480];
        leveller.step(&mut out);
        assert!((out[0] - 0.4).abs() < 0.01, "goes on where it was: {}", out[0]);
        assert!(out.windows(2).all(|w| (w[0] - w[1]).abs() < 0.01), "no step");
        assert!(out[48..].iter().all(|s| s * 5.0 <= LEVEL.ceiling + 1e-3), "and is there after a millisecond");
    }

    #[test]
    fn switched_off_it_goes_back_to_the_plain_voice() {
        let mut leveller = Leveller::new(None);
        hear(&mut leveller, &QUIET_VOWEL, 40);
        leveller.on = false;
        hear(&mut leveller, &QUIET_VOWEL, 40);
        assert_eq!(leveller.target(), 1.0);
    }
}
