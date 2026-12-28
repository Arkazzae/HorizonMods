//! What the hands of each player are doing: which move runs, since when, and
//! from which pose it took over. Time is in ticks.
use crate::body::Gait;
use crate::clips::{self, Clip, Pose};
use crate::kind::{Held, Kind};
use crate::math::*;
use mod_api::*;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The player of this window. Others go by their entity id.
pub const SELF: u32 = u32::MAX;

static TICKS: AtomicU64 = AtomicU64::new(0);
static ACTORS: Mutex<Option<HashMap<u32, Actor>>> = Mutex::new(None);

pub fn now(partial: f32) -> f64 {
    TICKS.load(Relaxed) as f64 + f64::from(partial)
}
fn actors() -> MutexGuard<'static, Option<HashMap<u32, Actor>>> {
    ACTORS.lock().unwrap_or_else(PoisonError::into_inner)
}
pub fn clear() {
    *actors() = None;
}
pub fn with<T>(id: u32, f: impl FnOnce(&mut Actor) -> T) -> T {
    let mut actors = actors();
    f(actors.get_or_insert_default().entry(id).or_default())
}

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

struct Track {
    held: Arc<Held>,
    mode: Mode,
    since: f64,
    join: f32,
    from: Pose,
    last: Pose,
    /// The progress of the game's own swing when it was last looked at.
    swing: f32,
    /// For how many ticks the blow sticks in what it hit.
    bite: f32,
}
/// When a blow lands, as a part of its clip.
const CONTACT: f32 = 0.3;

