//! One speaker: from the packets of the line to 10 ms of their voice.

use rusty_opus::OpusDecoder;
use voxtrail_audio::FRAME;
use voxtrail_audio::acoustics::{Heard, Trail};
use voxtrail_audio::dsp::BLOCK;
use voxtrail_audio::dsp::desk::Voice;
use voxtrail_audio::dsp::stretch::Stretch;
use voxtrail_audio::jitter::{Next, Queue};
use voxtrail_audio::packet::{Facing, Way};
use voxtrail_audio::state::{Condition, Tone, tone_of};
use voxtrail_audio::tuning::{LEAP_EVERY, LEAP_FROM};

use super::super::link::{self, Incoming};
use super::super::settings::Settings;

/// Samples over which a voice comes in and goes out, so that neither clicks.
const COMING: usize = 120;
const GOING: usize = 480;
/// Frames made up in a row until nothing is left of the voice.
const MADE_UP: f32 = 5.0;
/// Of the way to where the mouth is now, per block.
const FOLLOW: f64 = 0.15;
/// Farther than this from one frame to the next is a jump, not a walk.
const JUMP: f64 = 8.0;
/// A body in sight within this distance of the place in the packet is the better one of the two: it is where the
/// listener sees it.
const SAME: f64 = 6.0;
/// Blocks between two looks at the settings for this player.
const LOOK: u32 = 25;

pub struct Line {
    pub speaker: u32,
    pub voice: Voice,
    pub tone: Tone,
    pub way: Way,
    pub reach: f32,
    pub mouth: [f64; 3],
    facing: Facing,
    /// How much of the mouth points at the listener: 1 all of it, -1 none.
    towards: Option<f32>,
    trail: Trail,
    /// What the listener set for this player, 0 is muted.
    pub volume: f32,
    /// 0 to 1, for the eyes.
    pub level: f32,
    condition: Condition,
    at: [f64; 3],
    queue: Queue<Incoming>,
    decoder: OpusDecoder,
    decoded: Stretch,
    /// How loud the end of the last frame was allowed to be, and how many in a row were made up.
    loud: f32,
    made_up: f32,
    /// Frames of an utterance come in; its last one has been decoded and is still to be played.
    open: bool,
    ending: bool,
    blocks: u32,
    /// When the last packet came.
    pub last: f64,
}

impl Line {
    /// `None` when the codec doesn't start.
    pub fn new(speaker: u32) -> Option<Self> {
        Some(Self {
            speaker,
            voice: Voice::new(speaker),
            tone: Tone::PLAIN,
            way: Way::Air,
            reach: 0.0,
            mouth: [0.0; 3],
            facing: Facing::SOUTH,
            towards: None,
            trail: Trail::default(),
            volume: 1.0,
            level: 0.0,
            condition: Condition::NONE,
            at: [0.0; 3],
            queue: Queue::new(),
            decoder: OpusDecoder::new(voxtrail_audio::RATE as i32, 1).ok()?,
            decoded: Stretch::new(),
            loud: 0.0,
            made_up: 0.0,
            open: false,
            ending: false,
            blocks: 0,
            last: 0.0,
        })
    }

    pub fn take(&mut self, frame: Incoming, now: f64) {
        self.last = now;
        self.queue.push(frame.seq, frame.last, frame, now);
    }

    pub fn in_the_air(&self) -> bool {
        self.way == Way::Air
    }

    /// Whether this speaker makes any sound, or is about to.
    pub fn alive(&self) -> bool {
        !self.queue.idle() || !self.decoded.is_empty() || !self.voice.done()
    }

    /// The next 10 ms, made at the time `at` in an even flow; `true` while the speaker talks.
    pub fn block(&mut self, out: &mut [f32; BLOCK], at: f64, settings: &Settings, seen: Option<[f64; 3]>) -> bool {
        if self.blocks % LOOK == 0 {
            let player = link::who(self.speaker).map(|who| who.player);
            let own = player.and_then(|player| settings.players.get(&player).copied());
            self.volume = own.unwrap_or(1.0).clamp(0.0, 2.0);
        }
        self.tone = tone_of(self.condition, settings.disguise);
        self.blocks = self.blocks.wrapping_add(1);

        if self.blocks.is_multiple_of(LEAP_EVERY) && self.queue.behind() > LEAP_FROM {
            while self.decoded.len() < Stretch::VIEW && self.frame(at + self.decoded.len() as f64 / 48.0) {}
            self.queue.left_out(self.decoded.leap() as f64 / 48.0);
        }
        let speed = self.queue.speed();
        while !self.decoded.ready(BLOCK, speed) && self.frame(at + self.decoded.len() as f64 / 48.0) {}
        let talking = self.decoded.ready(BLOCK, speed);
        self.decoded.pull(out, speed);
        if self.ending && !talking {
            self.ending = false;
            self.decoded.clear();
            self.voice.end();
        }
        if !talking {
            self.level *= 0.8;
        }
        self.walk(seen);
        talking
    }

