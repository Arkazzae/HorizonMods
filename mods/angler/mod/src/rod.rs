//! The fishing rod in first person, from MerryChristmasCraft. Its tip is where the line begins, and the rod bends back
//! from there to the hand. Places are in the hands' view space: blocks, +x right, +y up, the view along -z.

pub type Spot = [f32; 3];
/// Models are drawn at this share of their size.
pub const SCALE: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub at: Spot,
    pub turn: Spot,
}

impl Pose {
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
}

pub fn dot(a: Spot, b: Spot) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}

pub fn cross(a: Spot, b: Spot) -> Spot {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The same way with the length 1.
pub fn unit(a: Spot) -> Spot {
    let long = dot(a, a).sqrt().max(1e-6);
    a.map(|v| v / long)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn mix3(a: Spot, b: Spot, t: f32) -> Spot {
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
pub fn wobble(t: f32, speed: f32, fall: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else {
        (t * speed).sin() * (-t / fall).exp()
    }
}

/// A place on a thing that is held by `grip`.
pub fn place(pose: Pose, grip: Spot, spot: Spot) -> Spot {
    let by = pose.way(std::array::from_fn(|i| (spot[i] - grip[i]) / 16.0 * SCALE));
    std::array::from_fn(|i| pose.at[i] + by[i])
}

/// Where the hand holds it, in the pixels of its model, and where its first link starts.
pub const GRIP: Spot = [8.0, 3.0, 8.0];
pub const BUTT: Spot = [8.0, 11.0, 8.0];
/// Links from the butt to the tip, and how long one is, in pixels.
pub const LINKS: usize = 8;
pub const LINK: f32 = 3.0;
/// The axle of the reel, and where the fingers turn its crank, out at the side of the other hand.
pub const REEL: Spot = [8.0, 6.5, 11.0];
pub const CRANK: f32 = 2.0;
pub const KNOB: f32 = 4.6;

/// How far away the tip is, in blocks.
pub const DEPTH: f32 = 1.42;
/// Where the hand wants to be when nothing pulls.
const HAND: Spot = [0.53, -0.41, -0.60];
/// Degrees all links turn together when it is bent as far as it goes.
const MOST: f32 = 96.0;

/// The rod as it is drawn: the butt at the hand and every link at its own start, and the tip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bent {
    pub butt: Pose,
    pub links: [Pose; LINKS],
    pub tip: Spot,
}

impl Bent {
    /// The same in the left hand.
    pub fn mirrored(mut self) -> Self {
        for pose in std::iter::once(&mut self.butt).chain(&mut self.links) {
            pose.at[0] *= -1.0;
            pose.turn[1] *= -1.0;
            pose.turn[2] *= -1.0;
        }
        self.tip[0] *= -1.0;
        self
    }
}

/// Bends the rod from the hand to `tip`. `pull` is the way the line leads from there, `bend` how far it is bent towards
/// it, 1 for as far as it goes. The hand comes as near to `hand` as the length of the rod lets it.
pub fn bent(hand: Spot, tip: Spot, pull: Spot, bend: f32) -> Bent {
    const PIXEL: f32 = SCALE / 16.0;
    let butt = (BUTT[1] - GRIP[1]) * PIXEL;
    // the nearer to the tip, the thinner it is and the more it gives way
    let turns: [f32; LINKS] = {
        let all: f32 = (1..=LINKS).map(|i| i as f32).sum();
        let mut sum = 0.0;
        std::array::from_fn(|i| {
            sum += (i + 1) as f32 / all;
            (bend * MOST * sum).to_radians()
        })
    };
    let mut ends = [[butt, 0.0]; LINKS + 1];
    for i in 0..LINKS {
        let (sin, cos) = turns[i].sin_cos();
        ends[i + 1] = [
            ends[i][0] + LINK * PIXEL * cos,
            ends[i][1] + LINK * PIXEL * sin,
        ];
    }
    let [cx, cy] = ends[LINKS];
    let (long, off) = (cx.hypot(cy), cy.atan2(cx));
    let to = unit(std::array::from_fn(|i| tip[i] - hand[i]));
    let across = |way: Spot| -> Spot {
        let part = dot(way, to);
        std::array::from_fn(|i| way[i] - to[i] * part)
    };
    // a line that leads straight on bends it down
    let aside = across(unit(pull));
    let down = across([0.0, -1.0, 0.0]);
    let side = unit(mix3(down, aside, ease(dot(aside, aside).sqrt(), 0.05, 0.4)));
    let (sin, cos) = off.sin_cos();
    let along: Spot = std::array::from_fn(|i| to[i] * cos - side[i] * sin);
    let over: Spot = std::array::from_fn(|i| to[i] * sin + side[i] * cos);
    let from: Spot = std::array::from_fn(|i| tip[i] - to[i] * long);
    // the reel hangs on the side of the other hand, where the rod doesn't hide it
    let out = cross(along, over);
    let up = [-0.80, -0.10, 0.45];
    let (a, b) = (dot(up, over), dot(up, out));
    let (a, b) = (a / a.hypot(b).max(1e-5), b / a.hypot(b).max(1e-5));
    let piece = |[x, y]: [f32; 2], turn: f32| {
        let (sin, cos) = turn.sin_cos();
        let way: Spot = std::array::from_fn(|i| along[i] * cos + over[i] * sin);
        let top: Spot = std::array::from_fn(|i| (over[i] * cos - along[i] * sin) * a + out[i] * b);
        Pose::of(
            std::array::from_fn(|i| from[i] + along[i] * x + over[i] * y),
            cross(way, top),
            way,
        )
    };
    Bent {
        butt: piece([0.0, 0.0], 0.0),
        links: std::array::from_fn(|i| piece(ends[i], turns[i])),
        tip,
    }
}

/// What the rod is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// Seconds since the line was thrown, since it was pulled in, and since the fish was struck.
    pub cast: Option<f32>,
    pub pulled: Option<f32>,
    pub time: f32,
    /// How far it is bent, about -0.4 to 1.2.
    pub bend: f32,
    /// How far it is turned towards where the line leads: -1 left to 1 right.
    pub leads: f32,
    /// How much the line trembles, 0 to 1.
    pub trembles: f32,
    /// The other hand on the crank, 0 to 1, and the turns of the crank in degrees.
    pub reels: f32,
    pub crank: f32,
}

/// Where the hand wants to be. `goes` is how far the start of the line is from its usual place: a swing takes the whole
/// rod along.
pub fn hand(m: &Moment, goes: Spot) -> Spot {
    let cast = m.cast.unwrap_or(LONG_AGO);
    let pulled = m.pulled.unwrap_or(LONG_AGO);
    let load = m.bend.clamp(0.0, 1.0);
    let (sin, cos) = m.crank.to_radians().sin_cos();
    let (back, out) = throw(cast);
    let up = jolt(pulled, 0.03, 0.16);
    let at = [
        HAND[0] - 0.05 * load - 0.10 * out + 0.05 * back - 0.05 * m.leads * load,
        HAND[1] + 0.10 * load + 0.13 * back - 0.02 * out
            + 0.13 * up
            + 0.006 * cos * m.reels
            + 0.005 * m.trembles * (m.time * 63.0).sin()
            + 0.012 * wobble(cast - 0.3, 15.0, 0.2),
        HAND[2] + 0.04 * load + 0.10 * back - 0.16 * out + 0.10 * up + 0.006 * sin * m.reels,
    ];
    std::array::from_fn(|i| at[i] + goes[i] * 0.5)
}

/// Seconds since something that never happened.
const LONG_AGO: f32 = 1e3;

/// A throw, so many seconds after it: how far the rod is back over the shoulder, and how far out over the water.
fn throw(t: f32) -> (f32, f32) {
    (jolt(t, 0.02, 0.035), jolt(t - 0.06, 0.035, 0.09))
}

/// Where the tip is off the place where the game begins the line: a throw takes it back and then after the bobber, a
/// strike pulls it away. `along` is the way to the bobber, one block long, and the tip keeps to it, so that the piece of
/// line from here to there goes on with the rest without a corner.
pub fn off(m: &Moment, along: Spot) -> Spot {
    let (back, out) = throw(m.cast.unwrap_or(LONG_AGO));
    let up = jolt(m.pulled.unwrap_or(LONG_AGO), 0.025, 0.07);
    along.map(|v| v * (0.42 * out - 0.16 * back - 0.20 * up))
}

/// The place of the fingers on the crank, and how far it has turned. `left` when the rod is in the left hand: then the
/// crank is on the other side.
pub fn knob(crank: f32, left: bool) -> Spot {
    let (sin, cos) = crank.to_radians().sin_cos();
    let side = if left { KNOB } else { -KNOB };
    [REEL[0] + side, REEL[1] - CRANK * sin, REEL[2] + CRANK * cos]
}

/// What gives way in the rod: how far it is bent, on a spring.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Whip {
    pub at: f32,
    speed: f32,
}

