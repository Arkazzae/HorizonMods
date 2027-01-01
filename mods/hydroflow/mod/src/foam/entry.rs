//! Who goes into water, and how hard.
use std::collections::BTreeMap;

/// Ticks a fall is remembered for. The water has slowed a body down before it is seen to be wet.
const KEPT: usize = 4;
/// A longer way in one tick is a teleport.
const JUMP: f64 = 8.;
/// Ticks that may be missing when the game stutters, and a body still counts as the same one on its way.
const GAP: i64 = 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Meets {
    /// It fell in with this speed, in blocks a tick.
    Enters(f64),
    /// It moves along the surface with this speed.
    Wades(f64),
}

#[derive(Clone, Copy, Debug)]
struct Body {
    at: [f64; 3],
    downs: [f64; KEPT],
    wet: bool,
    seen: i64,
}

#[derive(Default)]
pub struct Bodies(BTreeMap<u32, Body>);

impl Bodies {
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// Where a body is now, how tall it is, and how high the water stands there.
    pub fn meet(&mut self, id: u32, now: i64, at: [f64; 3], tall: f64, surface: Option<f64>) -> Option<Meets> {
        let wet = surface.is_some_and(|surface| at[1] < surface);
        let body = self.0.entry(id).or_insert(Body { at, downs: [0.; KEPT], wet, seen: now });
        let moved: [f64; 3] = std::array::from_fn(|k| at[k] - body.at[k]);
        let ticks = (now - body.seen).max(1);
        let whole = ticks <= GAP && moved.iter().all(|way| way.abs() < JUMP * ticks.min(3) as f64);
        let moved = moved.map(|way| way / ticks as f64);
        body.downs.rotate_right(1);
        body.downs[0] = -moved[1];
        let was = std::mem::replace(&mut body.wet, wet);
        (body.at, body.seen) = (at, now);
        if !whole {
            body.downs = [0.; KEPT];
            return None;
        }
        if wet && !was {
            return Some(Meets::Enters(body.downs.into_iter().fold(0., f64::max)));
        }
        let along = moved[0].hypot(moved[2]);
        (wet && along > 0.05 && at[1] + tall > surface?).then_some(Meets::Wades(along))
    }

    /// Lets go of whoever has not been seen for a while.
    pub fn tidy(&mut self, now: i64) {
        self.0.retain(|_, body| now - body.seen < 40);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// How a body of this width and speed throws the water up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Splash {
    /// From 0, a ring on the water and nothing more, to 1.
    pub force: f64,
    /// Height of the crown in blocks.
    pub tall: f64,
    /// Half the width of the crown where it stands on the water.
    pub half: f64,
    /// Ticks until it has fallen back.
    pub life: f64,
}

pub fn splash(speed: f64, width: f64) -> Splash {
    // A step into water is about 0.1, a jump from the ground 0.35, and a fall of twenty blocks 1.4.
    let force = super::ease(0.1, 0.85, speed);
    let size = width.clamp(0.2, 3.).sqrt();
    let tall = size * (0.2 + 0.75 * force) * (1. + 0.35 * (speed - 0.85).clamp(0., 2.));
    // As long as a drop thrown that high stays in the air, with the gravity of the game's own drops.
    Splash { force, tall, half: width * 0.5 + 0.12, life: (2. * (2. * tall / 0.045).sqrt()).max(8.) }
}
