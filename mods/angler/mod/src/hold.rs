//! The rods in the own player's hands. A rod bends with whatever is on the line, its reel turns with the other hand on
//! the crank, and the bobber swings from the tip until it is thrown.
use crate::{
    MOD_ID, arm_pose,
    carry::{Body, Swap, Sway},
    catalog::POLES,
    client::{self, Pull},
    gear, line,
    rod::{self, Bent, GRIP, LINK, LINKS, Moment, Pose, REEL, SCALE, Spot, Whip, place},
};
use mod_api::*;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

const X: Spot = [1., 0., 0.];
const Y: Spot = [0., 1., 0.];
const Z: Spot = [0., 0., 1.];
const RODS: usize = POLES.len();
/// The basic rod is one shaft, cut into links of its own.
const BASIC: usize = 6;
/// The size of the bobber and its turn about the line, as in design/game.mjs.
const FLOAT: f32 = 0.51;
const YAW: f32 = 76.;
/// Degrees the crank turns in a tick while the line is wound in, and the spool when a fish takes line.
const WINDS: f32 = 38.;
const RUNS: f32 = 95.;
/// Turns of the spool for one of the crank.
const GEAR: f32 = 2.6;
/// Ticks the hand stays on the crank after the line was pulled in.
const STAYS: u32 = 12;
/// The colour of a line that is about to snap.
const STRAINED: [f32; 3] = [176., 34., 30.];

const BODY: [&str; 5] = ["butt", "reel", "spool", "crank", "crank_left"];
const CHAIN: [&str; LINKS] = [
    "thick_eye",
    "thick",
    "thin_eye",
    "thin",
    "thin_eye",
    "thin",
    "thin_eye",
    "tip",
];
#[derive(Clone, Copy)]
struct Parts {
    body: [ModelRef; BODY.len()],
    links: [ModelRef; LINKS],
    float: ModelRef,
}
struct Models {
    rods: [Parts; RODS],
    line: ModelRef,
}
/// The Handcrafted resource pack brings the parts that move. Without it the game holds a flat rod as it holds its own.
static MOVES: AtomicBool = AtomicBool::new(false);
pub fn moves() -> bool {
    MOVES.load(Ordering::Relaxed)
}
/// Better Perspective puts away what the hand held before a rod.
static HELPED: AtomicBool = AtomicBool::new(false);
static MODELS: Mutex<Option<Models>> = Mutex::new(None);
static ARMS: Mutex<Option<(bool, [ModelPart; 2])>> = Mutex::new(None);

fn body(rod: usize, part: usize) -> String {
    format!("rod_{rod}_{}", BODY[part])
}
fn link(rod: usize, i: usize) -> String {
    if rod == BASIC {
        format!("rod_{rod}_link_{i}")
    } else {
        format!("rod_{rod}_{}", CHAIN[i])
    }
}
fn float(rod: usize) -> String {
    format!("float_{rod}")
}
fn path(name: &str) -> String {
    format!("{MOD_ID}:gear/{name}")
}
pub fn declare(e: &mut StandaloneModelsEvent<'_>) {
    let mut names = vec!["rod_line".to_owned()];
    for rod in 0..RODS {
        names.extend((0..BODY.len()).map(|i| body(rod, i)));
        names.extend((0..LINKS).map(|i| link(rod, i)));
        names.push(float(rod));
    }
    names.sort();
    names.dedup();
    e.models.extend(names.iter().map(|name| path(name)))
}
pub fn load(h: &dyn ClientHost) {
    HELPED.store(crate::carry::perspective_active(h), Ordering::Relaxed);
    let assets = h.render_assets();
    let get = |name: String| assets.model(&Identifier::parse(&path(&name)).ok()?).ok();
    fn all<T, const N: usize>(get: impl Fn(usize) -> Option<T>) -> Option<[T; N]> {
        (0..N).map(get).collect::<Option<Vec<_>>>()?.try_into().ok()
    }
    let rods = all(|rod| {
        Some(Parts {
            body: all(|i| get(body(rod, i)))?,
            links: all(|i| get(link(rod, i)))?,
            float: get(float(rod))?,
        })
    });
    let models = rods.zip(get("rod_line".into()));
    MOVES.store(models.is_some(), Ordering::Relaxed);
    *MODELS.lock().unwrap() = models.map(|(rods, line)| Models { rods, line });
    *ARMS.lock().unwrap() = None
}

