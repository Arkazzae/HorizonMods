//! Lays the neck, the head and the vines of a Vine Snatcher along curves, so that they can reach whoever it hunts.
//! Lengths are in sixteenths of a block from the mob's origin, y goes up. Nothing here knows about the game.

use crate::models::Model;
use std::f32::consts::{PI, TAU};

pub type V = [f32; 3];

/// Bones along the neck and along each vine, and their length in the model.
const NECK: usize = 4;
const JOINTS: usize = 9;
const BONE: f32 = 8.0;
const NECK_BONE: f32 = 11.0;
/// Joints from here on wind around the prey.
const WIND: usize = 4;
/// Where the hanging form holds on.
const CEILING: f32 = 48.0;
/// From the hinge of the jaws to the middle of what they bite.
pub const BITE: f32 = 6.5;
/// Ticks a sprout needs to stand up.
const GROWS: f32 = 65.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Folded up, with only the berries in sight.
    Wait,
    /// Awake, swaying in front of its prey.
    Watch,
    /// The vines draw back and strike.
    Lash,
    /// The prey hangs on the vines.
    Reel,
    /// Its head is in the jaws.
    Chew,
    /// Lets go and draws back.
    Spit,
    Grow,
    Die,
}

impl Mood {
    pub fn of(clip: &str) -> Self {
        match clip {
            "reveal" => Self::Watch,
            "grab" => Self::Lash,
            "reel" => Self::Reel,
            "chew" => Self::Chew,
            "spit" => Self::Spit,
            "grow" => Self::Grow,
            "die" => Self::Die,
            _ => Self::Wait,
        }
    }
    /// Whether the vines hold somebody.
    pub fn holds(self) -> bool {
        matches!(self, Self::Reel | Self::Chew)
    }
}

/// Ticks from one bite to the next, and how many there are.
pub const CHEW: f32 = 14.;
pub const BITES: i64 = 3;

/// How far apart the jaws are in the eyes of the prey: 0 is shut, from 1 on they are out of sight.
/// `gap` is how far its head still is from the plant, in sixteenths of a block.
pub fn view(mood: Mood, age: f32, gap: f32) -> f32 {
    match mood {
        // The tips of the teeth come into sight just before the first bite.
        Mood::Reel => 0.62 + ((gap - 18.) / 26.).clamp(0., 1.) * 0.5,
        Mood::Chew => {
            let t = age.rem_euclid(CHEW);
            let shut = if age < CHEW {
                0.62 * (1. - smooth(age / 2.))
            } else {
                0.
            };
            let opens = smooth((t - 3.) / 6.);
            let snaps = smooth((t - 11.) / 3.);
            shut.max(0.4 * opens * (1. - snaps))
        }
        Mood::Spit => smooth(age / 7.) * 1.15,
        _ => 1.2,
    }
}

/// What the rig has to know about this frame.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub rooted: bool,
    pub mood: Mood,
    /// Ticks since the mood changed.
    pub age: f32,
    /// The clock, in ticks, and what passed since the last frame.
    pub now: f32,
    pub dt: f32,
    /// The eyes of its prey.
    pub prey: Option<V>,
    /// Which way it looks when it has none, in radians. 0 is +z.
    pub rest: f32,
}

/// Where one bone goes: offset, turn (radians about z, then y, then x) and size.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub bone: usize,
    pub at: V,
    pub turn: V,
    pub size: V,
}

