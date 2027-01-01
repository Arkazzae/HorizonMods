//! Lays the neck, the head and the vines of a Glow Bud along curves, so that it sways and unfolds.
//! Lengths are in sixteenths of a block from the mob's origin, y goes up.

use crate::mob_models::{Frame, Limbs, Pose};
use crate::models::Model;
use crate::snatcher::rig::{Place, V, add, bezier, ease, even, flat, frame, length, mix, mul, smooth, sub, through, unit};
use std::f32::consts::PI;

/// Bones along the neck and along each vine, and their length in the model.
const NECK: usize = 4;
const JOINTS: usize = 9;
const BONE: f32 = 8.0;
const NECK_BONE: f32 = 11.0;
/// Where the neck leaves the base.
const FOOT: f32 = 8.0;
/// Ticks a sprout needs to stand up.
const GROWS: f32 = 65.0;
/// Which way it leans, in radians. 0 is +z.
const LEANS: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    /// Folded up, with only the berries in sight.
    Shut,
    Open,
    Grow,
    Die,
}

impl Mood {
    fn of(clip: &str) -> Self {
        match clip {
            "open" => Self::Open,
            "grow" => Self::Grow,
            "die" => Self::Die,
            _ => Self::Shut,
        }
    }
}

/// What the rig has to know about this frame.
#[derive(Clone, Copy, Debug)]
struct Scene {
    mood: Mood,
    /// Ticks since the mood changed.
    age: f32,
    /// The clock, in ticks, and what passed since the last frame.
    now: f32,
    dt: f32,
}

struct Rig {
    base: usize,
    maw: usize,
    neck: Vec<usize>,
    vines: Vec<Vec<usize>>,
    /// Where the head is, how fast it moves and where it points.
    head: V,
    speed: V,
    dir: V,
    lines: [[V; JOINTS + 1]; 4],
    started: bool,
    /// How far the neck has turned into a stalk, 0 to 1.
    straight: f32,
}

