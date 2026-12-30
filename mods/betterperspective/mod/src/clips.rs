//! The moves, drawn from scratch for this mod. One set serves both cameras: a
//! key says where the fist is and where the tool points, first person draws
//! exactly that and third person bends the player's arms until they reach it.
//!
//! Space is the view of a right-handed player, in blocks from the eye: x to
//! the right, y up, z towards the player. Left hands mirror x.
use crate::math::*;

/// Where an idle free hand waits, under the lower edge of the screen.
pub const AWAY: V3 = [-0.52, -1.02, -0.62];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The fist that holds the tool.
    pub at: V3,
    /// Where the tool points, and the side that leads a cut.
    pub tip: V3,
    pub edge: V3,
    /// The other fist, and how much it holds on to the handle instead.
    pub off: V3,
    pub both: f32,
    /// Pitch, yaw and roll of the camera, in degrees.
    pub kick: V3,
    /// How far the player steps into the move, 0 to 1.
    pub lunge: f32,
}
pub const FIELDS: usize = 17;

impl Pose {
    pub const fn new(at: V3, tip: V3, edge: V3) -> Self {
        Self {
            at,
            tip,
            edge,
            off: AWAY,
            both: 0.,
            kick: ZERO,
            lunge: 0.,
        }
    }
    pub const fn off(mut self, off: V3) -> Self {
        self.off = off;
        self
    }
    /// The same pose for the other hand.
    pub fn mirrored(mut self) -> Self {
        for v in [&mut self.at, &mut self.tip, &mut self.edge, &mut self.off] {
            v[0] = -v[0];
        }
        for i in [1, 2] {
            self.kick[i] = -self.kick[i];
        }
        self
    }
    /// The hand and its item, moved together.
    pub fn moved(mut self, place: &Place) -> Self {
        self.at = place.point(self.at);
        self.tip = place.turn.apply(self.tip);
        self.edge = place.turn.apply(self.edge);
        self
    }
    /// The frame of the tool.
    pub fn turn(&self) -> Turn {
        Turn::frame(self.tip, self.edge)
    }
    pub fn face(&mut self, turn: Turn) {
        (self.tip, self.edge) = (turn.apply(X), turn.apply(Y));
    }
    pub fn flat(&self) -> [f32; FIELDS] {
        let Pose {
            at,
            tip,
            edge,
            off,
            both,
            kick,
            lunge,
        } = *self;
        [
            at[0], at[1], at[2], tip[0], tip[1], tip[2], edge[0], edge[1], edge[2], off[0], off[1],
            off[2], both, kick[0], kick[1], kick[2], lunge,
        ]
    }
    pub fn from_flat(v: [f32; FIELDS]) -> Self {
        let at = |i: usize| [v[i], v[i + 1], v[i + 2]];
        let tip = unit(at(3), Y);
        Self {
            at: at(0),
            tip,
            edge: unit(across(at(6), tip), Z),
            off: at(9),
            both: v[12].clamp(0., 1.),
            kick: at(13),
            lunge: v[16],
        }
    }
    /// Between two poses the tool turns at an even pace, also when it turns far.
    pub fn mix(&self, to: &Self, t: f32) -> Self {
        let (a, b) = (self.flat(), to.flat());
        let mut p = Self::from_flat(std::array::from_fn(|i| lerp(a[i], b[i], t)));
        p.face(self.turn().mix(to.turn(), t));
        p
    }
}

pub struct Key {
    t: f32,
    pose: Pose,
    /// The hand gets here at full speed and stops dead, as in a blow.
    hard: bool,
}
const fn key(t: f32, at: V3, tip: V3, edge: V3) -> Key {
    Key {
        t,
        pose: Pose::new(at, tip, edge),
        hard: false,
    }
}
impl Key {
    const fn hard(mut self) -> Self {
        self.hard = true;
        self
    }
    const fn off(mut self, off: V3) -> Self {
        self.pose.off = off;
        self
    }
    const fn both(mut self) -> Self {
        self.pose.both = 1.;
        self
    }
    const fn kick(mut self, kick: V3) -> Self {
        self.pose.kick = kick;
        self
    }
    const fn lunge(mut self, lunge: f32) -> Self {
        self.pose.lunge = lunge;
        self
    }
}

pub struct Clip {
    /// Length in ticks when nothing speeds the player up.
    pub ticks: f32,
    /// How long the hand takes to join the move from wherever it was.
    pub join: f32,
    /// Loops return to the first key, other clips to the rest pose.
    pub looped: bool,
    /// Runs to its end: neither a swing nor another click cuts it short.
    pub whole: bool,
    /// How much time the start of the move lends from its end.
    snap: f32,
    keys: &'static [Key],
}

/// How much of its time a move takes until it lands.
pub const LANDS: f32 = 0.22;
/// Brings a blow that lands at 0.30 of its clip to [`LANDS`].
const SNAP: f32 = 0.52;