/// Ticks in which the server lets the player who threw the line swing the arm.
static THROWN: AtomicU32 = AtomicU32::new(0);
/// The rod throws in its own way here, so the swing that the server sends for it is left out.
pub fn thrown() {
    if moves() {
        THROWN.store(20, Ordering::Relaxed)
    }
}
struct Throws;
#[mod_api::horizon_part]
impl ItemPart for Throws {
    fn on_entity_swing(&self, side: HostSide<'_>, _: &mut OnEntitySwingEvent<'_>) -> Flow {
        match side {
            HostSide::Client(_) if THROWN.swap(0, Ordering::Relaxed) > 0 => Flow::Cancel,
            _ => Flow::Continue,
        }
    }
}
pub fn register(r: &mut dyn Registrar) {
    for pole in &POLES {
        let key = r.item_key(pole.id);
        r.item_part(key, Throws)
    }
}

/// What hangs from the tip. Angles in degrees: its lower end ahead, and to the right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pendulum {
    angle: [f32; 2],
    speed: [f32; 2],
}
impl Pendulum {
    const PULL: f32 = 20.;
    const LONG: f32 = 0.42;
    const CALM: f32 = 2.1;
    const MOST: f32 = 75.;
    /// One tick. `push` is how the tip speeds up, ahead and to the right, in blocks per second squared.
    /// What hangs from it stays behind.
    fn step(&mut self, push: [f32; 2]) {
        const PARTS: u8 = 4;
        const DT: f32 = 0.05 / PARTS as f32;
        for i in 0..2 {
            let push = push[i].clamp(-60., 60.);
            for _ in 0..PARTS {
                let (sin, cos) = self.angle[i].to_radians().sin_cos();
                let turn = (-Self::PULL * sin - push * cos) / Self::LONG;
                self.speed[i] += (turn.to_degrees() - Self::CALM * self.speed[i]) * DT;
                self.angle[i] += self.speed[i] * DT;
            }
            if self.angle[i].abs() > Self::MOST {
                // It knocks against the rod.
                self.angle[i] = self.angle[i].clamp(-Self::MOST, Self::MOST);
                self.speed[i] *= -0.3;
            }
        }
    }
}

/// A value a tick ago and now.
#[derive(Clone, Copy, Default)]
struct Pair([f32; 2]);
impl Pair {
    fn at(self, partial: f32) -> f32 {
        self.0[0] + (self.0[1] - self.0[0]) * partial
    }
    fn towards(&mut self, goal: f32, step: f32) {
        self.0 = [self.0[1], self.0[1] + (goal - self.0[1]).clamp(-step, step)]
    }
    /// Adds to a turn, and keeps the numbers small.
    fn turns(&mut self, by: f32) {
        let from = self.0[1].rem_euclid(360.);
        self.0 = [from, from + by]
    }
}

#[derive(Default)]
struct State {
    now: u32,
    /// The rod in each hand, and how its bobber hung in the last two ticks.
    hands: [(Option<usize>, [Pendulum; 2]); 2],
    /// The rods that are seen, which leave the hands and come into them, and whether they shine.
    seen: [Swap<usize>; 2],
    shines: [bool; 2],
    sway: Sway,
    at: Option<[f64; 3]>,
    velocity: [f64; 3],
    /// The view as the hand follows it, in degrees.
    yaw: Option<f32>,
    /// The line of the rod in the main hand.
    out: bool,
    fought: bool,
    bit: bool,
    cast: Option<u32>,
    pulled: Option<u32>,
    whip: [Whip; 2],
    crank: Pair,
    spool: Pair,
    /// The other hand on the crank, 0 to 1.
    reels: Pair,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);
pub fn reset() {
    *STATE.lock().unwrap() = None
}
fn index(hand: Hand) -> usize {
    usize::from(hand != Hand::Main)
}

/// The push on the tip from how the player moved and turned in a tick: ahead and to the right.
fn push(faster: [f64; 3], yaw: f32, turned: f32) -> [f32; 2] {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let ahead = -faster[0] * sin + faster[2] * cos + faster[1].clamp(-60., 60.) * 0.1;
    let right = -faster[0] * cos - faster[2] * sin + f64::from(turned) * 1.6;
    [ahead as f32, right as f32]
}