impl Rig {
    fn new(model: &Model) -> Option<Self> {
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
            started: false,
            straight: 0.,
        })
    }

    /// Moves everything on by a frame and says where the bones go.
    fn step(&mut self, s: &Scene) -> Vec<Place> {
        let fresh = !self.started;
        self.started = true;
        self.lead(s, fresh);
        let mut out = Vec::with_capacity(2 + NECK + 4 * JOINTS);
        // A sprout grows out of its base, a dying one sinks back into it.
        let rise = match s.mood {
            Mood::Grow => smooth(s.age / GROWS).max(0.05),
            Mood::Die => 1. - 0.45 * smooth(s.age / 20.),
            _ => 1.,
        };
        let throb = 1. + (s.now * 0.11).sin() * 0.014;
        out.push(Place {
            bone: self.base,
            at: [0.; 3],
            turn: [0.; 3],
            size: [rise.sqrt() * throb, rise * (2. - throb), rise.sqrt() * throb],
        });
        self.lay_neck(s, rise, fresh, &mut out);
        self.lay_vines(s, rise, fresh, &mut out);
        out
    }

    /// Takes the head where the mood wants it.
    fn lead(&mut self, s: &Scene, fresh: bool) {
        let ahead = flat(LEANS);
        let side = [ahead[2], 0., -ahead[0]];
        let sway = (s.now * 0.085).sin();
        let slow = (s.now * 0.047 + 1.3).sin();
        let place =
            |out: f32, y: f32, across: f32| add(add(mul(ahead, out), [0., y, 0.]), mul(side, across));
        let (goal, point, pull) = match s.mood {
            Mood::Shut | Mood::Grow => {
                (place(3. + slow * 0.6, 17. + sway * 0.4, sway * 0.8), [0., 1.9, 0.], 0.10)
            }
            Mood::Die => (place(17., 5., 5.), [0., -0.9, 0.], 0.16),
            Mood::Open => (place(3. + slow * 0.5, 18. + sway * 0.5, sway * 0.6), [0., 5., 0.], 0.05),
        };
        let want = unit(add(ahead, point));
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
            self.speed = mul(add(self.speed, mul(force, h)), (-1.7 * pull.sqrt() * h).exp());
            self.head = add(self.head, mul(self.speed, h));
            left -= h;
        }
        self.dir = unit(mix(self.dir, want, ease(pull * 1.1, s.dt, false)));
    }

    fn lay_neck(&mut self, s: &Scene, rise: f32, fresh: bool, out: &mut Vec<Place>) {
        let foot = [0., FOOT * rise, 0.];
        let ahead = flat(LEANS);
        let nape = sub(self.head, mul(self.dir, 3.5));
        // What the distance doesn't use up goes into the bend.
        let slack = (50. - length(sub(nape, foot))).max(0.);
        let lean = add([0., 12. + slack * 0.5, 0.], mul(ahead, -7. - slack * 0.42));
        // It stands straight on its stalk, shut or open, and goes limp when it wilts.
        let stands = s.mood != Mood::Die;
        self.straight += (f32::from(u8::from(stands)) - self.straight) * ease(0.08, s.dt, fresh);
        let bend = 11. + slack * 0.28;
        let curve = [
            foot,
            add(foot, mix(lean, [0., 3., 0.], self.straight)),
            sub(nape, mul(self.dir, bend + (3. - bend) * self.straight)),
            nape,
        ];
        let line: [V; NECK + 1] = even(|t| bezier(curve, t));
        let mut top = mul(ahead, -1.);
        for (i, &bone) in self.neck.iter().enumerate() {
            let along = sub(line[i + 1], line[i]);
            let (turn, y) = frame(along, top);
            top = y;
            let wide = (1. + 0.05 * (s.now * 0.13 - i as f32 * 0.8).sin()) * rise.sqrt();
            out.push(Place {
                bone,
                at: line[i],
                turn,
                size: [wide, wide, length(along) / NECK_BONE],
            });
        }
        let (turn, _) = frame(self.dir, [0., 1., 0.]);
        out.push(Place {
            bone: self.maw,
            at: self.head,
            turn,
            size: [rise.max(0.3); 3],
        });
    }

    fn lay_vines(&mut self, s: &Scene, rise: f32, fresh: bool, out: &mut Vec<Place>) {
        let speed = match s.mood {
            Mood::Shut | Mood::Open => 0.13,
            Mood::Grow => 0.3,
            Mood::Die => 0.22,
        };
        for i in 0..4 {
            for (j, want) in route(i, s.now).into_iter().enumerate() {
                // The tip trails behind the rest.
                let late = 1. - 0.45 * j as f32 / JOINTS as f32;
                self.lines[i][j] = mix(self.lines[i][j], want, ease(speed * late, s.dt, fresh));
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
}

/// The line a vine wants to take: over the roots, down to the ground and away in a curl.
fn route(i: usize, now: f32) -> [V; JOINTS + 1] {
    let out = flat(LEANS + PI / 4. + i as f32 * PI / 2. + [0.12, -0.2, 0.16, -0.08][i]);
    let turn = [out[2], 0., -out[0]];
    let bend = if i % 2 == 0 { 1. } else { -1. };
    let wave = |speed: f32, shift: f32| (now * speed + shift + i as f32 * 1.9).sin();
    let at = |r: f32, y: f32, c: f32| add(add(mul(out, r), [0., y, 0.]), mul(turn, c * bend));
    let crawl = wave(0.05, 0.) * 2.;
    let points = [
        add(mul(out, 4.6), [0., 6.5, 0.]),
        at(11., 11. + wave(0.07, 1.), 0.),
        at(19., 3.2, 2. + crawl * 0.4),
        at(28., 1.3, 7. + crawl),
        at(34., 1.3, 17. + crawl),
        at(29., 1.5 + wave(0.06, 2.).max(0.) * 2., 24. - crawl),
        at(23., 2.2 + wave(0.06, 2.).max(0.) * 5., 19. - crawl),
    ];
    even(|t| through(&points, t))
}

/// The limbs of a Glow Bud. No other model has such bones.
pub fn limbs(model: &'static Model) -> Option<Box<dyn Limbs>> {
    (model.id == "glow_bud").then(|| Rig::new(model)).flatten().map(|rig| Box::new(rig) as Box<dyn Limbs>)
}

impl Limbs for Rig {
    fn place(&mut self, frame: &Frame<'_>, poses: &mut [Pose]) {
        let scene = Scene {
            mood: Mood::of(frame.clip),
            age: frame.age,
            now: frame.now,
            dt: frame.dt,
        };
        for place in self.step(&scene) {
            poses[place.bone] = Pose { at: place.at, turn: place.turn, size: place.size };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOODS: [Mood; 4] = [Mood::Shut, Mood::Open, Mood::Grow, Mood::Die];

    fn rig() -> Rig {
        Rig::new(crate::models::all().find(|m| m.id == "glow_bud").unwrap()).unwrap()
    }
    fn scene(mood: Mood) -> Scene {
        Scene { mood, age: 0., now: 0., dt: 1. }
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
        for z in [[0., 0., 1.], [1., 0.2, -0.3], [-0.4, -0.9, 0.1], [0., 1., 0.]] {
            let ([a, b, c], _) = frame(z, [0., 1., 0.]);
            let ((sa, ca), (sb, cb), (sc, cc)) = (a.sin_cos(), b.sin_cos(), c.sin_cos());
            let got = [ca * sb * cc + sa * sc, ca * sb * sc - sa * cc, ca * cb];
            assert!(length(sub(got, unit(z))) < 1e-3, "{z:?} became {got:?}");
        }
    }

    #[test]
    fn only_the_glow_bud_has_its_limbs() {
        let with: Vec<_> = crate::models::all().filter(|m| limbs(m).is_some()).map(|m| m.id).collect();
        assert_eq!(with, ["glow_bud"]);
    }

    #[test]
    fn every_moving_bone_gets_a_finite_place_in_every_mood() {
        let mut rig = rig();
        for mood in MOODS {
            let places = play(&mut rig, scene(mood), 12);
            assert_eq!(places.len(), 2 + NECK + 4 * JOINTS);
            for p in places {
                assert!(p.at.iter().chain(&p.turn).chain(&p.size).all(|v| v.is_finite()));
            }
        }
    }

    #[test]
    fn it_opens_to_the_sky_and_wilts_to_the_ground() {
        let mut rig = rig();
        play(&mut rig, scene(Mood::Open), 80);
        assert!(rig.dir[1] > 0.9 && rig.head[1] > 16., "{:?} {:?}", rig.head, rig.dir);
        play(&mut rig, scene(Mood::Die), 40);
        assert!(rig.dir[1] < 0. && rig.head[1] < 8., "{:?} {:?}", rig.head, rig.dir);
    }

    #[test]
    fn the_frame_rate_does_not_change_where_the_head_ends_up() {
        let ends = [0.2, 1.].map(|dt| {
            let mut rig = rig();
            rig.step(&scene(Mood::Shut));
            play(&mut rig, Scene { dt, ..scene(Mood::Die) }, (13. / dt) as usize);
            rig.head
        });
        assert!(length(sub(ends[0], ends[1])) < 1., "{ends:?}");
    }
}
