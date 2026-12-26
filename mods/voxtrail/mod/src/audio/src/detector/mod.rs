//! When somebody speaks, and how loud: ported from the voice detector of Stellarr (MIT, the same author).
//!
//! ```text
//! frame ─► vad (is this a voice?) ─► effort (a shout?)
//!      └─► cleaner (takes noise away) ─► past ─► gate (opens and closes) ─► leveller (equally loud) ─► frame
//! ```

pub mod cleaner;
pub mod effort;
pub mod frame;
pub mod gate;
pub mod leveller;
pub mod resample;
#[cfg(test)]
mod signals;
pub mod vad;
pub mod voicing;

use crate::hiss::Hiss;
use crate::packet::Effort;
use crate::tuning::{GATE_BY_KEY, GATE_BY_VOICE, GATE_OVER, KEY_TAIL, REACH_ABOVE_DB, REACH_ACROSS, REACH_BACK};
use crate::{FRAME, Frame};
use std::collections::VecDeque;

use cleaner::Cleaner;
use effort::Loudness;
use gate::Gate;
use leveller::Leveller;
use vad::{PART, Reading, Thresholds, Vad};

const _: () = assert!(FRAME.is_multiple_of(PART));

/// What the player wants from the microphone right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish {
    pub open: Open,
    pub whisper: bool,
    /// Make a quiet or loud microphone as loud as the others.
    pub level_out: bool,
    /// Take the noise of the room away.
    pub denoise: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    /// Only while this is true: a key.
    Key(bool),
    /// When somebody speaks; how quiet a voice still counts, 0 to 100.
    Voice(u8),
}

/// What became of a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Verdict {
    /// The frame belongs to an utterance and has to go out.
    pub sends: bool,
    /// It is the last one of the utterance.
    pub last: bool,
    /// It stands out from the noise of the room.
    pub audible: bool,
    pub effort: Effort,
    /// 0 to 1, for the meter.
    pub level: f32,
    /// Where on that scale the voice opens the microphone; 0 when a key does.
    pub threshold: f32,
}

/// What stays known about a voice while the microphone is closed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Habits {
    noise_db: Option<f32>,
    speech_db: Option<f32>,
    usual_db: Option<f32>,
}

pub struct Detector {
    hiss: Hiss,
    vad: Vad,
    loudness: Loudness,
    gate: Gate,
    leveller: Leveller,
    /// Only while the player wants it: it makes the sound 10 ms late.
    cleaner: Option<Cleaner>,
    /// What the microphone heard since the last utterance, and whether it stood out from the room.
    past: VecDeque<(Frame, bool)>,
    before: Vec<Frame>,
    /// Frames a key still counts after it was let go: any of them, and the one for whispering.
    tail: u32,
    whisper_tail: u32,
    /// What goes out is still the end of a whisper.
    whispering: bool,
    sending: bool,
}

impl Detector {
    pub fn new(known: Habits) -> Self {
        Self {
            hiss: Hiss::new(),
            vad: Vad::new(Thresholds::new(50), known.noise_db),
            loudness: Loudness::new(known.usual_db),
            gate: Gate::new(GATE_BY_KEY),
            leveller: Leveller::new(known.speech_db),
            cleaner: None,
            past: VecDeque::with_capacity(REACH_BACK),
            before: Vec::new(),
            tail: 0,
            whisper_tail: 0,
            whispering: false,
            sending: false,
        }
    }

    pub fn habits(&self) -> Habits {
        Habits {
            noise_db: self.vad.noise_db(),
            speech_db: self.leveller.speech_db(),
            usual_db: self.loudness.usual_db(),
        }
    }

    /// What goes out in front of the frame of the last [`Self::step`]: the beginning of a word that has just opened the
    /// microphone. A key never sends anything from before it was pressed.
    pub fn before(&mut self) -> Vec<Frame> {
        std::mem::take(&mut self.before)
    }

    /// The frames since the word began, as far as it stood out from the noise of the room.
    fn reach_back(&mut self) -> Vec<Frame> {
        let (mut began, mut gap) = (0, 0);
        for (i, (_, audible)) in self.past.iter().rev().enumerate() {
            gap = if *audible { 0 } else { gap + 1 };
            if gap > REACH_ACROSS {
                break;
            }
            if *audible {
                began = i + 1;
            }
        }
        let from = self.past.len().saturating_sub(began + 1);
        self.past.drain(..).skip(from).map(|(frame, _)| frame).collect()
    }