impl Clip {
    /// How far the move is after a part of its time: fast off the mark and
    /// slow to settle.
    pub fn pace(&self, u: f32) -> f32 {
        let u = u.clamp(0., 1.);
        u * (1. + self.snap) / (1. + self.snap * u)
    }
    /// The pose at `u`, 0 to 1. A clip that isn't a loop ends at `rest`.
    pub fn sample(&self, u: f32, rest: &Pose) -> Pose {
        let n = self.keys.len();
        if n == 0 {
            return *rest;
        }
        // The times and poses around the ends, so that a loop runs on and a clip comes to rest.
        let at = |i: isize| -> (f32, [f32; FIELDS]) {
            let n = n as isize;
            if self.looped {
                let key = &self.keys[i.rem_euclid(n) as usize];
                (key.t + i.div_euclid(n) as f32, key.pose.flat())
            } else if i < 0 {
                (self.keys[0].t, self.keys[0].pose.flat())
            } else if i >= n {
                (1., rest.flat())
            } else {
                (self.keys[i as usize].t, self.keys[i as usize].pose.flat())
            }
        };
        let u = if self.looped {
            u.rem_euclid(1.)
        } else {
            u.clamp(0., 1.)
        };
        let i = self.keys.iter().take_while(|k| k.t <= u).count() as isize - 1;
        if i < 0 && !self.looped {
            return Pose::from_flat(self.keys[0].pose.flat());
        }
        let ((t0, a), (t1, b)) = (at(i), at(i + 1));
        let ((before, p), (after, q)) = (at(i - 1), at(i + 2));
        let hard = [i, i + 1].map(|i| {
            let i = if self.looped {
                i.rem_euclid(n as isize)
            } else {
                i
            };
            self.keys.get(i as usize).is_some_and(|key| key.hard)
        });
        let span = (t1 - t0).max(1e-4);
        let f = ((u - t0) / span).clamp(0., 1.);
        let slope = |x: f32, y: f32, dt: f32| if dt > 1e-4 { (y - x) / dt * span } else { 0. };
        let (f2, f3) = (f * f, f * f * f);
        Pose::from_flat(std::array::from_fn(|k| {
            // Stand still at a turning point instead of swinging past it.
            let calm = |m: f32| {
                let step = b[k] - a[k];
                if m * step <= 0. {
                    0.
                } else {
                    m.clamp(-3. * step.abs(), 3. * step.abs())
                }
            };
            let m0 = if hard[0] {
                0.
            } else {
                calm(slope(p[k], b[k], t1 - before))
            };
            let m1 = if hard[1] {
                2.2 * (b[k] - a[k])
            } else {
                calm(slope(a[k], q[k], after - t0))
            };
            (2. * f3 - 3. * f2 + 1.) * a[k]
                + (f3 - 2. * f2 + f) * m0
                + (3. * f2 - 2. * f3) * b[k]
                + (f3 - f2) * m1
        }))
    }
}

const fn clip(ticks: f32, keys: &'static [Key]) -> Clip {
    Clip {
        ticks: ticks * 0.90,
        join: 1.75,
        looped: false,
        whole: false,
        snap: SNAP,
        keys,
    }
}
const fn cycle(ticks: f32, keys: &'static [Key]) -> Clip {
    Clip {
        ticks: ticks * 0.90,
        join: 2.5,
        looped: true,
        whole: false,
        snap: 0.,
        keys,
    }
}
/// Something done with care, at an even pace.
const fn gesture(ticks: f32, keys: &'static [Key]) -> Clip {
    Clip {
        ticks,
        join: 3.0,
        looped: false,
        whole: true,
        snap: 0.,
        keys,
    }
}