impl Track {
    fn start(&mut self, now: f64, mode: Mode, join: f32) {
        self.from = self.last;
        self.mode = mode;
        self.since = now;
        self.join = join;
        self.bite = 0.;
    }
    fn play(&mut self, now: f64, clip: &'static Clip, pace: f32) {
        self.start(now, Mode::Move(clip, clip.ticks * pace), clip.join)
    }
    /// Whether a blow or a use has not got as far as `part` yet.
    fn busy(&self, now: f64, part: f32) -> bool {
        matches!(self.mode, Mode::Move(clip, ticks)
            if !std::ptr::eq(clip, &clips::DRAW) && !std::ptr::eq(clip, &clips::INSPECT)
                && now - self.since < f64::from(ticks * part + self.bite))
    }
    /// The time in a clip, which nearly stands still while the blow bites.
    fn clock(&self, t: f32, ticks: f32) -> f32 {
        let stuck = (t - CONTACT * ticks).clamp(0., self.bite);
        t - 0.88 * stuck
    }
    fn pose(&mut self, now: f64, rest: &Pose, using: Option<&Using>) -> Pose {
        let mut t = (now - self.since) as f32;
        if let Mode::Move(_, ticks) = self.mode
            && self.clock(t, ticks) >= ticks
        {
            (self.mode, self.join, t) = (Mode::Rest, 0., 0.);
        }
        let aim = match self.mode {
            Mode::Rest => *rest,
            Mode::Move(clip, ticks) => clip.sample(self.clock(t, ticks) / ticks, rest),
            Mode::Work(clip) => clip.sample(t / clip.ticks, rest),
            Mode::Hold(_) => using.and_then(|u| u.pose(&self.held)).unwrap_or(self.last),
        };
        self.last = if t < self.join {
            self.from.mix(&aim, ease(t, 0., self.join))
        } else {
            aim
        };
        self.last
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
    /// When this player last worked on a block.
    worked: f64,
    /// When fists last fought.
    fought: Option<f64>,
    seen: f64,
    /// How far a mace is raised for the blow at the end of a fall.
    pub raise: f32,
    pub gait: Gait,
    pub jolt: Jolt,
    /// The slot in the main hand, if known, and when it was last changed.
    slot: Option<u8>,
    picked: f64,
    /// When the hands of the first person were last drawn.
    pub drawn: f64,
    /// When each hand last used something, to the end if it takes time.
    released: [f64; 2],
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
    /// The player clicked to use what a hand holds, which may turn into something else.
    pub fn uses(&mut self, now: f64) {
        self.released = [now; 2];
    }
    /// Whether a hand turns what it holds into `kind` by using it, as with a
    /// bucket that is poured out, and goes on with its move.
    pub fn uses_up(&self, now: f64, hand: Hand, kind: Kind) -> bool {
        let i = index(hand);
        let Some(track) = &self.tracks[i] else {
            return false;
        };
        let kept = hand == Hand::Off || self.slot.is_some() && now - self.picked > 8.;
        let last = kind == Kind::Empty;
        match track.mode {
            Mode::Hold(_) => kept || last,
            Mode::Move(clip, _) if std::ptr::eq(clip, track.held.kind.using()) => {
                (kept || last || kind == track.held.kind) && track.busy(now, 0.9)
            }
            Mode::Move(..) => last && track.busy(now, 0.7),
            _ => kept && now - self.released[i] < 8.,
        }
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
                    t.play(now, &clips::DRAW, 1.);
                    t.from = clips::DRAW.sample(0., &t.held.rest);
                }
            }
            None => {
                *track = Some(Track {
                    mode: Mode::Rest,
                    since: now,
                    join: 0.,
                    from: held.rest,
                    last: held.rest,
                    held,
                    swing: 0.,
                    bite: 0.,
                })
            }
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
        self.queued = None;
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
        track.play(now, clip, (0.8 * delay / clip.ticks).clamp(0.8, 1.25));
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
            && matches!(track.mode, Mode::Move(..))
        {
            track.bite = weight;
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
        self.acted[index(hand)] = now;
        let kind = self.kind(hand);
        if let Some(track) = &mut self.tracks[index(hand)] {
            track.play(now, kind.using(), 1.);
        }
    }
    /// Starts or ends the steady strokes of work on a block.
    pub fn work(&mut self, now: f64, on: bool) {
        let kind = self.kind(Hand::Main);
        let Some(track) = &mut self.tracks[0] else {
            return;
        };
        match track.mode {
            Mode::Work(_) if on => self.acted[0] = now,
            Mode::Work(_) if now - track.since > 5. => track.start(now, Mode::Rest, 5.),
            Mode::Hold(_) => {}
            _ if on && !track.busy(now, 0.4) => {
                self.acted[0] = now;
                let clip = kind.mine();
                track.start(now, Mode::Work(clip), clip.join);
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
        starts && now - self.acted[i] > 3. && !matches!(track.mode, Mode::Work(_) | Mode::Hold(_))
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
            Kind::Block | Kind::Bucket | Kind::Thrown | Kind::Igniter | Kind::Thing => {
                self.reach(now, Hand::Main)
            }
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
        let using = self.using.filter(|u| u.hand == hand);
        let Some(held) = self.held(hand).cloned() else {
            return Pose::new(ZERO, Y, Z);
        };
        let rest = self.rest(now, hand, &held);
        match &mut self.tracks[index(hand)] {
            Some(track) => track.pose(now, &rest, using.as_ref()),
            None => rest,
        }
    }
    /// Pitch, yaw and roll that the main hand gives the camera, in degrees.
    /// A hand that is no longer drawn, as in the middle of a blow, gives none.
    pub fn kick(&self, now: f64) -> V3 {
        self.tracks[0]
            .as_ref()
            .filter(|_| now - self.seen < 2.)
            .map_or(ZERO, |t| t.last.kick)
    }
}

/// Counts a tick and follows the work of this player.
pub fn tick(host: &mut dyn ClientHost, attacking: bool) {
    if host.is_paused() {
        return;
    }
    let now = TICKS.fetch_add(1, Relaxed) as f64 + 1.;
    if now % 200. == 0.
        && let Some(actors) = actors().as_mut()
    {
        actors.retain(|id, a| *id == SELF || now - a.seen < 200.);
    }
    blocked(host, now);
    let at_block = matches!(host.crosshair_target(), Some(CrosshairTarget::Block { .. }));
    let attacking = attacking && host.local_item_use().is_none();
    let delay = host.local_attack_strength_delay().unwrap_or(12.);
    with(SELF, |a| {
        if attacking && at_block {
            a.worked = now;
            if a.kind(Hand::Main).fights() {
                return a.press(now, delay);
            }
        }
        // Between two blocks the tool keeps its rhythm.
        a.work(now, attacking && now - a.worked < 5.)
    });
    if host.consume_click("betterperspective", "inspect") {
        with(SELF, |a| a.inspect(now));
    }
}
/// What the game plays when a shield stops a blow, and where.
static BLOCKED: Mutex<Option<V3>> = Mutex::new(None);

pub fn heard(sound: &SoundPlay) {
    if sound.identifier.ends_with("item.shield.block") {
        let at = sound.position.map(|v| v as f32);
        *BLOCKED.lock().unwrap_or_else(PoisonError::into_inner) = Some(at);
    }
}
fn blocked(host: &dyn ClientHost, now: f64) {
    let Some(at) = BLOCKED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    else {
        return;
    };
    let near = host
        .local_player()
        .and_then(|p| p.entity().position(host))
        .is_some_and(|p| length(sub(p.map(|v| v as f32), at)) < 2.);
    if near {
        with(SELF, |a| {
            if a.using.is_some_and(|u| u.animation == UseAnimation::Block) {
                a.block(now)
            }
        })
    }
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
        let (mut t, mut last, mut most) = (from, a.pose(from, Hand::Main).at, 0_f32);
        while t < to {
            t += 0.1;
            let at = a.pose(t, Hand::Main).at;
            most = most.max(length(sub(at, last)));
            last = at;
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
    fn a_new_item_comes_up_from_below() {
        let mut a = ready(Kind::Sword);
        a.show(5., Hand::Main, example(Kind::Axe));
        assert!(a.pose(5.1, Hand::Main).at[1] < -0.9);
        assert!(a.pose(30., Hand::Main).at[1] > -0.6);
    }
}
