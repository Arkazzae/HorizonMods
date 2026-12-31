//! What the hands of each player are doing: which move runs, since when, and
//! from which pose it took over. Time is in ticks.
use crate::body::Gait;
use crate::clips::{self, Clip, FIELDS, Pose};
use crate::kind::{Held, Kind};
use crate::math::*;
use crate::now;
use mod_api::*;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The player of this window. Others go by their entity id.
pub const SELF: u32 = u32::MAX;

static ACTORS: Mutex<Option<HashMap<u32, Actor>>> = Mutex::new(None);

fn actors() -> MutexGuard<'static, Option<HashMap<u32, Actor>>> {
    ACTORS.lock().unwrap_or_else(PoisonError::into_inner)
}
pub fn clear() {
    *actors() = None;
    HEARD.lock().unwrap_or_else(PoisonError::into_inner).clear();
}
pub fn with<T>(id: u32, f: impl FnOnce(&mut Actor) -> T) -> T {
    let mut actors = actors();
    f(actors.get_or_insert_default().entry(id).or_default())
}

/// How long a hand takes to put something away.
const AWAY_TICKS: f64 = 2.2;

/// An item held in use, like a drawn bow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Using {
    pub hand: Hand,
    pub animation: UseAnimation,
    pub ticks: f32,
    pub total: f32,
}
impl Using {
    /// The use takes both hands and hides whatever the other one holds.
    pub fn takes_both(&self) -> bool {
        matches!(self.animation, UseAnimation::Bow | UseAnimation::Crossbow)
    }
    fn pose(&self, held: &Held) -> Option<Pose> {
        let rest = &held.rest;
        let t = self.ticks;
        let shake = |from: f32| {
            if t > from {
                0.004 * (t * 1.9).sin()
            } else {
                0.
            }
        };
        let arrive = |ticks: f32| ease(t, 0., ticks);
        Some(match self.animation {
            UseAnimation::Bow => {
                let p = (t / 20.).min(1.);
                let pull = (p * p + 2. * p) / 3.;
                let at = [0.32, -0.27 + shake(20.), -1.02];
                let shot = [-0.27, 0.01, -0.96];
                let string = sub(at, times(shot, 0.16 + 0.24 * pull));
                Pose::new(at, [-0.16, 0.98, 0.05], shot).off(add(string, [-0.02, -0.12, 0.]))
            }
            UseAnimation::Crossbow => {
                let pull = (t / self.total.max(1.)).min(1.);
                // Its back turns to the eye, so that the string is seen to come back.
                let at = [0.47, -0.34 - 0.03 * pull, -0.86];
                let tip = unit([-0.74, -0.06, -0.67], Z);
                let string = add(at, times(tip, 0.36 - 0.24 * pull));
                Pose::new(at, tip, [0.05, -0.80, -0.60]).off(add(string, [-0.05, -0.10, 0.06]))
            }
            UseAnimation::Trident => Pose::new(
                [0.56, -0.10 + shake(10.), -0.74 + 0.12 * arrive(10.)],
                [-0.62, -0.02, -0.78],
                [0., -1., 0.02],
            ),
            UseAnimation::Spear => {
                let bob = 0.006 * (t * 0.9).sin();
                Pose::new(
                    [0.44, -0.36 + bob, -0.80 - 0.10 * arrive(8.)],
                    [-0.22, 0.20, -0.95],
                    [0., -0.98, -0.20],
                )
            }
            // The board fills the lower half of the view and leaves the crosshair free.
            UseAnimation::Block if held.kind == Kind::Shield => Pose::new(
                [0.18, -0.49, -0.66],
                [-0.06, 0.93, -0.36],
                [-0.08, -0.36, -0.93],
            ),
            UseAnimation::Brush => {
                let (sin, cos) = (t / 10. * 2. * PI).sin_cos();
                Pose::new(
                    [0.24 + 0.13 * sin, -0.36 - 0.02 * cos.abs(), -0.94],
                    unit([-0.10 - 0.42 * cos, 0.34, -0.90], Z),
                    [-0.95, 0., 0.10],
                )
            }
            UseAnimation::Block => Pose::new(
                [0.32, -0.38, -0.74],
                [-0.72, 0.68, -0.14],
                [-0.10, -0.30, -0.95],
            ),
            UseAnimation::TootHorn => Pose::new([0.16, -0.32, -0.56], rest.tip, rest.edge),
            UseAnimation::Eat | UseAnimation::Drink => {
                let bite = 0.03 * (t * 0.8).sin().abs() * arrive(5.);
                Pose::new(
                    [0.14, -0.34 + bite, -0.54],
                    unit(add(rest.tip, [0., 0., 0.55]), Y),
                    rest.edge,
                )
            }
            _ => return None,
        })
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Rest,
    Move(&'static Clip, f32),
    Work(&'static Clip),
    Hold(UseAnimation),
}

/// What is left of the move before: how far the hand still is from the new
/// one, and how fast it was going. It dies away without a jolt or a stop.
#[derive(Clone, Copy)]
struct Drift {
    at: [f32; FIELDS],
    speed: [f32; FIELDS],
    turn: V3,
    spin: V3,
}
impl Drift {
    const NONE: Self = Self {
        at: [0.; FIELDS],
        speed: [0.; FIELDS],
        turn: ZERO,
        spin: ZERO,
    };
    /// The way from `aim` to `from` for a hand that moves at the given speeds.
    fn new(from: &Pose, aim: &Pose, speed: [f32; FIELDS], spin: V3) -> Self {
        let (a, b) = (from.flat(), aim.flat());
        Self {
            at: std::array::from_fn(|i| a[i] - b[i]),
            speed,
            turn: from.turn().then(aim.turn().back()).vector(),
            spin,
        }
    }
    /// What it adds to `aim` after `t` ticks, when it is as good as gone after `join`.
    fn put(&self, aim: &Pose, t: f32, join: f32) -> Pose {
        let rate = 4.7 / join.max(0.01);
        let fade = (-rate * t).exp();
        let left = |at: f32, speed: f32| (at + (speed + rate * at) * t) * fade;
        let flat = aim.flat();
        let mut p = Pose::from_flat(std::array::from_fn(|i| {
            flat[i] + left(self.at[i], self.speed[i])
        }));
        let turn = std::array::from_fn(|i| left(self.turn[i], self.spin[i]));
        p.face(Turn::from_vector(turn).then(aim.turn()));
        p
    }
}

/// The weight of a tool: it trails behind the hand and swings past when the hand stops.
#[derive(Clone, Copy, Default)]
struct Whip {
    at: [Spring; 3],
    turn: [Spring; 3],
}
impl Whip {
    fn step(&mut self, speed: V3, spin: V3, weight: f32, ticks: f32) {
        let stiff = 0.9 / weight.max(0.6);
        for (springs, by, most) in [
            (&mut self.at, times(speed, -0.10 * weight), 0.035),
            (&mut self.turn, times(spin, -0.17 * weight), 0.17),
        ] {
            // The longest pull is limited, not its parts, so that it keeps its direction.
            let by = times(by, (most / length(by).max(1e-6)).min(1.));
            for (spring, by) in springs.iter_mut().zip(by) {
                spring.step(by, stiff, stiff.sqrt(), ticks);
            }
        }
    }
    fn put(&self, pose: &Pose, give: f32) -> Pose {
        let [at, turn] = [&self.at, &self.turn].map(|s| times(s.map(|s| s.at), give));
        let mut p = *pose;
        p.at = add(p.at, at);
        p.face(Turn::from_vector(turn).then(pose.turn()));
        p
    }
}

struct Track {
    held: Arc<Held>,
    mode: Mode,
    since: f64,
    join: f32,
    /// A move has started that the hand has not been led over to.
    fresh: bool,
    drift: Drift,
    whip: Whip,
    /// The pose of the last frame without the whip, its time and its speed.
    last: Pose,
    seen: f64,
    speed: [f32; FIELDS],
    spin: V3,
    /// The progress of the game's own swing when it was last looked at.
    swing: f32,
    /// For how many ticks the blow sticks in what it hit.
    bite: f32,
}
impl Track {
    fn new(now: f64, held: Arc<Held>) -> Self {
        Self {
            mode: Mode::Rest,
            since: now,
            join: 0.,
            fresh: false,
            drift: Drift::NONE,
            whip: Whip::default(),
            last: held.rest,
            seen: now,
            speed: [0.; FIELDS],
            spin: ZERO,
            held,
            swing: 0.,
            bite: 0.,
        }
    }
    /// Puts the hand somewhere at once.
    fn jump(&mut self, to: Pose) {
        self.last = to;
        (self.speed, self.spin) = ([0.; FIELDS], ZERO);
        self.whip = Whip::default();
    }
    fn start(&mut self, now: f64, mode: Mode, join: f32) {
        self.fresh = true;
        self.mode = mode;
        self.since = now;
        self.join = join;
        self.bite = 0.;
    }
    fn play(&mut self, now: f64, clip: &'static Clip, pace: f32) {
        let data = clip.track();
        self.start(now, Mode::Move(clip, data.ticks * pace), data.join)
    }
    fn draw(&mut self, now: f64) {
        self.play(now, &clips::DRAW, 1.);
        self.jump(clips::DRAW.sample(0., &self.held.rest));
    }
    /// How far a move that nothing cuts short is, 0 to 1.
    fn gesture(&self, now: f64) -> Option<(&'static Clip, f32)> {
        match self.mode {
            Mode::Move(clip, ticks) if clip.track().whole => {
                Some((clip, (now - self.since) as f32 / ticks))
            }
            _ => None,
        }
    }
    /// Whether a blow or a use has not got as far as `part` yet.
    fn busy(&self, now: f64, part: f32) -> bool {
        matches!(self.mode, Mode::Move(clip, ticks)
            if !std::ptr::eq(clip, &clips::DRAW) && !std::ptr::eq(clip, &clips::INSPECT)
                && now - self.since < f64::from(ticks * part + self.bite))
    }
    /// The time in a clip, which nearly stands still while the blow bites.
    fn clock(&self, t: f32, ticks: f32) -> f32 {
        let stuck = (t - clips::LANDS * ticks).clamp(0., self.bite);
        t - 0.88 * stuck
    }
    /// The pose that the move alone asks for after `t` ticks.
    fn aim(&self, t: f32, rest: &Pose, using: Option<&Using>) -> Pose {
        match self.mode {
            Mode::Rest => *rest,
            Mode::Move(clip, ticks) => {
                let data = clip.track();
                data.sample(data.pace(self.clock(t, ticks) / ticks), rest)
            }
            Mode::Work(clip) => {
                let data = clip.track();
                data.sample(t / data.ticks, rest)
            }
            Mode::Hold(_) => using.and_then(|u| u.pose(&self.held)).unwrap_or(self.last),
        }
    }
    fn pose(&mut self, now: f64, rest: &Pose, using: Option<&Using>) -> Pose {
        let mut t = (now - self.since) as f32;
        if let Mode::Move(_, ticks) = self.mode
            && self.clock(t, ticks) >= ticks
        {
            (self.mode, self.join, t) = (Mode::Rest, 0., 0.);
        }
        if std::mem::take(&mut self.fresh) {
            let aim = self.aim(0., rest, using);
            self.drift = Drift::new(&self.last, &aim, self.speed, self.spin);
        }
        let mut pose = self.aim(t, rest, using);
        if t < 2. * self.join {
            pose = self.drift.put(&pose, t.max(0.), self.join);
        }
        let ticks = (now - self.seen) as f32;
        if ticks > 1e-3 {
            if ticks < 3. {
                let (is, was) = (pose.flat(), self.last.flat());
                self.speed = std::array::from_fn(|i| (is[i] - was[i]) / ticks);
                let turned = pose.turn().then(self.last.turn().back()).vector();
                self.spin = times(turned, 1. / ticks);
                let [x, y, z, ..] = self.speed;
                let weight = self.held.kind.weight();
                self.whip.step([x, y, z], self.spin, weight, ticks);
            } else {
                self.jump(pose);
            }
            self.seen = now;
        }
        self.last = pose;
        pose
    }
    /// How often a stroke of work has landed.
    fn strokes(&self, now: f64) -> i32 {
        match self.mode {
            Mode::Work(clip) if !clip.track().whole => {
                ((now - self.since) as f32 / clip.track().ticks) as i32
            }
            _ => 0,
        }
    }
}

/// What knocks the hands and the chest about: shots, blows and hits taken.
#[derive(Default)]
pub struct Jolt {
    at: f64,
    /// To the right, up and towards the player.
    recoil: [Spring; 3],
    /// Along the x and z of the world.
    shove: [Spring; 2],
}
impl Jolt {
    fn step(&mut self, now: f64) {
        let ticks = (now - self.at).clamp(0., 3.) as f32;
        self.at = now;
        for spring in self.recoil.iter_mut().chain(&mut self.shove) {
            spring.step(0., 0.5, 0.7, ticks);
        }
    }
    /// The way it moves someone who faces `yaw`: to the right, up and back.
    pub fn felt(&mut self, now: f64, yaw: f32) -> V3 {
        self.step(now);
        let [right, up, back] = [0, 1, 2].map(|i| self.recoil[i].at);
        let [x, z] = [0, 1].map(|i| self.shove[i].at);
        let (sin, cos) = yaw.to_radians().sin_cos();
        [right - x * cos - z * sin, up, back + x * sin - z * cos]
    }
}

#[derive(Default)]
pub struct Actor {
    tracks: [Option<Track>; 2],
    using: Option<Using>,
    chain: usize,
    /// When the last attack started, and the last thing done with each hand.
    struck: f64,
    acted: [f64; 2],
    /// A click that came too early for the next blow.
    queued: Option<(f32, bool, bool)>,
    /// When the blow that is under way meets its target, and how heavy it is.
    lands: Option<(f64, f32)>,
    /// How many strokes of work have landed.
    strokes: i32,
    /// How little the weight of a tool shows: 0 is all of it, 1 none.
    pub stiff: f32,
    /// When this player last worked on a block.
    worked: f64,
    /// When fists last fought.
    fought: Option<f64>,
    /// When a crystal in the main hand was last heard to gather its power.
    charged: Option<f64>,
    seen: f64,
    /// How far a mace is raised for the blow at the end of a fall.
    pub raise: f32,
    pub gait: Gait,
    pub jolt: Jolt,
    /// The slot in the main hand, if known, and when it was last changed.
    slot: Option<u8>,
    picked: f64,
    /// When each hand of the first person was last drawn. Other mods draw some of
    /// what a hand holds themselves.
    pub drawn: [f64; 2],
    /// Since when each hand puts away what it holds.
    away: [Option<f64>; 2],
    /// When each hand last used something, to the end if it takes time.
    released: [f64; 2],
    /// When the player last clicked to use something, and what the hands held then.
    clicked: Option<(f64, [Kind; 2])>,
}

fn index(hand: Hand) -> usize {
    usize::from(hand == Hand::Off)
}

impl Actor {
    /// Tells the actor which slot the main hand holds.
    pub fn pick(&mut self, now: f64, slot: Option<u8>) {
        if self.slot != slot {
            (self.slot, self.picked) = (slot, now);
        }
    }
    /// Whether the hand is seen again after a while in which another mod or
    /// nobody drew it.
    pub fn returns(&mut self, now: f64, hand: Hand) -> bool {
        now - std::mem::replace(&mut self.drawn[index(hand)], now) > 3.
    }
    /// Takes the item into a hand that is seen again, unless it was there all along.
    pub fn draw_again(&mut self, now: f64, hand: Hand) {
        let picked = hand == Hand::Main && now - self.picked < 12.;
        if let Some(track) = &mut self.tracks[index(hand)] {
            let draws =
                matches!(track.mode, Mode::Move(clip, _) if std::ptr::eq(clip, &clips::DRAW));
            if picked || draws {
                track.draw(now);
            }
        }
    }
    /// Whether the hand still holds the same thing, apart from what became of it.
    fn kept(&self, now: f64, hand: Hand) -> bool {
        hand == Hand::Off || self.slot.is_some() && now - self.picked > 8.
    }
    /// Whether the hand is still on its way with something that it gives away.
    pub fn gives(&self, now: f64, hand: Hand) -> bool {
        let track = self.tracks[index(hand)].as_ref();
        self.kept(now, hand)
            && track.is_some_and(|t| match t.mode {
                Mode::Move(clip, ticks)
                    if clip.track().whole || std::ptr::eq(clip, &clips::THROW) =>
                {
                    clip.track().pace((now - t.since) as f32 / ticks) < 0.34
                }
                _ => false,
            })
    }
    /// How far a whistle is raised to the lips, 0 to 1.
    pub fn blows(&self, now: f64, hand: Hand) -> f32 {
        let track = self.tracks[index(hand)].as_ref();
        track.and_then(|t| t.gesture(now)).map_or(0., |(clip, t)| {
            f32::from(std::ptr::eq(clip, &clips::WHISTLE))
                * ease(t, 0., 0.24)
                * (1. - ease(t, 0.66, 0.95))
        })
    }
    /// The player clicked to use what a hand holds, which may turn into something else.
    pub fn uses(&mut self, now: f64) {
        self.released = [now; 2];
        self.clicked = Some((now, [Hand::Main, Hand::Off].map(|h| self.kind(h))));
    }
    /// Whether a hand turns what it holds into `kind` by using it, as with a
    /// bucket that is poured out, and goes on with its move.
    pub fn uses_up(&self, now: f64, hand: Hand, kind: Kind) -> bool {
        let i = index(hand);
        let Some(track) = &self.tracks[i] else {
            return false;
        };
        let kept = self.kept(now, hand);
        let last = kind == Kind::Empty;
        match track.mode {
            Mode::Hold(_) => kept || last,
            Mode::Move(clip, _)
                if clip.track().whole || std::ptr::eq(clip, track.held.kind.using()) =>
            {
                (kept || last || kind == track.held.kind) && track.busy(now, 0.9)
            }
            Mode::Move(..) => last && track.busy(now, 0.7),
            _ => kept && now - self.released[i] < 8.,
        }
    }
    /// Takes an item down to the hip, where the hand draws the next one from.
    pub fn put_away(&mut self, now: f64, hand: Hand, away: bool, pose: &Pose) -> Pose {
        let since = &mut self.away[index(hand)];
        if !away {
            *since = None;
            return *pose;
        }
        let t = (now - *since.get_or_insert(now)) as f32 / AWAY_TICKS as f32;
        pose.mix(&clips::DRAW.sample(0., pose), t.clamp(0., 1.).powi(2))
    }
    pub fn is_away(&self, now: f64, hand: Hand) -> bool {
        self.away[index(hand)].is_some_and(|since| now - since >= AWAY_TICKS)
    }
    /// Tells the actor what a hand shows. A new item is drawn into the hand.
    pub fn show(&mut self, now: f64, hand: Hand, held: Arc<Held>) {
        self.seen = now;
        let goes_on = self.uses_up(now, hand, held.kind);
        let track = &mut self.tracks[index(hand)];
        match track {
            Some(t) if Arc::ptr_eq(&t.held, &held) => {}
            Some(t) => {
                let same = t.held.id == held.id;
                let shot = same && t.held.rest.off != clips::AWAY && held.rest.off == clips::AWAY;
                t.held = held;
                if shot {
                    t.play(now, &clips::RECOIL, 1.);
                } else if same {
                    t.start(now, Mode::Rest, 4.);
                } else if !goes_on {
                    t.draw(now);
                }
            }
            None => *track = Some(Track::new(now, held)),
        }
    }
    pub fn held(&self, hand: Hand) -> Option<&Arc<Held>> {
        self.tracks[index(hand)].as_ref().map(|t| &t.held)
    }
    pub fn kind(&self, hand: Hand) -> Kind {
        self.held(hand).map_or(Kind::Empty, |h| h.kind)
    }
    /// Whether the main hand is in the middle of a move.
    pub fn active(&self) -> bool {
        let main = self.tracks[0].as_ref();
        main.is_some_and(|t| !matches!(t.mode, Mode::Rest))
    }
    /// The item in use, if any. Poses that belong to it start and end here.
    pub fn using(&mut self, now: f64, using: Option<Using>) {
        self.using = using;
        for hand in [Hand::Main, Hand::Off] {
            let Some(track) = &mut self.tracks[index(hand)] else {
                continue;
            };
            let animation = using
                .filter(|u| u.hand == hand && u.pose(&track.held).is_some())
                .map(|u| u.animation);
            if matches!(track.mode, Mode::Hold(_)) && animation.is_none() {
                self.released[index(hand)] = now;
            }
            match (track.mode, animation) {
                (Mode::Hold(old), Some(new)) if old == new => {}
                (_, Some(new)) => track.start(now, Mode::Hold(new), 4.),
                (Mode::Hold(UseAnimation::Trident), None) if now - track.since > 9. => {
                    track.play(now, &clips::THROW, 1.)
                }
                (Mode::Hold(UseAnimation::Bow), None) if now - track.since > 3. => {
                    track.play(now, &clips::LOOSE, 1.)
                }
                (Mode::Hold(_), None) => track.start(now, Mode::Rest, 4.),
                _ => {}
            }
        }
    }
    pub fn in_use(&self) -> Option<Using> {
        self.using
    }
    /// The next blow. `delay` is the time in ticks until the tool has its full strength again.
    pub fn attack(&mut self, now: f64, delay: f32, run: bool, fall: bool) {
        self.acted[0] = now;
        let kind = self.kind(Hand::Main);
        let free = self.kind(Hand::Off) == Kind::Empty;
        let Some(track) = &mut self.tracks[0] else {
            return;
        };
        // The next blow waits for this one to land.
        if track.busy(now, 0.5) {
            self.queued = Some((delay, run, fall));
            return;
        }
        (self.queued, self.lands) = (None, None);
        if now - self.struck > f64::from(delay.max(8.)) + 14. {
            self.chain = 0;
        }
        let mut clip = kind.attack(self.chain, run, fall);
        if !free && std::ptr::eq(clip, &clips::CROSS) {
            clip = &clips::PUNCH;
        }
        self.chain += 1;
        self.struck = now;
        if kind == Kind::Empty {
            self.fought = Some(now);
        }
        track.play(
            now,
            clip,
            (0.72 * delay / clip.track().ticks).clamp(0.8, 1.25),
        );
    }
    /// The blow that just started hits something. The heavier it is, the longer it sticks.
    pub fn connect(&mut self, now: f64) {
        let weight = match self.kind(Hand::Main) {
            Kind::Mace => 2.6,
            Kind::Axe => 2.2,
            Kind::Empty => 1.,
            _ => 1.5,
        };
        if let Some(track) = &mut self.tracks[0]
            && now - self.struck < 1.
            && let Mode::Move(_, ticks) = track.mode
        {
            track.bite = weight;
            self.lands = Some((self.struck + f64::from(clips::LANDS * ticks), weight));
        }
    }
    /// The player is hit by something that comes along `way` in the world.
    pub fn hurt(&mut self, now: f64, way: Option<[f32; 2]>) {
        self.jolt.step(now);
        self.jolt.recoil[1].speed -= 0.05;
        match way {
            Some(way) => {
                for (spring, by) in self.jolt.shove.iter_mut().zip(way) {
                    spring.speed += 0.11 * by;
                }
            }
            None => self.jolt.recoil[2].speed += 0.04,
        }
    }
    /// A raised shield stops a blow.
    pub fn block(&mut self, now: f64) {
        self.jolt.step(now);
        self.jolt.recoil[1].speed -= 0.05;
        self.jolt.recoil[2].speed += 0.22;
    }
    /// The button is held on a block with a weapon: a blow whenever it is ready again.
    pub fn press(&mut self, now: f64, delay: f32) {
        self.acted[0] = now;
        if now - self.struck >= f64::from(delay.max(12.)) {
            self.attack(now, delay, false, false);
        }
    }
    /// One hand reaches out to place or use something.
    pub fn reach(&mut self, now: f64, hand: Hand) {
        let mut kind = self.kind(hand);
        // The last flare is gone before the hand has thrown it.
        if kind == Kind::Empty
            && let Some((at, held)) = self.clicked
            && now - at < 6.
        {
            kind = held[index(hand)];
        }
        self.gesture(now, hand, kind.using());
    }
    /// One hand does something of its own, unless it is still busy with the last
    /// such thing. The game repeats a click for as long as the button is down.
    pub fn gesture(&mut self, now: f64, hand: Hand, clip: &'static Clip) {
        self.acted[index(hand)] = now;
        if let Some(track) = &mut self.tracks[index(hand)]
            && track.gesture(now).is_none_or(|(_, part)| part > 0.85)
        {
            track.play(now, clip, 1.);
        }
    }
    /// A crystal in the main hand gathers its power, or has done so.
    fn charge(&mut self, now: f64, heard: bool) {
        if heard && self.kind(Hand::Main) == Kind::Crystal {
            self.charged = Some(now);
        }
        let on =
            self.charged.is_some_and(|t| now - t < 24.) && self.kind(Hand::Main) == Kind::Crystal;
        let Some(track) = &mut self.tracks[0] else {
            return;
        };
        match track.mode {
            Mode::Work(clip) if clip.track().whole => {
                if !on {
                    track.start(now, Mode::Rest, 6.)
                }
            }
            _ if on && !track.busy(now, 0.3) => track.start(
                now,
                Mode::Work(&clips::CHARGE),
                clips::CHARGE.track().join + 2.,
            ),
            _ => {}
        }
    }
    /// Starts or ends the steady strokes of work on a block.
    pub fn work(&mut self, now: f64, on: bool) {
        let kind = self.kind(Hand::Main);
        let Some(track) = &mut self.tracks[0] else {
            return;
        };
        match track.mode {
            Mode::Work(clip) if clip.track().whole => {}
            Mode::Work(_) if on => self.acted[0] = now,
            Mode::Work(_) if now - track.since > 4. => track.start(now, Mode::Rest, 3.8),
            Mode::Hold(_) => {}
            _ if on && !track.busy(now, 0.4) => {
                self.acted[0] = now;
                let clip = kind.mine();
                track.start(now, Mode::Work(clip), clip.track().join);
            }
            _ => {}
        }
    }
    pub fn inspect(&mut self, now: f64) {
        if let Some(track) = &mut self.tracks[0]
            && matches!(track.mode, Mode::Rest)
            && track.held.kind != Kind::Own
        {
            track.play(now, &clips::INSPECT, 1.);
        }
    }
    /// Follows the game's swing. True when a swing starts that no move answers yet.
    pub fn swung(&mut self, now: f64, hand: Hand, progress: f32) -> bool {
        let i = index(hand);
        let Some(track) = &mut self.tracks[i] else {
            return false;
        };
        let last = std::mem::replace(&mut track.swing, progress);
        let starts = progress > 0. && (last <= 0. || progress < last - 0.05);
        starts
            && now - self.acted[i] > 3.
            && track.gesture(now).is_none()
            && !matches!(track.mode, Mode::Work(_) | Mode::Hold(_))
    }
    /// Whether a swing that starts now has no move of ours yet.
    pub fn unanswered(&self, now: f64) -> bool {
        now - self.acted[0] > 3. && !self.active()
    }
    /// Whether a hand is in the middle of a move, or raised by a guard or a fall.
    pub fn moves(&self, hand: Hand) -> bool {
        let track = self.tracks[index(hand)].as_ref();
        track.is_some_and(|t| match t.mode {
            Mode::Rest => false,
            Mode::Move(clip, _) => !std::ptr::eq(clip, &clips::DRAW),
            _ => true,
        }) || hand == Hand::Main && self.raise > 0.3
    }
    /// A swing of another player, whose reason has to be guessed.
    pub fn guess(&mut self, now: f64, run: bool, fall: bool) {
        let quick = now - self.acted[0] < 5.;
        match self.kind(Hand::Main) {
            Kind::Block
            | Kind::Backpack
            | Kind::Bedroll
            | Kind::Mushroom
            | Kind::Bucket
            | Kind::Thrown
            | Kind::Igniter
            | Kind::Lantern
            | Kind::Chalk
            | Kind::Rocket
            | Kind::Crystal
            | Kind::Thing => self.reach(now, Hand::Main),
            kind if quick && !kind.fights() => self.work(now, true),
            _ => self.attack(now, 12., run, fall),
        }
        self.acted[0] = now;
    }
    /// The work of another player ends when the swings stop.
    pub fn idle(&mut self, now: f64) {
        if now - self.acted[0] > 6. {
            self.work(now, false);
        }
    }
    fn rest(&self, now: f64, hand: Hand, held: &Held) -> Pose {
        let rest = held.rest;
        if hand == Hand::Off {
            return rest;
        }
        if held.kind == Kind::Mace && self.raise > 0. {
            return rest.mix(&clips::SLAM.sample(0.15, &rest), self.raise);
        }
        match self.fought {
            Some(t) if held.kind == Kind::Empty => {
                let t = (now - t) as f32;
                let guard = Pose::new([0.46, -0.48, -0.68], Y, [0., 0., -1.]).off(clips::GUARD);
                rest.mix(&guard, ease(t, 0., 4.) * (1. - ease(t, 44., 56.)))
            }
            _ => rest,
        }
    }
    pub fn pose(&mut self, now: f64, hand: Hand) -> Pose {
        if hand == Hand::Main
            && let Some((delay, run, fall)) = self.queued
        {
            self.attack(now, delay, run, fall);
        }
        if hand == Hand::Main {
            self.knock(now);
        }
        let using = self.using.filter(|u| u.hand == hand);
        let Some(held) = self.held(hand).cloned() else {
            return Pose::new(ZERO, Y, Z);
        };
        let rest = self.rest(now, hand, &held);
        match &mut self.tracks[index(hand)] {
            Some(track) => {
                let pose = track.pose(now, &rest, using.as_ref());
                track.whip.put(&pose, 1. - self.stiff)
            }
            None => rest,
        }
    }
    /// What blows and strokes that land do to the hand.
    fn knock(&mut self, now: f64) {
        let strokes = self.tracks[0].as_ref().map_or(0, |t| t.strokes(now));
        let mut by = 0.;
        if strokes > std::mem::replace(&mut self.strokes, strokes) {
            by = 0.012 * self.kind(Hand::Main).weight();
        }
        if let Some((_, weight)) = self.lands.take_if(|(at, _)| now >= *at) {
            by = 0.026 * weight;
        }
        if by > 0. {
            self.jolt.step(now);
            self.jolt.recoil[1].speed += 0.4 * by;
            self.jolt.recoil[2].speed += by;
        }
    }
    /// Pitch, yaw and roll that the main hand gives the camera, in degrees.
    /// A hand that is no longer drawn, as in the middle of a blow, gives none, and
    /// neither does one that another mod draws.
    pub fn kick(&self, now: f64) -> V3 {
        let inside = self.drawn.iter().any(|t| now - t < 2.);
        let seen = if inside { self.drawn[0] } else { self.seen };
        self.tracks[0]
            .as_ref()
            .filter(|_| now - seen < 2.)
            .map_or(ZERO, |t| t.last.kick)
    }
}

/// Follows the work of this player.
pub fn tick(host: &mut dyn ClientHost, attacking: bool) {
    let now = now(0.);
    if now % 200. == 0.
        && let Some(actors) = actors().as_mut()
    {
        actors.retain(|id, a| *id == SELF || now - a.seen < 200.);
    }
    let (blocked, charging) = listen(host);
    let at_block = matches!(host.crosshair_target(), Some(CrosshairTarget::Block { .. }));
    let attacking = attacking && host.local_item_use().is_none();
    let delay = host.local_attack_strength_delay().unwrap_or(12.);
    let slot = host.local_selected_slot();
    with(SELF, |a| {
        a.pick(now, slot);
        if blocked && a.using.is_some_and(|u| u.animation == UseAnimation::Block) {
            a.block(now);
        }
        a.charge(now, charging);
        if attacking && at_block {
            a.worked = now;
            if a.kind(Hand::Main).fights() {
                return a.press(now, delay);
            }
        }
        // Between two blocks the tool keeps its rhythm.
        a.work(now, attacking && now - a.worked < 5.)
    });
}
/// Sounds that tell what happens to this player, and where they were played.
static HEARD: Mutex<Vec<(Cue, V3)>> = Mutex::new(Vec::new());
#[derive(Clone, Copy, PartialEq)]
enum Cue {
    /// A shield stops a blow.
    Blocked,
    /// A crystal gathers its power.
    Charging,
}

pub fn heard(sound: &SoundPlay) {
    let id = &sound.identifier;
    let cue = if id.ends_with("item.shield.block") {
        Cue::Blocked
    } else if id.ends_with("block.amethyst_block.hit") {
        Cue::Charging
    } else {
        return;
    };
    let mut all = HEARD.lock().unwrap_or_else(PoisonError::into_inner);
    if all.len() < 16 {
        all.push((cue, sound.position.map(|v| v as f32)));
    }
}
/// Whether a shield of this player stopped a blow, and whether a crystal is charging.
fn listen(host: &dyn ClientHost) -> (bool, bool) {
    let all = std::mem::take(&mut *HEARD.lock().unwrap_or_else(PoisonError::into_inner));
    if all.is_empty() {
        return (false, false);
    }
    let Some(at) = host.local_player().and_then(|p| p.entity().position(host)) else {
        return (false, false);
    };
    let near = |cue: Cue, far: f32| {
        all.iter()
            .any(|(c, p)| *c == cue && length(sub(at.map(|v| v as f32), *p)) < far)
    };
    (near(Cue::Blocked, 2.), near(Cue::Charging, 0.8))
}
/// The server tells of a blow to a player.
pub fn hit(host: &dyn ClientHost, e: &ClientLivingHurtEvent) {
    let id = e.entity.id();
    let own = host.local_player().map(|p| p.entity().id()) == Some(id);
    let id = if own { SELF } else { id };
    let at = |e: EntityRef| e.position(host);
    let way = e
        .direct_entity
        .or(e.causing_entity)
        .and_then(|from| Some((at(from)?, at(e.entity)?)))
        .map(|(from, to)| {
            let [x, _, z] = unit(
                [(to[0] - from[0]) as f32, 0., (to[2] - from[2]) as f32],
                ZERO,
            );
            [x, z]
        });
    if let Some(a) = actors().as_mut().and_then(|all| all.get_mut(&id)) {
        a.hurt(now(0.), way);
    }
}

/// This player clicked to attack. On a block a tool starts to work at once,
/// also when that breaks the block. A weapon cuts.
pub fn strike(host: &dyn ClientHost) {
    let Some(player) = host.local_player().map(|p| p.entity()) else {
        return;
    };
    let at_block = matches!(host.crosshair_target(), Some(CrosshairTarget::Block { .. }));
    if at_block && !with(SELF, |a| a.kind(Hand::Main).fights()) {
        return with(SELF, |a| {
            a.worked = now(0.);
            a.work(now(0.), true)
        });
    }
    let delay = host.local_attack_strength_delay().unwrap_or(12.);
    let falls =
        !host.local_is_on_ground() && player.velocity(host).is_some_and(|[_, y, _]| y < -0.1);
    let runs = player.is_sprinting(host) == Some(true);
    with(SELF, |a| {
        a.attack(now(0.), delay, runs && !at_block, falls && !at_block)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kind::tests::example;

    fn ready(kind: Kind) -> Actor {
        let mut a = Actor {
            acted: [-100.; 2],
            struck: -100.,
            ..Actor::default()
        };
        a.show(0., Hand::Main, example(kind));
        a.show(0., Hand::Off, example(Kind::Empty));
        a
    }
    /// The longest jump of the fist between two frames, ten to a tick.
    fn walk(a: &mut Actor, from: f64, to: f64) -> f32 {
        let (mut t, mut last, mut most) = (from, a.pose(from, Hand::Main), 0_f32);
        while t < to {
            t += 0.1;
            let pose = a.pose(t, Hand::Main);
            most = most.max(length(sub(pose.at, last.at)));
            // The tool never turns by more than 25 degrees at once.
            assert!(dot(pose.tip, last.tip) > 0.9, "the tool flips at {t}");
            assert!(dot(pose.edge, last.edge) > 0.9, "the edge flips at {t}");
            last = pose;
        }
        most
    }

    #[test]
    fn blows_chain_without_a_jump_and_come_to_rest() {
        let mut a = ready(Kind::Sword);
        let rest = a.pose(0., Hand::Main);
        for i in 0..5 {
            a.attack(f64::from(i) * 7., 12.5, false, false);
            assert!(walk(&mut a, f64::from(i) * 7., f64::from(i + 1) * 7.) < 0.12);
        }
        assert_eq!(a.chain, 5);
        walk(&mut a, 35., 60.);
        assert!(length(sub(a.pose(60., Hand::Main).at, rest.at)) < 1e-3);
        a.attack(80., 12.5, false, false);
        assert_eq!(a.chain, 1);
    }
    #[test]
    fn a_new_move_takes_over_the_speed_of_the_hand() {
        // A click in the middle of a stroke, wherever the hand is by then.
        for start in [21., 22., 23.5, 25., 27.] {
            let mut a = ready(Kind::Axe);
            a.work(0., true);
            let at = |a: &mut Actor, t: f64| a.pose(t, Hand::Main).at;
            for i in 0..200 {
                at(&mut a, start - 2. + f64::from(i) * 0.01);
            }
            let (p, q) = (at(&mut a, start - 0.01), at(&mut a, start));
            a.attack(start, 20., false, false);
            let r = at(&mut a, start + 0.01);
            let turn = length(sub(sub(r, q), sub(q, p))) * 100.;
            assert!(turn < 0.06, "{start}: the speed jumps by {turn}");
        }
    }
    #[test]
    fn hasty_clicks_and_changes_of_mind_stay_smooth() {
        for kind in [Kind::Sword, Kind::Axe, Kind::Mace, Kind::Spear, Kind::Empty] {
            for gap in [1., 2.5, 4., 5.5, 9.] {
                let mut a = ready(kind);
                for i in 0..12 {
                    let t = f64::from(i) * gap;
                    match i % 4 {
                        3 => a.work(t, i % 8 == 3),
                        2 => a.reach(t, Hand::Main),
                        _ => a.attack(t, 12.5, i % 5 == 0, i % 7 == 0),
                    }
                    a.connect(t);
                    assert!(walk(&mut a, t, t + gap) < 0.14, "{kind:?} every {gap}");
                }
            }
        }
    }
    #[test]
    fn a_heavy_tool_swings_past_and_settles() {
        let past = |kind| {
            let mut a = ready(kind);
            let rest = a.pose(0., Hand::Main);
            a.tracks[0]
                .as_mut()
                .unwrap()
                .play(0., &clips::CHOP_DOWN, 1.);
            walk(&mut a, 0., 14.);
            let mut most = 0_f32;
            for i in 0..80 {
                let p = a.pose(14. + f64::from(i) * 0.1, Hand::Main);
                most = most.max(length(sub(p.tip, rest.tip)));
            }
            walk(&mut a, 22., 60.);
            let end = a.pose(60., Hand::Main);
            assert!(length(sub(end.tip, rest.tip)) < 2e-3, "{kind:?}");
            most
        };
        let (mace, sword) = (past(Kind::Mace), past(Kind::Sword));
        assert!(mace > sword && mace < 0.3, "{mace} {sword}");
    }
    #[test]
    fn a_hidden_hand_leaves_the_camera_alone() {
        let mut a = ready(Kind::Mace);
        let mace = a.held(Hand::Main).unwrap().clone();
        a.attack(20., 12., false, false);
        let mut t = 20.;
        while a.kick(t) == ZERO {
            t += 0.2;
            assert!(t < 60., "a mace never shakes the view");
            a.show(t, Hand::Main, mace.clone());
            a.pose(t, Hand::Main);
        }
        assert_eq!(a.kick(t + 3.), ZERO);
    }
    #[test]
    fn fast_clicks_wait_for_the_strike() {
        let mut a = ready(Kind::Axe);
        for i in 0..4 {
            a.attack(f64::from(i), 20., false, false);
        }
        assert_eq!(a.chain, 1);
    }
    #[test]
    fn an_early_click_is_kept_for_the_next_blow() {
        let mut a = ready(Kind::Sword);
        a.attack(0., 12.5, false, false);
        a.attack(3., 12.5, false, false);
        assert_eq!(a.chain, 1);
        walk(&mut a, 3., 8.);
        assert_eq!((a.chain, a.queued), (2, None));
        walk(&mut a, 8., 40.);
        assert_eq!(a.chain, 2);
    }
    #[test]
    fn a_held_sword_cuts_at_the_pace_of_its_strength() {
        let mut a = ready(Kind::Sword);
        a.attack(0., 12.5, false, false);
        for t in 1..=40 {
            a.press(f64::from(t), 12.5);
            a.pose(f64::from(t), Hand::Main);
        }
        assert_eq!(a.chain, 4);
        assert!(!a.swung(40.5, Hand::Main, 0.1));
    }
    #[test]
    fn the_games_swing_starts_only_what_no_click_did() {
        let mut a = ready(Kind::Block);
        assert!(a.swung(10., Hand::Main, 0.1));
        a.reach(10., Hand::Main);
        assert!(!a.swung(10.5, Hand::Main, 0.2));
        assert!(!a.swung(20., Hand::Main, 0.));
        a.attack(30., 5., false, false);
        assert!(!a.swung(31., Hand::Main, 0.1));
    }
    #[test]
    fn work_lasts_while_the_block_does() {
        let mut a = ready(Kind::Pickaxe);
        a.work(0., true);
        assert!(walk(&mut a, 0., 30.) < 0.12);
        assert!(matches!(a.tracks[0].as_ref().unwrap().mode, Mode::Work(_)));
        a.work(30., false);
        assert!(walk(&mut a, 30., 40.) < 0.12);
        assert!(matches!(a.tracks[0].as_ref().unwrap().mode, Mode::Rest));
    }
    #[test]
    fn a_drawn_bow_pulls_the_string_and_lets_go() {
        let mut a = ready(Kind::Bow);
        let using = |ticks| Using {
            hand: Hand::Main,
            animation: UseAnimation::Bow,
            ticks,
            total: 72000.,
        };
        a.using(0., Some(using(0.)));
        a.using(6., Some(using(6.)));
        let early = a.pose(6., Hand::Main).off[2];
        a.using(20., Some(using(20.)));
        assert!(a.pose(20., Hand::Main).off[2] > early + 0.1);
        a.using(21., None);
        assert!(walk(&mut a, 21., 33.) < 0.12);
        assert_eq!(a.pose(33., Hand::Main).off, clips::AWAY);
    }
    #[test]
    fn a_thrown_trident_leaves_the_hand_in_its_move() {
        let mut a = ready(Kind::Trident);
        let using = Using {
            hand: Hand::Main,
            animation: UseAnimation::Trident,
            ticks: 12.,
            total: 72000.,
        };
        a.using(0., Some(using));
        a.pose(12., Hand::Main);
        a.using(12., None);
        assert!(a.uses_up(13., Hand::Main, Kind::Empty));
        a.show(13., Hand::Main, example(Kind::Empty));
        assert!(walk(&mut a, 13., 25.) < 0.12);
    }
    #[test]
    fn a_bucket_is_poured_out_unless_another_slot_is_picked() {
        for picks in [false, true] {
            let mut a = ready(Kind::Bucket);
            a.pick(0., Some(1));
            a.reach(20., Hand::Main);
            if picks {
                a.pick(21., Some(2));
            }
            assert_eq!(a.uses_up(22., Hand::Main, Kind::Thing), !picks);
        }
    }
    #[test]
    fn a_blow_that_connects_sticks_and_then_goes_on() {
        let mut ends = [0.; 2];
        for (end, connects) in ends.iter_mut().zip([false, true]) {
            let mut a = ready(Kind::Axe);
            a.attack(0., 20., false, false);
            if connects {
                a.connect(0.);
            }
            assert!(walk(&mut a, 0., 60.) < 0.12);
            a.attack(100., 20., false, false);
            if connects {
                a.connect(100.);
            }
            while a.active() {
                *end += 0.1;
                a.pose(100. + *end, Hand::Main);
            }
        }
        assert!((ends[1] - ends[0] - 0.88 * 2.2).abs() < 0.3, "{ends:?}");
    }
    #[test]
    fn a_blow_from_the_north_pushes_south_whoever_looks_where() {
        // Yaw 0 looks south, 180 north and 90 west.
        for (yaw, way) in [
            (0., [0., 0., -1.]),
            (180., [0., 0., 1.]),
            (90., [-1., 0., 0.]),
        ] {
            let mut a = ready(Kind::Empty);
            a.hurt(10., Some([0., 1.]));
            let mut felt = a.jolt.felt(11., yaw);
            felt[1] = 0.;
            assert!(dot(unit(felt, Y), way) > 0.99, "{yaw}: {felt:?}");
        }
    }
    #[test]
    fn an_item_goes_where_the_next_one_comes_from() {
        let mut a = ready(Kind::Sword);
        let rest = a.pose(5., Hand::Main);
        assert_eq!(a.put_away(5., Hand::Main, false, &rest), rest);
        assert!(length(sub(a.put_away(5., Hand::Main, true, &rest).at, rest.at)) < 1e-4);
        let gone = a.put_away(7.3, Hand::Main, true, &rest);
        a.show(7.3, Hand::Main, example(Kind::Axe));
        assert!(length(sub(gone.at, a.pose(7.3, Hand::Main).at)) < 0.01);
    }
    #[test]
    fn a_hand_that_another_mod_drew_takes_the_next_item() {
        let mut a = ready(Kind::Sword);
        a.pick(0., Some(1));
        assert!(!a.returns(1., Hand::Main));
        // The rod of another mod is drawn there for a while, then the sword comes back.
        a.pick(40., Some(2));
        a.pick(60., Some(1));
        assert!(a.returns(63., Hand::Main));
        a.draw_again(63., Hand::Main);
        assert!(a.pose(63.1, Hand::Main).at[1] < -0.9);
        // Back from the third person the sword simply is there.
        a.pose(90., Hand::Main);
        assert!(a.returns(120., Hand::Main));
        a.draw_again(120., Hand::Main);
        assert!(a.pose(120.1, Hand::Main).at[1] > -0.6);
    }
    #[test]
    fn a_gesture_runs_to_its_end() {
        let mut a = ready(Kind::Thing);
        a.pick(-20., Some(1));
        a.gesture(10., Hand::Main, &clips::WHISTLE);
        assert_eq!(a.blows(10., Hand::Main), 0.);
        assert!(!a.swung(14., Hand::Main, 0.2));
        a.reach(15., Hand::Main);
        assert_eq!(a.blows(18., Hand::Main), 1.);
        assert!(walk(&mut a, 10., 40.) < 0.12);
        assert!(!a.active());
    }
    #[test]
    fn what_is_given_away_leaves_the_hand_when_it_is_stretched_out() {
        let mut a = ready(Kind::Thing);
        a.pick(-20., Some(1));
        a.gesture(10., Hand::Main, &clips::OFFER);
        assert!(a.gives(12., Hand::Main) && !a.gives(17., Hand::Main));
        assert!(a.uses_up(17., Hand::Main, Kind::Empty));
        a.pick(12., Some(2));
        assert!(!a.gives(13., Hand::Main));
    }
    #[test]
    fn the_last_flare_is_thrown_though_it_is_gone() {
        for (after, clip) in [(2., &clips::THROW), (30., &clips::TOUCH)] {
            let mut a = ready(Kind::Thrown);
            a.uses(20.);
            a.show(20. + after, Hand::Main, example(Kind::Empty));
            a.reach(20. + after, Hand::Main);
            let mode = a.tracks[0].as_ref().unwrap().mode;
            assert!(matches!(mode, Mode::Move(c, _) if std::ptr::eq(c, clip)));
        }
    }
    #[test]
    fn a_crystal_stays_up_until_it_falls_silent() {
        let mut a = ready(Kind::Crystal);
        a.reach(0., Hand::Main);
        for t in 1..=100 {
            let t = f64::from(t);
            a.charge(t, t < 60. && t % 20. == 5.);
            a.work(t, false);
            assert!(walk(&mut a, t, t + 1.) < 0.12);
            if (20. ..60.).contains(&t) {
                assert!(a.pose(t + 1., Hand::Main).at[1] > -0.27, "{t}");
            }
        }
        assert!(!a.active());
        let mut a = ready(Kind::Sword);
        a.charge(5., true);
        assert!(!a.active());
    }
    #[test]
    fn a_new_item_comes_up_from_below() {
        let mut a = ready(Kind::Sword);
        a.show(5., Hand::Main, example(Kind::Axe));
        assert!(a.pose(5.1, Hand::Main).at[1] < -0.9);
        assert!(a.pose(30., Hand::Main).at[1] > -0.6);
    }
}
