//! Ropes of the grappling hooks as they are seen: the hook's head, and links laid along the joints of
//! [`crate::Line`]. A vine is two shades of the same twine, like the game's lead; a chain is real links.

use crate::{Hook, Line};
use mod_api::{
    ClientHost, LevelRef, LightCoords, LightLayer, ModelInstance, Overlay,
    SubmitCustomGeometryEvent,
};

use crate::gear_models::{self, Part};

type Point = [f64; 3];

/// Length of a drawn piece of twine, and the step from one chain link to the next.
const PIECE: f64 = 0.22;
const CHAIN_STEP: f64 = 0.19;
/// Rope behind a flying hook, as a share of the straight way: it waves.
const TRAIL: f64 = 1.07;
/// The rope is this thick for what it lies on.
const THICK: f64 = 0.04;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    #[default]
    Stowed,
    Flying,
    Holding,
    Returning,
}

impl State {
    pub fn of(hook: &Hook) -> Self {
        match hook {
            Hook::Stowed => Self::Stowed,
            Hook::Flying { .. } => Self::Flying,
            Hook::Holding(_) => Self::Holding,
            Hook::Returning { .. } => Self::Returning,
        }
    }
}

impl From<u8> for State {
    fn from(n: u8) -> Self {
        [Self::Stowed, Self::Flying, Self::Holding, Self::Returning]
            .get(usize::from(n))
            .copied()
            .unwrap_or_default()
    }
}

/// One rope between two ticks.
pub struct Drawn {
    pub state: State,
    chain: bool,
    /// What flies at the end.
    pub head: Part,
    line: Line,
    /// Which way the hook points: where it flew, also after it bit.
    facing: Point,
    light: Vec<LightCoords>,
    /// Where the rope leads from the hand.
    leads_to: Option<Point>,
}

fn add(a: Point, b: Point, k: f64) -> Point {
    std::array::from_fn(|i| a[i] + b[i] * k)
}

fn sub(a: Point, b: Point) -> Point {
    add(a, b, -1.0)
}

fn unit(a: Point) -> Option<Point> {
    let long = a.iter().map(|v| v * v).sum::<f64>().sqrt();
    (long > 1e-6).then(|| a.map(|v| v / long))
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The nearest place around `p` where a thin rope fits.
fn out_of(host: &dyn ClientHost, level: LevelRef, p: Point) -> Option<Point> {
    let [x, y, z] = p;
    let boxes = level.collision_boxes(
        host,
        [
            x - THICK,
            y - THICK,
            z - THICK,
            x + THICK,
            y + THICK,
            z + THICK,
        ],
    )?;
    let mut at = p;
    let mut moved = false;
    for b in &boxes {
        let inside = (0..3).all(|i| at[i] + THICK > b[i] && at[i] - THICK < b[i + 3]);
        if !inside {
            continue;
        }
        let ways = [0, 1, 2]
            .into_iter()
            .flat_map(|i| [(i, b[i] - THICK - at[i]), (i, b[i + 3] + THICK - at[i])]);
        if let Some((i, by)) = ways.min_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) {
            at[i] += by;
            moved = true;
        }
    }
    moved.then_some(at)
}

pub fn light_at(host: &dyn ClientHost, level: LevelRef, p: Point) -> LightCoords {
    let pos = p.map(|v| v.floor() as i32);
    let read = |layer| {
        level
            .brightness(host, layer, pos)
            .unwrap_or(15)
            .clamp(0, 15) as u8
    };
    LightCoords::new(read(LightLayer::Block), read(LightLayer::Sky))
        .unwrap_or(LightCoords::FULL_BRIGHT)
}

/// A model turned so that its south is `z` and its up is `y`, stretched to `long`. Its middle line runs through the
/// middle of the block's north and south faces.
pub fn along(
    at: Point,
    x: Point,
    y: Point,
    z: Point,
    thick: f64,
    long: f64,
    light: LightCoords,
) -> ModelInstance {
    let mut transform = [0.0_f32; 12];
    for row in 0..3 {
        transform[row * 4] = (x[row] * thick) as f32;
        transform[row * 4 + 1] = (y[row] * thick) as f32;
        transform[row * 4 + 2] = (z[row] * long) as f32;
        transform[row * 4 + 3] = (-(x[row] + y[row]) * thick / 2.0) as f32;
    }
    ModelInstance::new(at, transform, 0xffff_ffff, light, Overlay::NONE)
}

/// Two directions square to a way.
pub fn square(z: Point) -> (Point, Point) {
    let up = if z[1].abs() > 0.96 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let x = unit(cross(up, z)).unwrap_or([1.0, 0.0, 0.0]);
    (x, cross(z, x))
}

