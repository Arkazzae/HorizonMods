//! The thread that mixes all voices and keeps the game's stream filled.

use std::collections::VecDeque;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use mod_api::{AudioStreamRef, AudioStreamState};
use voxtrail_audio::acoustics::{Heard, Material};
use voxtrail_audio::dsp::BLOCK;
use voxtrail_audio::dsp::desk::{Around, Desk, Room, Voice};
use voxtrail_audio::dsp::ear::{Arrival, Head};
use voxtrail_audio::packet::Way;
use voxtrail_audio::state::{Condition, Tone, tone_of};
use voxtrail_audio::tuning::{CATHEDRAL, CAVE, HUT, TALK_REACH, TEST_AHEAD, TEST_LATER};

use super::super::keys;
use super::super::room;
use super::super::settings::{self, Settings};
use super::line::{Line, distance};
use super::{ARRIVED, LISTENER, Listener, SOUNDS, Shared, Sound, Stage, TALKING, Talking, lock, testing};

/// Speakers at once, far more than there are players.
const LINES: usize = 16;
/// Milliseconds after which a silent speaker is forgotten.
const FORGET: f64 = 30_000.0;
/// Milliseconds of sound kept ready in the stream. It grows when the machine doesn't keep up and slowly shrinks again.
const READY: u32 = 40;
const READY_MOST: u32 = 120;
const READY_STEP: u32 = 20;
/// Milliseconds of decoded sound a line may hold: it takes whole frames of 20 and gives blocks of 10.
const SPARE: f64 = 10.0;
/// So long without a gap before it shrinks: twice as long after every gap, half as long again after every calm while.
const CALM_DOWN: Duration = Duration::from_secs(30);
const CALM_DOWN_MOST: Duration = Duration::from_secs(960);
/// Between two looks at the stream while something sounds, and while nothing does.
const BUSY: Duration = Duration::from_millis(4);
const IDLE: Duration = Duration::from_millis(250);
/// A sound older than this is from before the pause, the loading screen or whatever held the thread up.
const STALE: Duration = Duration::from_millis(1500);