// Swords. Each cut starts where the last one ends, and the same edge stays in
// front, so that the blade never flips over. A thrust at a run.
pub static CUT_LEFT: Clip = clip(
    11.,
    &[
        key(
            0.12,
            [0.60, -0.36, -0.82],
            [0.56, 0.82, 0.12],
            [-0.42, 0.40, -0.82],
        )
        .kick([0., 0., -0.2]),
        key(
            0.30,
            [0.22, -0.42, -1.05],
            [-0.16, 0.54, -0.83],
            [-0.84, -0.50, -0.20],
        )
        .kick([0.2, -0.2, 0.4])
        .lunge(0.7),
        key(
            0.46,
            [-0.22, -0.46, -0.94],
            [-0.76, 0.52, -0.40],
            [-0.52, -0.85, -0.10],
        )
        .kick([0.2, 0.1, 0.4])
        .lunge(0.8),
        key(
            0.66,
            [-0.32, -0.46, -0.86],
            [-0.72, 0.66, -0.22],
            [-0.52, -0.72, -0.46],
        )
        .lunge(0.4),
    ],
);
pub static CUT_RIGHT: Clip = clip(
    11.,
    &[
        key(
            0.10,
            [-0.34, -0.42, -0.84],
            [-0.64, 0.75, -0.14],
            [-0.56, -0.60, -0.56],
        )
        .kick([0., 0., 0.2]),
        key(
            0.30,
            [0.18, -0.42, -1.05],
            [-0.02, 0.56, -0.83],
            [-0.80, -0.50, -0.33],
        )
        .kick([0.1, 0.2, -0.4])
        .lunge(0.6),
        key(
            0.46,
            [0.54, -0.40, -0.94],
            [0.64, 0.67, -0.38],
            [-0.62, 0.18, -0.76],
        )
        .kick([0., -0.1, -0.3])
        .lunge(0.7),
        key(
            0.64,
            [0.59, -0.41, -0.88],
            [0.58, 0.80, -0.15],
            [-0.53, 0.23, -0.81],
        )
        .lunge(0.3),
    ],
);
pub static CUT_DOWN: Clip = clip(
    13.,
    &[
        key(
            0.17,
            [0.52, -0.34, -0.90],
            [0.36, 0.932, 0.04],
            [-0.27, 0.146, -0.952],
        )
        .kick([-0.3, 0., 0.]),
        key(
            0.35,
            [0.30, -0.41, -1.06],
            [-0.10, 0.70, -0.71],
            [-0.42, -0.675, -0.606],
        )
        .kick([0.7, 0., 0.2])
        .lunge(1.0),
        key(
            0.49,
            [0.10, -0.51, -1.00],
            [-0.44, 0.44, -0.783],
            [-0.44, -0.865, -0.239],
        )
        .kick([0.4, 0., 0.1])
        .lunge(1.0),
        key(
            0.68,
            [0.10, -0.52, -0.96],
            [-0.47, 0.47, -0.747],
            [-0.43, -0.859, -0.27],
        )
        .lunge(0.6),
    ],
);
pub static THRUST: Clip = clip(
    10.,
    &[
        key(
            0.10,
            [0.58, -0.42, -0.72],
            [0.02, 0.34, -0.94],
            [-0.4, -0.86, -0.32],
        ),
        key(
            0.29,
            [0.28, -0.38, -1.18],
            [-0.1, 0.18, -0.98],
            [-0.45, -0.88, -0.12],
        )
        .kick([0.2, 0., -0.4])
        .lunge(1.0)
        .hard(),
        key(
            0.46,
            [0.3, -0.4, -1.12],
            [-0.1, 0.2, -0.97],
            [-0.45, -0.88, -0.13],
        )
        .lunge(0.9),
    ],
);
pub static LEAP_CUT: Clip = clip(
    13.,
    &[
        key(
            0.13,
            [0.26, -0.16, -0.8],
            [0.08, 0.88, 0.47],
            [0., 0.47, -0.88],
        )
        .both()
        .kick([-0.7, 0., 0.]),
        key(
            0.30,
            [0.14, -0.4, -1.04],
            [-0.03, 0.4, -0.92],
            [0., -0.92, -0.4],
        )
        .both()
        .kick([1.4, 0., 0.3])
        .lunge(1.0),
        key(
            0.44,
            [0.1, -0.55, -0.98],
            [-0.06, 0.06, -1.],
            [0., -1., -0.06],
        )
        .both()
        .kick([0.9, 0., 0.1])
        .lunge(1.0)
        .hard(),
        key(
            0.68,
            [0.11, -0.55, -0.96],
            [-0.06, 0.1, -0.99],
            [0., -1., -0.1],
        )
        .both()
        .lunge(0.7),
    ],
);

// Axes and other tools fall across the body, then straight down.
pub static CHOP_LEFT: Clip = clip(
    14.,
    &[
        key(
            0.15,
            [0.56, -0.36, -0.86],
            [0.44, 0.88, 0.17],
            [-0.34, 0.35, -0.87],
        )
        .kick([-0.3, 0., -0.4]),
        key(
            0.34,
            [0.28, -0.46, -1.08],
            [-0.2, 0.7, -0.685],
            [-0.66, -0.61, -0.43],
        )
        .kick([0.7, -0.1, 0.7])
        .lunge(1.0),
        key(
            0.49,
            [0.02, -0.53, -1.],
            [-0.6, 0.46, -0.655],
            [-0.6, -0.79, -0.005],
        )
        .kick([0.5, 0.1, 0.4])
        .lunge(1.0),
        key(
            0.68,
            [0., -0.53, -0.96],
            [-0.64, 0.48, -0.6],
            [-0.56, -0.83, -0.07],
        )
        .lunge(0.5),
    ],
);
pub static CHOP_DOWN: Clip = clip(
    14.,
    &[
        key(
            0.16,
            [0.46, -0.36, -0.88],
            [0.24, 0.965, 0.10],
            [-0.16, 0.142, -0.977],
        )
        .kick([-0.3, 0., 0.1]),
        key(
            0.34,
            [0.36, -0.44, -1.08],
            [0.02, 0.66, -0.75],
            [-0.14, -0.74, -0.655],
        )
        .kick([0.8, 0., -0.1])
        .lunge(1.0),
        key(
            0.49,
            [0.30, -0.52, -1.02],
            [-0.06, 0.40, -0.914],
            [-0.14, -0.91, -0.389],
        )
        .kick([0.5, 0., -0.1])
        .lunge(1.0),
        key(
            0.68,
            [0.31, -0.52, -0.98],
            [-0.06, 0.44, -0.896],
            [-0.14, -0.892, -0.429],
        )
        .lunge(0.5),
    ],
);
pub static SLAM: Clip = clip(
    17.,
    &[
        key(
            0.16,
            [0.28, -0.14, -0.8],
            [0.1, 0.86, 0.5],
            [0., 0.5, -0.866],
        )
        .both()
        .kick([-0.8, 0., 0.]),
        key(
            0.33,
            [0.14, -0.4, -1.05],
            [-0.02, 0.36, -0.93],
            [0., -0.93, -0.36],
        )
        .both()
        .kick([1.6, 0., 0.3])
        .lunge(1.0),
        key(
            0.43,
            [0.1, -0.57, -0.98],
            [-0.04, -0.02, -1.],
            [0., -1., 0.02],
        )
        .both()
        .kick([1.1, 0., -0.3])
        .lunge(1.0)
        .hard(),
        key(
            0.70,
            [0.11, -0.56, -0.97],
            [-0.04, 0.02, -1.],
            [0., -1., -0.02],
        )
        .both()
        .lunge(0.7),
    ],
);

