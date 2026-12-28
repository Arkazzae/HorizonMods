//! How a weapon lies in the hands and what a shot does to it, as functions of time.
//!
//! Poses are in the hands' view space: blocks, +x right, +y up, the view along -z. Angles are in degrees: the muzzle
//! up, to the left, the top tilting left. Places on a gun are in the pixels of its model, with the barrel along -z.

use crate::carry::Body;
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
    /// Seconds since the gun was taken in the hands, and how far it is put away, 0 to 1.
    pub taken: f32,
    pub gone: f32,
    pub load: Option<(Stage, f32)>,
    /// How far the gun is lowered to load it, 0 to 1.
    pub lowered: f32,
    /// Seconds since it was loaded again.
    pub loaded: Option<f32>,
    /// What steps, leaps and turns do to the hands.
    pub body: Body,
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

const HIP: Pose = Pose::new([0.255, -0.308, -0.45], [2.5, 8.0, 0.0]);
const RUN: Pose = Pose::new([0.20, -0.40, -0.52], [18.0, 50.0, -16.0]);
/// Turn the barrel across the lap to bring the muzzle within reach.
const LOADING: Pose = Pose::new([0.425, -0.495, -0.365], [10.5, 59.0, -4.0]);

fn shouldered(gun: Gun) -> Pose {
    let near = if matches!(gun, Gun::Musket) {
        -0.36
    } else {
        -0.425
    };
    Pose::new([0.0, -sights(gun) / 16.0 * SCALE, near], [0.0; 3])
}

/// What a shot does to the gun, `t` seconds after it.
fn recoil(gun: Gun, t: f32, aim: f32) -> Pose {
    let hard = handling(gun).jump * mix(1.0, 0.5, aim);
    let back = jolt(t, 0.012, 0.10);
    let up = jolt(t, 0.03, 0.16);
    // It falls back past its place and settles.
    let settles = wobble(t - 0.24, 13.0, 0.13);
    Pose::new(
        [
            0.012 * back * hard,
            (0.020 * up - 0.034 * back - 0.012 * settles) * hard,
            (0.095 * back - 0.010 * settles) * hard,
        ],
        [
            (15.0 * up - 4.0 * settles) * hard,
            -2.5 * wobble(t, 18.0, 0.12) * hard,
            4.5 * wobble(t, 26.0, 0.13) * hard,
        ],
    )
}

/// Up from the hip with a turn of the wrist and a little past its place, and down there again. `taken` is in seconds,
/// `gone` goes from 0 to 1.
pub fn handled(taken: f32, gone: f32) -> Pose {
    let up = 1.0 - (1.0 - (taken / 0.26).clamp(0.0, 1.0)).powi(3);
    let down = (1.0 - up).max(gone * gone);
    let past = wobble(taken - 0.15, 14.0, 0.11);
    Pose::new(
        [0.08 * down, -0.62 * down + 0.014 * past, 0.05 * down],
        [-40.0 * down + 4.0 * past, 0.0, 16.0 * down - 2.5 * past],
    )
}

pub fn swayed(body: Body) -> Pose {
    Pose::new(body.at, body.turn)
}