pub fn run(shared: &Shared) {
    let mut mixer = Box::new(Mixer::new());
    let mut feed = Feed::new();
    while !shared.stop.load(Ordering::Relaxed) {
        mixer.collect();
        let stream = lock(&shared.stream).clone();
        let sounding = stream.is_some() && mixer.sounding();
        match stream {
            Some(stream) if sounding => feed.fill(&stream, &mut mixer),
            Some(_) => feed.rest(),
            // no sound device: what comes in is not kept for later
            None => mixer.forget(),
        }
        let sounds = lock(&SOUNDS);
        if sounds.is_empty() && !shared.stop.load(Ordering::Relaxed) {
            let _ = ARRIVED.wait_timeout(sounds, if sounding { BUSY } else { IDLE });
        } else {
            drop(sounds);
            // packets come far more often than sound has to be made
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    lock(&TALKING).clear();
}

/// Keeps the stream just full enough.
struct Feed {
    ready: u32,
    /// The stream has begun to play since the last rest.
    playing: bool,
    changed: Instant,
    calm_down: Duration,
}

impl Feed {
    fn new() -> Self {
        Self { ready: READY, playing: false, changed: Instant::now(), calm_down: CALM_DOWN }
    }

    /// Nobody talks: the stream runs dry, and that is fine.
    fn rest(&mut self) {
        self.playing = false;
    }

    fn fill(&mut self, stream: &AudioStreamRef, mixer: &mut Mixer) {
        match stream.state() {
            AudioStreamState::Stopped => return,
            AudioStreamState::Playing => self.playing = true,
            _ if self.playing => {
                self.playing = false;
                self.ready = (self.ready + READY_STEP).min(READY_MOST);
                self.changed = Instant::now();
                self.calm_down = (self.calm_down * 2).min(CALM_DOWN_MOST);
            }
            _ => {}
        }
        if self.ready > READY && self.changed.elapsed() > self.calm_down {
            self.ready -= READY_STEP / 2;
            self.calm_down = (self.calm_down / 2).max(CALM_DOWN);
            self.changed = Instant::now();
        }
        loop {
            let waiting = stream.buffered_ms();
            if waiting >= self.ready {
                break;
            }
            let mut pcm = [0; BLOCK * 2];
            mixer.block(&mut pcm, f64::from(waiting) - f64::from(self.ready) - SPARE);
            if stream.push(&pcm) < BLOCK as u32 {
                break;
            }
        }
    }
}

struct Mixer {
    start: Instant,
    lines: Vec<Line>,
    own: Own,
    desk: Desk,
    listener: Listener,
    talking: Vec<Talking>,
    /// Those of them who speak through the air, and where.
    mouths: Vec<(u32, [f64; 3])>,
    fresh: VecDeque<(Instant, Sound)>,
}

impl Mixer {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            lines: Vec::with_capacity(LINES),
            own: Own::new(),
            desk: Desk::new(),
            listener: Listener::default(),
            talking: Vec::with_capacity(LINES),
            mouths: Vec::with_capacity(LINES),
            fresh: VecDeque::new(),
        }
    }

    fn time(&self, at: Instant) -> f64 {
        at.saturating_duration_since(self.start).as_secs_f64() * 1000.0
    }

    fn sounding(&self) -> bool {
        self.desk.sounding() || self.own.sounding() || self.lines.iter().any(Line::alive)
    }

    fn forget(&mut self) {
        self.lines.clear();
        lock(&TALKING).clear();
    }

    /// Takes what came in since the last time.
    fn collect(&mut self) {
        std::mem::swap(&mut *lock(&SOUNDS), &mut self.fresh);
        if let Some(listener) = &*lock(&LISTENER) {
            self.listener.clone_from(listener);
        }
        self.own.stage = testing();
        while let Some((when, sound)) = self.fresh.pop_front() {
            if when.elapsed() > STALE {
                continue;
            }
            let now = self.time(when);
            match sound {
                Sound::Own { before, frame } => self.own.take(&before, &frame),
                Sound::Frame(frame) => {
                    if let Some(line) = self.line(frame.speaker, now) {
                        line.take(frame, now);
                    }
                }
            }
        }
    }

    fn line(&mut self, speaker: u32, now: f64) -> Option<&mut Line> {
        if let Some(i) = self.lines.iter().position(|l| l.speaker == speaker) {
            return self.lines.get_mut(i);
        }
        self.lines.retain(|l| l.alive() || now - l.last < FORGET);
        if self.lines.len() == LINES {
            let oldest = (0..LINES).min_by(|a, b| self.lines[*a].last.total_cmp(&self.lines[*b].last))?;
            self.lines.swap_remove(oldest);
        }
        self.lines.push(Line::new(speaker)?);
        self.lines.last_mut()
    }

    /// Mixes the next 10 ms. The sound card empties the stream in gulps, so blocks are made in gulps too; `early` says
    /// how much sooner than now this one would have been made in an even flow, in milliseconds.
    fn block(&mut self, pcm: &mut [i16; BLOCK * 2], early: f64) {
        let at = self.time(Instant::now()) + early;
        let settings = settings::get();
        let testing = self.own.stage;
        let room = room::here();
        let deaf = keys::deafened() || self.listener.paused;
        let strength = settings.echo.clamp(0.0, 1.0);
        let mut around = Around {
            room: Room { wet: room.wet * strength, ..room },
            under_water: self.listener.under_water,
            silent: deaf && testing.is_none(),
        };
        if let Some(stage) = testing.filter(|s| *s != Stage::Here) {
            let (seconds, wet) = place(stage);
            let room = Room { seconds, wet: wet * strength, bright: Material::Stone.surface().bright };
            around = Around { room, under_water: false, silent: false };
        }
        self.desk.begin(around);
        self.talking.clear();
        self.mouths.clear();
        for line in &mut self.lines {
            let seen = self.listener.mouths.iter().find(|(who, _)| *who == line.speaker).map(|(_, at)| *at);
            let mut sound = [0.0; BLOCK];
            let talks = line.block(&mut sound, at, &settings, seen);
            if !talks && line.voice.done() {
                continue;
            }
            let volume = if deaf { 0.0 } else { line.volume * settings.volume.clamp(0.0, 2.0) };
            let arrival = arrival(line, &self.listener.head, volume, &settings);
            let in_the_air = line.in_the_air();
            self.desk.add(&mut line.voice, &mut sound, talks, &line.tone, &arrival, in_the_air);
            if talks {
                // Keep following the visible body even at zero gain, so the mouth
                // cannot drift back to an older in-range packet and flash the HUD.
                let audible = arrival.gain > 0.0;
                let air = in_the_air.then_some((line.mouth, line.reach));
                self.talking.push(Talking { speaker: line.speaker, level: line.level, audible, air });
                if audible && in_the_air {
                    self.mouths.push((line.speaker, line.mouth));
                }
            }
        }
        self.own.block(&mut self.desk, &settings);
        self.desk.finish(pcm);
        lock(&TALKING).clone_from(&self.talking);
        room::speaking(&self.mouths);
    }
}