// Spears and tridents.
pub static JAB: Clip = clip(
    12.,
    &[
        key(
            0.12,
            [0.62, -0.42, -0.62],
            [-0.12, 0.30, -0.945],
            [0., -0.95, -0.30],
        ),
        key(
            0.29,
            [0.30, -0.36, -1.18],
            [-0.18, 0.20, -0.96],
            [0., -0.98, -0.20],
        )
        .kick([0.2, 0., -0.4])
        .lunge(1.0)
        .hard(),
        key(
            0.43,
            [0.33, -0.39, -1.10],
            [-0.17, 0.22, -0.96],
            [0., -0.975, -0.22],
        )
        .lunge(0.9),
    ],
);

// Fists. The left one crosses over, the right one hooks to finish.
pub const GUARD: V3 = [-0.46, -0.48, -0.68];
pub static PUNCH: Clip = clip(
    7.,
    &[
        key(0.06, [0.58, -0.42, -0.52], [0., 1., 0.], [0., 0., -1.]).off([-0.46, -0.48, -0.68]),
        key(0.33, [0.16, -0.30, -1.18], [0., 1., 0.], [0., 0., -1.])
            .off([-0.50, -0.48, -0.58])
            .kick([0., 0.3, 0.7])
            .lunge(0.7)
            .hard(),
        key(0.48, [0.20, -0.33, -1.10], [0., 1., 0.], [0., 0., -1.])
            .off([-0.50, -0.48, -0.60])
            .lunge(0.6),
    ],
);
pub static CROSS: Clip = clip(
    7.,
    &[
        key(0.06, [0.48, -0.48, -0.68], [0., 1., 0.], [0., 0., -1.]).off([-0.58, -0.42, -0.52]),
        key(0.33, [0.52, -0.47, -0.58], [0., 1., 0.], [0., 0., -1.])
            .off([-0.14, -0.30, -1.18])
            .kick([0., -0.3, -0.7])
            .lunge(0.7)
            .hard(),
        key(0.48, [0.52, -0.48, -0.60], [0., 1., 0.], [0., 0., -1.])
            .off([-0.18, -0.33, -1.10])
            .lunge(0.6),
    ],
);
pub static HOOK: Clip = clip(
    9.,
    &[
        key(0.13, [0.70, -0.34, -0.62], [0., 1., 0.], [0., 0., -1.])
            .off([-0.46, -0.48, -0.68])
            .kick([0., 0., -0.7]),
        key(0.33, [0.24, -0.28, -1.06], [0., 1., 0.], [0., 0., -1.])
            .off([-0.50, -0.48, -0.60])
            .kick([0.2, -0.3, 1.5])
            .lunge(0.9),
        key(0.50, [-0.12, -0.36, -0.92], [0., 1., 0.], [0., 0., -1.])
            .off([-0.52, -0.50, -0.58])
            .kick([0., 0., 0.7])
            .lunge(0.7),
    ],
);

// Work. The strike of each loop is at zero, when the swing starts. It goes on
// for minutes: the camera holds still and the tool stays in the picture.
pub static PICK: Clip = cycle(
    11.,
    &[
        key(
            0.00,
            [0.42, -0.47, -1.06],
            [0.02, 0.77, -0.64],
            [-0.2, -0.62, -0.76],
        )
        .lunge(0.5)
        .hard(),
        key(
            0.13,
            [0.44, -0.46, -1.02],
            [0.08, 0.83, -0.55],
            [-0.24, -0.52, -0.82],
        )
        .lunge(0.4),
        key(
            0.55,
            [0.53, -0.41, -0.92],
            [0.34, 0.93, 0.1],
            [-0.33, 0.22, -0.92],
        )
        .lunge(0.3),
        key(
            0.74,
            [0.535, -0.405, -0.915],
            [0.36, 0.92, 0.14],
            [-0.32, 0.27, -0.91],
        )
        .lunge(0.3),
    ],
);
pub static FELL: Clip = cycle(
    12.,
    &[
        key(
            0.00,
            [0.38, -0.47, -1.06],
            [-0.16, 0.76, -0.63],
            [-0.62, -0.57, -0.54],
        )
        .lunge(0.6)
        .hard(),
        key(
            0.14,
            [0.41, -0.46, -1.01],
            [-0.04, 0.83, -0.56],
            [-0.6, -0.46, -0.65],
        )
        .lunge(0.5),
        key(
            0.56,
            [0.57, -0.43, -0.92],
            [0.5, 0.86, 0.05],
            [-0.42, 0.3, -0.86],
        )
        .lunge(0.4),
        key(
            0.75,
            [0.575, -0.425, -0.915],
            [0.52, 0.85, 0.08],
            [-0.4, 0.33, -0.855],
        )
        .lunge(0.4),
    ],
);
pub static DIG: Clip = cycle(
    13.,
    &[
        key(
            0.00,
            [0.44, -0.47, -1.08],
            [-0.1, 0.34, -0.935],
            [-0.98, -0.06, 0.08],
        )
        .lunge(0.7)
        .hard(),
        key(
            0.16,
            [0.44, -0.5, -1.04],
            [-0.1, 0.26, -0.96],
            [-0.98, -0.06, 0.085],
        )
        .lunge(0.7),
        key(
            0.45,
            [0.48, -0.42, -0.96],
            [-0.02, 0.62, -0.78],
            [-0.97, 0.15, 0.15],
        )
        .lunge(0.4),
        key(
            0.72,
            [0.52, -0.45, -0.9],
            [0.04, 0.52, -0.85],
            [-0.98, 0.12, 0.03],
        )
        .lunge(0.5),
    ],
);
pub static PUMMEL: Clip = cycle(
    11.,
    &[
        key(0.00, [0.26, -0.38, -1.08], [0., 1., 0.], [0., 0., -1.])
            .off([-0.5, -0.49, -0.74])
            .lunge(0.4)
            .hard(),
        key(0.16, [0.32, -0.4, -0.98], [0., 1., 0.], [0., 0., -1.])
            .off([-0.51, -0.47, -0.72])
            .lunge(0.3),
        key(0.50, [0.5, -0.49, -0.74], [0., 1., 0.], [0., 0., -1.])
            .off([-0.24, -0.38, -1.08])
            .lunge(0.4)
            .hard(),
        key(0.66, [0.51, -0.47, -0.72], [0., 1., 0.], [0., 0., -1.])
            .off([-0.3, -0.4, -0.98])
            .lunge(0.3),
    ],
);
pub static SCRATCH: Clip = cycle(
    10.,
    &[
        key(
            0.00,
            [0.34, -0.44, -1.02],
            [-0.12, 0.76, -0.64],
            [-0.96, -0.24, -0.105],
        )
        .lunge(0.3)
        .hard(),
        key(
            0.50,
            [0.46, -0.43, -0.86],
            [0.04, 0.94, -0.34],
            [-0.99, 0.01, -0.09],
        )
        .lunge(0.2),
    ],
);