pub struct Rig {
    base: usize,
    maw: usize,
    neck: Vec<usize>,
    vines: Vec<Vec<usize>>,
    /// Where the head is, how fast it moves and where it points.
    head: V,
    speed: V,
    dir: V,
    lines: [[V; JOINTS + 1]; 4],
    /// Which two vines strike.
    first: [usize; 2],
    aim: f32,
    eye: V,
    awake: bool,
    started: bool,
    /// How far the neck has turned into a stalk, 0 to 1.
    straight: f32,
}

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V, k: f32) -> V {
    a.map(|v| v * k)
}
pub fn mix(a: V, b: V, t: f32) -> V {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn length(a: V) -> f32 {
    dot(a, a).sqrt()
}
pub fn unit(a: V) -> V {
    let l = length(a);
    if l < 1e-4 {
        [0., 0., 1.]
    } else {
        mul(a, 1. / l)
    }
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn flat(angle: f32) -> V {
    [angle.sin(), 0., angle.cos()]
}
fn turned(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}
pub fn bezier(p: [V; 4], t: f32) -> V {
    let u = 1. - t;
    let w = [u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t];
    [0, 1, 2].map(|i| (0..4).map(|k| p[k][i] * w[k]).sum())
}
/// A smooth line through points, `t` from 0 to 1.
pub fn through(points: &[V], t: f32) -> V {
    let last = points.len() - 1;
    let at = (t.clamp(0., 1.) * last as f32).min(last as f32 - 1e-3);
    let i = at as usize;
    let f = at - i as f32;
    let p = |k: isize| points[(i as isize + k).clamp(0, last as isize) as usize];
    let [a, b, c, d] = [p(-1), p(0), p(1), p(2)];
    [0, 1, 2].map(|k| {
        0.5 * (2. * b[k]
            + (c[k] - a[k]) * f
            + (2. * a[k] - 5. * b[k] + 4. * c[k] - d[k]) * f * f
            + (3. * b[k] - a[k] - 3. * c[k] + d[k]) * f * f * f)
    })
}
/// `N` points at equal distances along a curve.
pub fn even<const N: usize>(curve: impl Fn(f32) -> V) -> [V; N] {
    const FINE: usize = 48;
    let mut fine = [[0.; 3]; FINE + 1];
    let mut run = [0.; FINE + 1];
    for i in 0..=FINE {
        fine[i] = curve(i as f32 / FINE as f32);
        if i > 0 {
            run[i] = run[i - 1] + length(sub(fine[i], fine[i - 1]));
        }
    }
    let mut k = 1;
    std::array::from_fn(|n| {
        let want = run[FINE] * n as f32 / (N - 1) as f32;
        while k < FINE && run[k] < want {
            k += 1;
        }
        let gap = (run[k] - run[k - 1]).max(1e-4);
        mix(
            fine[k - 1],
            fine[k],
            ((want - run[k - 1]) / gap).clamp(0., 1.),
        )
    })
}

/// Turns about z, then y, then x that carry +z to `z` and keep +y as close to `up` as it goes.
pub fn frame(z: V, up: V) -> (V, V) {
    let z = unit(z);
    let mut x = cross(up, z);
    if length(x) < 0.05 {
        x = cross([0.31, 0., 0.95], z);
    }
    let x = unit(x);
    let y = cross(z, x);
    let b = (-x[2]).clamp(-1., 1.).asin();
    ([y[2].atan2(z[2]), b, x[1].atan2(x[0])], y)
}

impl Rig {
    pub fn new(model: &Model) -> Option<Self> {
        let named = |prefix: String, count: usize| {
            (0..count)
                .map(|i| model.bone(&format!("{prefix}{i}")))
                .collect::<Option<Vec<_>>>()
        };
        Some(Self {
            base: model.bone("base")?,
            maw: model.bone("maw")?,
            neck: named("neck".into(), NECK)?,
            vines: (0..4)
                .map(|i| named(format!("vine{i}_"), JOINTS))
                .collect::<Option<_>>()?,
            head: [0.; 3],
            speed: [0.; 3],
            dir: [0., 0., 1.],
            lines: [[[0.; 3]; JOINTS + 1]; 4],
            first: [0, 1],
            aim: 0.,
            eye: [0., 26., 60.],
            awake: false,
            started: false,
            straight: 0.,
        })
    }

    /// Where the hinge of the jaws is and where they point.
    #[cfg(test)]
    pub fn head(&self) -> (V, V) {
        (self.head, self.dir)
    }

    /// Moves everything on by a frame and says where the bones go.
    pub fn step(&mut self, s: &Scene) -> Vec<Place> {
        let fresh = !self.started;
        if fresh {
            self.aim = s.rest;
        }
        self.started = true;
        if let Some(eye) = s.prey {
            self.eye = eye;
        }
        let awake = !matches!(s.mood, Mood::Wait | Mood::Grow | Mood::Die);
        let bearing = self.eye[0].atan2(self.eye[2]);
        if awake {
            if !self.awake {
                // The two that stand closest to the prey do the catching.
                let mut order = [0, 1, 2, 3];
                order.sort_by(|a, b| {
                    let off = |i: usize| turned(root(i, s.rest), bearing).abs();
                    off(*a).total_cmp(&off(*b))
                });
                self.first = [order[0], order[1]];
            }
            self.aim += turned(self.aim, bearing) * ease(0.35, s.dt, fresh);
        }
        self.awake = awake;

        self.lead(s, fresh);
        let mut out = Vec::with_capacity(2 + NECK + 4 * JOINTS);
        // A sprout grows out of its base, a dying one sinks back into it.
        let rise = match s.mood {
            Mood::Grow => smooth(s.age / GROWS).max(0.05),
            Mood::Die => 1. - 0.45 * smooth(s.age / 20.),
            _ => 1.,
        };
        let beat = (s.now * if s.mood == Mood::Chew { 0.62 } else { 0.11 }).sin();
        let throb = 1. + beat * if s.mood == Mood::Chew { 0.035 } else { 0.014 };
        out.push(Place {
            bone: self.base,
            at: [0., if s.rooted { 0. } else { CEILING }, 0.],
            turn: [0., 0., if s.rooted { 0. } else { PI }],
            size: [
                rise.sqrt() * throb,
                rise * (2. - throb),
                rise.sqrt() * throb,
            ],
        });
        self.lay_neck(s, rise, fresh, &mut out);
        self.lay_vines(s, rise, fresh, &mut out);
        out
    }

    /// Takes the head where the mood wants it.
    fn lead(&mut self, s: &Scene, fresh: bool) {
        let ahead = flat(self.aim);
        let side = [ahead[2], 0., -ahead[0]];
        let eye = self.eye;
        let gap = eye[0].hypot(eye[2]);
        let sway = (s.now * 0.085).sin();
        let slow = (s.now * 0.047 + 1.3).sin();
        let place = |out: f32, y: f32, across: f32| {
            add(add(mul(ahead, out), [0., y, 0.]), mul(side, across))
        };
        let near = smooth((56. - gap) / 34.);
        let (goal, point, pull) = match s.mood {
            Mood::Wait | Mood::Grow if s.rooted => (
                place(3. + slow * 0.6, 17. + sway * 0.4, sway * 0.8),
                [0., 1.9, 0.],
                0.10,
            ),
            Mood::Wait | Mood::Grow => (
                place(3. + slow, 32. + sway * 0.6, sway * 1.4),
                [0., -1.9, 0.],
                0.10,
            ),
            Mood::Die => (
                place(17., if s.rooted { 5. } else { 14. }, 5.),
                [0., -0.9, 0.],
                0.16,
            ),
            Mood::Watch => {
                // It weaves like a snake, and now and then its head jerks.
                let jerk = if (s.now * 0.021).sin() > 0.86 {
                    (s.now * 1.9).sin() * 0.9
                } else {
                    0.
                };
                let y = if s.rooted { 41. } else { 20. };
                (
                    place(8. + slow * 1.6, y + sway * 1.4, sway * 4.6 + jerk),
                    [0.; 3],
                    0.2,
                )
            }
            Mood::Lash => {
                // Back like a cobra, then forward with the vines.
                let strike = smooth((s.age - 9.) / 5.);
                let y = if s.rooted {
                    45. - 4. * strike
                } else {
                    27. - 6. * strike
                };
                (place(-3. + 14. * strike, y, sway * 2.), [0.; 3], 0.45)
            }
            Mood::Reel => {
                let shake = (s.now * 1.3).sin();
                let y = if s.rooted { 42. } else { 23. };
                let wait = place(10., y + shake * 0.8, shake * 1.1);
                // It opens over the prey as soon as that is close.
                let over = add(eye, add(mul(ahead, -5.), [0., 13., 0.]));
                (mix(wait, over, near), [0., -0.35 * near, 0.], 0.4)
            }
            Mood::Chew => {
                // It worries the head from side to side, hardest right after a bite.
                let bite = (-(s.age.rem_euclid(14.)) / 4.5).exp();
                let shake = (s.now * 1.55).sin() * bite;
                let from = unit(add(
                    add(mul(ahead, 0.72), [0., -0.7, 0.]),
                    mul(side, shake * 0.3),
                ));
                self.dir = from;
                self.head = sub(eye, mul(from, BITE - 1.4 * bite));
                self.head = add(self.head, mul(side, shake * 1.1));
                self.speed = [0.; 3];
                return;
            }
            Mood::Spit => {
                let back = smooth(s.age / 8.);
                let y = if s.rooted { 46. } else { 28. };
                (
                    place(-2. * back, y, sway * 3.),
                    [0., 0.5 * (1. - back), 0.],
                    0.35,
                )
            }
        };
        let look = if self.awake {
            unit(sub(eye, self.head))
        } else {
            ahead
        };
        let want = unit(add(look, point));
        if fresh {
            self.head = goal;
            self.dir = want;
            return;
        }
        // A spring in small steps, so that the frame rate doesn't matter.
        let mut left = s.dt.min(6.);
        while left > 0. {
            let h = left.min(0.5);
            let force = mul(sub(goal, self.head), pull);
            self.speed = mul(
                add(self.speed, mul(force, h)),
                (-1.7 * pull.sqrt() * h).exp(),
            );
            self.head = add(self.head, mul(self.speed, h));
            left -= h;
        }
        self.dir = unit(mix(self.dir, want, ease(pull * 1.1, s.dt, false)));
    }

    fn lay_neck(&mut self, s: &Scene, rise: f32, fresh: bool, out: &mut Vec<Place>) {
        let up = if s.rooted { 1. } else { -1. };
        let foot = [0., if s.rooted { 8. * rise } else { CEILING - 8. }, 0.];
        let ahead = flat(self.aim);
        let nape = sub(self.head, mul(self.dir, 3.5));
        let far = length(sub(nape, foot));
        // What the distance doesn't use up goes into the bend.
        let slack = (50. - far).max(0.);
        let lean = add(
            [0., up * (12. + slack * 0.5), 0.],
            mul(ahead, -7. - slack * 0.42),
        );
        // The shut bud stands straight on its stalk.
        let stands = matches!(s.mood, Mood::Wait | Mood::Grow);
        self.straight += (f32::from(u8::from(stands)) - self.straight) * ease(0.08, s.dt, fresh);
        let bend = 11. + slack * 0.28;
        let curve = [
            foot,
            add(foot, mix(lean, [0., up * 3., 0.], self.straight)),
            sub(nape, mul(self.dir, bend + (3. - bend) * self.straight)),
            nape,
        ];
        let line: [V; NECK + 1] = even(|t| bezier(curve, t));
        let mut top = mul(ahead, -up);
        for (i, &bone) in self.neck.iter().enumerate() {
            let along = sub(line[i + 1], line[i]);
            let (turn, y) = frame(along, top);
            top = y;
            let swell = 1. + 0.05 * (s.now * 0.13 - i as f32 * 0.8).sin();
            let gulp = if s.mood == Mood::Chew {
                // What it swallows travels down the neck.
                let at = NECK as f32 - (s.now * 0.42).rem_euclid(NECK as f32 + 3.);
                0.3 * (-(i as f32 - at).powi(2) / 1.6).exp()
            } else {
                0.
            };
            let wide = (swell + gulp) * rise.sqrt();
            out.push(Place {
                bone,
                at: line[i],
                turn,
                size: [wide, wide, length(along) / NECK_BONE],
            });
        }
        // It cocks its head now and then.
        let tilt = if self.awake && !s.mood.holds() {
            let t = (s.now * 0.031).sin();
            t * t * t * 0.42
        } else {
            0.
        };
        let side = [self.dir[2], 0., -self.dir[0]];
        let (turn, _) = frame(self.dir, add([0., 1., 0.], mul(side, tilt)));
        out.push(Place {
            bone: self.maw,
            at: self.head,
            turn,
            size: [rise.max(0.3); 3],
        });
    }

    fn lay_vines(&mut self, s: &Scene, rise: f32, fresh: bool, out: &mut Vec<Place>) {
        for i in 0..4 {
            let rank = self.first.iter().position(|v| *v == i);
            let (goal, speed) = self.route(s, i, rank);
            for (j, want) in goal.into_iter().enumerate() {
                // The tip whips ahead of the rest in a strike and trails behind it otherwise.
                let late = 1. - 0.45 * j as f32 / JOINTS as f32;
                let t = ease(
                    speed * if s.mood == Mood::Lash { 1. } else { late },
                    s.dt,
                    fresh,
                );
                self.lines[i][j] = mix(self.lines[i][j], want, t);
            }
            let line = &self.lines[i];
            let mut top = [0., 1., 0.];
            for (j, &bone) in self.vines[i].iter().enumerate() {
                let along = sub(line[j + 1], line[j]);
                let (turn, y) = frame(along, top);
                top = y;
                let wide = rise.sqrt();
                out.push(Place {
                    bone,
                    at: line[j],
                    turn,
                    size: [wide, wide, (length(along) / BONE).max(0.02)],
                });
            }
        }
    }

    /// The line a vine wants to take, and how quickly it gets there.
    fn route(&self, s: &Scene, i: usize, rank: Option<usize>) -> ([V; JOINTS + 1], f32) {
        let up = if s.rooted { 1. } else { -1. };
        let ground = if s.rooted { 0. } else { CEILING };
        let spread = root(i, s.rest);
        let out = flat(spread);
        let turn = [out[2], 0., -out[0]];
        let from = add(mul(out, 4.6), [0., ground + up * 6.5, 0.]);
        let wave = |speed: f32, shift: f32| (s.now * speed + shift + i as f32 * 1.9).sin();
        let ahead = flat(self.aim);
        let side = [ahead[2], 0., -ahead[0]];
        let hand = if turned(self.aim, spread) > 0. {
            1.
        } else {
            -1.
        };
        let resting = || -> [V; JOINTS + 1] {
            let bend = if i % 2 == 0 { 1. } else { -1. };
            if s.rooted {
                // Over the roots, down to the ground and away in a curl.
                let at = |r: f32, y: f32, c: f32| {
                    add(add(mul(out, r), [0., y, 0.]), mul(turn, c * bend))
                };
                let crawl = wave(0.05, 0.) * 2.;
                let points = [
                    from,
                    at(11., 11. + wave(0.07, 1.), 0.),
                    at(19., 3.2, 2. + crawl * 0.4),
                    at(28., 1.3, 7. + crawl),
                    at(34., 1.3, 17. + crawl),
                    at(29., 1.5 + wave(0.06, 2.).max(0.) * 2., 24. - crawl),
                    at(23., 2.2 + wave(0.06, 2.).max(0.) * 5., 19. - crawl),
                ];
                even(|t| through(&points, t))
            } else {
                // A curtain, like the cave vines around it.
                let drop = [44., 36., 50., 40.][i];
                let at = |r: f32, y: f32, c: f32| {
                    add(add(mul(out, r), [0., CEILING - y, 0.]), mul(turn, c * bend))
                };
                let points = [
                    from,
                    at(11., 6., 0.),
                    at(14. + wave(0.04, 0.), drop * 0.42, wave(0.05, 1.) * 1.5),
                    at(
                        13. + wave(0.04, 1.) * 1.6,
                        drop * 0.74,
                        wave(0.05, 2.) * 2.6,
                    ),
                    at(15. + wave(0.04, 2.) * 2., drop, 2. + wave(0.05, 3.) * 3.4),
                    at(
                        19. + wave(0.04, 2.) * 2.,
                        drop - 3.,
                        4. + wave(0.05, 3.) * 3.4,
                    ),
                ];
                even(|t| through(&points, t))
            }
        };
        // Up in the air with its hook towards the prey.
        let raised = |back: f32| -> [V; JOINTS + 1] {
            // Like the arms of a mantis: out, up, and hooked over the front.
            let level = if s.rooted { 38. } else { 27. };
            let lead = if rank.is_some() { 1. } else { 0.4 };
            let tip = add(
                add(
                    mul(ahead, 21. * lead - back * 26.),
                    mul(side, hand * (21. + back * 4.)),
                ),
                [0., level + back * 9. + wave(0.12, 0.) * 2.2, 0.],
            );
            let elbow = add(
                add(mul(ahead, 3. * lead - back * 12.), mul(side, hand * 25.)),
                [0., level - 9. + back * 6., 0.],
            );
            let hook = add(
                tip,
                add(mul(ahead, 6.), [0., -6. + wave(0.3, 0.) * 0.8, 0.]),
            );
            let points = [
                from,
                add(from, add(mul(out, 9.), [0., up * 5., 0.])),
                elbow,
                tip,
                hook,
            ];
            even(|t| through(&points, t))
        };
        // Taut to the prey, then around it.
        let caught = |loose: f32| -> [V; JOINTS + 1] {
            let far = self.eye[0].hypot(self.eye[2]);
            // Chest and waist for the first pair, legs for the other.
            let low = match rank {
                Some(0) => 9.,
                Some(_) => 14.5,
                None if i % 2 == 0 => 19.5,
                None => 23.,
            };
            let middle = add(self.eye, [0., -low, 0.]);
            let radius = if low > 17. { 6.4 } else { 8.6 } + loose * 9.;
            // A quarter turn for each piece: the coil is square, like everything it holds.
            let start = self.aim + PI + hand * PI / 4.;
            let wind = |t: f32| {
                let angle = start + hand * t * (JOINTS - WIND) as f32 * PI / 2.;
                add(
                    add(middle, mul(flat(angle), radius)),
                    [0., (0.5 - t) * 6., 0.],
                )
            };
            let near = wind(0.);
            let lift = (far * 0.10).min(9.) + 3.;
            let shoulder = add(from, add(mul(out, 5.), [0., up * 5., 0.]));
            std::array::from_fn(|j| {
                if j <= WIND {
                    let t = j as f32 / WIND as f32;
                    let mut p = bezier(
                        [
                            from,
                            shoulder,
                            add(mix(from, near, 0.62), [0., lift, 0.]),
                            near,
                        ],
                        t,
                    );
                    // A rope under load trembles.
                    let hum = (s.now * 2.3 + j as f32 * 1.4).sin() * (PI * t).sin();
                    p[1] += hum * 0.7;
                    p
                } else {
                    let last = (JOINTS - WIND) as f32;
                    let t = (j - WIND) as f32;
                    // The last piece stops halfway along a side, and its thorn lies on the rest.
                    if j < JOINTS {
                        wind(t / last)
                    } else {
                        mix(wind((t - 1.) / last), wind(t / last), 0.45)
                    }
                }
            })
        };
        match s.mood {
            Mood::Wait => (resting(), 0.13),
            Mood::Grow => (resting(), 0.3),
            Mood::Die => (resting(), 0.22),
            Mood::Watch if rank.is_some() => (raised(0.), 0.2),
            Mood::Watch => (resting(), 0.2),
            Mood::Spit => (raised(0.7), 0.3),
            Mood::Lash if rank.is_none() => (raised(0.), 0.25),
            Mood::Lash if s.age < 9. || s.prey.is_none() => (raised(1.), 0.38),
            Mood::Lash => {
                // Out in a wide loop that closes when it lands.
                (caught(1. - smooth((s.age - 9.) / 5.)), 0.62)
            }
            Mood::Reel if rank.is_none() => {
                // The other two help as soon as they can reach.
                if self.eye[0].hypot(self.eye[2]) < 46. {
                    (caught(0.), 0.4)
                } else {
                    (raised(0.), 0.3)
                }
            }
            Mood::Reel | Mood::Chew => (caught(0.), 1.6),
        }
    }
}

/// Which way a vine leaves the base.
fn root(i: usize, rest: f32) -> f32 {
    rest + PI / 4. + i as f32 * PI / 2. + [0.12, -0.2, 0.16, -0.08][i]
}

pub fn ease(rate: f32, dt: f32, fresh: bool) -> f32 {
    if fresh { 1. } else { 1. - (-rate * dt).exp() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rigs() -> impl Iterator<Item = (bool, Rig)> {
        crate::models::all()
            .filter(|m| m.id.starts_with("vine_snatcher"))
            .map(|m| (m.id.ends_with("_ground"), Rig::new(m).unwrap()))
    }
    fn scene(rooted: bool, mood: Mood, prey: V) -> Scene {
        Scene {
            rooted,
            mood,
            age: 0.,
            now: 0.,
            dt: 1.,
            prey: Some(prey),
            rest: 0.4,
        }
    }
    fn play(rig: &mut Rig, mut s: Scene, ticks: usize) -> Vec<Place> {
        let mut last = Vec::new();
        for _ in 0..ticks {
            last = rig.step(&s);
            s.age += s.dt;
            s.now += s.dt;
        }
        last
    }

    #[test]
    fn turns_carry_the_z_axis_to_the_wanted_direction() {
        for z in [
            [0., 0., 1.],
            [1., 0.2, -0.3],
            [-0.4, -0.9, 0.1],
            [0., 1., 0.],
        ] {
            let ([a, b, c], _) = frame(z, [0., 1., 0.]);
            let ((sa, ca), (sb, cb), (sc, cc)) = (a.sin_cos(), b.sin_cos(), c.sin_cos());
            let got = [ca * sb * cc + sa * sc, ca * sb * sc - sa * cc, ca * cb];
            assert!(length(sub(got, unit(z))) < 1e-3, "{z:?} became {got:?}");
        }
    }

    #[test]
    fn every_moving_bone_gets_a_finite_place_in_every_mood() {
        let moods = [
            Mood::Wait,
            Mood::Watch,
            Mood::Lash,
            Mood::Reel,
            Mood::Chew,
            Mood::Spit,
            Mood::Grow,
            Mood::Die,
        ];
        for (rooted, mut rig) in rigs() {
            for mood in moods {
                for prey in [[0., 26., 0.], [90., 26., -40.], [-3., -20., 12.]] {
                    let places = play(&mut rig, scene(rooted, mood, prey), 12);
                    assert_eq!(places.len(), 2 + NECK + 4 * JOINTS);
                    for p in places {
                        assert!(
                            p.at.iter()
                                .chain(&p.turn)
                                .chain(&p.size)
                                .all(|v| v.is_finite())
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn jaws_close_on_the_eyes_and_the_vines_reach_the_chest() {
        for (rooted, mut rig) in rigs() {
            let eye = [-9., 30., 14.];
            play(&mut rig, scene(rooted, Mood::Reel, eye), 20);
            play(&mut rig, scene(rooted, Mood::Chew, eye), 30);
            let (head, dir) = rig.head();
            assert!(length(sub(add(head, mul(dir, BITE)), eye)) < 3.);
            assert!(dir[1] < -0.4, "it bites from above");
            for i in rig.first {
                let tip = rig.lines[i][JOINTS];
                let away = (tip[0] - eye[0]).hypot(tip[2] - eye[2]);
                assert!((4.5..9.).contains(&away), "{away}");
            }
        }
    }

    #[test]
    fn the_frame_rate_does_not_change_where_the_head_ends_up() {
        for (rooted, _) in rigs() {
            let ends = [0.2, 1.].map(|dt| {
                let mut rig = rigs().find(|(r, _)| *r == rooted).unwrap().1;
                rig.step(&scene(rooted, Mood::Wait, [0., 26., 70.]));
                let s = Scene {
                    dt,
                    ..scene(rooted, Mood::Lash, [0., 26., 70.])
                };
                play(&mut rig, s, (13. / dt) as usize);
                rig.head
            });
            assert!(length(sub(ends[0], ends[1])) < 4., "{ends:?}");
        }
    }
}
