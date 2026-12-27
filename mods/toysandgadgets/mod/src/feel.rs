//! How a weapon lies in the hands and what a shot does to it, as functions of time.
//!
//! Poses are in the hands' view space: blocks, +x right, +y up, the view along -z. Angles are in degrees: the muzzle
//! up, to the left, the top tilting left. Places on a gun are in the pixels of its model, with the barrel along -z.

use crate::tuning::handling;
use crate::{Gun, Stage};

pub type Spot = [f32; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub at: Spot,
    pub turn: Spot,
}

impl Pose {
    const fn new(at: Spot, turn: Spot) -> Self {
        Self { at, turn }
    }

    /// Something whose own x and y point these two ways, which have the length 1 and a right angle between them.
    pub fn of(at: Spot, x: Spot, y: Spot) -> Self {
        let z = cross(x, y);
        let turn = [
            (-z[1]).clamp(-1.0, 1.0).asin(),
            z[0].atan2(z[2]),
            x[1].atan2(y[1]),
        ];
        Self {
            at,
            turn: turn.map(f32::to_degrees),
        }
    }

    /// A part of the way to another pose, turning about one axis all the way: for poses that are far apart, which `mix`
    /// would take round a corner.
    pub(crate) fn towards(self, to: Self, t: f32) -> Self {
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let (a, b) = (axes.map(|v| self.way(v)), axes.map(|v| to.way(v)));
        // the turn that takes one to the other
        let turn = |i: usize, k: usize| (0..3).map(|n| b[n][i] * a[n][k]).sum::<f32>();
        let axis = [
            turn(2, 1) - turn(1, 2),
            turn(0, 2) - turn(2, 0),
            turn(1, 0) - turn(0, 1),
        ];
        let (sin, cos) = (
            dot(axis, axis).sqrt() / 2.0,
            (turn(0, 0) + turn(1, 1) + turn(2, 2) - 1.0) / 2.0,
        );
        let at = mix3(self.at, to.at, t);
        if sin < 1e-4 {
            return Self {
                at,
                turn: if cos > 0.0 { to.turn } else { self.turn },
            };
        }
        let axis = unit(axis);
        let (sin, cos) = (sin.atan2(cos) * t).sin_cos();
        let turned = |v: Spot| -> Spot {
            let (side, along) = (cross(axis, v), dot(axis, v) * (1.0 - cos));
            std::array::from_fn(|i| v[i] * cos + side[i] * sin + axis[i] * along)
        };
        Self::of(at, turned(a[0]), turned(a[1]))
    }

    pub(crate) fn mix(self, to: Self, t: f32) -> Self {
        Self {
            at: mix3(self.at, to.at, t),
            turn: mix3(self.turn, to.turn, t),
        }
    }

    /// A way on the thing as it goes in the view: the top is turned first, then the front up, then to the side.
    pub fn way(self, [x, y, z]: Spot) -> Spot {
        let [pitch, yaw, roll] = self.turn.map(f32::to_radians);
        let (sr, cr) = roll.sin_cos();
        let [x, y] = [x * cr - y * sr, x * sr + y * cr];
        let (sp, cp) = pitch.sin_cos();
        let [y, z] = [y * cp - z * sp, y * sp + z * cp];
        let (sy, cy) = yaw.sin_cos();
        [x * cy + z * sy, y, -x * sy + z * cy]
    }

    pub(crate) fn plus(self, by: Self) -> Self {
        Self {
            at: std::array::from_fn(|i| self.at[i] + by.at[i]),
            turn: std::array::from_fn(|i| self.turn[i] + by.turn[i]),
        }
    }
}

pub(crate) fn dot(a: Spot, b: Spot) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}

