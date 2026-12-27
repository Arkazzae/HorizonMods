//! From the microphone to a packet: capture, the gate, levelling and the codec.
//!
//! One thread of its own owns the microphone. It runs only while somebody could hear it, so closing the microphone is
//! ending the thread: nobody listens while the player is muted, or outside of a world with voice chat unless they test how
//! they sound.

mod capture;
#[cfg(target_os = "linux")]
mod nodes;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use capture::{Choice, Microphone, PATIENCE, Trouble};
use mod_api::ClientHost;
use rusty_opus::{Application, OpusEncoder, SignalType};
use voxtrail_audio::detector::resample::Resampler;
use voxtrail_audio::detector::{Detector, Habits, Open, Wish};
use voxtrail_audio::packet::Effort;
use voxtrail_audio::tuning::{BITRATE, EXPECTED_LOSS};
use voxtrail_audio::{FRAME, Frame, RATE};

use super::link::{self, Outgoing};
use super::settings::Settings;
use super::{keys, settings, speaker};

/// What the microphone hears, for the meter in the window and on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meter {
    /// 0 to 1.
    pub level: f32,
    /// The voice goes out right now.
    pub open: bool,
    /// The microphone is open at all.
    pub running: bool,
    /// How the voice goes out right now.
    pub effort: Effort,
    /// Where on the scale of `level` the voice opens the microphone right now; 0 with push to talk.
    pub threshold: f32,
}

impl Meter {
    const OFF: Self = Self { level: 0.0, open: false, running: false, effort: Effort::Talk, threshold: 0.0 };
}

impl Default for Meter {
    fn default() -> Self {
        Self::OFF
    }
}

/// Somebody could hear the microphone, so it may be open.
static WANTED: AtomicBool = AtomicBool::new(false);
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
static NOW: Mutex<(Meter, Option<Trouble>)> = Mutex::new((Meter::OFF, None));
/// What was learned about the voice, and on which microphone.
static KNOWN: Mutex<Option<(Option<String>, Habits)>> = Mutex::new(None);
static NAMES: Mutex<Names> = Mutex::new(Names { all: Vec::new(), asked: None });

struct Names {
    all: Vec<String>,
    asked: Option<Instant>,
}

/// A list of microphones is good for this long.
const NAMES_AGE: Duration = Duration::from_secs(2);
/// How long to wait before opening a microphone that gave trouble; every failure doubles it.
const FIRST_RETRY: Duration = Duration::from_secs(1);
const LAST_RETRY: Duration = Duration::from_secs(8);
/// An open microphone without a single sample: say so, and later try again.
const SILENT: Duration = Duration::from_secs(2);
const DEAD: Duration = Duration::from_secs(30);
/// How often to look whether another microphone is the right one by now.
const LOOK_AGAIN: Duration = Duration::from_secs(5);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn meter() -> Meter {
    lock(&NOW).0
}

/// The names of the microphones there are, as they were a moment ago: asking the system takes a while, so that
/// happens in the background and a later call has the news. Without any there is only the system's own choice.
pub fn devices() -> Vec<String> {
    let mut names = lock(&NAMES);
    if names.asked.is_none_or(|asked| asked.elapsed() > NAMES_AGE) {
        names.asked = Some(Instant::now());
        let look = || {
            let all = capture::names();
            lock(&NAMES).all = all;
        };
        let _ = std::thread::Builder::new().name("voice-mic-names".into()).spawn(look);
    }
    names.all.clone()
}

/// Why there is no sound from the microphone, as a translation key.
pub fn trouble() -> Option<&'static str> {
    lock(&NOW).1.map(|trouble| match trouble {
        Trouble::Missing => "hud.voxtrail.voice.trouble.none",
        Trouble::Gone => "hud.voxtrail.voice.trouble.gone",
        Trouble::Busy => "hud.voxtrail.voice.trouble.busy",
        Trouble::Denied => "hud.voxtrail.voice.trouble.denied",
        Trouble::Failed => "hud.voxtrail.voice.trouble.failed",
    })
}

pub fn client_tick(host: &mut dyn ClientHost) {
    // A solo world needs playback acoustics, but no capture until the player tests the mic.
    let somebody_hears = host.local_player().is_some()
        && (link::has_peers() || super::window::shows_meter() || speaker::testing().is_some());
    let wanted = somebody_hears && settings::get().on && !keys::muted() && !keys::deafened();
    WANTED.store(wanted, Ordering::Relaxed);
    if !wanted {
        return;
    }
    let mut thread = lock(&THREAD);
    if thread.as_ref().is_none_or(JoinHandle::is_finished) {
        // The list for the window is ready before somebody opens it.
        devices();
        *thread = std::thread::Builder::new().name("voice-mic".into()).spawn(run).ok();
    }
}

/// The player left the world. The thread ends by itself, nobody waits for it.
pub fn closed() {
    WANTED.store(false, Ordering::Relaxed);
}

/// The keys are asked too: they are faster than the next tick.
fn wanted() -> bool {
    WANTED.load(Ordering::Relaxed) && !keys::muted() && !keys::deafened()
}

/// Whatever ends the thread, the meter must not go on showing an open microphone.
struct Quiet;

impl Drop for Quiet {
    fn drop(&mut self) {
        let trouble = std::thread::panicking().then_some(Trouble::Failed);
        *lock(&NOW) = (Meter::OFF, trouble);
        if trouble.is_some() {
            // Not again at the very next tick.
            std::thread::sleep(LOOK_AGAIN);
        }
    }
}

