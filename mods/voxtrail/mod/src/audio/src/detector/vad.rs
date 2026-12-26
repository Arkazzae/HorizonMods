//! When somebody speaks.
//!
//! A fixed loudness is wrong in every room: a hot microphone passes it all the time, a voice next to a fan never does.
//! So this follows the noise of the room and looks at how far a sound rises above it, and whether it has a pitch.

use super::frame::{dbfs, measure};
use super::voicing::Voicing;
use crate::RATE;
use crate::tuning::VAD;

/// Samples in one step: 10 ms.
pub const PART: usize = RATE as usize / 100;

/// What a sensitivity of 0 to 100 means.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    pub on_db: f32,
    pub off_db: f32,
    pub least_db: f32,
    pub hangover: u32,
    pub voicing_on: f32,
}

impl Thresholds {
    /// 0 wants clear speech above the room, 100 takes a whisper.
    pub fn new(sensitivity: u8) -> Self {
        let t = f32::from(sensitivity.min(100)) / 100.0;
        let between = |[a, b]: [f32; 2]| a + (b - a) * t;
        let quiet = ((t - VAD.whispers_from) / (1.0 - VAD.whispers_from)).max(0.0);
        Self {
            on_db: between(VAD.on_db),
            off_db: between(VAD.off_db),
            least_db: between(VAD.least_db),
            hangover: between(VAD.hangover).round() as u32,
            voicing_on: VAD.voicing_on * (1.0 - quiet),
        }
    }
}

/// What 10 ms of sound were.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub speaking: bool,
    pub dbfs: f32,
    /// Largest amplitude, 0 to 1.
    pub peak: f32,
    /// Decibels above the noise of the room.
    pub above_db: f32,
    /// A short hard knock: a key, a switch.
    pub click: bool,
    /// How much of a pitch it had, 0 to 1; 0 when nobody asked.
    pub voicing: f32,
    /// A vowel: loud enough and with a pitch.
    pub voiced: bool,
}

impl Reading {
    pub const NOTHING: Self =
        Self { speaking: false, dbfs: -180.0, peak: 0.0, above_db: 0.0, click: false, voicing: 0.0, voiced: false };
}

pub struct Vad {
    pub limits: Thresholds,
    speaking: bool,
    /// 0 to 1, for the meter.
    level: f32,
    noise_db: f32,
    voicing: Voicing,
    attack: u32,
    hangover: u32,
    click_block: u32,
    quiet: u32,
    seen: u32,
    last_db: f32,
    smooth_db: f32,
    wobble_db: f32,
    steady: u32,
    voiced_hold: u32,
    unvoiced: u32,
}

impl Vad {
    /// `noise_db`: the noise of this room, if it is known from the last time.
    pub fn new(limits: Thresholds, noise_db: Option<f32>) -> Self {
        let noise = noise_db.unwrap_or(VAD.noise_start_db);
        Self {
            limits,
            speaking: false,
            level: 0.0,
            noise_db: noise,
            voicing: Voicing::default(),
            attack: 0,
            hangover: 0,
            click_block: 0,
            quiet: 0,
            seen: if noise_db.is_some() { VAD.warmup } else { 0 },
            last_db: noise,
            smooth_db: noise,
            wobble_db: 0.0,
            steady: 0,
            voiced_hold: 0,
            unvoiced: 0,
        }
    }

    /// Still learning the room.
    fn warming_up(&self) -> bool {
        self.seen < VAD.warmup
    }

    pub fn speaking(&self) -> bool {
        self.speaking
    }

    pub fn level(&self) -> f32 {
        self.level
    }

    pub fn noise_db(&self) -> Option<f32> {
        (!self.warming_up()).then_some(self.noise_db)
    }

    /// The loudness that opens the microphone, on the scale of [`Self::level`].
    pub fn threshold(&self) -> f32 {
        on_meter((self.noise_db + self.limits.on_db).max(self.limits.least_db))
    }