pub(crate) fn cross(a: Spot, b: Spot) -> Spot {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The same way with the length 1.
pub(crate) fn unit(a: Spot) -> Spot {
    let long = dot(a, a).sqrt().max(1e-6);
    a.map(|v| v / long)
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub(crate) fn mix3(a: Spot, b: Spot, t: f32) -> Spot {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

/// 0 before `from`, 1 after `to`, and soft at both ends.
pub fn ease(t: f32, from: f32, to: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A jolt: up within about `rise` seconds, gone after a few `fall`. Its peak is 1.
pub fn jolt(t: f32, rise: f32, fall: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    let shape = |t: f32| (1.0 - (-t / rise).exp()) * (-t / fall).exp();
    shape(t) / shape(rise * (1.0 + fall / rise).ln())
}

/// Swings back and forth and dies down.
pub(crate) fn wobble(t: f32, speed: f32, fall: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else {
        (t * speed).sin() * (-t / fall).exp()
    }
}

/// What the hands do right now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// From the hip, 0, to the shoulder, 1.
    pub aim: f32,
    /// Seconds since the last shot.
    pub shot: Option<f32>,
    /// Seconds since the gun was taken in the hands.
    pub taken: f32,
    pub load: Option<(Stage, f32)>,
    /// How far the gun is lowered to load it, 0 to 1.
    pub lowered: f32,
    /// How fast the view turns to the right and down, degrees a tick.
    pub sway: [f32; 2],
    /// Running, 0 to 1.
    pub run: f32,
    /// Speed upwards, blocks a second.
    pub lift: f32,
    /// Seconds, for breathing.
    pub time: f32,
    /// Loaded and cocked.
    pub ready: bool,
}

/// Where a gun, its moving parts and both hands are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    pub gun: Pose,
    /// Where the hands hold on, on the gun.
    pub right: Spot,
    pub left: Spot,
    /// The hammer pulled back, in degrees; 0 lies on the pan.
    pub hammer: f32,
    /// The trigger pulled, 0 to 1.
    pub trigger: f32,
    /// How far the ramrod, the pump or the bolt is from its place.
    pub slide: Spot,
    /// Turn of the crank in degrees.
    pub crank: f32,
    /// The powder horn in the left hand and how far it is tipped, in degrees.
    pub horn: Option<f32>,
    /// The ball, the snow or the bolt in the left hand.
    pub shot_in_hand: bool,
}

/// Models are drawn at this share of their size.
pub const SCALE: f32 = 0.5;
/// The hammer at full cock.
pub const COCKED: f32 = 52.0;

/// Where the right hand holds each gun: its pose is told for this place.
pub const fn grip(gun: Gun) -> Spot {
    match gun {
        Gun::Musket => [8.0, 8.0, 14.0],
        Gun::SnowLauncher => [8.0, 6.0, 12.0],
    }
}

/// Where the shot leaves each gun.
pub const fn muzzle(gun: Gun) -> Spot {
    match gun {
        Gun::Musket => [8.0, 11.0, -16.0],
        Gun::SnowLauncher => [8.0, 10.0, -10.0],
    }
}

/// The height of the sights over the grip, in pixels: at the shoulder they stand in the middle of the view.
const fn sights(gun: Gun) -> f32 {
    match gun {
        Gun::Musket => 5.35,
        Gun::SnowLauncher => 7.7,
    }
}

const HIP: Pose = Pose::new([0.27, -0.27, -0.50], [2.5, 5.0, 0.0]);
const RUN: Pose = Pose::new([0.20, -0.40, -0.52], [18.0, 50.0, -16.0]);
/// The musket stands on its butt, so to say, with the muzzle before the eyes.
const LOADING: Pose = Pose::new([0.17, -0.55, -0.78], [56.0, 17.0, -10.0]);

fn shouldered(gun: Gun) -> Pose {
    let near = if matches!(gun, Gun::Musket) {
        -0.36
    } else {
        -0.46
    };
    Pose::new([0.0, -sights(gun) / 16.0 * SCALE, near], [0.0; 3])
}

/// What a shot does to the gun, `t` seconds after it.
fn recoil(gun: Gun, t: f32, aim: f32) -> Pose {
    let hard = handling(gun).jump * mix(1.0, 0.5, aim);
    let back = jolt(t, 0.014, 0.11);
    let up = jolt(t, 0.03, 0.15);
    Pose::new(
        [0.012 * back * hard, 0.035 * up * hard, 0.17 * back * hard],
        [
            (13.0 * up - 3.0 * wobble(t - 0.18, 14.0, 0.12)) * hard,
            -2.5 * wobble(t, 18.0, 0.12) * hard,
            4.5 * wobble(t, 26.0, 0.13) * hard,
        ],
    )
}

/// The pose of a gun apart from its loading.
fn carried(gun: Gun, m: &Moment) -> Pose {
    let aim = ease(m.aim, 0.0, 1.0);
    let run = ease(m.run, 0.0, 1.0) * (1.0 - aim);
    let mut pose = HIP.mix(RUN, run).mix(shouldered(gun), aim);
    // it lags behind the view and settles again
    let free = mix(1.0, 0.25, aim);
    let sway = m.sway.map(|v| v.clamp(-18.0, 18.0) * free);
    pose = pose.plus(Pose::new(
        [-sway[0] * 0.0016, sway[1] * 0.0013, 0.0],
        [-sway[1] * 0.22, -sway[0] * 0.3, -sway[0] * 0.25],
    ));
    // breath, and the weight of it when jumping
    let breath = (m.time * 1.7).sin();
    pose.at[1] += breath * mix(0.0035, 0.0009, aim) - (m.lift * 0.004).clamp(-0.05, 0.05) * free;
    pose.at[0] += (m.time * 0.85).sin() * mix(0.002, 0.0006, aim);
    // taken out: it comes up from below and swings a little past
    let up = ease(m.taken, 0.0, 0.32);
    let past = wobble(m.taken - 0.24, 13.0, 0.12);
    pose.plus(Pose::new(
        [0.05 * (1.0 - up), -0.55 * (1.0 - up) + 0.012 * past, 0.0],
        [-38.0 * (1.0 - up) + 3.0 * past, 0.0, 14.0 * (1.0 - up)],
    ))
}

pub fn hold(gun: Gun, m: &Moment) -> Hold {
    let shot = m.shot.unwrap_or(f32::MAX);
    let aim = ease(m.aim, 0.0, 1.0);
    let mut hold = match gun {
        Gun::Musket => musket(m),
        Gun::SnowLauncher => snow_launcher(m),
    };
    hold.trigger = jolt(shot, 0.01, 0.08);
    if shot < 2.0 {
        hold.gun = hold.gun.plus(recoil(gun, shot, aim));
    }
    hold
}

fn musket(m: &Moment) -> Hold {
    const FORE: Spot = [8.0, 7.6, -5.0];
    const BELT: Spot = [2.0, 0.0, 4.0];
    const MOUTH: Spot = [7.4, 11.6, -17.5];
    let down = ease(m.lowered, 0.0, 1.0);
    let mut hold = Hold {
        gun: carried(Gun::Musket, m).mix(LOADING, down),
        right: [8.0, 6.6, 15.0],
        left: FORE,
        hammer: if m.ready { COCKED } else { 0.0 },
        ..Hold::default()
    };
    match m.load {
        Some((Stage::Powder, p)) => {
            // a horn from the belt, tipped over the muzzle
            let there = ease(p, 0.08, 0.42);
            let back = ease(p, 0.86, 1.0);
            hold.left = mix3(mix3(FORE, BELT, ease(p, 0.0, 0.18)), MOUTH, there);
            hold.left = mix3(hold.left, BELT, back);
            hold.horn = (p > 0.14).then_some(ease(p, 0.38, 0.55) * (1.0 - back) * 118.0);
            hold.gun.turn[2] += 5.0 * there * (1.0 - back);
        }
        Some((Stage::Ball, p)) => {
            hold.left = mix3(BELT, MOUTH, ease(p, 0.1, 0.55));
            // the thumb pushes it in
            hold.left[2] += 1.6 * jolt(p - 0.68, 0.05, 0.1);
            hold.shot_in_hand = p < 0.74;
        }
        Some((Stage::Ram, p)) => {
            // out of its pipe, twice down the barrel, and home again
            const OUT: f32 = -20.0;
            let z = [
                (0.10, 0.26, 0.0, OUT),
                (0.34, 0.46, OUT, -3.0),
                (0.48, 0.56, -3.0, -11.0),
                (0.57, 0.64, -11.0, -2.0),
                (0.68, 0.80, -2.0, OUT),
                (0.86, 1.0, OUT, 0.0),
            ];
            let mut slide = 0.0;
            for (from, to, a, b) in z {
                if p >= from {
                    slide = mix(a, b, ease(p, from, to));
                }
            }
            let over = ease(p, 0.26, 0.33) * (1.0 - ease(p, 0.80, 0.86));
            hold.slide = [0.0, 3.0 * over, slide];
            let end = [8.0, 8.0 + 3.0 * over, -14.0 + slide];
            hold.left = mix3(MOUTH, end, ease(p, 0.0, 0.1));
            // each blow goes through the gun
            hold.gun.at[1] -= 0.028 * (jolt(p - 0.45, 0.012, 0.03) + jolt(p - 0.63, 0.012, 0.03));
        }
        Some((Stage::Cock, p)) => {
            hold.left = mix3([8.0, 8.0, -14.0], FORE, ease(p, 0.0, 0.5));
            let pull = ease(p, 0.35, 0.8);
            hold.hammer = COCKED * pull + 6.0 * jolt(p - 0.8, 0.03, 0.06);
            // the thumb is on the hammer
            hold.right = mix3(
                hold.right,
                [8.8, 9.6, 14.0],
                pull * (1.0 - ease(p, 0.85, 1.0)),
            );
            hold.gun = hold.gun.plus(Pose::new(
                [0.0, -0.02 * pull, 0.0],
                [4.0 * pull * (1.0 - p), 0.0, 9.0 * pull * (1.0 - p)],
            ));
        }
        _ => {
            // the hammer falls faster than the eye sees
            if let Some(shot) = m.shot.filter(|t| *t < 0.04 && !m.ready) {
                hold.hammer = COCKED * (1.0 - shot / 0.04);
            }
        }
    }
    hold
}

fn snow_launcher(m: &Moment) -> Hold {
    let mut hold = Hold {
        gun: carried(Gun::SnowLauncher, m),
        right: [8.0, 4.6, 12.6],
        left: [8.0, 5.8, -3.0],
        ..Hold::default()
    };
    if let Some((Stage::Pump, p)) = m.load {
        // one hard pull: back, and the spring helps it home
        let pull = ease(p, 0.22, 0.5) * (1.0 - ease(p, 0.62, 0.86));
        hold.slide = [0.0, 0.0, 6.0 * pull];
        hold.gun = hold.gun.plus(Pose::new(
            [0.0, -0.025 * pull, 0.02 * pull],
            [7.0 * pull, 0.0, 7.0 * pull],
        ));
    }
    hold.left[2] += hold.slide[2];
    hold
}

/// The launcher of the grappling hook in one hand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rope {
    /// Seconds since the hook was shot.
    pub shot: Option<f32>,
    pub taken: f32,
    /// How hard the rope pulls, 1 when the player hangs on it.
    pub load: f32,
    /// Where it leads, in degrees to the left and up from the middle of the view.
    pub towards: [f32; 2],
    /// How far the launcher follows that, 0 to 1.
    pub follows: f32,
    /// Angle of the drum in degrees, and whether a hand turns it.
    pub crank: f32,
    pub winds: f32,
    pub sway: [f32; 2],
    pub lift: f32,
    pub time: f32,
}

/// Where the launcher is held and where the rope leaves it.
pub const HOOK_GRIP: Spot = [8.0, 4.0, 11.0];
pub const HOOK_MOUTH: Spot = [8.0, 9.0, -3.0];
/// The middle of the drum's axle on the left side, and how far out its handle is. It hangs down at 0 degrees.
pub const HOOK_CRANK: Spot = [3.4, 9.0, 8.0];
pub const HOOK_HANDLE: f32 = 2.5;

pub fn hold_hook(m: &Rope) -> Hold {
    let still = Moment {
        taken: m.taken,
        sway: m.sway,
        lift: m.lift,
        time: m.time,
        ..Moment::default()
    };
    let mut gun =
        carried(Gun::SnowLauncher, &still).plus(Pose::new([0.05, -0.09, -0.16], [0.0; 3]));
    // both hands go up when the player hangs
    let hang = m.load.clamp(0.0, 2.5) * m.follows;
    let towards = m.towards.map(|v| v.clamp(-60.0, 70.0) * 0.72 * m.follows);
    gun = gun.plus(Pose::new(
        [
            -0.06 * m.follows,
            0.05 * m.follows + 0.02 * hang,
            -0.04 * hang,
        ],
        [towards[1], towards[0], 0.0],
    ));
    if let Some(shot) = m.shot.filter(|t| *t < 1.5) {
        let kick = recoil(Gun::SnowLauncher, shot, 0.0);
        gun = gun.plus(Pose {
            at: kick.at.map(|v| v * 1.1),
            turn: kick.turn.map(|v| v * 1.3),
        });
    }
    let (sin, cos) = m.crank.to_radians().sin_cos();
    let handle = [
        HOOK_CRANK[0] - 1.2,
        HOOK_CRANK[1] - HOOK_HANDLE * cos,
        HOOK_CRANK[2] - HOOK_HANDLE * sin,
    ];
    gun.at[1] -= 0.006 * sin * m.winds;
    Hold {
        gun,
        right: [8.0, 3.4, 11.4],
        left: mix3([6.0, -14.0, 14.0], handle, ease(m.winds, 0.0, 1.0)),
        crank: m.crank,
        ..Hold::default()
    }
}