impl Default for Drawn {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Drawn {
    pub fn new(chain: bool) -> Self {
        Self {
            state: State::Stowed,
            chain,
            head: if chain { Part::ChainHook } else { Part::Hook },
            line: Line::default(),
            facing: [0.0; 3],
            light: Vec::new(),
            leads_to: None,
        }
    }

    /// One tick: `path` goes from the hook over the corners to the hand.
    pub fn step(
        &mut self,
        host: &dyn ClientHost,
        level: LevelRef,
        state: State,
        path: &[Point],
        out: f64,
    ) {
        let [hook, .., hand] = path[..] else { return };
        self.state = state;
        if state == State::Flying {
            let from = self.line.at.first().copied().unwrap_or(hand);
            self.facing = unit(sub(hook, from)).unwrap_or(self.facing);
        }
        let out = if state == State::Holding {
            out
        } else {
            super::hook::distance(hook, hand) * TRAIL
        };
        self.line.step(path, out, |p| out_of(host, level, p));
        self.light = self
            .line
            .at
            .iter()
            .map(|p| light_at(host, level, *p))
            .collect();
        self.leads_to = path.iter().rev().nth(1).copied();
    }

    pub fn pluck(&mut self) {
        self.line.pluck(if self.chain { 0.05 } else { 0.12 });
    }

    pub fn leads_to(&self) -> Option<Point> {
        self.leads_to.filter(|_| self.state != State::Stowed)
    }

    /// Draws the rope from the hook, or from `hook` when that moves by itself, to `from`.
    pub fn draw(
        &self,
        event: &mut SubmitCustomGeometryEvent<'_>,
        partial: f64,
        hook: Option<Point>,
        from: Point,
    ) {
        let Some((now, light)) = self
            .line
            .at
            .first()
            .copied()
            .zip(self.light.first().copied())
        else {
            return;
        };
        let before = self.line.before.first().copied().unwrap_or(now);
        let hook = hook.unwrap_or_else(|| add(before, sub(now, before), partial));
        let joints = self.line.frame(partial, hook, from);
        let (mut first, mut second) = (Vec::new(), Vec::new());
        let step = if self.chain { CHAIN_STEP } else { PIECE };
        let mut spare = 0.0;
        let mut odd = false;
        for i in 1..joints.len() {
            // a curve through the joints
            let (a, b) = (joints[i - 1], joints[i]);
            let before = if i > 1 { joints[i - 2] } else { a };
            let after = joints.get(i + 1).copied().unwrap_or(b);
            let long = super::hook::distance(a, b);
            if long < 1e-4 {
                continue;
            }
            let light = self.light.get(i).copied().unwrap_or(light);
            let at = |t: f64| -> Point {
                std::array::from_fn(|k| {
                    let (p0, p1, p2, p3) = (before[k], a[k], b[k], after[k]);
                    let (t2, t3) = (t * t, t * t * t);
                    0.5 * (2.0 * p1
                        + (p2 - p0) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3)
                })
            };
            if self.chain {
                let mut way = spare;
                while way < long {
                    let place = at(way / long);
                    if let Some(z) = unit(sub(at((way / long + 0.1).min(1.1)), place)) {
                        let (x, y) = square(z);
                        // every other link stands across the one before
                        let (x, y) = if odd { (y, x.map(|v| -v)) } else { (x, y) };
                        first.push(along(place, x, y, z, 1.0, 1.0, light));
                    }
                    odd = !odd;
                    way += step;
                }
                spare = way - long;
            } else {
                let pieces = (long / step).ceil().max(1.0) as u32;
                for n in 0..pieces {
                    let (from, to) = (
                        at(f64::from(n) / f64::from(pieces)),
                        at(f64::from(n + 1) / f64::from(pieces)),
                    );
                    if let Some(z) = unit(sub(to, from)) {
                        let (x, y) = square(z);
                        let long = super::hook::distance(from, to) + 0.01;
                        let piece = along(from, x, y, z, 1.0, long, light);
                        if odd {
                            second.push(piece)
                        } else {
                            first.push(piece)
                        }
                    }
                    odd = !odd;
                }
            }
        }
        let parts = if self.chain {
            [Part::ChainLink, Part::ChainLink]
        } else {
            [Part::RopeLight, Part::RopeDark]
        };
        for (part, list) in parts.into_iter().zip([&first, &second]) {
            if let Some(model) = gear_models::model(part).filter(|_| !list.is_empty()) {
                let _ = event.draw.draw_model_instances(model, list);
            }
        }
        if let (Some(model), Some(z)) = (gear_models::model(self.head), unit(self.facing)) {
            let (x, y) = square(z);
            // the head's points are a little in what it hit
            let at = add(hook, z, -0.42);
            let _ = event
                .draw
                .draw_model_instances(model, &[along(at, x, y, z, 0.6, 0.6, light)]);
        }
    }
}