// Using things.
pub static PLACE: Clip = clip(
    7.,
    &[
        key(
            0.10,
            [0.48, -0.44, -0.72],
            [0.02, 0.98, -0.18],
            [-0.30, -0.17, -0.94],
        ),
        key(
            0.36,
            [0.24, -0.42, -1.12],
            [-0.04, 0.91, -0.42],
            [-0.12, -0.42, -0.90],
        )
        .kick([0.3, 0., 0.3])
        .lunge(0.4)
        .hard(),
        key(
            0.54,
            [0.28, -0.45, -1.06],
            [-0.04, 0.92, -0.38],
            [-0.16, -0.38, -0.91],
        )
        .lunge(0.3),
    ],
);
pub static TOUCH: Clip = clip(
    8.,
    &[
        key(0.10, [0.52, -0.46, -0.70], [0., 1., 0.], [0., 0., -1.]),
        key(0.36, [0.20, -0.36, -1.12], [0., 1., 0.], [0., 0., -1.])
            .kick([0., 0.1, 0.2])
            .lunge(0.3)
            .hard(),
        key(0.54, [0.24, -0.39, -1.06], [0., 1., 0.], [0., 0., -1.]).lunge(0.2),
    ],
);
pub static THROW: Clip = clip(
    9.,
    &[
        key(
            0.13,
            [0.54, -0.10, -0.54],
            [0.20, 0.96, 0.20],
            [-0.27, 0.25, -0.93],
        )
        .kick([-0.4, 0., -0.5]),
        key(
            0.35,
            [0.20, -0.26, -1.12],
            [-0.10, 0.55, -0.83],
            [-0.30, -0.81, -0.50],
        )
        .kick([0.6, 0., 0.9])
        .lunge(0.8),
        key(
            0.54,
            [0.04, -0.52, -0.98],
            [-0.40, 0.20, -0.90],
            [-0.41, -0.91, -0.02],
        )
        .lunge(0.6),
    ],
);
pub static POUR: Clip = clip(
    11.,
    &[
        key(
            0.14,
            [0.46, -0.34, -0.82],
            [-0.08, 0.96, -0.26],
            [-0.96, -0.15, -0.24],
        ),
        key(
            0.38,
            [0.28, -0.32, -1.02],
            [-0.50, 0.06, -0.86],
            [-0.83, 0.25, 0.50],
        )
        .kick([0.4, 0., 0.2])
        .lunge(0.4),
        key(
            0.60,
            [0.30, -0.34, -0.99],
            [-0.50, 0.10, -0.86],
            [-0.82, 0.25, 0.51],
        )
        .lunge(0.3),
    ],
);
pub static STRIKE: Clip = clip(
    8.,
    &[
        key(
            0.13,
            [0.50, -0.28, -0.72],
            [-0.10, 0.94, -0.32],
            [-0.91, -0.22, -0.36],
        ),
        key(
            0.37,
            [0.24, -0.44, -1.06],
            [-0.46, 0.52, -0.72],
            [-0.76, -0.65, 0.01],
        )
        .hard(),
        key(
            0.54,
            [0.22, -0.47, -1.],
            [-0.52, 0.44, -0.73],
            [-0.71, -0.70, 0.09],
        ),
    ],
);
pub static RAKE: Clip = clip(
    12.,
    &[
        key(
            0.14,
            [0.52, -0.22, -0.66],
            [0.10, 0.86, -0.50],
            [-0.10, -0.49, -0.87],
        ),
        key(
            0.34,
            [0.32, -0.42, -1.14],
            [-0.12, 0.36, -0.92],
            [0., -0.93, -0.36],
        )
        .kick([0.8, 0., 0.])
        .lunge(0.8),
        key(
            0.62,
            [0.46, -0.50, -0.80],
            [-0.10, 0.42, -0.90],
            [0., -0.91, -0.42],
        )
        .kick([0.2, 0., 0.])
        .lunge(0.4),
    ],
);
pub static CAST: Clip = clip(
    12.,
    &[
        key(
            0.14,
            [0.56, -0.18, -0.50],
            [0.20, 0.74, 0.64],
            [0., 0.65, -0.76],
        )
        .kick([-0.5, 0., 0.]),
        key(
            0.34,
            [0.34, -0.38, -1.06],
            [-0.08, 0.40, -0.91],
            [0., -0.92, -0.40],
        )
        .kick([0.7, 0., 0.2])
        .lunge(0.6),
        key(
            0.56,
            [0.40, -0.43, -0.96],
            [-0.06, 0.56, -0.83],
            [0., -0.83, -0.56],
        )
        .lunge(0.3),
    ],
);

