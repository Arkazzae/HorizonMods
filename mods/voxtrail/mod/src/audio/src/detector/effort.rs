//! Tells a shout from talking, measured against how this person usually talks.

use super::vad::Reading;
use crate::tuning::{SHOUT, SHOUT_OVER_DB};

/// A quiet microphone can shout too: only the distance to the usual voice counts.
#[derive(Default)]
pub struct Loudness {
    usual_db: f32,
    /// Vowel frames behind `usual_db`.
    heard: u32,
    now_db: Option<f32>,
    silent: u32,
    loud: u32,
    hold: u32,
}

impl Loudness {
    /// `usual_db`: how loud this voice was the last time, if that is known.
    pub fn new(usual_db: Option<f32>) -> Self {
        Self {
            usual_db: usual_db.unwrap_or_default(),
            heard: if usual_db.is_some() { SHOUT.known_after } else { 0 },
            ..Self::default()
        }
    }

    pub fn usual_db(&self) -> Option<f32> {
        (self.heard >= SHOUT.known_after).then_some(self.usual_db)
    }

    pub fn shouts(&self) -> bool {
        self.hold > 0
    }

    pub fn observe(&mut self, heard: &Reading) {
        if !heard.voiced {
            self.silent += 1;
            self.hold = self.hold.saturating_sub(1);
            if self.silent > SHOUT.hold {
                self.now_db = None;
                self.loud = 0;
            }
            return;
        }
        self.silent = 0;
        let now = self.now_db.map_or(heard.dbfs, |db| db + (heard.dbfs - db) * SHOUT.follow);
        self.now_db = Some(now);

        if let Some(usual) = self.usual_db() {
            let shout_db = (usual + SHOUT_OVER_DB).min(SHOUT.surely_db.max(usual + SHOUT.least_db));
            self.loud = if now >= shout_db { self.loud + 1 } else { 0 };
            if self.loud >= SHOUT.start || (self.shouts() && now >= shout_db - SHOUT.slack_db) {
                self.hold = SHOUT.hold;
            } else {
                self.hold = self.hold.saturating_sub(1);
            }
        }

        self.heard = (self.heard + 1).min(SHOUT.memory);
        let lesson = if self.shouts() || self.loud > 0 { SHOUT.lesson } else { 1.0 };
        self.usual_db += (heard.dbfs - self.usual_db) * lesson / self.heard as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::super::signals::speech;
    use super::super::vad::{PART, Thresholds, Vad};
    use super::*;

    /// Runs speech through the detector and says in which part of the frames it was a shout, and how often that changed.
    fn listen(loudness: &mut Loudness, vad: &mut Vad, amplitude: f32, seconds: f32) -> (f32, u32) {
        let (mut shouted, mut changes, mut frames) = (0, 0, 0);
        for part in speech(amplitude, seconds).chunks_exact(PART) {
            let before = loudness.shouts();
            loudness.observe(&vad.step(part));
            shouted += u32::from(loudness.shouts());
            changes += u32::from(loudness.shouts() != before);
            frames += 1;
        }
        (shouted as f32 / frames as f32, changes)
    }

    fn ears() -> (Loudness, Vad) {
        (Loudness::default(), Vad::new(Thresholds::new(50), Some(-70.0)))
    }

    #[test]
    fn talking_is_no_shout_and_a_shout_is_one_on_any_microphone() {
        for amplitude in [0.01, 0.05, 0.2] {
            let (mut loudness, mut vad) = ears();
            assert_eq!(listen(&mut loudness, &mut vad, amplitude, 20.0), (0.0, 0));
            // 12 dB up.
            let (share, changes) = listen(&mut loudness, &mut vad, amplitude * 4.0, 3.0);
            assert!(share > 0.85 && changes == 1, "{amplitude}: {share} {changes}");
            // Back to talking: over within a second, and not again.
            let (share, changes) = listen(&mut loudness, &mut vad, amplitude, 10.0);
            assert!(share < 0.12 && changes == 1, "{amplitude}: {share} {changes}");
        }
    }

    #[test]
    fn a_little_louder_is_still_talking() {
        let (mut loudness, mut vad) = ears();
        listen(&mut loudness, &mut vad, 0.05, 20.0);
        assert_eq!(listen(&mut loudness, &mut vad, 0.08, 5.0).0, 0.0);
    }

    #[test]
    fn the_first_words_are_never_a_shout() {
        let (mut loudness, mut vad) = ears();
        assert_eq!(listen(&mut loudness, &mut vad, 0.4, 1.0).0, 0.0);
        assert_eq!(loudness.usual_db(), None);
    }

    #[test]
    fn a_microphone_turned_up_stops_shouting_after_a_while() {
        let (mut loudness, mut vad) = ears();
        listen(&mut loudness, &mut vad, 0.05, 20.0);
        for _ in 0..15 {
            listen(&mut loudness, &mut vad, 0.2, 10.0);
        }
        assert_eq!(listen(&mut loudness, &mut vad, 0.2, 10.0).0, 0.0);
    }

    #[test]
    fn a_hot_microphone_can_shout_into_its_limit() {
        let (mut loudness, mut vad) = ears();
        listen(&mut loudness, &mut vad, 1.2, 20.0);
        let usual = loudness.usual_db().unwrap();
        assert!(usual > -14.0, "{usual}");
        // Everything above full scale is cut off, so there are no 9 dB left.
        assert!(listen(&mut loudness, &mut vad, 5.0, 3.0).0 > 0.8);
    }

    #[test]
    fn a_known_voice_can_shout_at_once() {
        let (mut loudness, mut vad) = ears();
        listen(&mut loudness, &mut vad, 0.05, 20.0);
        let mut again = Loudness::new(loudness.usual_db());
        assert!(listen(&mut again, &mut vad, 0.2, 2.0).0 > 0.7);
    }
}