    /// Decodes one more frame; `false` when there is none to come now.
    fn frame(&mut self, at: f64) -> bool {
        let mut pcm = [0.0; FRAME];
        match self.queue.pull(at) {
            Next::Quiet => {
                self.ending |= self.open;
                (self.open, self.loud) = (false, 0.0);
                return false;
            }
            Next::Frame { frame, first, last } => {
                // an end without sound after silence ends nothing: the codec would make up a bit of the last word
                let nothing = frame.opus.is_empty() && self.loud == 0.0;
                // a broken packet sounds like a lost one
                if !nothing && self.decoder.decode(&frame.opus, FRAME, &mut pcm).is_err() {
                    let _ = self.decoder.decode(&[], FRAME, &mut pcm);
                }
                self.made_up = 0.0;
                self.news(&frame, first);
                fade(&mut pcm, self.loud, 1.0, COMING);
                (self.open, self.loud) = (true, 1.0);
                if last {
                    fade_out(&mut pcm);
                    (self.open, self.loud, self.ending) = (false, 0.0, true);
                }
            }
            Next::Lost(next) => {
                // one without sound only says that the voice has ended
                let made = match next.filter(|next| !next.opus.is_empty()) {
                    Some(next) => self.decoder.decode_fec(&next.opus, FRAME, &mut pcm),
                    None => self.decoder.decode(&[], FRAME, &mut pcm),
                };
                if made.is_err() {
                    pcm = [0.0; FRAME];
                }
                self.made_up += 1.0;
                let loud = (1.0 - (self.made_up - 1.0) / (MADE_UP - 1.0)).clamp(0.0, 1.0);
                fade(&mut pcm, self.loud, loud.min(self.loud), FRAME);
                self.loud = loud.min(self.loud);
            }
        }
        // broken packets may decode to anything
        pcm.iter_mut().for_each(|s| *s = if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 });
        self.meter(&pcm);
        self.decoded.push(&pcm);
        true
    }

    /// What the packet says besides the sound.
    fn news(&mut self, frame: &Incoming, first: bool) {
        self.way = frame.way;
        self.condition = frame.condition;
        self.reach = frame.reach;
        self.facing = frame.facing;
        if frame.at.iter().all(|v| v.is_finite()) {
            self.at = frame.at.map(f64::from);
        }
        if first && self.voice.done() || distance(self.mouth, self.at) > JUMP {
            (self.mouth, self.towards) = (self.at, None);
            self.trail.forget();
        }
    }

    /// The mouth goes on smoothly to where it is now.
    fn walk(&mut self, seen: Option<[f64; 3]>) {
        let goal = seen.filter(|m| distance(*m, self.at) < SAME);
        let goal = goal.unwrap_or(self.at);
        self.mouth = std::array::from_fn(|i| self.mouth[i] + (goal[i] - self.mouth[i]) * FOLLOW);
    }

    /// Whether the speaker talks towards the listener, gliding when they turn round.
    pub fn towards(&mut self, ear: [f64; 3]) -> f32 {
        let goal = self.facing.towards(self.mouth, ear);
        let was = self.towards.unwrap_or(goal);
        let now = was + (goal - was) * FOLLOW as f32;
        self.towards = Some(now);
        now
    }

    /// What the walls do, gliding when the speaker steps out from behind one or another doorway is nearer.
    pub fn through(&mut self, ear: [f64; 3], heard: Heard) -> Heard {
        self.trail.step(BLOCK as f32 / voxtrail_audio::RATE as f32, ear, self.mouth, heard)
    }

    fn meter(&mut self, pcm: &[f32]) {
        let power = pcm.iter().map(|s| s * s).sum::<f32>() / pcm.len() as f32;
        let level = level_of(power);
        self.level = if level > self.level { level } else { self.level * 0.7 + level * 0.3 };
    }
}

/// From -50 dB, which is nothing, to -14, which is loud.
fn level_of(power: f32) -> f32 {
    ((10.0 * power.max(1e-9).log10() + 50.0) / 36.0).clamp(0.0, 1.0)
}

pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt()
}

/// Goes from one loudness to another over the first samples.
fn fade(pcm: &mut [f32], from: f32, to: f32, over: usize) {
    if from == to && to == 1.0 {
        return;
    }
    for (i, s) in pcm.iter_mut().enumerate() {
        *s *= from + (to - from) * (i as f32 / over as f32).min(1.0);
    }
}

fn fade_out(pcm: &mut [f32]) {
    let from = pcm.len() - GOING;
    for (i, s) in pcm[from..].iter_mut().enumerate() {
        *s *= 1.0 - (i + 1) as f32 / GOING as f32;
    }
}
