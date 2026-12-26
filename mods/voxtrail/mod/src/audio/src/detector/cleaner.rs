//! Takes the noise of the room out of a voice: fans, the hum of a computer, keys. RNNoise does the work, a small
//! network that knows what speech looks like; `nnnoiseless` is its port to safe Rust.
//!
//! What it doesn't know is people who scream or laugh: of a scream it leaves next to nothing. So whatever has the pitch of
//! a voice and is far louder than the room goes past it. The noise in it can't be heard then anyway.

use nnnoiseless::DenoiseState;

use super::vad::{PART, Reading};
use crate::tuning::{CLEANER_BREATH, CLEANER_KNOCK, CLEANER_LEAVES, CLEANER_LETS_GO, CLEANER_SURE_DB, CLEANER_VOWEL};

const _: () = assert!(DenoiseState::FRAME_SIZE == PART);

/// What the network takes for full scale.
const FULL: f32 = 32_768.0;

/// The sound comes out one [`PART`] later than it went in.
pub struct Cleaner {
    network: Box<DenoiseState<'static>>,
    before: [f32; PART],
    /// Parts since the last vowel.
    silent: u32,
    /// Parts in a row that were far louder than the room and no knock.
    lasts: u32,
    /// How sure it was that the part before is a voice, 0 to 1.
    sure: f32,
    /// The share of the sound that goes out as it was.
    leaves: f32,
}

impl Default for Cleaner {
    fn default() -> Self {
        Self::new()
    }
}

impl Cleaner {
    pub fn new() -> Self {
        Self {
            network: DenoiseState::new(),
            before: [0.0; PART],
            silent: u32::MAX,
            lasts: 0,
            sure: 0.0,
            leaves: CLEANER_LEAVES,
        }
    }

    /// 0 to 1: a voice, and so far above the noise that there is nothing to take away.
    fn sure(&mut self, heard: &Reading) -> f32 {
        let [from, to] = CLEANER_SURE_DB;
        self.silent = if heard.voiced { 0 } else { self.silent.saturating_add(1) };
        self.lasts = if heard.above_db > from && !heard.click { self.lasts.saturating_add(1) } else { 0 };
        // The breath between the vowels of a laugh lasts, a key pressed between two words doesn't.
        let breath = self.silent < CLEANER_BREATH && self.lasts > CLEANER_KNOCK;
        if self.lasts == 0 || self.silent >= CLEANER_VOWEL && !breath {
            return 0.0;
        }
        ((heard.above_db - from) / (to - from)).clamp(0.0, 1.0)
    }