    /// Turns what the microphone heard into what goes out.
    pub fn step(&mut self, frame: &mut Frame, wish: Wish) -> Verdict {
        let (timing, held) = match wish.open {
            Open::Key(held) => (GATE_BY_KEY, held),
            Open::Voice(sensitivity) => {
                self.vad.limits = Thresholds::new(sensitivity);
                (GATE_BY_VOICE, false)
            }
        };
        if self.gate.timing() != timing {
            self.gate = Gate::new(timing);
        }
        self.leveller.on = wish.level_out;
        // Nobody can whisper with a pitch, so the key for it has to open the microphone by itself.
        let count = |tail: u32, held: bool| if held { KEY_TAIL + 1 } else { tail.saturating_sub(1) };
        self.tail = count(self.tail, held || wish.whisper);
        self.whisper_tail = count(self.whisper_tail, wish.whisper);
        let mut talks = held;
        let (mut opens, mut audible) = ([false; FRAME / PART], false);
        let mut readings = [Reading::NOTHING; FRAME / PART];

        for ((part, opens), reading) in frame.chunks_exact_mut(PART).zip(&mut opens).zip(&mut readings) {
            part.iter_mut().for_each(|sample| *sample = frame::sound(*sample));
            self.hiss.add(part);
            let heard = self.vad.step(part);
            *reading = heard;
            if !wish.whisper {
                self.loudness.observe(&heard);
            }
            // A shout is made neither quieter nor the new measure of the voice: it should sound like one.
            self.leveller.observe(&heard, !wish.whisper && !self.loudness.shouts());
            let by_voice = matches!(wish.open, Open::Voice(_)) && heard.speaking;
            talks |= by_voice && heard.voiced;
            audible |= heard.above_db >= REACH_ABOVE_DB && !heard.click;
            *opens = self.tail > 0 || by_voice;
        }
        // Whether somebody speaks is judged by the sound as it was, which is what the thresholds are made for.
        if wish.denoise {
            let cleaner = self.cleaner.get_or_insert_default();
            frame.chunks_exact_mut(PART).zip(&readings).for_each(|(part, heard)| cleaner.step(part, heard));
        } else {
            self.cleaner = None;
        }
        let heard = *frame;
        self.before.clear();
        if self.tail == 0 && !self.sending && opens.contains(&true) {
            self.before = self.reach_back();
            opens = [true; FRAME / PART];
        }
        self.gate.open = opens[0];
        for part in self.before.iter_mut().flat_map(|frame| frame.chunks_exact_mut(PART)) {
            self.gate.step(part);
            self.leveller.step(part);
        }
        for (part, open) in frame.chunks_exact_mut(PART).zip(opens) {
            self.gate.open = open;
            self.gate.step(part);
            self.leveller.step(part);
        }

        // Letting go of the key doesn't turn the end of a whisper into talking that everybody hears.
        self.whispering = self.whisper_tail > 0 || (self.whispering && self.sending && !talks);

        let was_sending = self.sending;
        self.sending = self.gate.open || self.gate.gain() > GATE_OVER;
        if self.sending {
            self.past.clear();
        } else {
            self.gate.shut();
            if self.past.len() == REACH_BACK {
                self.past.pop_front();
            }
            self.past.push_back((heard, audible));
        }
        Verdict {
            sends: self.sending || was_sending,
            last: was_sending && !self.sending,
            audible,
            effort: if self.whispering {
                Effort::Whisper
            } else if self.loudness.shouts() {
                Effort::Shout
            } else {
                Effort::Talk
            },
            level: self.vad.level(),
            threshold: if matches!(wish.open, Open::Voice(_)) { self.vad.threshold() } else { 0.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::frame::{dbfs, measure};
    use super::signals::{noise, speech};
    use super::*;
    use crate::RATE;

    const BY_VOICE: Wish = Wish { open: Open::Voice(50), whisper: false, level_out: true, denoise: false };
    const KEY_DOWN: Wish = Wish { open: Open::Key(true), whisper: false, level_out: true, denoise: false };
    const KEY_UP: Wish = Wish { open: Open::Key(false), whisper: false, level_out: true, denoise: false };

    /// The frames that come out, with the verdicts. Those from before the opening stand where they were spoken.
    fn run(detector: &mut Detector, sound: &[f32], wish: Wish) -> Vec<(Verdict, Frame)> {
        let (frames, _) = sound.as_chunks::<FRAME>();
        let mut out = Vec::<(Verdict, Frame)>::new();
        for frame in frames {
            let mut frame = *frame;
            let verdict = detector.step(&mut frame, wish);
            let before = detector.before();
            assert!(before.is_empty() || verdict.sends && !verdict.last);
            for (early, slot) in before.into_iter().rev().zip(out.iter_mut().rev()) {
                assert!(!slot.0.sends, "nothing goes out twice");
                *slot = (Verdict { effort: verdict.effort, sends: true, ..slot.0 }, early);
            }
            out.push((verdict, frame));
        }
        out
    }

    fn in_a_room(mut sound: Vec<f32>) -> Vec<f32> {
        let room = noise(0.002, sound.len(), 9);
        sound.iter_mut().zip(room).for_each(|(s, n)| *s += n);
        sound
    }

    fn silence(seconds: f32) -> Vec<f32> {
        vec![0.0; (RATE as f32 * seconds) as usize]
    }

    #[test]
    fn a_sentence_goes_out_whole_and_ends_once() {
        let mut detector = Detector::new(Habits::default());
        let sound = in_a_room([silence(1.0), speech(0.1, 2.0), silence(2.0)].concat());
        let out = run(&mut detector, &sound, BY_VOICE);
        let first = out.iter().position(|(v, _)| v.sends).unwrap();
        let last = out.iter().position(|(v, _)| v.last).unwrap();
        // The sentence begins at frame 50, with a hiss.
        assert!((48..=50).contains(&first), "{first}");
        assert!(dbfs(measure(&out[50].1).0) > -45.0, "the hiss before the vowel is there");
        assert!((150..200).contains(&last), "{last}");
        assert_eq!(out.iter().filter(|(v, _)| v.last).count(), 1);
        assert!(out[first..=last].iter().all(|(v, _)| v.sends), "no holes");
        assert!(out[last + 1..].iter().all(|(v, f)| !v.sends && f.iter().all(|s| *s == 0.0)));
    }

    #[test]
    fn a_long_hiss_before_the_vowel_goes_out_too() {
        // "Stół": 120 ms of "s", 50 ms with the tongue at the teeth, the vowel.
        let hiss = noise(0.02, RATE as usize * 12 / 100, 41);
        let word = [silence(1.0), hiss, silence(0.05), speech(0.1, 0.13)[RATE as usize * 3 / 100..].to_vec()];
        let sound = in_a_room([word.concat(), silence(1.5)].concat());
        let out = run(&mut Detector::new(Habits::default()), &sound, BY_VOICE);
        let first = out.iter().position(|(v, _)| v.sends).unwrap();
        assert!((47..=50).contains(&first), "{first}");
        // A knock long before the word isn't its beginning.
        let mut knock = silence(1.0);
        knock[RATE as usize * 85 / 100..][..PART].copy_from_slice(&signals::click(0.3));
        let sound = in_a_room([knock, speech(0.1, 0.5), silence(1.0)].concat());
        let out = run(&mut Detector::new(Habits::default()), &sound, BY_VOICE);
        assert!(out.iter().position(|(v, _)| v.sends).unwrap() >= 48);
    }

    #[test]
    fn a_key_sends_nothing_from_before_it_was_pressed() {
        for wish in [KEY_DOWN, Wish { whisper: true, ..BY_VOICE }] {
            let mut detector = Detector::new(Habits::default());
            let sound = in_a_room([silence(0.6), speech(0.1, 0.4)].concat());
            for frame in sound.as_chunks::<FRAME>().0 {
                detector.step(&mut frame.clone(), KEY_UP);
            }
            assert!(detector.step(&mut [0.1; FRAME], wish).sends);
            assert!(detector.before().is_empty());
        }
    }

    #[test]
    fn a_key_opens_at_once_and_closes_soon() {
        let mut detector = Detector::new(Habits::default());
        let sound = in_a_room(speech(0.1, 1.0));
        assert!(
            run(&mut detector, &sound, KEY_UP).iter().all(|(v, _)| !v.sends && v.level > 0.0 && v.threshold == 0.0)
        );
        let open = run(&mut detector, &sound, KEY_DOWN);
        assert!(open.iter().all(|(v, _)| v.sends && !v.last));
        // The same frame comes out, not an older one.
        let same = open[0].1.iter().zip(&sound).skip(FRAME / 2).all(|(a, b)| (a / b).is_nan() || (a - b).abs() < 0.03);
        assert!(same);
        let closing = run(&mut detector, &sound, KEY_UP);
        let last = closing.iter().position(|(v, _)| v.last).unwrap();
        assert!((KEY_TAIL as usize..KEY_TAIL as usize + 7).contains(&last), "{last}");
        assert!(closing[last + 1..].iter().all(|(v, _)| !v.sends));
    }

    #[test]
    fn the_whisper_key_opens_for_sounds_without_a_pitch() {
        let mut detector = Detector::new(Habits::default());
        run(&mut detector, &in_a_room(silence(1.0)), BY_VOICE);
        let whisper = noise(0.02, FRAME * 50, 5);
        assert!(run(&mut detector, &whisper, BY_VOICE).iter().all(|(v, _)| !v.sends));
        let out = run(&mut detector, &whisper, Wish { whisper: true, ..BY_VOICE });
        assert!(out.iter().all(|(v, _)| v.sends && v.effort == Effort::Whisper));
    }

    #[test]
    fn a_whisper_ends_as_a_whisper() {
        for wish in [BY_VOICE, KEY_UP] {
            let mut detector = Detector::new(Habits::default());
            run(&mut detector, &in_a_room(silence(1.0)), wish);
            // Murmured, with a pitch, which alone would open the microphone.
            run(&mut detector, &in_a_room(speech(0.05, 1.0)), Wish { whisper: true, ..wish });
            let end = run(&mut detector, &in_a_room(silence(1.5)), wish);
            let last = end.iter().position(|(v, _)| v.last).unwrap();
            assert!(end[..=last].iter().all(|(v, _)| v.effort == Effort::Whisper));
            // The next word is an ordinary one.
            let open = if wish == KEY_UP { KEY_DOWN } else { wish };
            let next = run(&mut detector, &in_a_room(speech(0.05, 1.0)), open);
            assert!(next.iter().skip(15).all(|(v, _)| v.sends && v.effort == Effort::Talk));
        }
    }

    /// Only the pauses may be sent as silence, however little like speech a sound is.
    #[test]
    fn the_breath_of_a_laugh_is_no_silence() {
        for denoise in [false, true] {
            let wish = Wish { denoise, ..KEY_DOWN };
            let mut detector = Detector::new(Habits::default());
            let room = run(&mut detector, &in_a_room(silence(2.0)), wish);
            assert!(room[50..].iter().filter(|(v, _)| v.audible).count() <= 1, "a room is silence");
            let breath = run(&mut detector, &in_a_room(noise(0.1, RATE as usize, 4)), wish);
            assert!(breath.iter().all(|(v, _)| v.audible));
        }
    }

    #[test]
    fn quiet_and_loud_microphones_come_out_alike_but_a_shout_stays_louder() {
        let loudness = |out: &[(Verdict, Frame)]| {
            let sum: f32 = out.iter().map(|(_, f)| measure(f).0).sum();
            dbfs(sum / out.len() as f32)
        };
        let mut results = Vec::new();
        for amplitude in [0.05, 0.3] {
            let mut detector = Detector::new(Habits::default());
            run(&mut detector, &in_a_room(speech(amplitude, 12.0)), KEY_DOWN);
            let usual = loudness(&run(&mut detector, &in_a_room(speech(amplitude, 2.0)), KEY_DOWN));
            results.push(usual);
            let shout = run(&mut detector, &in_a_room(speech(amplitude * 4.0, 2.0)), KEY_DOWN);
            assert_eq!(shout[60].0.effort, Effort::Shout);
            assert!(loudness(&shout) > usual + 3.0);
            assert!(shout.iter().flat_map(|(_, f)| f).all(|s| s.abs() <= 1.0));
        }
        assert!((results[0] - results[1]).abs() < 4.0, "{results:?}");
    }

    #[test]
    fn a_closed_microphone_forgets_nothing_it_learned() {
        let mut detector = Detector::new(Habits::default());
        run(&mut detector, &in_a_room(silence(0.5)), BY_VOICE);
        run(&mut detector, &in_a_room(speech(0.03, 10.0)), BY_VOICE);
        let known = detector.habits();
        assert!(known.noise_db.is_some() && known.speech_db.is_some() && known.usual_db.is_some());
        // Opened again in the middle of a word: it goes out from the first syllable on.
        let mut again = Detector::new(known);
        let out = run(&mut again, &in_a_room(speech(0.03, 1.0)), BY_VOICE);
        assert!(out.iter().position(|(v, _)| v.sends).unwrap() <= 4);
    }

    #[test]
    fn torn_samples_do_no_harm() {
        let mut detector = Detector::new(Habits::default());
        for wish in [BY_VOICE, KEY_DOWN] {
            let mut frame = [f32::NAN; FRAME];
            frame[3] = f32::INFINITY;
            detector.step(&mut frame, wish);
            assert!(frame.iter().all(|s| s.is_finite()));
        }
        let out = run(&mut detector, &speech(0.1, 1.0), KEY_DOWN);
        assert!(out.iter().flat_map(|(_, f)| f).all(|s| s.is_finite()));
    }

    /// Run with `--ignored --nocapture` in release to see the cost of a frame.
    #[test]
    #[ignore = "measures time"]
    fn cost() {
        let sound = in_a_room(speech(0.1, 20.0));
        for wish in [BY_VOICE, KEY_DOWN] {
            let mut detector = Detector::new(Habits::default());
            let start = std::time::Instant::now();
            let frames = run(&mut detector, &sound, wish).len();
            println!("{:?}: {:.1} µs per frame", wish.open, start.elapsed().as_secs_f64() * 1e6 / frames as f64);
        }
        let mut resampler = resample::Resampler::new(44_100);
        let mut out = Vec::with_capacity(sound.len() * 2);
        let start = std::time::Instant::now();
        sound.chunks(882).for_each(|part| resampler.push(part, &mut out));
        println!("44.1 kHz: {:.1} µs per frame", start.elapsed().as_secs_f64() * 1e6 / (sound.len() / 882) as f64);
    }

    #[test]
    fn noise_suppression_changes_the_sound_and_not_when_it_goes_out() {
        let mut sound = noise(0.01, 2 * RATE as usize, 3);
        let from = RATE as usize / 2;
        sound[from..].iter_mut().zip(speech(0.3, 1.0)).for_each(|(sample, voice)| *sample += voice);
        let as_it_is = run(&mut Detector::new(Habits::default()), &sound, BY_VOICE);
        let cleaned = run(&mut Detector::new(Habits::default()), &sound, Wish { denoise: true, ..BY_VOICE });
        let verdicts = |all: &[(Verdict, Frame)]| all.iter().map(|(verdict, _)| *verdict).collect::<Vec<_>>();
        assert_eq!(verdicts(&as_it_is), verdicts(&cleaned));

        // the quietest frames are the gaps between syllables, the loudest ones the vowels
        let db = |all: &[(Verdict, Frame)]| {
            let sent = all.iter().filter(|(verdict, _)| verdict.sends && !verdict.last);
            let mut levels: Vec<f32> = sent.map(|(_, frame)| dbfs(measure(frame).0)).collect();
            levels.sort_by(f32::total_cmp);
            (levels[levels.len() / 20], levels[levels.len() * 4 / 5])
        };
        let ((pause, voice), (clean_pause, clean_voice)) = (db(&as_it_is), db(&cleaned));
        assert!(clean_pause < pause - 3.0, "{pause} dB between the words became {clean_pause}");
        // This voice is only drawn with a few sines. A recorded one loses 0.2 dB.
        assert!((clean_voice - voice).abs() < 3.0, "{voice} dB of voice became {clean_voice}");
    }
}