// What is done with the things of other mods.
/// Holds something out to an animal, and waits for it a moment.
pub static OFFER: Clip = gesture(
    15.,
    &[
        key(
            0.32,
            [0.25, -0.29, -1.04],
            [-0.05, 0.93, -0.36],
            [-0.62, -0.32, -0.72],
        )
        .lunge(0.35),
        key(
            0.60,
            [0.24, -0.27, -1.06],
            [-0.06, 0.92, -0.39],
            [-0.62, -0.34, -0.70],
        )
        .lunge(0.35),
    ],
);
/// Lays a saddle or a pack over a back, with both hands.
pub static FIT: Clip = gesture(
    15.,
    &[
        key(
            0.26,
            [0.27, -0.20, -0.92],
            [0., 0.97, -0.24],
            [-0.66, -0.18, -0.73],
        )
        .off([-0.27, -0.30, -0.92]),
        key(
            0.52,
            [0.25, -0.36, -1.08],
            [-0.02, 0.90, -0.43],
            [-0.64, -0.35, -0.69],
        )
        .off([-0.25, -0.44, -1.06])
        .kick([0.3, 0., 0.])
        .lunge(0.5),
        key(
            0.68,
            [0.27, -0.38, -1.04],
            [-0.02, 0.91, -0.41],
            [-0.64, -0.33, -0.69],
        )
        .off([-0.27, -0.50, -1.02])
        .lunge(0.4),
    ],
);
/// Bends down to put something on the ground.
pub static SET_DOWN: Clip = gesture(
    13.,
    &[
        key(
            0.20,
            [0.32, -0.34, -0.90],
            [0., 0.96, -0.28],
            [-0.67, -0.21, -0.71],
        )
        .off([-0.28, -0.52, -0.88]),
        key(
            0.50,
            [0.22, -0.56, -1.06],
            [-0.04, 0.84, -0.54],
            [-0.62, -0.44, -0.65],
        )
        .off([-0.20, -0.64, -1.02])
        .kick([0.7, 0., 0.])
        .lunge(0.9),
        key(
            0.64,
            [0.24, -0.58, -1.02],
            [-0.04, 0.86, -0.51],
            [-0.62, -0.42, -0.66],
        )
        .off([-0.24, -0.72, -0.96])
        .lunge(0.7),
    ],
);
/// Brings a whistle or a horn to the lips, blows and lowers it.
pub static WHISTLE: Clip = gesture(
    20.,
    &[
        key(
            0.24,
            [0.12, -0.25, -0.54],
            [-0.02, 0.97, 0.24],
            [-0.70, 0.16, -0.69],
        ),
        key(
            0.44,
            [0.10, -0.235, -0.52],
            [-0.02, 0.95, 0.31],
            [-0.70, 0.21, -0.68],
        )
        .kick([-0.4, 0., 0.]),
        key(
            0.66,
            [0.11, -0.24, -0.53],
            [-0.02, 0.96, 0.28],
            [-0.70, 0.18, -0.69],
        ),
    ],
);
/// Draws a sign on a wall in a few strokes.
pub static SCRIBBLE: Clip = gesture(
    15.,
    &[
        key(
            0.16,
            [0.40, -0.24, -0.98],
            [-0.18, 0.80, -0.57],
            [-0.70, -0.49, -0.47],
        ),
        key(
            0.31,
            [0.19, -0.33, -1.08],
            [-0.32, 0.72, -0.62],
            [-0.69, -0.61, -0.35],
        ),
        key(
            0.45,
            [0.36, -0.37, -1.07],
            [-0.18, 0.75, -0.64],
            [-0.71, -0.55, -0.44],
        ),
        key(
            0.60,
            [0.17, -0.44, -1.06],
            [-0.32, 0.68, -0.66],
            [-0.69, -0.64, -0.33],
        ),
    ],
);
/// Holds a rocket up to the sky until it is off.
pub static SIGNAL: Clip = gesture(
    17.,
    &[
        key(
            0.10,
            [0.48, -0.50, -0.80],
            [0.04, 0.98, -0.19],
            [-0.70, -0.11, -0.71],
        ),
        key(
            0.34,
            [0.34, -0.05, -0.92],
            [-0.02, 0.99, 0.10],
            [-0.70, 0.06, -0.71],
        )
        .kick([-0.5, 0., 0.]),
        key(
            0.44,
            [0.35, -0.13, -0.88],
            [0.02, 0.98, 0.18],
            [-0.70, 0.14, -0.70],
        )
        .kick([0.3, 0., 0.2]),
        key(
            0.62,
            [0.36, -0.09, -0.90],
            [0., 0.99, 0.10],
            [-0.70, 0.07, -0.71],
        ),
    ],
);
/// Holds a crystal up while it gathers its power.
pub static CHARGE: Clip = Clip {
    whole: true,
    ..cycle(
        20.,
        &[
            key(
                0.00,
                [0.25, -0.24, -0.88],
                [-0.03, 0.99, -0.12],
                [-0.66, -0.11, -0.74],
            ),
            key(
                0.25,
                [0.256, -0.226, -0.885],
                [-0.06, 0.99, -0.10],
                [-0.68, -0.11, -0.72],
            ),
            key(
                0.50,
                [0.25, -0.215, -0.88],
                [-0.03, 0.99, -0.08],
                [-0.70, -0.08, -0.71],
            ),
            key(
                0.75,
                [0.244, -0.229, -0.875],
                [0., 0.99, -0.10],
                [-0.68, -0.07, -0.73],
            ),
        ],
    )
};