fn run() {
    let _quiet = Quiet;
    let mut retry = FIRST_RETRY;
    while wanted() {
        let wish = settings::get().microphone.clone();
        let choice = capture::choose(wish.as_deref());
        let trouble = match Microphone::open(&choice) {
            Ok(microphone) => match listen(microphone, wish.as_ref(), &choice, &mut retry) {
                Some(trouble) => trouble,
                None => continue,
            },
            Err(trouble) => trouble,
        };
        *lock(&NOW) = (Meter::OFF, Some(trouble));
        let until = Instant::now() + retry;
        retry = (retry * 2).min(LAST_RETRY);
        while wanted() && Instant::now() < until && settings::get().microphone == wish {
            std::thread::sleep(PATIENCE);
        }
    }
}

/// Records until nobody wants it, another microphone is the right one (`None`), or something breaks.
fn listen(mut microphone: Microphone, wish: Option<&String>, choice: &Choice, retry: &mut Duration) -> Option<Trouble> {
    let known = lock(&KNOWN).clone().filter(|(on, _)| on.as_ref() == wish).map(|(_, habits)| habits);
    let mut voice = Voice::new(known.unwrap_or_default());
    let mut resampler = Resampler::new(microphone.rate);
    let (mut raw, mut sound) = (Vec::new(), Vec::new());
    let (mut heard_at, mut looked_at) = (Instant::now(), Instant::now());
    let mut delivers = false;
    let trouble = loop {
        let settings = settings::get();
        if !wanted() || settings.microphone.as_ref() != wish {
            break None;
        }
        raw.clear();
        if let Err(trouble) = microphone.read(&mut raw) {
            break Some(trouble);
        }
        if !raw.is_empty() {
            heard_at = Instant::now();
            *retry = FIRST_RETRY;
            delivers = true;
        }
        let silent = heard_at.elapsed();
        if silent > DEAD {
            break Some(Trouble::Missing);
        }
        if delivers && silent > SILENT {
            // It worked and then stopped without a word: opened anew it often goes on.
            break None;
        }
        let trouble = if silent > SILENT {
            Some(Trouble::Missing)
        } else if microphone.is_denied() {
            Some(Trouble::Denied)
        } else {
            choice.instead.then_some(Trouble::Gone)
        };
        resampler.push(&raw, &mut sound);
        let mut meter = lock(&NOW).0;
        let (frames, _) = sound.as_chunks::<FRAME>();
        for frame in frames {
            meter = voice.frame(*frame, &settings);
        }
        let done = frames.len() * FRAME;
        sound.drain(..done);
        *lock(&NOW) = (Meter { running: true, ..meter }, trouble);

        if looked_at.elapsed() > LOOK_AGAIN {
            looked_at = Instant::now();
            let other = if choice.instead {
                devices().iter().any(|name| Some(name) == wish)
            } else {
                // Linux moves us to a new default microphone by itself.
                cfg!(not(target_os = "linux")) && wish.is_none() && capture::choose(None) != *choice
            };
            if other {
                break None;
            }
        }
    };
    voice.hang_up();
    *lock(&KNOWN) = Some((wish.cloned(), voice.detector.habits()));
    trouble
}

/// What happens to a frame between the microphone and the line.
struct Voice {
    detector: Detector,
    encoder: Option<OpusEncoder>,
    testing: bool,
    /// The others are in the middle of an utterance, spoken like this.
    talking: Option<Effort>,
}

impl Voice {
    fn new(known: Habits) -> Self {
        let encoder = OpusEncoder::new(RATE as i32, 1, Application::Voip).ok().map(|mut encoder| {
            encoder.bitrate_bps = BITRATE;
            encoder.signal_type = Some(SignalType::Voice);
            encoder.use_inband_fec = true;
            encoder.packet_loss_perc = EXPECTED_LOSS;
            encoder
        });
        Self { detector: Detector::new(known), encoder, testing: false, talking: None }
    }

    fn frame(&mut self, mut frame: Frame, settings: &Settings) -> Meter {
        let testing = speaker::testing().is_some();
        if testing != self.testing {
            // Nothing of a test goes to the others, not even its last word.
            self.testing = testing;
            self.hang_up();
            self.detector = Detector::new(self.detector.habits());
        }
        let wish = Wish {
            open: if settings.push_to_talk {
                Open::Key(testing || keys::talk())
            } else {
                Open::Voice(settings.sensitivity)
            },
            whisper: keys::whisper(),
            level_out: settings.level_out,
            denoise: settings.denoise,
        };
        let verdict = self.detector.step(&mut frame, wish);
        let before = self.detector.before();
        if testing {
            speaker::own(before, &frame);
        } else if verdict.sends {
            before.iter().for_each(|early| self.say(early, true, verdict.effort, false));
            self.say(&frame, verdict.audible, verdict.effort, verdict.last);
        }
        Meter {
            level: verdict.level,
            open: verdict.sends,
            running: true,
            effort: verdict.effort,
            threshold: verdict.threshold,
        }
    }

    fn say(&mut self, frame: &Frame, audible: bool, effort: Effort, last: bool) {
        let mut packet = [0; 512];
        let Some(encoder) = &mut self.encoder else { return };
        // Hardly anything is sent for silence. What silence is, the codec may not decide: it takes laughter for it.
        encoder.use_dtx = !audible;
        if let Ok(length) = encoder.encode(frame, FRAME, &mut packet) {
            link::speak(Outgoing { effort, last, opus: packet[..length].to_vec() });
            if audible {
                super::mimic::hear(frame);
            }
            self.talking = (!last).then_some(effort);
        }
    }

    /// Ends an utterance that was cut off.
    fn hang_up(&mut self) {
        if let Some(effort) = self.talking {
            self.say(&[0.0; FRAME], false, effort, true);
        }
    }
}