/// Once per tick of the own player.
pub fn tick(h: &dyn ClientHost, player: PlayerRef) {
    let _ = THROWN.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
    let entity = player.entity();
    let (Some(at), Some([yaw, _])) = (entity.position(h), entity.rotation(h)) else {
        return;
    };
    let out = client::line_out(h);
    let pull = client::pull();
    let mut guard = STATE.lock().unwrap();
    let s = guard.get_or_insert_default();
    s.now = s.now.wrapping_add(1);
    let was = s.at.replace(at).unwrap_or(at);
    let velocity: [f64; 3] = std::array::from_fn(|i| (at[i] - was[i]) * 20.);
    // A teleport is not a push.
    let jumped = velocity.iter().any(|v| v.abs() > 80.);
    let velocity = if jumped { [0.; 3] } else { velocity };
    let faster = if jumped {
        [0.; 3]
    } else {
        std::array::from_fn(|i| (velocity[i] - s.velocity[i]) * 20.)
    };
    s.velocity = velocity;
    let old = s.yaw.unwrap_or(yaw);
    let turned = 0.5 * line::delta(yaw, old);
    s.yaw = Some(old + turned);
    let push = push(faster, yaw, turned);
    for (i, slot) in [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .enumerate()
    {
        let rod = LivingRef::new(entity)
            .equipment(h, slot)
            .and_then(|s| gear::rod(&s.item().id(h).to_string()));
        if s.hands[i].0 != rod {
            s.hands[i].0 = rod;
            if rod.is_some() {
                // The bobber still swings when the rod comes up.
                s.hands[i].1[1].speed = [130., 40.];
            }
            if i == 0 {
                (s.out, s.fought, s.bit) = (false, false, false);
                (s.cast, s.pulled) = (None, None);
                (s.whip, s.reels) = Default::default();
                s.whip[1].jerks(3.);
            }
        }
    }
    s.reel(out && s.hands[0].0.is_some(), pull);
    for (_, swing) in &mut s.hands {
        swing[0] = swing[1];
        swing[1].step(push);
    }
}
impl State {
    /// What the line does to the rod in the main hand in a tick.
    fn reel(&mut self, out: bool, pull: Pull) {
        let now = self.now;
        let whip = &mut self.whip[1];
        if out && !self.out {
            (self.cast, self.pulled) = (Some(now), None);
            whip.throws();
        } else if !out && self.out {
            self.pulled = Some(now);
            whip.jerks(7.);
            // The bobber arrives at the tip with the speed of the line.
            self.hands[0].1 = [
                Pendulum::default(),
                Pendulum {
                    speed: [240., 60.],
                    ..Default::default()
                },
            ];
        } else if pull.fights && !self.fought {
            // The strike.
            self.pulled = Some(now);
            whip.jerks(9.);
        }
        if pull.bites && !self.bit {
            whip.jerks(8.);
        }
        (self.out, self.fought, self.bit) = (out, pull.fights, pull.bites);
        // A fish that has just bitten tears at it again and again.
        let tears = if pull.bites {
            0.3 * (now as f32 * 1.35).sin().max(0.)
        } else {
            0.
        };
        let bend = if out {
            pull.bend + 0.16 * pull.nibbles + tears
        } else {
            0.05
        };
        self.whip[0] = self.whip[1];
        self.whip[1].step(bend);
        let since = self.pulled.map_or(u32::MAX, |at| now.wrapping_sub(at));
        let winds = if pull.reels {
            WINDS
        } else if !out && since < STAYS {
            WINDS * 1.8 * (1. - since as f32 / STAYS as f32)
        } else {
            0.
        };
        self.crank.turns(winds);
        self.spool
            .turns(if pull.runs { -RUNS } else { winds * GEAR });
        self.reels
            .towards(if winds > 0. || pull.fights { 1. } else { 0. }, 0.2);
    }
}

/// Belongs to `render_hand`, for the hand that has no rod: while the other one fights a fish, it is on the crank.
pub fn helps(h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
    if e.render.hand == Hand::Main || !moves() {
        return Flow::Continue;
    }
    let away = STATE
        .lock()
        .unwrap()
        .as_ref()
        .filter(|s| s.hands[0].0.is_some())
        .map_or(0., |s| s.reels.at(e.render.partial));
    if away <= 0. || !h.camera_type().is_first_person() {
        return Flow::Continue;
    }
    e.render.translation[1] -= 0.7 * away;
    e.render.equip += away;
    if away < 1. {
        Flow::Continue
    } else {
        Flow::Cancel
    }
}

/// Belongs to `render_hand`. `thrown` is the swing with which the world has drawn the line in this frame.
pub fn render(h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>, thrown: Option<f32>) -> Flow {
    if !moves() {
        return Flow::Continue;
    }
    let (hand, partial) = (e.render.hand, e.render.partial);
    let shown = e
        .render
        .stack
        .and_then(|stack| Some((gear::rod(&stack.item().id(h).to_string())?, stack)));
    let mut guard = STATE.lock().unwrap();
    let Some(s) = guard.as_mut() else {
        return Flow::Continue;
    };
    let now = f64::from(s.now) + f64::from(partial);
    let (i, helped) = (index(hand), HELPED.load(Ordering::Relaxed));
    let next = s.hands[i].0;
    let ready = next.is_some() && next == shown.map(|(rod, _)| rod);
    let Some(seen) = s.seen[i].step(now, next, ready, helped) else {
        // The game still shows a rod for a moment after it has left the hand.
        let late = !helped && shown.is_some();
        return if late { Flow::Cancel } else { Flow::Continue };
    };
    let rod = seen.what;
    if let Some((_, stack)) = shown.filter(|(it, _)| *it == rod) {
        s.shines[i] = !stack.enchantments().is_empty();
    }
    s.sway.step(h, now);
    let s = &*s;
    let models = MODELS.lock().unwrap();
    let Some((parts, piece)) = models.as_ref().and_then(|m| Some((m.rods[rod], m.line))) else {
        return Flow::Continue;
    };
    let held = next == Some(rod);
    let main = held && hand == Hand::Main;
    let left = !arm_pose::right(h, hand);
    let side = if left { -1. } else { 1. };
    let out = main && s.out && thrown.is_some();
    let Some(still) = line::start(h, side, 0., None) else {
        return Flow::Continue;
    };
    let swing = e.render.swing.max(0.);
    let mut tip = if out {
        // The line starts where the game says, whatever the hand does.
        let Some(at) = line::start(h, side, thrown.unwrap_or(0.), Some(partial)) else {
            return Flow::Continue;
        };
        at
    } else {
        let up = (swing.sqrt() * std::f32::consts::PI).sin();
        [
            still[0] - 0.42 * up * side,
            still[1] + 0.1 * up,
            still[2] - 0.12 * up,
        ]
    };
    let mut goes: Spot = std::array::from_fn(|i| tip[i] - still[i]);
    let mut leads = [0., -1., -0.15];
    let mut along = [0., 0., -1.];
    if out && let Some(there) = client::float_at().and_then(|at| line::in_view(h, at)) {
        let way: Spot = std::array::from_fn(|i| there[i] - tip[i]);
        along = rod::unit(way);
        // The line sags, so it leaves the tip steeper than it goes on.
        leads = [along[0], along[1] * 1.5, along[2]];
    }
    if left {
        for way in [&mut tip, &mut goes, &mut leads, &mut along] {
            way[0] = -way[0]
        }
    }
    let pull = if main {
        client::pull()
    } else {
        Pull::default()
    };
    let since = |tick: u32| (s.now.wrapping_sub(tick) as f32 + partial) / 20.;
    let time = e.draw.animation_time() as f32 / 20.;
    let moment = if main {
        Moment {
            cast: s.cast.map(since),
            pulled: s.pulled.map(since),
            time,
            bend: s.whip[0].at + (s.whip[1].at - s.whip[0].at) * partial,
            leads: leads[0].clamp(-1., 1.),
            trembles: (pull.trembles / 4.).clamp(0., 1.),
            reels: s.reels.at(partial),
            crank: s.crank.at(partial),
        }
    } else {
        Moment {
            time,
            bend: 0.05,
            ..Moment::default()
        }
    };
    // Other mods and the album put the hand away with a translation.
    // A line that is out holds the tip, and the hand has less play. Otherwise all of the rod goes along with it.
    let body = s.sway.body(0.9).calmed(if out { 0.45 } else { 1. });
    let body = if left { body.mirrored() } else { body };
    let [hand, end] = carried(body, seen.taken * 0.05, seen.gone);
    let lowers = 0.004 * (time * 1.7).sin() + e.render.translation[1];
    let mut wants = rod::hand(&moment, goes);
    for i in 0..3 {
        wants[i] += hand[i];
        if !out {
            tip[i] += end[i];
        }
    }
    wants[1] += lowers;
    if !out {
        tip[1] += lowers;
    }
    let begins = if left { [-tip[0], tip[1], tip[2]] } else { tip };
    let off = rod::off(&moment, along);
    let bent = rod::bent(
        wants,
        std::array::from_fn(|i| tip[i] + off[i]),
        leads,
        moment.bend,
    );
    let bent = if left { bent.mirrored() } else { bent };

    let d = &mut *e.draw;
    let ink = POLES[rod].scene;
    let shines = s.shines[i];
    draw(
        d,
        &parts,
        piece,
        &bent,
        &moment,
        s.spool.at(partial),
        left,
        shines,
        ink,
        pull.strain,
    );
    if out {
        string(d, piece, bent.tip, begins, tinted(ink, 0.));
    } else {
        let [a, b] = s.hands[i].1;
        let hangs: [f32; 2] =
            std::array::from_fn(|i| a.angle[i] + (b.angle[i] - a.angle[i]) * partial);
        dangle(d, parts.float, bent.tip, hangs, side);
    }
    arm(
        h,
        d,
        side,
        place(bent.butt, GRIP, GRIP),
        [0.62, -0.78, -0.05],
    );
    if moment.reels > 0.02 {
        let knob = place(bent.butt, GRIP, rod::knob(moment.crank, left));
        let low = [-side * 0.3, -0.95, -0.4];
        let at = rod::mix3(low, knob, moment.reels);
        // Its elbow is low, so that the rod is seen over it.
        arm(h, d, -side, at, [0.24, -1.05, -0.3]);
    }
    Flow::Cancel
}

/// How far the hand and the tip are off their places: the body moves them, and a rod comes up with a swing and is put
/// away with its tip last. `taken` is in seconds, `gone` goes from 0 to 1.
fn carried(body: Body, taken: f32, gone: f32) -> [Spot; 2] {
    /// The tip is so far ahead of the hand that a degree moves it by this much.
    const LEVER: f32 = 0.0157;
    let up = |t: f32| 1. - (1. - (t / 0.28).clamp(0., 1.)).powi(3);
    let past = |t: f32| {
        let t = (t - 0.16).max(0.);
        (t * 13.).sin() * (-t / 0.12).exp()
    };
    let down = (1. - up(taken)).max(gone * gone);
    let late = (1. - up(taken - 0.05)).max(gone * gone * gone);
    let [pitch, yaw, _] = body.turn;
    let run = body.run;
    let hand = [
        body.at[0] - 0.02 * run + 0.06 * down,
        body.at[1] - 0.05 * run - 0.62 * down + 0.012 * past(taken),
        body.at[2] + 0.04 * run + 0.05 * down,
    ];
    let end = [
        body.at[0] - LEVER * yaw - 0.13 * run + 0.10 * late,
        body.at[1] + LEVER * pitch + 0.05 * run - 0.80 * late + 0.075 * past(taken - 0.04),
        body.at[2] + 0.06 * run + 0.05 * late,
    ];
    [hand, end]
}

fn enter(d: &mut dyn BlockEntityDrawContext, pose: Pose, grip: Spot) {
    d.push();
    d.translate(pose.at);
    let [pitch, yaw, roll] = pose.turn;
    for (axis, degrees) in [(Y, yaw), (X, pitch), (Z, roll)] {
        d.rotate_about(axis, degrees, [0.; 3])
    }
    d.scale([SCALE; 3]);
    d.translate(grip.map(|v| -v / 16.));
}
const WHITE: u32 = 0xffff_ffff;

#[allow(clippy::too_many_arguments)]
fn draw(
    d: &mut dyn BlockEntityDrawContext,
    parts: &Parts,
    piece: ModelRef,
    bent: &Bent,
    moment: &Moment,
    spool: f32,
    left: bool,
    shines: bool,
    ink: u8,
    strain: f32,
) {
    let [butt, reel, drum, right_crank, left_crank] = parts.body;
    d.set_glint(shines);
    enter(d, bent.butt, GRIP);
    let _ = d.model(butt, WHITE);
    let _ = d.model(reel, WHITE);
    let crank = if left { left_crank } else { right_crank };
    for (model, turn) in [(drum, spool), (crank, moment.crank)] {
        d.push();
        d.rotate_about(X, turn, REEL.map(|v| v / 16.));
        let _ = d.model(model, WHITE);
        d.pop();
    }
    d.pop();
    let start = [8., 0., 8.];
    for (model, pose) in parts.links.iter().zip(bent.links) {
        enter(d, pose, start);
        let _ = d.model(*model, WHITE);
        d.pop();
    }
    d.set_glint(false);
    // The line goes along the rod from eye to eye.
    let colour = tinted(ink, strain * strain);
    let mut from = place(bent.butt, GRIP, [REEL[0], REEL[1] + 1., REEL[2]]);
    for i in [0, 2, 4, 6] {
        let eye = [8., 1.4, if i == 0 { 9.8 } else { 9.3 }];
        let to = place(bent.links[i], start, eye);
        string(d, piece, from, to, colour);
        from = to;
    }
    string(d, piece, from, bent.tip, colour);
}

fn tinted(scene: u8, strain: f32) -> u32 {
    let ink = if scene == 2 {
        [101., 84., 120.]
    } else {
        [22., 19., 26.]
    };
    let [r, g, b]: [u32; 3] =
        std::array::from_fn(|i| (ink[i] + (STRAINED[i] - ink[i]) * strain) as u32);
    0xff00_0000 | r << 16 | g << 8 | b
}

/// A straight piece of line between two places in the view.
fn string(d: &mut dyn BlockEntityDrawContext, piece: ModelRef, from: Spot, to: Spot, colour: u32) {
    let way: Spot = std::array::from_fn(|i| to[i] - from[i]);
    let long = rod::dot(way, way).sqrt();
    if long < 1e-4 {
        return;
    }
    let y = way.map(|v| v / long);
    // Any way that is square to it will do.
    let flat = y[0].hypot(y[2]);
    let x = if flat > 1e-3 {
        [y[2] / flat, 0., -y[0] / flat]
    } else {
        X
    };
    let Pose {
        at,
        turn: [pitch, yaw, roll],
    } = Pose::of(from, x, y);
    d.push();
    d.translate(at);
    for (axis, degrees) in [(Y, yaw), (X, pitch), (Z, roll)] {
        d.rotate_about(axis, degrees, [0.; 3])
    }
    d.scale([SCALE, long * 16. / LINK, SCALE]);
    d.translate([-0.5, 0., -0.5]);
    let _ = d.model(piece, colour);
    d.pop();
}

/// The bobber on its short end of line.
fn dangle(
    d: &mut dyn BlockEntityDrawContext,
    model: ModelRef,
    tip: Spot,
    [ahead, right]: [f32; 2],
    side: f32,
) {
    d.push();
    d.translate(tip);
    d.rotate_about(X, ahead, [0.; 3]);
    d.rotate_about(Z, right, [0.; 3]);
    d.rotate_about(Y, side * YAW, [0.; 3]);
    d.scale([FLOAT; 3]);
    d.translate([-0.5, -1., -0.5]);
    let _ = d.model(model, WHITE);
    d.pop();
}

/// An arm from its elbow, given for the right side, to the hand.
fn arm(h: &dyn ClientHost, d: &mut dyn BlockEntityDrawContext, side: f32, hand: Spot, elbow: Spot) {
    let Some((skin, slim)) = h.local_player_arm_skin() else {
        return;
    };
    let mut arms = ARMS.lock().unwrap();
    if arms.as_ref().is_none_or(|(kept, _)| *kept != slim) {
        *arms = arm_pose::arms(h, slim).map(|pair| (slim, pair));
    }
    let Some((_, pair)) = arms.as_ref() else {
        return;
    };
    let [x, y, z] = [
        hand[0] - side * elbow[0],
        hand[1] - elbow[1],
        hand[2] - elbow[2],
    ];
    arm_pose::Wrist {
        at: hand,
        rotation: [
            z.atan2(x.hypot(y)),
            (-20_f32 * side).to_radians(),
            (-x).atan2(y),
        ],
    }
    .draw(d, skin, &pair[usize::from(side < 0.)], slim, side)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_stays_behind_swings_past_and_comes_to_rest() {
        let mut p = Pendulum::default();
        for _ in 0..4 {
            p.step([0., 30.]);
        }
        assert!(p.angle[1] < -5., "{p:?}");
        assert_eq!(p.angle[0], 0.);
        let mut most = 0f32;
        for _ in 0..200 {
            p.step([0.; 2]);
            most = most.max(p.angle[1]);
        }
        assert!(most > 4., "{most}");
        assert!(p.angle[1].abs() < 0.5, "{p:?}");
    }
    #[test]
    fn it_never_goes_over_the_rod() {
        let mut p = Pendulum::default();
        for i in 0..400 {
            let push = if i % 14 < 7 { 1e4 } else { -1e4 };
            p.step([push, -push]);
            assert!(p.angle.iter().all(|a| a.abs() <= Pendulum::MOST));
        }
    }
    fn fight(reels: bool, bend: f32) -> Pull {
        Pull {
            bend,
            fights: true,
            reels,
            runs: !reels,
            ..Pull::default()
        }
    }
    #[test]
    fn the_reel_turns_only_when_the_line_moves() {
        let mut s = State::default();
        let turned = |pair: Pair| pair.0[1] - pair.0[0];
        s.reel(true, Pull::default());
        assert_eq!((turned(s.crank), turned(s.spool)), (0., 0.));
        s.reel(true, fight(true, 0.5));
        assert!(turned(s.crank) > 30. && turned(s.spool) > turned(s.crank));
        // A fish takes line: the spool runs back and the crank stands.
        s.reel(true, fight(false, 0.5));
        assert_eq!(turned(s.crank), 0.);
        assert!(turned(s.spool) < -90.);
    }
    #[test]
    fn it_bends_with_the_load_and_stands_up_again() {
        let mut s = State::default();
        for _ in 0..60 {
            s.reel(true, fight(true, 0.9));
        }
        assert!((s.whip[1].at - 0.9).abs() < 0.05 && s.reels.0[1] == 1.);
        for _ in 0..80 {
            s.now += 1;
            s.reel(false, Pull::default());
        }
        assert!((s.whip[1].at - 0.05).abs() < 0.02 && s.reels.0[1] == 0.);
    }
    #[test]
    fn a_rod_swings_up_when_it_is_taken_and_sinks_when_it_is_put_away() {
        let at = |taken, gone| carried(Body::default(), taken, gone);
        let [hand, tip] = at(0., 0.);
        assert!(hand[1] < -0.6 && tip[1] < hand[1]);
        // The tip goes past its place, and then it rests.
        assert!((0..40).any(|i| at(i as f32 * 0.02, 0.)[1][1] > 0.02));
        assert!(at(2., 0.).iter().flatten().all(|v| v.abs() < 1e-4));
        let [hand, tip] = at(2., 0.5);
        assert!(hand[1] < tip[1]);
        assert!(at(2., 1.).iter().all(|spot| spot[1] < -0.6));
    }
    #[test]
    fn the_tip_moves_more_than_the_hand_when_the_view_turns() {
        let body = Body {
            at: [-0.04, 0.02, 0.],
            turn: [4., 6., 0.],
            ..Body::default()
        };
        let [hand, tip] = carried(body, 2., 0.);
        assert!(tip[0] < hand[0] - 0.05 && tip[1] > hand[1] + 0.03);
    }
    #[test]
    fn the_push_follows_the_view() {
        // South is ahead at yaw 0 and west is to the right.
        let near =
            |a: [f32; 2], b: [f32; 2]| assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-4, "{a:?}");
        near(push([0., 0., 5.], 0., 0.), [5., 0.]);
        near(push([-5., 0., 0.], 0., 0.), [0., 5.]);
        near(push([-5., 0., 0.], 90., 0.), [5., 0.]);
        near(push([0., 0., -5.], 90., 0.), [0., 5.]);
        // Turning right moves the tip to the right.
        near(push([0.; 3], 0., 10.), [0., 16.]);
    }
}