/// The bow jumps as the string goes, and the other hand flies back past the cheek.
pub static LOOSE: Clip = Clip {
    ticks: 10.,
    join: 0.6,
    looped: false,
    whole: false,
    snap: 0.,
    keys: &[
        key(
            0.08,
            [0.31, -0.25, -1.09],
            [-0.16, 0.98, 0.10],
            [-0.27, 0.01, -0.96],
        )
        .off([0.44, -0.30, -0.42])
        .kick([-0.4, 0., 0.3]),
        key(
            0.34,
            [0.33, -0.29, -1.03],
            [-0.14, 0.95, -0.28],
            [-0.28, -0.20, -0.94],
        )
        .off([0.52, -0.52, -0.42]),
    ],
};
/// The crossbow kicks up and back, and settles.
pub static RECOIL: Clip = Clip {
    ticks: 11.,
    join: 0.7,
    looped: false,
    whole: false,
    snap: 0.,
    keys: &[
        key(
            0.09,
            [0.38, -0.33, -0.58],
            [-0.12, 0.34, -0.93],
            [0., -0.94, -0.34],
        )
        .off([0.21, -0.48, -0.82])
        .kick([-0.7, 0., 0.2]),
        key(
            0.38,
            [0.37, -0.39, -0.76],
            [-0.14, 0.05, -0.99],
            [0., -0.99, -0.05],
        )
        .off([0.21, -0.54, -0.94]),
    ],
};

/// Taken into the hand: up from the hip with a turn of the wrist.
pub static DRAW: Clip = Clip {
    ticks: 7.,
    join: 0.01,
    looped: false,
    whole: false,
    snap: SNAP,
    keys: &[
        key(
            0.00,
            [0.60, -1.05, -0.62],
            [0.60, 0.30, -0.74],
            [-0.49, -0.60, -0.64],
        ),
        key(
            0.46,
            [0.48, -0.42, -0.84],
            [-0.12, 0.92, -0.37],
            [-0.77, -0.32, -0.55],
        )
        .kick([0., 0., 0.2]),
    ],
};
/// A look at what the hand holds, laid across the view one way and then the other.
pub static INSPECT: Clip = Clip {
    ticks: 62.,
    join: 7.,
    looped: false,
    whole: false,
    snap: 0.,
    keys: &[
        key(
            0.12,
            [0.18, -0.36, -0.80],
            [0.92, 0.30, -0.25],
            [-0.31, 0.95, 0.],
        ),
        key(
            0.38,
            [0.15, -0.36, -0.78],
            [0.95, 0.20, -0.24],
            [-0.21, 0.98, 0.],
        ),
        key(
            0.53,
            [0.24, -0.40, -0.80],
            [-0.04, 0.98, -0.18],
            [-0.99, -0.06, -0.10],
        ),
        key(
            0.65,
            [0.38, -0.38, -0.80],
            [-0.92, 0.28, -0.27],
            [-0.29, -0.96, 0.],
        ),
        key(
            0.84,
            [0.36, -0.38, -0.79],
            [-0.94, 0.20, -0.27],
            [-0.21, -0.98, 0.],
        ),
    ],
};

#[cfg(test)]
pub static ALL: &[(&str, &Clip)] = &[
    ("cut_left", &CUT_LEFT),
    ("cut_right", &CUT_RIGHT),
    ("cut_down", &CUT_DOWN),
    ("thrust", &THRUST),
    ("leap_cut", &LEAP_CUT),
    ("chop_left", &CHOP_LEFT),
    ("chop_down", &CHOP_DOWN),
    ("slam", &SLAM),
    ("jab", &JAB),
    ("punch", &PUNCH),
    ("cross", &CROSS),
    ("hook", &HOOK),
    ("pick", &PICK),
    ("fell", &FELL),
    ("dig", &DIG),
    ("pummel", &PUMMEL),
    ("scratch", &SCRATCH),
    ("place", &PLACE),
    ("touch", &TOUCH),
    ("throw", &THROW),
    ("pour", &POUR),
    ("strike", &STRIKE),
    ("rake", &RAKE),
    ("cast", &CAST),
    ("offer", &OFFER),
    ("fit", &FIT),
    ("set_down", &SET_DOWN),
    ("whistle", &WHISTLE),
    ("scribble", &SCRIBBLE),
    ("signal", &SIGNAL),
    ("charge", &CHARGE),
    ("loose", &LOOSE),
    ("recoil", &RECOIL),
    ("draw", &DRAW),
    ("inspect", &INSPECT),
];