fn arrival(line: &mut Line, head: &Head, volume: f32, settings: &Settings) -> Arrival {
    let whole = if line.way == Way::Wire {
        Arrival::WIRE
    } else {
        let (heard, there) = room::path(line.speaker, line.mouth);
        let Heard { gain, echo, lowpass, from } = line.through(head.at, heard);
        let there = there.map(|room| Room { wet: room.wet * settings.echo.clamp(0.0, 1.0), ..room });
        let towards = if settings.facing { line.towards(head.at) } else { 1.0 };
        Arrival::air(head, line.mouth, line.reach, gain, lowpass, from).in_rooms(echo, there).turned(
            towards,
            gain,
            distance(head.at, line.mouth) as f32,
        )
    };
    Arrival { gain: whole.gain * volume, room: whole.room * volume, ..whole }
}

/// The echo of a place of the test.
fn place(stage: Stage) -> (f32, f32) {
    match stage {
        Stage::Hut => HUT,
        Stage::Cave => CAVE,
        Stage::Cathedral => CATHEDRAL,
        Stage::Here | Stage::Water | Stage::Radio => (0.2, 0.0),
    }
}

/// The player's own voice, for the test.
struct Own {
    stage: Option<Stage>,
    voice: Voice,
    waiting: VecDeque<f32>,
    /// Enough is there to play it with the delay it should have.
    flowing: bool,
    /// Where the sound stopped. It goes to nothing from there within a few milliseconds.
    last: f32,
}

impl Own {
    const LATER: usize = (voxtrail_audio::RATE / 1000 * TEST_LATER) as usize;

    fn new() -> Self {
        Self {
            stage: None,
            voice: Voice::new(0),
            waiting: VecDeque::with_capacity(Self::LATER * 3),
            flowing: false,
            last: 0.0,
        }
    }

    fn take(&mut self, before: &[voxtrail_audio::Frame], frame: &voxtrail_audio::Frame) {
        let early = before.as_flattened().iter().rev();
        self.waiting.iter_mut().rev().zip(early).for_each(|(silence, early)| *silence = *early);
        if self.waiting.len() > Self::LATER * 2 {
            self.waiting.drain(..Self::LATER);
        }
        self.waiting.extend(frame);
    }

    fn fade(&mut self, sound: &mut [f32; BLOCK]) {
        for s in sound {
            self.last *= 0.98;
            *s = self.last;
        }
    }

    fn sounding(&self) -> bool {
        self.stage.is_some() || !self.voice.done()
    }

    fn block(&mut self, desk: &mut Desk, settings: &Settings) {
        let Some(stage) = self.stage else {
            self.waiting.clear();
            self.flowing = false;
            if !self.voice.done() {
                let mut sound = [0.0; BLOCK];
                self.fade(&mut sound);
                desk.add(&mut self.voice, &mut sound, false, &Tone::PLAIN, &Arrival::WIRE, true);
            }
            return;
        };
        let mut sound = [0.0; BLOCK];
        self.flowing = self.waiting.len() >= if self.flowing { BLOCK } else { Self::LATER };
        if self.flowing {
            sound.iter_mut().zip(self.waiting.drain(..BLOCK)).for_each(|(s, own)| *s = own);
            self.last = sound[BLOCK - 1];
        } else {
            self.fade(&mut sound);
        }
        let tone = match stage {
            Stage::Water => tone_of(Condition::UNDER_WATER, settings.disguise),
            Stage::Radio => tone_of(Condition::RADIO, settings.disguise),
            Stage::Here | Stage::Hut | Stage::Cave | Stage::Cathedral => Tone::PLAIN,
        };
        let ahead = [0.0, 0.0, TEST_AHEAD];
        let mut arrival = Arrival::air(&Head::default(), ahead, TALK_REACH, 1.0, 20_000.0, ahead);
        if stage == Stage::Radio {
            arrival = Arrival::WIRE;
        }
        arrival.gain *= settings.volume.clamp(0.0, 2.0);
        desk.add(&mut self.voice, &mut sound, self.flowing, &tone, &arrival, stage != Stage::Radio);
    }
}