    /// Cleans [`PART`] samples, which have to be numbers: a single other one would stay in the network for good. `heard`
    /// is what the detector says about them.
    pub fn step(&mut self, part: &mut [f32], heard: &Reading) {
        let mut input = [0.0; PART];
        input.iter_mut().zip(&*part).for_each(|(to, sample)| *to = sample * FULL);
        let mut cleaned = [0.0; PART];
        self.network.process_frame(&mut cleaned, &input);
        // What goes out now is the part before, so its successor may open the way a little early.
        let sure = self.sure(heard);
        let wish = sure.max(std::mem::replace(&mut self.sure, sure)).max(CLEANER_LEAVES);
        let from = self.leaves;
        self.leaves = wish.max(from * CLEANER_LETS_GO);
        let step = (self.leaves - from) / PART as f32;
        for (i, ((sample, before), cleaned)) in part.iter_mut().zip(&mut self.before).zip(cleaned).enumerate() {
            let raw = std::mem::replace(before, *sample);
            let leaves = from + step * (i + 1) as f32;
            *sample = raw * leaves + cleaned / FULL * (1.0 - leaves);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::frame::{dbfs, measure};
    use super::super::signals::{noise, speech, tone};
    use super::super::vad::{Thresholds, Vad};
    use super::*;
    use crate::RATE;

    const SECOND: usize = RATE as usize;

    fn clean(sound: &[f32]) -> Vec<f32> {
        let (mut cleaner, mut vad, mut sound) = (Cleaner::new(), Vad::new(Thresholds::new(50), None), sound.to_vec());
        for part in sound.chunks_exact_mut(PART) {
            let heard = vad.step(part);
            cleaner.step(part, &heard);
        }
        sound
    }

    fn db(sound: &[f32]) -> f32 {
        dbfs(measure(sound).0)
    }

    #[test]
    fn noise_goes_and_a_voice_stays() {
        let hiss = noise(0.02, 3 * SECOND, 5);
        let quieter = db(&hiss[SECOND..]) - db(&clean(&hiss)[SECOND..]);
        assert!(quieter > 10.0, "a hiss gets quieter by {quieter} dB only");

        let voice = speech(0.3, 3.0);
        let lost = db(&voice[SECOND..]) - db(&clean(&voice)[SECOND..]);
        assert!(lost.abs() < 1.0, "a voice loses {lost} dB");
    }

    /// A second of a quiet room, then `sound` in it.
    fn in_a_room(sound: &[f32]) -> Vec<f32> {
        let mut room = noise(0.002, SECOND + sound.len(), 9);
        room[SECOND..].iter_mut().zip(sound).for_each(|(room, sound)| *room += sound);
        room
    }

    /// The network alone takes 21 dB away from this one.
    #[test]
    fn a_scream_passes_whole() {
        let mut scream = vec![0.0; SECOND];
        for n in 1..=4_u8 {
            let overtone = tone(600.0 * f32::from(n), 0.3 / f32::from(n), SECOND);
            scream.iter_mut().zip(overtone).for_each(|(sum, wave)| *sum += wave);
        }
        let sound = in_a_room(&scream);
        let from = SECOND + SECOND / 10;
        let lost = db(&sound[from..]) - db(&clean(&sound)[from..]);
        assert!(lost.abs() < 0.5, "a scream loses {lost} dB");
    }

    #[test]
    fn a_laugh_keeps_its_breath() {
        let ha = [tone(180.0, 0.4, SECOND * 6 / 100), noise(0.2, SECOND * 30 / 100, 4)].concat();
        let sound = in_a_room(&ha.repeat(4));
        let cleaned = clean(&sound);
        // The first 50 ms of a breath might be a knock.
        let breath = |n: usize| SECOND + n * ha.len() + SECOND * 11 / 100..SECOND + (n + 1) * ha.len();
        for n in 0..4 {
            let lost = db(&sound[breath(n)]) - db(&cleaned[breath(n)]);
            assert!(lost < 1.0, "breath {n} loses {lost} dB");
        }
    }

    #[test]
    fn keys_and_rattles_after_a_word_are_still_noise() {
        let word = tone(200.0, 0.4, SECOND / 2);
        let after = SECOND + word.len();
        let quieter = |noises: Vec<f32>, from: usize| {
            let sound = in_a_room(&[word.clone(), noises].concat());
            db(&sound[after + from..]) - db(&clean(&sound)[after + from..])
        };
        let key = [vec![0.0; SECOND / 10], noise(0.06, SECOND / 50, 3)].concat();
        // Not from the start: what comes out is a part late, and that one is still the word.
        let keys = quieter(key.repeat(8), SECOND / 50);
        assert!(keys > 5.0, "keys get quieter by {keys} dB only");
        let rattle = quieter(noise(0.06, SECOND, 3), SECOND / 2);
        assert!(rattle > 8.0, "a rattle gets quieter by {rattle} dB only");
    }

    /// The detector judges the raw sound and lets the cleaned one through: the two may not drift apart.
    #[test]
    fn the_sound_comes_one_part_later() {
        let voice = speech(0.3, 2.0);
        let cleaned = clean(&voice);
        let alike =
            |late: usize| -> f32 { voice[SECOND..].iter().zip(&cleaned[SECOND + late..]).map(|(a, b)| a * b).sum() };
        let best = (0..2 * PART).step_by(8).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap();
        assert!(best.abs_diff(PART) <= 8, "{best}");
    }

    #[test]
    fn silence_stays_silent() {
        let cleaned = clean(&[0.0; 50 * PART]);
        assert!(cleaned.iter().all(|sample| sample.abs() < 1e-6));
    }
}