#[cfg(test)]
mod tests {
    use super::*;
    const REST: Pose = Pose::new([0.5, -0.42, -0.8], [-0.2, 0.86, -0.46], [-0.5, -0.4, -0.77]);

    #[test]
    fn keys_are_in_order_and_hold_real_directions() {
        for (name, clip) in ALL {
            assert!(clip.ticks > clip.join, "{name}");
            let mut last = -1.;
            for key in clip.keys {
                assert!(key.t > last && key.t < 1., "{name} at {}", key.t);
                last = key.t;
                for v in [key.pose.tip, key.pose.edge] {
                    assert!((length(v) - 1.).abs() < 0.05, "{name} at {}: {v:?}", key.t);
                }
                let skew = dot(key.pose.tip, key.pose.edge).abs();
                assert!(skew < 0.3, "{name} at {}: {skew}", key.t);
            }
        }
    }
    #[test]
    fn moves_stay_smooth_and_in_front_of_the_eye() {
        for (name, clip) in ALL {
            let mut last: Option<Pose> = None;
            for i in 0..=400 {
                let p = clip.sample(i as f32 / 400., &REST);
                assert!(p.at[2] < -0.3 && length(p.at) < 1.4, "{name}: {:?}", p.at);
                assert!(
                    p.off[2] < -0.3 && length(p.off) < 1.4,
                    "{name}: {:?}",
                    p.off
                );
                assert!(dot(p.tip, p.edge).abs() < 1e-3);
                if let Some(q) = last {
                    // The fastest strike crosses the view in about two ticks.
                    let speed = length(sub(p.at, q.at)) * 400. / clip.ticks;
                    assert!(speed < 1.05, "{name} at {i}: {speed}");
                    assert!(dot(p.tip, q.tip) > 0.9, "{name} at {i}");
                    assert!(dot(p.edge, q.edge) > 0.8, "{name} at {i}");
                }
                last = Some(p);
            }
        }
    }
    /// Where the head of a tool is on the screen, and how far away.
    fn head(p: &Pose) -> V3 {
        let [x, y, z] = add(p.at, times(p.tip, 0.5));
        [x / -z, y / -z, -z]
    }
    #[test]
    fn blows_land_early_and_at_full_speed() {
        for (name, clip) in ALL.iter().take_while(|(name, _)| *name != "pick") {
            assert!((clip.pace(LANDS) - 0.30).abs() < 0.01, "{name}");
            assert!((clip.pace(1.) - 1.).abs() < 1e-5, "{name}");
        }
        for (name, clip) in ALL {
            for key in clip.keys.iter().filter(|key| key.hard) {
                let speed = |u: f32| {
                    let [p, q] = [u - 0.005, u + 0.005].map(|u| clip.sample(u, &REST).flat());
                    let far = p.iter().zip(q).map(|(p, q)| (p - q).powi(2)).sum::<f32>();
                    far.sqrt()
                };
                let (hits, before) = (speed(key.t - 0.006), speed(key.t - 0.08));
                assert!(hits > before, "{name} slows down before it lands");
            }
        }
    }
    #[test]
    fn work_is_easy_on_the_eyes() {
        for (name, clip) in ALL.iter().filter(|(_, c)| c.looped) {
            let poses: Vec<Pose> = (0..100)
                .map(|i| clip.sample(i as f32 / 100., &REST))
                .collect();
            let (mut near, mut far) = (f32::MAX, 0_f32);
            for p in &poses {
                assert_eq!(p.kick, ZERO, "{name}");
                let [x, y, z] = head(p);
                assert!(x.abs() < 1.05 && y.abs() < 0.6, "{name}: {x} {y}");
                (near, far) = (near.min(z), far.max(z));
            }
            assert!(far / near < 1.75, "{name}: {}", far / near);
        }
    }
    #[test]
    fn blows_stay_in_the_picture() {
        for (name, clip) in ALL.iter().take_while(|(name, _)| *name != "pick") {
            for i in 0..100 {
                let [x, _, z] = head(&clip.sample(i as f32 / 100., &REST));
                assert!(x.abs() < 1.2 && z > 0.4, "{name} at {i}: {x} {z}");
            }
        }
    }
    #[test]
    fn blades_never_flip_over() {
        let chains: [&[&Clip]; 2] = [
            &[&CUT_LEFT, &CUT_RIGHT, &CUT_DOWN],
            &[&CHOP_LEFT, &CHOP_DOWN],
        ];
        for blows in chains {
            for (i, clip) in blows.iter().enumerate() {
                let next = blows[(i + 1) % blows.len()].sample(0., &REST);
                // About a right angle at most, where turning to the other edge takes two.
                assert!(dot(clip.sample(0.6, &REST).edge, next.edge) > -0.2, "{i}");
            }
        }
    }
    #[test]
    fn clips_come_to_rest_and_loops_close() {
        for (name, clip) in ALL {
            let end = clip.sample(1., &REST);
            if clip.looped {
                let start = clip.sample(0., &REST);
                assert!(length(sub(end.at, start.at)) < 1e-3, "{name}");
            } else {
                assert!(length(sub(end.at, REST.at)) < 1e-3, "{name}");
                assert!(dot(end.tip, unit(REST.tip, Y)) > 0.999, "{name}");
            }
        }
    }
}