impl Whip {
    /// One tick.
    pub fn step(&mut self, wants: f32) {
        const PARTS: u8 = 4;
        const DT: f32 = 0.05 / PARTS as f32;
        for _ in 0..PARTS {
            self.speed += ((wants - self.at) * 420.0 - self.speed * 11.0) * DT;
            self.at += self.speed * DT;
        }
        self.at = self.at.clamp(-0.45, 1.2);
    }

    /// The line is thrown: the tip stays behind and then whips past.
    pub fn throws(&mut self) {
        self.speed -= 9.0;
    }

    /// It is jerked up, or something jerks at the line.
    pub fn jerks(&mut self, hard: f32) {
        self.speed += hard;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the line starts with a field of view of 70 degrees in a wide window.
    const TIP: Spot = [0.928, -0.099, -1.42];

    fn far(a: Spot, b: Spot) -> f32 {
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
    }

    #[test]
    fn the_rod_reaches_from_the_hand_to_the_line_however_it_is_bent() {
        let tip = TIP;
        for bend in [-0.4, 0.0, 0.06, 0.5, 1.2] {
            for pull in [
                [0.0, -0.2, -1.0],
                [-0.8, -0.3, -0.5],
                [0.3, -0.9, -0.2],
                [0.0, 0.0, -1.0],
            ] {
                let rod = bent(HAND, tip, pull, bend);
                let last = rod.links[LINKS - 1];
                let way = last.way([0.0, LINK * SCALE / 16.0, 0.0]);
                assert!(
                    far(std::array::from_fn(|i| last.at[i] + way[i]), tip) < 1e-3,
                    "{bend} {pull:?}"
                );
                let up = rod.butt.way([0.0, (BUTT[1] - GRIP[1]) * SCALE / 16.0, 0.0]);
                assert!(
                    far(
                        std::array::from_fn(|i| rod.butt.at[i] + up[i]),
                        rod.links[0].at
                    ) < 1e-3
                );
                assert!(
                    far(rod.butt.at, HAND) < 0.5,
                    "the hand is at {:?} with {bend}",
                    rod.butt.at
                );
            }
        }
    }

    #[test]
    fn the_hand_is_in_the_view_before_anything_was_thrown() {
        let at = hand(&Moment::default(), [0.0; 3]);
        assert!(far(at, HAND) < 0.01, "{at:?}");
    }

    #[test]
    fn a_load_bends_the_tip_towards_the_line() {
        let (tip, pull) = (TIP, unit([-0.5, -0.4, -0.7]));
        let points = |bend: f32| {
            dot(
                bent(HAND, tip, pull, bend).links[LINKS - 1].way([0.0, 1.0, 0.0]),
                pull,
            )
        };
        assert!(points(1.0) > points(0.3) && points(0.3) > points(0.0));
    }

    #[test]
    fn the_rod_never_jumps() {
        let tip = TIP;
        let mut last = None::<Bent>;
        for i in 0..2000 {
            let t = i as f32 / 1000.0;
            let turn = t * 3.0;
            let pull = [turn.sin() * 0.9, -0.3, -turn.cos().abs()];
            let rod = bent(HAND, tip, pull, 0.4 + 0.7 * (t * 5.0).sin());
            if let Some(last) = last {
                assert!(far(last.butt.at, rod.butt.at) < 0.02);
                for (a, b) in last.links.iter().zip(&rod.links) {
                    let moved = far(a.way([0.0, 0.0, 1.0]), b.way([0.0, 0.0, 1.0]));
                    assert!(moved < 0.05, "the reel turns round at {t}: {moved}");
                }
            }
            last = Some(rod);
        }
    }

    #[test]
    fn a_throw_whips_back_and_then_past_its_rest() {
        let mut whip = Whip::default();
        whip.throws();
        let mut seen = Vec::new();
        for _ in 0..40 {
            whip.step(0.06);
            seen.push(whip.at);
        }
        let (least, most) = seen
            .iter()
            .fold((1.0_f32, -1.0_f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(least < -0.1 && most > 0.12, "{least} {most}");
        assert!((seen[39] - 0.06).abs() < 0.02, "it is still at last");
    }
}
