//! The moves, drawn from scratch for this mod. One set serves both cameras: a
//! key says where the fist is and where the tool points, first person draws
//! exactly that and third person bends the player's arms until they reach it.
//!
//! Space is the view of a right-handed player, in blocks from the eye: x to
//! the right, y up, z towards the player. Left hands mirror x.
use crate::math::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};

/// Where an idle free hand waits, under the lower edge of the screen.
pub const AWAY: V3 = [-0.52, -1.02, -0.62];

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Pose {
    /// The fist that holds the tool.
    pub at: V3,
    /// Where the tool points, and the side that leads a cut.
    pub tip: V3,
    pub edge: V3,
    /// The other fist, and how much it holds on to the handle instead.
    #[serde(default = "away")]
    pub off: V3,
    #[serde(default)]
    pub both: f32,
    /// Pitch, yaw and roll of the camera, in degrees.
    #[serde(default)]
    pub kick: V3,
    /// How far the player steps into the move, 0 to 1.
    #[serde(default)]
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

pub const GUARD: V3 = [-0.46, -0.48, -0.68];

fn away() -> V3 {
    AWAY
}

#[derive(Deserialize)]
struct Key {
    t: f32,
    #[serde(flatten)]
    pose: Pose,
    /// The hand gets here at full speed and stops dead, as in a blow.
    #[serde(default)]
    hard: bool,
}

#[derive(Deserialize)]
pub struct Track {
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
    keys: Vec<Key>,
}

/// How much of its time a move takes until it lands.
pub const LANDS: f32 = 0.22;
// Actors keep stable action IDs. The pack supplies all timings and keyframes.
pub struct Clip(&'static str);

macro_rules! actions {
    ($($id:ident => $name:literal),+ $(,)?) => {
        $(pub static $id: Clip = Clip($name);)+
        pub static ALL: &[(&str, &Clip)] = &[$(($name, &$id)),+];
    };
}

actions! {
    CUT_LEFT => "cut_left",
    CUT_RIGHT => "cut_right",
    CUT_DOWN => "cut_down",
    THRUST => "thrust",
    LEAP_CUT => "leap_cut",
    CHOP_LEFT => "chop_left",
    CHOP_DOWN => "chop_down",
    SLAM => "slam",
    JAB => "jab",
    PUNCH => "punch",
    CROSS => "cross",
    HOOK => "hook",
    PICK => "pick",
    FELL => "fell",
    DIG => "dig",
    PUMMEL => "pummel",
    SCRATCH => "scratch",
    PLACE => "place",
    TOUCH => "touch",
    THROW => "throw",
    POUR => "pour",
    STRIKE => "strike",
    RAKE => "rake",
    CAST => "cast",
    OFFER => "offer",
    FIT => "fit",
    SET_DOWN => "set_down",
    WHISTLE => "whistle",
    SCRIBBLE => "scribble",
    SIGNAL => "signal",
    CHARGE => "charge",
    LOOSE => "loose",
    RECOIL => "recoil",
    DRAW => "draw",
    INSPECT => "inspect",
}

type Tracks = HashMap<String, Arc<Track>>;
static TRACKS: LazyLock<RwLock<Tracks>> = LazyLock::new(|| {
    #[cfg(test)]
    let tracks = parse(&crate::test_animation("clips")).unwrap();
    #[cfg(not(test))]
    let tracks = Tracks::new();
    RwLock::new(tracks)
});

fn parse(bytes: &[u8]) -> Result<Tracks, String> {
    let mut tracks: HashMap<String, Track> =
        serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    ALL.iter()
        .map(|&(name, _)| {
            let track = tracks
                .remove(name)
                .ok_or_else(|| format!("missing {name}"))?;
            if !track.valid() {
                return Err(format!("invalid timing or pose in {name}"));
            }
            Ok((name.to_owned(), Arc::new(track)))
        })
        .collect()
}

pub fn reload(bytes: Option<&[u8]>) -> bool {
    let tracks = match bytes.map(parse) {
        Some(Ok(tracks)) => tracks,
        Some(Err(e)) => {
            eprintln!("Better Perspective: clips.json: {e}");
            Tracks::new()
        }
        None => Tracks::new(),
    };
    let enabled = !tracks.is_empty();
    *TRACKS.write().unwrap() = tracks;
    enabled
}

impl Clip {
    pub fn track(&self) -> Arc<Track> {
        TRACKS.read().unwrap()[self.0].clone()
    }
    pub fn sample(&self, u: f32, rest: &Pose) -> Pose {
        self.track().sample(u, rest)
    }
}

impl Track {
    fn valid(&self) -> bool {
        (0.1..=1200.).contains(&self.ticks)
            && (0.0..self.ticks).contains(&self.join)
            && (0.0..=10.).contains(&self.snap)
            && !self.keys.is_empty()
            && self.keys.windows(2).all(|pair| pair[0].t < pair[1].t)
            && self.keys.iter().all(|key| {
                (0.0..1.0).contains(&key.t)
                    && key.pose.flat().into_iter().all(|v| v.abs() <= 100.)
                    && length(cross(key.pose.tip, key.pose.edge)) > 1e-4
            })
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    const REST: Pose = Pose::new([0.5, -0.42, -0.8], [-0.2, 0.86, -0.46], [-0.5, -0.4, -0.77]);

    #[test]
    fn incomplete_or_invalid_pack_is_rejected() {
        let mut clips: serde_json::Value =
            serde_json::from_slice(&crate::test_animation("clips")).unwrap();
        clips["draw"]["ticks"] = 0.into();
        assert!(parse(&serde_json::to_vec(&clips).unwrap()).is_err());
        clips.as_object_mut().unwrap().remove("draw");
        assert!(parse(&serde_json::to_vec(&clips).unwrap()).is_err());
    }
    #[test]
    fn keys_are_in_order_and_hold_real_directions() {
        for (name, clip) in ALL {
            let clip = clip.track();
            assert!(clip.ticks > clip.join, "{name}");
            let mut last = -1.;
            for key in &clip.keys {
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
            let clip = clip.track();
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
            let clip = clip.track();
            assert!((clip.pace(LANDS) - 0.30).abs() < 0.01, "{name}");
            assert!((clip.pace(1.) - 1.).abs() < 1e-5, "{name}");
        }
        for (name, clip) in ALL {
            let clip = clip.track();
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
        for (name, clip) in ALL.iter().filter(|(_, c)| c.track().looped) {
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
            let clip = clip.track();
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
            let clip = clip.track();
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
