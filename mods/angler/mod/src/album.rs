//! The album in the hand. It opens there before its window comes up, and shuts after it.
use crate::{MOD_ID, arm_pose};
use mod_api::*;
use std::sync::Mutex;

type Spot = [f32; 3];
const X: Spot = [1., 0., 0.];
const Y: Spot = [0., 1., 0.];
const Z: Spot = [0., 0., 1.];
const PARTS: [&str; 5] = ["body", "cover", "leaf", "line", "bobber"];
const BODY: usize = 0;
const COVER: usize = 1;
const LEAF: usize = 2;
const LINE: usize = 3;
const BOBBER: usize = 4;

/// How far it opens in a tick, and how far open it is, 0 to 1, when the window comes up.
const PACE: f32 = 0.12;
const READABLE: f32 = 0.82;
/// How far open it is when the item in the other hand is out of sight.
const AWAY: f32 = 0.3;
/// Ticks to wait for the server to send the pages.
const PATIENCE: u32 = 24;
/// How far the cover turns, in degrees, and where it is hinged, in pixels of the model.
const OPEN: f32 = 158.;
const HINGE: Spot = [3., 8., 9.];
const LEAVES: usize = 4;
/// Where the bobber hangs out of it, and how long its line is.
const MARK: Spot = [6.6, 2.6, 8.];
const MARK_LINE: f32 = 2.2;

struct State {
    hand: Option<Hand>,
    open: bool,
    reads: bool,
    waited: u32,
    /// How far open it was in the last two ticks.
    work: [f32; 2],
}
static STATE: Mutex<State> = Mutex::new(State {
    hand: None,
    open: false,
    reads: false,
    waited: 0,
    work: [0.; 2],
});
static MODELS: Mutex<[Option<ModelRef>; 5]> = Mutex::new([None; 5]);
static ARMS: Mutex<Option<(bool, [ModelPart; 2])>> = Mutex::new(None);

pub fn declare(e: &mut StandaloneModelsEvent<'_>) {
    e.models
        .extend(PARTS.map(|part| format!("{MOD_ID}:gear/album_{part}")))
}
pub fn load(h: &dyn ClientHost) {
    let assets = h.render_assets();
    *MODELS.lock().unwrap() = PARTS.map(|part| {
        let id = Identifier::parse(&format!("{MOD_ID}:gear/album_{part}")).ok()?;
        assets.model(&id).ok()
    });
    *ARMS.lock().unwrap() = None
}

impl State {
    fn step(&mut self, holds: bool, window: bool) {
        self.waited += 1;
        // The window was shut, never came, or the album is out of the hand.
        self.open &= holds
            && if self.reads {
                window
            } else {
                self.waited <= PATIENCE
            };
        self.reads &= window;
        let goal = f32::from(u8::from(self.open));
        let now = self.work[1];
        self.work = [now, now + (goal - now).clamp(-PACE, PACE)];
        if !holds {
            self.work = [0.; 2]
        }
        // Not before the last frames of the way back are drawn.
        if !self.open && self.work == [0.; 2] {
            self.hand = None
        }
    }
}
fn holds(h: &dyn ClientHost, hand: Hand) -> bool {
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        _ => EquipmentSlot::OffHand,
    };
    h.local_player()
        .and_then(|p| LivingRef::new(p.entity()).equipment(h, slot))
        .is_some_and(|s| s.item().id(h) == "angler:album")
}

/// The use key with the album in this hand.
pub fn used(h: &dyn ClientHost, hand: Hand) {
    let mut s = STATE.lock().unwrap();
    if s.open {
        return;
    }
    if h.camera_type().is_first_person() {
        (s.hand, s.open, s.reads, s.waited) = (Some(hand), true, false, 0);
    }
    drop(s);
    h.play_local_sound(&SoundPlay::ui("angler:item.album.open"), 0);
}
/// The window has to wait until the pages are seen.
pub fn opening() -> bool {
    let s = STATE.lock().unwrap();
    s.open && !s.reads && s.work[1] < READABLE
}
pub fn shown() {
    STATE.lock().unwrap().reads = true
}
/// The click opened the record board instead.
pub fn cancel() {
    STATE.lock().unwrap().open = false
}
pub fn reset() {
    let mut s = STATE.lock().unwrap();
    (s.hand, s.open, s.reads, s.work) = (None, false, false, [0.; 2])
}
pub fn tick(h: &dyn ClientHost) {
    let mut s = STATE.lock().unwrap();
    let Some(hand) = s.hand else { return };
    let before = s.work[1];
    s.step(holds(h, hand), h.mod_screen() == Some(MOD_ID));
    let now = s.work[1];
    drop(s);
    if before > 0.36 && now <= 0.36 && now > 0. {
        h.play_local_sound(&SoundPlay::ui("minecraft:item.book.put"), 0);
    }
}

