//! From a packet to the ear: puts the frames of each speaker in order, decodes them, gives them the sound of their
//! condition and of the walls in between, and mixes the echo of all of them.
//!
//! Everything goes out through one stereo stream, mixed here ([`voxtrail_audio::dsp::desk`]), and not through one stream per
//! speaker at their place in the world: the game sets how loud and how far left such a stream is only once per buffer of
//! the sound card, in steps one can hear when a head turns, knows no delay between the ears, and has no echo for it.
//! The sliders of the game (voice and master), `muffle_sounds` and its own limiter still work on what comes out here.
//!
//! The game thread only leaves notes in the statics below; [`mixer`] has a thread of its own.

mod line;
mod mixer;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use mod_api::{AudioStreamRef, AudioStreamState, ClientHost, SoundSource, StreamSpec};
use voxtrail_audio::dsp::ear::Head;
use voxtrail_audio::tuning::CHIN;

use super::link::{self, Incoming};
use super::settings;

/// Frames that may wait for the mixer. More than a second of everybody talking at once.
const INBOX: usize = 512;
/// The game starts to play once so many milliseconds are there.
const PREBUFFER: u32 = 20;
/// Between two tries to open the stream, when there is no sound device.
const RETRY: Duration = Duration::from_secs(3);

/// Somebody who can be heard right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Talking {
    pub speaker: u32,
    /// 0 to 1.
    pub level: f32,
}

/// Where the microphone test puts the player's own voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Here,
    Hut,
    Cave,
    Cathedral,
    Water,
    Radio,
}

/// What comes in for the mixer.
enum Sound {
    Frame(Incoming),
    Own { before: Vec<voxtrail_audio::Frame>, frame: Box<voxtrail_audio::Frame> },
}

/// What the game thread knows and the mixer needs.
#[derive(Clone, Default)]
struct Listener {
    head: Head,
    under_water: bool,
    /// The game stands still.
    paused: bool,
    /// Mouths of speakers whose bodies are in sight, as the game draws them.
    mouths: Vec<(u32, [f64; 3])>,
}

/// The thread that mixes.
struct Run {
    shared: Arc<Shared>,
    thread: JoinHandle<()>,
    started: Instant,
    /// When the stream was asked for the last time.
    tried: Option<Instant>,
}

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    stream: Mutex<Option<AudioStreamRef>>,
}

static SOUNDS: Mutex<VecDeque<(Instant, Sound)>> = Mutex::new(VecDeque::new());
static ARRIVED: Condvar = Condvar::new();
static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);
static TALKING: Mutex<Vec<Talking>> = Mutex::new(Vec::new());
static TEST: Mutex<Option<Stage>> = Mutex::new(None);
static RUN: Mutex<Option<Run>> = Mutex::new(None);

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes a frame from the line. From any thread, never waits.
pub fn heard(frame: Incoming) {
    arrived(Sound::Frame(frame));
}

fn arrived(sound: Sound) {
    let mut sounds = lock(&SOUNDS);
    if sounds.len() < INBOX {
        sounds.push_back((Instant::now(), sound));
        drop(sounds);
        ARRIVED.notify_one();
    }
}

pub fn talking() -> Vec<Talking> {
    lock(&TALKING).clone()
}

/// Starts or ends hearing oneself. Nothing is sent while it runs.
pub fn test(stage: Option<Stage>) {
    *lock(&TEST) = stage;
}

pub fn testing() -> Option<Stage> {
    *lock(&TEST)
}

/// The player's own frame, before the codec, while a test runs. `before` belongs in front of it: the beginning of the
/// word that opened the microphone, in place of the silence that came then.
pub fn own(before: Vec<voxtrail_audio::Frame>, frame: &voxtrail_audio::Frame) {
    if testing().is_some() {
        arrived(Sound::Own { before, frame: Box::new(*frame) });
    }
}

/// Before every picture: the voices turn with the head.
pub fn frame(host: &mut dyn ClientHost) {
    if lock(&RUN).is_none() {
        return;
    }
    let Some(camera) = host.camera() else { return };
    let partial = f64::from(camera.partial_tick.clamp(0.0, 1.0));
    let speakers = talking();
    let mouths = speakers.iter().filter_map(|t| Some((t.speaker, mouth_in_sight(host, t.speaker, partial)?))).collect();
    let mut listener = lock(&LISTENER);
    let listener = listener.get_or_insert_default();
    listener.head = Head { at: camera.position, yaw: camera.yaw, pitch: camera.pitch };
    listener.mouths = mouths;
}

/// Where the game draws a speaker's mouth right now.
fn mouth_in_sight(host: &dyn ClientHost, speaker: u32, partial: f64) -> Option<[f64; 3]> {
    let entity = host.entity(speaker)?;
    let (from, to) = (entity.previous_position(host)?, entity.position(host)?);
    let [x, y, z]: [f64; 3] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * partial);
    Some([x, y + entity.eye_height(host)? - CHIN, z])
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let me = host.local_player();
    // On the title screen there is only the test.
    let others = me.is_some() && link::status() != link::Status::Off;
    if !settings::get().on || !others && testing().is_none() {
        if lock(&RUN).is_some() {
            closed();
        }
        return;
    }
    let under_water = me.is_some_and(|me| me.entity().is_under_water(host) == Some(true));
    let paused = host.is_paused() || host.sounds_paused();
    {
        let mut listener = lock(&LISTENER);
        let listener = listener.get_or_insert_default();
        (listener.under_water, listener.paused) = (under_water, paused);
    }
    let Some(shared) = running() else { return };
    let gone = |stream: &AudioStreamRef| stream.state() == AudioStreamState::Stopped;
    if lock(&shared.stream).as_ref().is_none_or(gone) && time_to_try() {
        let spec = StreamSpec::new(voxtrail_audio::RATE, 2, SoundSource::Voice).with_prebuffer_ms(PREBUFFER);
        // without a sound device there is nothing to hear and nothing to say about it
        *lock(&shared.stream) = host.open_audio_stream(&spec).ok();
    }
}

/// The mixer's thread, started if it isn't there.
fn running() -> Option<Arc<Shared>> {
    let mut run = lock(&RUN);
    if run.as_ref().is_some_and(|r| r.thread.is_finished() && r.started.elapsed() < RETRY) {
        return None;
    }
    if run.as_ref().is_none_or(|r| r.thread.is_finished()) {
        let shared = Arc::new(Shared::default());
        let theirs = shared.clone();
        let thread =
            std::thread::Builder::new().name("voice speaker".into()).spawn(move || mixer::run(&theirs)).ok()?;
        let old = run.replace(Run { shared, thread, started: Instant::now(), tried: None });
        if let Some(stream) = old.and_then(|old| lock(&old.shared.stream).take()) {
            stream.stop();
        }
    }
    run.as_ref().map(|r| r.shared.clone())
}

fn time_to_try() -> bool {
    let mut run = lock(&RUN);
    let Some(run) = run.as_mut() else { return false };
    let now = run.tried.is_none_or(|at| at.elapsed() > RETRY);
    if now {
        run.tried = Some(Instant::now());
    }
    now
}

/// The player left the world: silence at once, the thread ends by itself.
pub fn closed() {
    let run = lock(&RUN).take();
    if let Some(run) = run {
        run.shared.stop.store(true, Ordering::Relaxed);
        if let Some(stream) = lock(&run.shared.stream).take() {
            stream.stop();
        }
        ARRIVED.notify_all();
    }
    test(None);
    lock(&SOUNDS).clear();
    lock(&TALKING).clear();
    *lock(&LISTENER) = None;
}