    /// Takes [`PART`] samples.
    pub fn step(&mut self, samples: &[f32]) -> Reading {
        let (energy, peak) = measure(samples);
        let db = dbfs(energy);
        let crest_db = 20.0 * (peak / energy.sqrt().max(1e-9)).max(1.0).log10();
        let warming = self.warming_up();
        if warming {
            self.seen += 1;
        }
        self.learn_noise(db, warming);

        let above_db = db - self.noise_db;
        let needed = if self.speaking { self.limits.off_db } else { self.limits.on_db };
        let loud = !warming && db > self.limits.least_db && above_db >= needed;

        // Keys and switches: a sharp peak right after a quieter frame. A vowel or an "s" is far flatter.
        let click = !warming
            && db > self.limits.least_db
            && db - self.last_db >= VAD.click_rise_db
            && crest_db >= VAD.click_crest_db;
        let quiet_before = self.quiet;
        self.quiet = if loud && !click { 0 } else { self.quiet + 1 };
        if click {
            self.click_block = self.click_block.max(VAD.click_block);
            self.attack = 0;
            // The hangover is for gaps between words, not for a key pressed after them.
            if self.speaking && quiet_before >= VAD.click_quiet {
                self.speaking = false;
                self.hangover = 0;
            }
        }
        let blocked = self.click_block > 0;
        self.click_block = self.click_block.saturating_sub(1);
        self.last_db = db;

        self.voicing.push(samples);
        let voicing_on = self.limits.voicing_on;
        let voicing = if loud || self.speaking { self.voicing.peak() } else { 0.0 };
        let usable = loud && !click;
        if usable && voicing >= voicing_on {
            self.voiced_hold = VAD.voiced_hold;
            self.unvoiced = 0;
        } else {
            self.voiced_hold = self.voiced_hold.saturating_sub(1);
            self.unvoiced = self.unvoiced.saturating_add(1);
        }

        if loud && !blocked {
            self.hangover = self.limits.hangover;
            if !self.speaking {
                // A fan or a bag of crisps waits here at the brink; the first vowel opens.
                self.attack = (self.attack + 1).min(VAD.attack);
                if self.attack == VAD.attack && (voicing_on <= 0.0 || self.voiced_hold > 0) {
                    self.speaking = true;
                    self.attack = 0;
                }
            }
        } else {
            self.attack = 0;
            self.hangover = self.hangover.min(self.limits.hangover).saturating_sub(1);
            self.speaking &= self.hangover > 0;
        }
        // Loud but without a vowel for too long: the sentence is over and something else makes the noise.
        if self.speaking && voicing_on > 0.0 && self.unvoiced > VAD.unvoiced_most {
            self.speaking = false;
            self.hangover = 0;
        }

        let level = on_meter(db);
        self.level += (level - self.level) * if level > self.level { VAD.meter_rise } else { VAD.meter_fall };
        // Others learn from the vowels, so for them a pitch is a must at every sensitivity.
        let voiced = usable && voicing >= VAD.voicing_on;
        Reading { speaking: self.speaking, dbfs: db, peak, above_db, click, voicing, voiced }
    }

    fn learn_noise(&mut self, db: f32, warming: bool) {
        // No signal at all says nothing about the room. Following it down would make the first real frame after a mute
        // look like speech.
        if db <= VAD.nothing_db {
            self.steady = 0;
            return;
        }
        let held = self.speaking || self.attack > 0;
        let change = (db - self.smooth_db).abs();
        self.smooth_db += (db - self.smooth_db) * 0.12;
        self.wobble_db += (change - self.wobble_db) * 0.08;
        self.steady = if held && self.wobble_db <= VAD.hum_db { self.steady + 1 } else { 0 };

        let share = if warming {
            VAD.noise_warmup
        } else if db < self.noise_db {
            VAD.noise_down
        } else if self.steady >= VAD.hum_after {
            VAD.noise_up_hum
        } else if held {
            // So slow that a speech can't teach the detector to ignore itself.
            VAD.noise_up_speaking
        } else {
            VAD.noise_up
        };
        self.noise_db += (db - self.noise_db) * share;
        self.noise_db = self.noise_db.clamp(VAD.noise_db[0], VAD.noise_db[1]);
    }
}

