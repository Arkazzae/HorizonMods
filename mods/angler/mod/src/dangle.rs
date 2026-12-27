//! The bobber hangs from the tip of the rod in the hand and swings when the player turns, walks or jumps.
use crate::{MOD_ID, arm_pose, client, gear, line};
use mod_api::*;
use std::sync::Mutex;

const X: [f32; 3] = [1., 0., 0.];
const Y: [f32; 3] = [0., 1., 0.];
const Z: [f32; 3] = [0., 0., 1.];
const RODS: usize = crate::catalog::POLES.len();
/// The size and the turn of the rods in the hand, as in design/game.mjs.
const SIZE: f32 = 0.51;
const YAW: f32 = 76.;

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

#[derive(Default)]
struct State {
    /// The rod in each hand, and how its bobber hung in the last two ticks.
    hands: [(Option<usize>, [Pendulum; 2]); 2],
    out: bool,
    at: Option<[f64; 3]>,
    velocity: [f64; 3],
    /// The view as the hand follows it, in degrees.
    yaw: Option<f32>,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);
static MODELS: Mutex<[Option<ModelRef>; RODS]> = Mutex::new([None; RODS]);

fn path(i: usize) -> String {
    format!("{MOD_ID}:gear/float_{i}")
}
pub fn declare(e: &mut StandaloneModelsEvent<'_>) {
    e.models.extend((0..RODS).map(path))
}
pub fn load(h: &dyn ClientHost) {
    let assets = h.render_assets();
    *MODELS.lock().unwrap() =
        std::array::from_fn(|i| assets.model(&Identifier::parse(&path(i)).ok()?).ok());
}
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
    let entity = player.entity();
    let (Some(at), Some([yaw, _])) = (entity.position(h), entity.rotation(h)) else {
        return;
    };
    let out = client::line_out(h);
    let mut guard = STATE.lock().unwrap();
    let s = guard.get_or_insert_default();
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
    let came_back = std::mem::replace(&mut s.out, out) && !out;
    for (i, slot) in [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .enumerate()
    {
        let rod = LivingRef::new(entity)
            .equipment(h, slot)
            .and_then(|s| gear::rod(&s.item().id(h).to_string()));
        let (held, swing) = &mut s.hands[i];
        if *held != rod {
            (*held, *swing) = (rod, Default::default())
        }
        if rod.is_none() {
            continue;
        }
        if came_back && i == 0 {
            // It arrives at the tip with the speed of the line.
            swing[1] = Pendulum {
                speed: [240., 60.],
                ..Default::default()
            }
        }
        swing[0] = swing[1];
        swing[1].step(push);
    }
}

/// Belongs to `render_hand`, after the rod has its place. `equip` is the height the game draws it at.
pub fn draw(h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>, equip: f32) {
    let hand = e.render.hand;
    let Some(rod) = e
        .render
        .stack
        .and_then(|s| gear::rod(&s.item().id(h).to_string()))
    else {
        return;
    };
    if hand == Hand::Main && client::line_out(h) {
        return;
    }
    let Some(model) = MODELS.lock().unwrap()[rod] else {
        return;
    };
    let [ahead, right] = STATE
        .lock()
        .unwrap()
        .as_ref()
        .filter(|s| s.hands[index(hand)].0 == Some(rod))
        .map_or([0.; 2], |s| {
            let [a, b] = s.hands[index(hand)].1;
            std::array::from_fn(|i| a.angle[i] + (b.angle[i] - a.angle[i]) * e.render.partial)
        });
    let side = if arm_pose::right(h, hand) { 1. } else { -1. };
    let mut tip = line::tip(e.render.swing, side);
    for (v, by) in tip.iter_mut().zip(e.render.translation) {
        *v += by
    }
    tip[1] -= 0.6 * equip;
    let d = &mut *e.draw;
    d.push();
    d.translate(tip);
    d.rotate_about(X, ahead, [0.; 3]);
    d.rotate_about(Z, right, [0.; 3]);
    d.rotate_about(Y, side * YAW, [0.; 3]);
    d.scale([SIZE; 3]);
    d.translate([-0.5, -1., -0.5]);
    let _ = d.model(model, 0xffff_ffff);
    d.pop();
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