/// The pose of a gun apart from what the hands do to it. `lowered` is how far it is down to be loaded.
fn carried(gun: Gun, m: &Moment, lowered: f32) -> Pose {
    let aim = ease(m.aim, 0.0, 1.0);
    let run = ease(m.body.run, 0.0, 1.0) * (1.0 - aim) * (1.0 - lowered);
    let mut pose = HIP
        .mix(RUN, run)
        .mix(shouldered(gun), aim)
        .mix(LOADING, lowered);
    // it lags behind the view, bobs with the steps and settles again
    let free = mix(1.0, 0.22, aim) * mix(1.0, 0.45, lowered);
    let mut body = swayed(m.body.calmed(free));
    // up it goes only as far as the arm in front of the other one can follow
    for up in [&mut body.at[1], &mut body.turn[0]] {
        *up = up.min(*up * 0.35);
    }
    pose = pose.plus(body);
    let breath = (m.time * 1.7).sin();
    pose.at[1] += breath * mix(0.0035, 0.0009, aim);
    pose.at[0] += (m.time * 0.85).sin() * mix(0.002, 0.0006, aim);
    // back from loading it comes up a little too far
    let past = m.loaded.map_or(0.0, |t| wobble(t + 0.04, 14.0, 0.10));
    pose = pose.plus(Pose::new(
        [0.0, 0.010 * past, 0.0],
        [3.5 * past, 0.0, -2.0 * past],
    ));
    pose.plus(handled(m.taken, m.gone))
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
    const FORE: Spot = [6.9, 6.4, 1.65];
    const BELT: Spot = [-6.0, -2.0, 5.0];
    const MOUTH: Spot = [4.1, 10.4, -17.5];
    let down = ease(m.lowered, 0.0, 1.0);
    let mut hold = Hold {
        gun: carried(Gun::Musket, m, down),
        right: [8.0, 6.6, 15.0],
        left: FORE,
        hammer: if m.ready { COCKED } else { 0.0 },
        ..Hold::default()
    };
    match m.load {
        Some((Stage::Powder, p)) => {
            // a horn from the belt, tipped over the muzzle
            let there = ease(p, 0.16, 0.5);
            let back = ease(p, 0.74, 1.0);
            let pour = [0.15, 10.75, -17.4];
            hold.left = mix3(mix3(FORE, BELT, ease(p, 0.0, 0.18)), pour, there);
            hold.left = mix3(hold.left, BELT, back);
            // shaken, so that the last grains fall
            let shakes = ease(p, 0.55, 0.60) * (1.0 - ease(p, 0.70, 0.76));
            hold.horn = (p > 0.14).then_some(
                ease(p, 0.42, 0.59) * (1.0 - back) * 39.0 + 5.0 * shakes * (p * 75.0).sin(),
            );
            // the horn sets down on the muzzle
            let rests = jolt(p - 0.44, 0.03, 0.09);
            hold.gun = hold.gun.plus(Pose::new(
                [0.0, -0.008 * rests, 0.0],
                [-1.5 * rests, 0.0, 5.0 * there * (1.0 - back) + 1.5 * rests],
            ));
        }
        Some((Stage::Ball, p)) => {
            hold.left = mix3(BELT, MOUTH, ease(p, 0.02, 0.59));
            // the thumb pushes it in
            let push = jolt(p - 0.71, 0.05, 0.1);
            hold.left[2] += 1.6 * push;
            hold.gun = hold.gun.plus(Pose::new(
                [0.006 * push, -0.010 * push, 0.0],
                [-2.5 * push, -1.5 * push, 0.0],
            ));
            hold.shot_in_hand = p < 0.83;
        }
        Some((Stage::Ram, p)) => {
            // Slide the hand down the shaft while drawing the rod so
            // the wrist stays within reach even with the rod fully out.
            let outside = ease(p, 0.07, 0.31) * (1. - ease(p, 0.73, 1.));
            // twice: down to the ball and then hard on it
            let press = (0.72 * ease(p, 0.35, 0.44) - 0.34 * ease(p, 0.45, 0.50)
                + 0.62 * ease(p, 0.51, 0.57))
                * (1. - ease(p, 0.60, 0.70));
            let over = ease(p, 0.30, 0.36) * (1. - ease(p, 0.68, 0.74));
            let slide = -20.8 * outside + 17.5 * press;
            hold.slide = [0., 3. * over, slide];
            let end = [5.55, 8. + 3. * over, -14.5 + slide * 0.26];
            hold.left = mix3(MOUTH, end, ease(p, 0., 0.12));
            let hit = 0.5 * jolt(p - 0.42, 0.018, 0.04) + jolt(p - 0.55, 0.018, 0.05);
            // the muzzle comes to meet the hand and gives way to the rod
            hold.gun = hold.gun.plus(Pose::new(
                [0.0, -0.022 * hit, 0.010 * hit],
                [2.5 * outside - 3.0 * hit, -2.0 * outside, 1.5 * outside],
            ));
        }
        Some((Stage::Cock, p)) => {
            hold.left = mix3([5.55, 8.0, -14.5], FORE, ease(p, 0.0, 0.5));
            let pull = ease(p, 0.35, 0.8);
            hold.hammer = COCKED * pull + 6.0 * jolt(p - 0.8, 0.03, 0.06);
            // the thumb is on the hammer
            hold.right = mix3(
                hold.right,
                [8.8, 9.6, 14.0],
                pull * (1.0 - ease(p, 0.85, 1.0)),
            );
            hold.gun = hold.gun.plus(Pose::new(
                [0.0, -0.02 * pull + 0.006 * jolt(p - 0.8, 0.03, 0.06), 0.0],
                [
                    4.0 * pull * (1.0 - p) + 2.0 * jolt(p - 0.8, 0.03, 0.06),
                    0.0,
                    9.0 * pull * (1.0 - p),
                ],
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
        gun: carried(Gun::SnowLauncher, m, 0.0),
        right: [8.0, 4.6, 12.6],
        left: [6.7, 4.0, -0.95],
        ..Hold::default()
    };
    if let Some((Stage::Pump, p)) = m.load {
        // one hard pull: back, and the spring helps it home
        let pull = ease(p, 0.22, 0.5) * (1.0 - ease(p, 0.62, 0.86));
        hold.slide = [0.0, 0.0, 6.0 * pull];
        // the pump knocks at both ends
        let (back, home) = (jolt(p - 0.47, 0.03, 0.06), jolt(p - 0.83, 0.03, 0.07));
        hold.gun = hold.gun.plus(Pose::new(
            [
                0.0,
                -0.025 * pull - 0.008 * back,
                0.02 * pull + 0.022 * back - 0.020 * home,
            ],
            [7.0 * pull + 2.0 * back - 3.0 * home, 0.0, 7.0 * pull],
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
    pub gone: f32,
    /// How hard the rope pulls, 1 when the player hangs on it.
    pub load: f32,
    /// Where it leads, in degrees to the left and up from the middle of the view.
    pub towards: [f32; 2],
    /// How far the launcher follows that, 0 to 1.
    pub follows: f32,
    /// Angle of the drum in degrees, and whether a hand turns it.
    pub crank: f32,
    pub winds: f32,
    pub body: Body,
    pub time: f32,
}

/// Where the launcher is held and where the rope leaves it.
pub const HOOK_GRIP: Spot = [8.0, 4.0, 11.0];
pub const HOOK_MOUTH: Spot = [8.0, 9.0, -3.0];
/// The middle of the drum's axle on the left side, and how far out its handle is. It hangs down at 0 degrees.
pub const HOOK_CRANK: Spot = [3.4, 9.0, 8.0];
pub const HOOK_HANDLE: f32 = 2.5;

pub fn hold_hook(m: &Rope) -> Hold {
    // It hangs from the rope as soon as that leads somewhere, whatever the legs do.
    let still = Moment {
        taken: m.taken,
        gone: m.gone,
        body: Body {
            run: m.body.run * (1.0 - m.follows.min(1.0)),
            ..m.body.calmed(mix(1.0, 0.5, m.follows.min(1.0)))
        },
        time: m.time,
        ..Moment::default()
    };
    let mut gun =
        carried(Gun::SnowLauncher, &still, 0.0).plus(Pose::new([0.05, -0.09, -0.16], [0.0; 3]));
    // Brace the winch against the chest as the line takes the weight.
    let hang = m.load.clamp(0.0, 2.5) * m.follows;
    let towards = m.towards.map(|v| v.clamp(-60.0, 70.0) * 0.72 * m.follows);
    gun = gun.plus(Pose::new(
        [
            -0.1 * m.follows,
            -0.035 * m.winds - 0.06 * m.follows,
            0.085 * m.winds + 0.015 * hang,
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
    // the arm on the crank pushes and pulls at it
    gun.at[1] -= 0.008 * sin * m.winds;
    gun.at[2] += 0.005 * cos * m.winds;
    gun.turn[2] += 1.2 * sin * m.winds;
    Hold {
        gun,
        right: [8.0, 3.4, 11.4],
        left: mix3([6.0, -14.0, 14.0], handle, ease(m.winds, 0.0, 1.0)),
        crank: m.crank,
        ..Hold::default()
    }
}