fn on_meter(db: f32) -> f32 {
    ((db - VAD.meter_db[0]) / (VAD.meter_db[1] - VAD.meter_db[0])).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::super::signals::{click, noise, tone};
    use super::*;

    /// The defaults of Stellarr, which its tests were written for.
    const PLAIN: Thresholds = Thresholds { on_db: 7.5, off_db: 3.5, least_db: -68.0, hangover: 45, voicing_on: 0.6 };

    fn vad() -> Vad {
        Vad::new(PLAIN, None)
    }

    /// Frames of one long tone, so that no edge of a frame jumps.
    fn tones(hz: f32, amplitude: f32, frames: usize) -> Vec<Vec<f32>> {
        tone(hz, amplitude, frames * PART).chunks(PART).map(<[f32]>::to_vec).collect()
    }

    /// Changes in loudness like speech does.
    fn speech(i: usize) -> Vec<f32> {
        let loudness = [0.08, 0.13, 0.24, 0.4, 0.31, 0.17, 0.1, 0.05][i % 8];
        tone(185.0 + (i % 5) as f32 * 17.0, loudness, PART)
    }

    fn feed(vad: &mut Vad, frames: usize, make: impl Fn(usize) -> Vec<f32>) -> Reading {
        vad.step(&[0.0; PART]);
        (0..frames).fold(Reading::NOTHING, |_, i| vad.step(&make(i)))
    }

    fn room(vad: &mut Vad) {
        feed(vad, 200, |i| noise(0.01, PART, i + 1));
    }

    /// What a noise filter leaves between the words: almost nothing.
    fn filtered_room(vad: &mut Vad) {
        feed(vad, 200, |i| noise(0.0002, PART, i + 1));
    }

    #[test]
    fn learns_the_room_before_judging_it() {
        let mut vad = vad();
        let mut frames = 0;
        while vad.warming_up() {
            assert!(!vad.step(&tone(220.0, 0.4, PART)).speaking);
            frames += 1;
        }
        assert_eq!(frames, VAD.warmup);
    }

    #[test]
    fn a_known_room_needs_no_learning() {
        let mut first = vad();
        assert_eq!(first.noise_db(), None);
        room(&mut first);
        let mut again = Vad::new(PLAIN, first.noise_db());
        tones(220.0, 0.4, 4).iter().for_each(|t| {
            again.step(t);
        });
        // The search for a pitch needs 47 ms of past.
        assert!(!again.speaking());
        again.step(&tones(220.0, 0.4, 5)[4]);
        assert!(again.speaking());
    }

    #[test]
    fn steady_noise_never_opens() {
        let mut loud = vad();
        assert!(!feed(&mut loud, 500, |i| noise(0.01, PART, i + 1)).speaking);
        let mut quiet = vad();
        feed(&mut quiet, 100, |i| noise(0.0005, PART, i + 1));
        assert!(quiet.noise_db < -60.0 && !quiet.speaking());
    }

    #[test]
    fn digital_silence_teaches_nothing() {
        let mut silent = vad();
        assert!(!feed(&mut silent, 200, |_| vec![0.0; PART]).speaking);
        assert!(silent.level() < 0.05);

        let mut vad = vad();
        room(&mut vad);
        let before = vad.noise_db;
        feed(&mut vad, 100, |_| vec![0.0; PART]);
        assert!((vad.noise_db - before).abs() < 1e-5);
        assert!(!feed(&mut vad, 5, |i| noise(0.01, PART, i + 4000)).speaking, "unmuting isn't speaking");
    }

    #[test]
    fn opens_on_the_third_loud_frame() {
        let mut vad = vad();
        room(&mut vad);
        let speaking: Vec<bool> = (0..3).map(|_| vad.step(&tone(220.0, 0.4, PART)).speaking).collect();
        assert_eq!(speaking, [false, false, true]);
    }

    #[test]
    fn keys_and_switches_never_open() {
        let mut vad = vad();
        room(&mut vad);
        for i in 0..20 {
            assert!(vad.step(&click(0.45 + (i % 4) as f32 * 0.1)).click);
            feed(&mut vad, 9, |k| noise(0.01, PART, i * 20 + k + 5000));
            assert!(!vad.speaking());
        }
    }

    #[test]
    fn speech_opens_soon_after_a_click() {
        let mut vad = vad();
        room(&mut vad);
        assert!(vad.step(&click(0.8)).click);
        feed(&mut vad, 9, speech);
        assert!(vad.speaking());
    }

    #[test]
    fn a_click_does_not_use_up_the_hangover() {
        let mut vad = vad();
        room(&mut vad);
        feed(&mut vad, 10, speech);
        feed(&mut vad, 10, |i| noise(0.01, PART, i + 900));
        assert!(vad.speaking(), "a natural pause");
        let click = vad.step(&click(0.8));
        assert!(click.click && !click.speaking);
    }

    #[test]
    fn holds_through_a_short_gap_and_closes_after_a_long_one() {
        for (gap, speaking) in [(20, true), (40, false)] {
            let mut vad = Vad::new(Thresholds { hangover: 30, ..PLAIN }, None);
            room(&mut vad);
            feed(&mut vad, 10, |_| tone(220.0, 0.4, PART));
            feed(&mut vad, gap, |i| noise(0.01, PART, i + 500));
            assert_eq!(vad.speaking(), speaking);
        }
    }

    #[test]
    fn hears_a_voice_in_a_loud_room_and_a_quiet_one_in_silence() {
        let mut loud = vad();
        assert!(!feed(&mut loud, 600, |i| noise(0.05, PART, i + 1)).speaking);
        assert!(loud.noise_db > -40.0);
        feed(&mut loud, 5, |_| tone(220.0, 0.5, PART));
        assert!(loud.speaking());

        let mut silent = vad();
        feed(&mut silent, 300, |_| vec![0.0; PART]);
        feed(&mut silent, 6, |_| tone(220.0, 0.008, PART));
        assert!(silent.speaking(), "-46 dBFS, but far above this room");
    }

    #[test]
    fn half_a_minute_of_talking_does_not_deafen_it() {
        let mut vad = vad();
        room(&mut vad);
        let last = feed(&mut vad, 3000, speech);
        assert!(vad.speaking() && last.above_db > 9.5, "{last:?}");
    }

    #[test]
    fn gets_used_to_a_new_fan_within_three_seconds() {
        let mut vad = vad();
        feed(&mut vad, 200, |i| noise(0.005, PART, i + 1));
        feed(&mut vad, 10, |_| tone(220.0, 0.4, PART));
        assert!(vad.speaking());
        feed(&mut vad, 300, |i| noise(0.12, PART, i + 7000));
        assert!(!vad.speaking());
    }

    #[test]
    fn noise_level_and_meter_stay_in_their_ranges() {
        let mut silent = vad();
        feed(&mut silent, 50, |_| vec![0.0; PART]);
        assert!(silent.noise_db >= VAD.noise_db[0]);
        let mut loud = vad();
        feed(&mut loud, 500, |_| tone(220.0, 1.0, PART));
        assert!(loud.noise_db <= VAD.noise_db[1] && loud.level() <= 1.0);
        let level = |amplitude| {
            let mut vad = vad();
            feed(&mut vad, 40, |_| tone(220.0, amplitude, PART));
            vad.level()
        };
        assert!(level(0.02) >= 0.0 && level(0.6) > level(0.02));
    }

    #[test]
    fn crunching_never_opens_however_loud_and_long() {
        let mut vad = vad();
        filtered_room(&mut vad);
        for i in 0..300 {
            let loudness = if (i / 20) % 2 == 0 { 0.2 } else { 0.0002 };
            assert!(!vad.step(&noise(loudness, PART, i + 3)).speaking);
        }
    }

    #[test]
    fn a_vowel_opens_as_loud_as_a_crunch_that_does_not() {
        let mut voiced = vad();
        filtered_room(&mut voiced);
        let last = tones(120.0, 0.05, 6).iter().fold(Reading::NOTHING, |_, t| voiced.step(t));
        assert!(last.speaking && last.voiced && last.voicing > VAD.voicing_on);
        assert!((last.peak - 0.05).abs() < 0.005);

        let mut crunch = vad();
        filtered_room(&mut crunch);
        assert!(!feed(&mut crunch, 6, |i| noise(0.05, PART, i + 3)).speaking);
    }

    #[test]
    fn a_word_may_begin_with_a_hiss() {
        let mut vad = vad();
        filtered_room(&mut vad);
        assert!(!feed(&mut vad, 8, |i| noise(0.05, PART, i + 5)).speaking);
        tones(120.0, 0.05, 4).iter().for_each(|t| {
            vad.step(t);
        });
        assert!(vad.speaking());
    }

    #[test]
    fn closes_when_speech_turns_into_crunching() {
        let mut vad = vad();
        filtered_room(&mut vad);
        tones(120.0, 0.1, 30).iter().for_each(|t| {
            vad.step(t);
        });
        assert!(feed(&mut vad, 20, |i| noise(0.2, PART, i + 3)).speaking, "as it must hold through a long s");
        assert!(!feed(&mut vad, VAD.unvoiced_most as usize, |i| noise(0.2, PART, i + 300)).speaking);
        assert!(!feed(&mut vad, 50, |i| noise(0.2, PART, i + 600)).speaking);
    }

    #[test]
    fn sensitivity_moves_every_threshold_the_right_way() {
        assert_eq!(
            Thresholds::new(0),
            Thresholds { on_db: 14.0, off_db: 11.0, least_db: -45.0, hangover: 25, voicing_on: 0.6 }
        );
        let loose = Thresholds::new(100);
        assert_eq!((loose.on_db, loose.off_db, loose.least_db, loose.hangover), (3.0, 1.5, -68.0, 45));
        assert!(loose.voicing_on.abs() < 1e-6);
        assert_eq!(Thresholds::new(255), loose);
        for value in (5..=100).step_by(5) {
            let (before, now) = (Thresholds::new(value - 5), Thresholds::new(value));
            assert!(now.on_db < before.on_db && now.off_db < now.on_db && now.off_db >= 1.5);
            assert!(now.least_db < before.least_db && now.voicing_on <= before.voicing_on);
            assert!(value > 70 || now.voicing_on == VAD.voicing_on);
        }
    }

    #[test]
    fn quiet_sounds_count_only_at_the_top_of_the_dial() {
        for (sensitivity, speaking) in [(0, false), (100, true)] {
            let mut vad = Vad::new(Thresholds::new(sensitivity), None);
            room(&mut vad);
            feed(&mut vad, 6, |_| tone(220.0, 0.02, PART));
            assert_eq!(vad.speaking(), speaking);

            // Far above a filtered room, but nearly silent.
            let mut vad = Vad::new(Thresholds::new(sensitivity), None);
            filtered_room(&mut vad);
            feed(&mut vad, 12, |_| tone(220.0, 0.004, PART));
            assert_eq!(vad.speaking(), speaking);
        }
        let mut whisper = Vad::new(Thresholds::new(100), None);
        filtered_room(&mut whisper);
        assert!(feed(&mut whisper, 6, |i| noise(0.05, PART, i + 3)).speaking, "a whisper has no pitch");
    }

    #[test]
    fn new_thresholds_keep_what_was_learned() {
        let mut vad = vad();
        room(&mut vad);
        let noise_before = vad.noise_db;
        vad.limits = Thresholds::new(100);
        assert!(vad.noise_db == noise_before && !vad.warming_up());

        // A shorter hangover counts for the gap that has already begun.
        let mut vad = Vad::new(Thresholds { hangover: 60, ..PLAIN }, None);
        room(&mut vad);
        feed(&mut vad, 10, |_| tone(220.0, 0.4, PART));
        assert!(vad.speaking());
        vad.limits.hangover = 3;
        feed(&mut vad, 8, |i| noise(0.01, PART, i + 900));
        assert!(!vad.speaking());
    }

    #[test]
    fn the_threshold_lies_where_the_voice_opens() {
        let mut vad = Vad::new(Thresholds::new(50), None);
        room(&mut vad);
        let line = vad.threshold();
        assert!(line > vad.level(), "above the room: {line} {}", vad.level());
        feed(&mut vad, 30, |_| tone(220.0, 0.2, PART));
        assert!(vad.speaking() && vad.level() > line);
    }
}