fn ease(t: f32, from: f32, to: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mix(a: Spot, b: Spot, t: f32) -> Spot {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
/// The angle of leaf `i` when the cover has come so far, 0 to 1. The cover stays ahead of all of them.
fn leaf(i: usize, opened: f32) -> f32 {
    let i = i as f32;
    let turns = ease(opened, 0.1 + 0.14 * i, 0.55 + 0.15 * i) * (OPEN - 2.5 - 3. * i);
    turns.min(OPEN * opened - 1.5 - 2. * i).max(0.)
}
/// A place on the cover when it is open by so many degrees.
fn on_cover([x, y, z]: Spot, degrees: f32) -> Spot {
    let (s, c) = (-degrees).to_radians().sin_cos();
    let (x, z) = (x - HINGE[0], z - HINGE[2]);
    [HINGE[0] + x * c + z * s, y, HINGE[2] - x * s + z * c]
}

/// Where the fingers are in view space, and the turn of the book about Y, X and Z.
struct Pose {
    at: Spot,
    turn: Spot,
    grip: Spot,
}
const SIZE: f32 = 0.5;
impl Pose {
    /// From upright in one hand, with the cover to the eyes, to open in both.
    fn at(work: f32, side: f32) -> Self {
        let near = ease(work, 0., 0.75);
        let rest = [side * 0.37, -0.44, -0.72];
        Self {
            // The open book is in the same place for both hands, which grip it 2 pixels apart.
            at: mix(rest, [0.154 + side * 0.031, -0.33, -0.6], near),
            turn: mix([-16., side * 20., side * -4.], [-24., -11., 0.], near),
            grip: [8. + side, 2.2, 7.8],
        }
    }
    /// The swing of the arm when it hits something, 0 to 1.
    fn swung(mut self, swing: f32, side: f32) -> Self {
        let root = swing.sqrt() * std::f32::consts::PI;
        self.at[0] -= side * 0.3 * root.sin();
        self.at[1] += 0.15 * (2. * root).sin();
        self.at[2] -= 0.2 * (swing * std::f32::consts::PI).sin();
        self.turn[0] -= 40. * root.sin();
        self
    }
    fn place(&self, spot: Spot) -> Spot {
        let [x, y, z]: Spot = std::array::from_fn(|i| (spot[i] - self.grip[i]) / 16. * SIZE);
        let [a, b, c] = self.turn.map(f32::to_radians);
        let (s, k) = c.sin_cos();
        let (x, y) = (x * k - y * s, x * s + y * k);
        let (s, k) = a.sin_cos();
        let (y, z) = (y * k - z * s, y * s + z * k);
        let (s, k) = b.sin_cos();
        let (x, z) = (x * k + z * s, z * k - x * s);
        [self.at[0] + x, self.at[1] + y, self.at[2] + z]
    }
}

pub fn render(h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
    let (opens, work) = {
        let s = STATE.lock().unwrap();
        (
            s.hand,
            s.work[0] + (s.work[1] - s.work[0]) * e.render.partial,
        )
    };
    let hand = e.render.hand;
    if work > 0. && opens != Some(hand) {
        // The other hand puts its item away and holds the book. A mod that draws
        // the item itself, such as Better Perspective, reads the equip height.
        let away = ease(work, 0., AWAY);
        e.render.translation[1] -= 0.7 * away;
        e.render.equip += away;
        return if work < AWAY {
            Flow::Continue
        } else {
            Flow::Cancel
        };
    }
    let work = if opens == Some(hand) { work } else { 0. };
    if e.render
        .stack
        .is_none_or(|s| s.item().id(h) != "angler:album")
    {
        return Flow::Continue;
    }
    let models = *MODELS.lock().unwrap();
    if models.iter().any(Option::is_none) {
        return Flow::Continue;
    }
    let side = if arm_pose::right(h, hand) { 1. } else { -1. };
    let mut pose = Pose::at(work, side).swung(e.render.swing, side);
    pose.at[1] -= 0.6 * e.render.equip;
    let opened = ease(work, 0.28, 1.);
    let d = &mut *e.draw;
    // It breathes.
    pose.at[1] += 0.004 * (d.animation_time() * 0.085).sin() as f32;
    let [pitch, yaw, roll] = pose.turn;
    d.push();
    d.translate(pose.at);
    for (axis, degrees) in [(Y, yaw), (X, pitch), (Z, roll)] {
        d.rotate_about(axis, degrees, [0.; 3]);
    }
    d.scale([SIZE; 3]);
    d.translate(pose.grip.map(|v| -v / 16.));
    let part = |d: &mut dyn BlockEntityDrawContext, i: usize| {
        if let Some(model) = models[i] {
            let _ = d.model(model, 0xffff_ffff);
        }
    };
    let turned = |d: &mut dyn BlockEntityDrawContext, i, degrees: f32, hinge: Spot| {
        d.push();
        d.rotate_about(Y, -degrees, hinge.map(|v| v / 16.));
        part(d, i);
        d.pop();
    };
    part(d, BODY);
    turned(d, COVER, OPEN * opened, HINGE);
    if opened > 0. {
        for i in 0..LEAVES {
            // Each lies a hair above the one below.
            let hinge = [HINGE[0], HINGE[1], HINGE[2] - 0.1 + 0.03 * i as f32];
            turned(d, LEAF, leaf(i, opened), hinge);
        }
    }
    // The bobber hangs down, however the book is turned.
    d.push();
    d.translate(MARK.map(|v| (v - 8.) / 16.));
    d.rotate_about(X, -pitch, [0.5; 3]);
    d.rotate_about(Z, -roll, [0.5; 3]);
    part(d, LINE);
    d.translate([0., -MARK_LINE / 16., 0.]);
    part(d, BOBBER);
    d.pop();
    d.pop();

    // The right hand holds the pages. The left one goes along with the cover, below it while it passes the eyes.
    // The hand that carried the book slides there from its grip, and the other one comes from below.
    let degrees = OPEN * opened;
    let passes = degrees.to_radians().sin();
    let cover = on_cover([12.7 - 5. * passes, 4.6 - 3.2 * passes, 9.3], degrees);
    let slides = ease(work, 0.1, 0.6);
    let comes = ease(work, 0., 0.3);
    for (own, spot) in [(1., [12.7, 4.6, 7.8]), (-1., cover)] {
        let spot = if own == side {
            mix(pose.grip, spot, slides)
        } else if comes > 0. {
            mix([8. + own * 16., -12., 14.], spot, comes)
        } else {
            continue;
        };
        arm(h, d, own, pose.place(spot));
    }
    Flow::Cancel
}
fn arm(h: &dyn ClientHost, d: &mut dyn BlockEntityDrawContext, side: f32, hand: Spot) {
    let Some((skin, slim)) = h.local_player_arm_skin() else {
        return;
    };
    let mut arms = ARMS.lock().unwrap();
    if arms.as_ref().is_none_or(|(kept, _)| *kept != slim) {
        *arms = arm_pose::arms(h, slim).map(|pair| (slim, pair));
    }
    if let Some((_, pair)) = arms.as_ref() {
        arm_pose::Wrist::new(hand, side).draw(d, skin, &pair[usize::from(side < 0.)], slim, side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        State {
            hand: Some(Hand::Main),
            open: true,
            reads: false,
            waited: 0,
            work: [0.; 2],
        }
    }
    #[test]
    fn it_opens_for_the_window_and_shuts_after_it() {
        let mut s = state();
        let mut ticks = 0;
        while s.work[1] < READABLE {
            s.step(true, false);
            ticks += 1;
        }
        assert!((5..=8).contains(&ticks), "{ticks}");
        s.reads = true;
        for _ in 0..200 {
            s.step(true, true);
        }
        assert_eq!((s.open, s.work), (true, [1.; 2]));
        while s.hand.is_some() {
            assert_ne!(s.work, [0.; 2]);
            s.step(true, false);
        }
        assert_eq!((s.open, s.work), (false, [0.; 2]));
    }
    #[test]
    fn it_shuts_when_the_window_is_gone_before_the_next_tick() {
        let mut s = state();
        for _ in 0..7 {
            s.step(true, false);
        }
        s.reads = true;
        s.step(true, false);
        assert!(!s.open);
    }
    #[test]
    fn it_shuts_without_an_answer_and_at_once_out_of_the_hand() {
        let mut s = state();
        for _ in 0..PATIENCE + 10 {
            s.step(true, false);
        }
        assert_eq!((s.open, s.work[1]), (false, 0.));
        let mut s = state();
        s.step(true, false);
        s.step(false, false);
        assert_eq!((s.open, s.work), (false, [0.; 2]));
    }
    #[test]
    fn the_leaves_follow_one_another_and_never_pass_the_cover() {
        for step in 0..=100 {
            let opened = step as f32 / 100.;
            let mut before = OPEN * opened;
            for i in 0..LEAVES {
                let angle = leaf(i, opened);
                assert!(angle <= before, "leaf {i} at {opened}");
                before = angle;
            }
        }
    }
}
