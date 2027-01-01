//! Moving water as both sides of the game know it: points on a line that each push whatever is near. Currents of the
//! caves always run, those of the open sea come and go by themselves.
//!
//! The water runs as in the rivers of Hydroflow, from which the units, the speeds and the shape of a current come, see
//! `rivers/carve.rs` and `rivers/plan.rs` there. So a river and the cave below it carry a swimmer in the same way.
use super::{
    chart::{Sea, WATER},
    net::{Net, WIDE},
    noise::{Spot, chance},
};
use std::collections::HashMap;

/// How far a current of 1, which is that of an ordinary stream in the lowlands, carries everything in a tick.
pub const DRIFT: f32 = 0.07;
/// The speed of rapids. No water runs faster.
pub const FASTEST: f32 = 2.5;
/// Half the width of a current, and the blocks beside it in which the water slows down until it is still.
pub type Bed = [f32; 2];
pub const CAVE: Bed = [WIDE, 1.6];
pub const OPEN: Bed = [4., 4.];
/// A point stands for the water this far before and behind it.
pub const HALF: f32 = 2.;

/// A point in the middle of a current, and the way and speed of the water there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    pub at: Spot,
    pub flow: Spot,
}
/// The strongest push at a place. Water is fastest in the middle of its bed.
pub fn strongest(pushes: &[Push], [wide, beside]: Bed, at: Spot) -> Option<Spot> {
    let mut best: Option<(f32, Spot)> = None;
    for push in pushes {
        let off: Spot = std::array::from_fn(|i| at[i] - push.at[i]);
        let full = length(push.flow).max(1e-3);
        let way = push.flow.map(|v| v / full);
        let along = (0..3).map(|i| off[i] * way[i]).sum::<f32>().clamp(-HALF, HALF);
        let gap = length(std::array::from_fn(|i| off[i] - way[i] * along));
        if gap >= wide + beside {
            continue;
        }
        let middle = (1. - (gap / wide).powi(2)).max(0.);
        let share = (0.45 + 0.55 * middle) * (1. - (gap - wide) / beside).clamp(0., 1.);
        if best.is_none_or(|(old, _)| full * share > old) {
            best = Some((full * share, push.flow.map(|v| v * share)));
        }
    }
    best.map(|(_, flow)| flow)
}

/// A current of the open sea.
#[derive(Clone, Debug, PartialEq)]
pub struct Tide {
    pub id: i32,
    pub from: i64,
    pub until: i64,
    pub line: Vec<Push>,
}
/// Ticks in which every square of the sea can get one more current, and how long it lasts at least and at most.
pub const TURN: i64 = 1400;
const LASTS: [f32; 2] = [1200., 2400.];
/// Ticks in which one swells and dies down.
const SWELL: i64 = 100;
/// The squares of the sea.
const SQUARE: i32 = 76;
/// The id of a current is below this, and each later part of it has this much more.
const PART: i32 = 1 << 24;
impl Tide {
    pub fn strength(&self, now: i64) -> f32 {
        ((now - self.from).min(self.until - now) as f32 / SWELL as f32).clamp(0., 1.)
    }
    pub fn is_near(&self, at: [f64; 3], reach: f32) -> bool {
        self.line.iter().step_by(3).any(|push| (0..3).all(|a| (push.at[a] - at[a] as f32).abs() < reach))
    }
    /// Takes out the part where the land is loaded, and gives what of it is in the water of the sea. The rest waits under
    /// another id, and runs as a current of its own once it is loaded too.
    pub fn take(&mut self, is_loaded: impl Fn([i32; 3]) -> bool, is_sea: impl Fn([i32; 3]) -> bool) -> Option<Self> {
        let block = |push: &Push| push.at.map(|v| v.floor() as i32);
        let (mut line, rest): (Vec<Push>, Vec<Push>) = self.line.iter().partition(|push| is_loaded(block(push)));
        if line.is_empty() {
            return None;
        }
        line.retain(|push| is_sea(block(push)));
        let part = Self { line, ..*self };
        self.line = rest;
        self.id += PART;
        (!part.line.is_empty()).then_some(part)
    }
}
/// The currents that begin in one turn of a sea. They come from its map alone, which knows nothing of the land above, see
/// [`Tide::take`].
pub fn tides(sea: &Sea, turn: i64) -> Vec<Tide> {
    let side = super::chart::REACH / SQUARE + 1;
    let squares = (-side..=side).flat_map(|a| (-side..=side).map(move |b| [a, b]));
    squares.filter_map(|square| tide(sea, turn, square)).collect()
}
fn tide(sea: &Sea, turn: i64, [a, b]: [i32; 2]) -> Option<Tide> {
    let seed = sea.seed ^ (turn as u32).wrapping_mul(0x9e37_79b9) ^ 0x71de;
    let roll = |n: i32| chance(seed, [a, n, b]);
    if roll(0) > 0.55 {
        return None;
    }
    let [x, z] = [sea.middle[0] + a * SQUARE, sea.middle[1] + b * SQUARE];
    let (x, z) = (x as f32 + roll(1) * SQUARE as f32, z as f32 + roll(2) * SQUARE as f32);
    let free = |[x, y, z]: Spot| {
        let column = sea.column(x as i32, z as i32, 200);
        column.inside > 6. && y > column.floor + 4. && y < column.roof.min(WATER as f32) - 3. && column.open(sea.seed, [x, y, z].map(|v| v as i32), [9.; 2])
    };
    let column = sea.column(x as i32, z as i32, 200);
    let [low, high] = [column.floor + 5., column.roof.min(WATER as f32) - 4.];
    // Level, rising or falling.
    let (slope, height) = match (roll(3) * 3.) as i32 {
        0 => (0., 0.25 + 0.5 * roll(4)),
        1 => (0.75, 0.1 + 0.2 * roll(4)),
        _ => (-0.75, 0.7 + 0.25 * roll(4)),
    };
    let mut at = [x, low + (high - low) * height, z];
    if high - low < 8. || !free(at) {
        return None;
    }
    let (mut way, bend, speed) = (roll(5) * std::f32::consts::TAU, (roll(6) - 0.5) * 0.24, 1.5 + roll(7));
    let long = (1f32 + slope * slope).sqrt();
    let mut line = Vec::new();
    for _ in 0..26 {
        let step = [way.cos() / long, slope / long, way.sin() / long];
        line.push(Push { at, flow: step.map(|v| v * speed) });
        at = std::array::from_fn(|i| at[i] + step[i] * 3.);
        way += bend;
        if !free(at) {
            break;
        }
    }
    let from = turn * TURN + (roll(8) * TURN as f32) as i64;
    let lasts = LASTS[0] + (LASTS[1] - LASTS[0]) * roll(9);
    let id = (super::noise::chance(seed ^ 77, [a, 1, b]) * 16_777_215.) as i32 + 1;
    (line.len() > 8).then_some(Tide { id, from, until: from + lasts as i64, line })
}

/// All the currents that one side of the game knows.
#[derive(Default)]
pub struct Waters {
    pub runs: HashMap<[i32; 2], Vec<Push>>,
    pub tides: Vec<Tide>,
    pub now: i64,
}
impl Waters {
    pub fn flow(&self, at: [f64; 3]) -> Option<Spot> {
        let spot = at.map(|v| v as f32);
        let run = self.runs.get(&[at[0], at[2]].map(|v| v.floor() as i32 >> 4)).and_then(|pushes| strongest(pushes, CAVE, spot));
        let tides = self.tides.iter().filter(|tide| tide.is_near(at, OPEN[0] + OPEN[1] + 9.));
        let tides = tides.filter_map(|tide| strongest(&tide.line, OPEN, spot).map(|flow| flow.map(|v| v * tide.strength(self.now))));
        run.into_iter().chain(tides).max_by(|a, b| length(*a).total_cmp(&length(*b))).filter(|flow| length(*flow) > 0.05)
    }
}
pub fn length(v: Spot) -> f32 {
    v.iter().map(|v| v * v).sum::<f32>().sqrt()
}

/// Everything that pushes in a chunk of the caves.
pub fn pushes(net: &Net, chunk: [i32; 2]) -> Vec<Push> {
    net.near(chunk).map(|(at, flow)| Push { at, flow }).collect()
}
/// Points close to a chunk in a few bytes each.
pub fn pack(pushes: &[Push], [x, z]: [i32; 2]) -> Vec<u8> {
    let base = [(x * 16) as f32, 0., (z * 16) as f32];
    let mut data = Vec::with_capacity(pushes.len() * 9);
    for push in pushes {
        (0..3).for_each(|i| data.extend((((push.at[i] - base[i]) * 8.).round() as i16).to_le_bytes()));
        data.extend(push.flow.map(|v| (v / FASTEST * 127.).clamp(-127., 127.).round() as i8 as u8));
    }
    data
}
pub fn unpack(data: &[u8], [x, z]: [i32; 2]) -> Vec<Push> {
    let base = [x as f32 * 16., 0., z as f32 * 16.];
    let all = data.chunks_exact(9).map(|part| Push {
        at: std::array::from_fn(|i| f32::from(i16::from_le_bytes([part[i * 2], part[i * 2 + 1]])) / 8. + base[i]),
        flow: std::array::from_fn(|i| f32::from(part[6 + i] as i8) / 127. * FASTEST),
    });
    all.collect()
}

#[test]
fn currents_come_and_go_in_the_open_sea() {
    let chart = super::chart::Chart::of(5);
    let sea = (-3..3).flat_map(|x| (-3..3).map(move |z| [x * 800, z * 800])).find_map(|[x, z]| chart.near(x, z)).unwrap();
    let all: Vec<Tide> = (0..6).flat_map(|turn| tides(&sea, turn)).collect();
    assert!(all.len() > 24, "{}", all.len());
    let slopes = all.iter().map(|tide| tide.line[0].flow[1]);
    assert!(slopes.clone().any(|v| v > 0.8) && slopes.clone().any(|v| v < -0.8) && slopes.clone().any(|v| v == 0.));
    for tide in &all {
        assert!(tide.until - tide.from >= 1200 && tide.strength(tide.from) == 0. && tide.strength(tide.from + 300) == 1.);
        let middle = tide.line[4];
        let waters = Waters { tides: vec![tide.clone()], now: tide.from + 300, ..Waters::default() };
        let speed = length(waters.flow(middle.at.map(f64::from)).unwrap());
        assert!((1.49..=FASTEST + 0.01).contains(&speed), "{speed}");
        let chunk = [middle.at[0], middle.at[2]].map(|v| v as i32 >> 4);
        let back = unpack(&pack(&tide.line, chunk), chunk);
        assert!(back.iter().zip(&tide.line).all(|(a, b)| (0..3).all(|i| (a.at[i] - b.at[i]).abs() < 0.1 && (a.flow[i] - b.flow[i]).abs() < 0.03)));
    }
}

#[test]
fn a_lake_above_the_sea_stays_calm() {
    let chart = super::chart::Chart::of(5);
    let sea = chart.near(680, -520).unwrap();
    // A valley with its ground at 45, full of water.
    let ground = 45;
    let all: Vec<Tide> = (0..4).flat_map(|turn| tides(&sea, turn)).collect();
    let in_lake = |tide: &Tide| {
        let waters = Waters { tides: vec![tide.clone()], now: tide.from + 300, ..Waters::default() };
        tide.line.iter().any(|push| (ground..=WATER).any(|y| waters.flow([push.at[0], y as f32 + 0.5, push.at[2]].map(f64::from)).is_some()))
    };
    assert!(all.iter().any(in_lake));
    let left: Vec<Tide> = all.iter().cloned().filter_map(|mut tide| tide.take(|_| true, |at| sea.is_roofed(at, ground))).collect();
    assert!(left.len() > all.len() / 4 && !left.iter().any(in_lake), "{} of {}", left.len(), all.len());
}

#[test]
fn a_current_loses_nothing_where_the_land_loads_late() {
    let sea = super::chart::Chart::of(5).near(680, -520).unwrap();
    for whole in (0..4).flat_map(|turn| tides(&sea, turn)) {
        let (mut rest, mut parts) = (whole.clone(), Vec::new());
        assert!(rest.take(|_| false, |_| true).is_none() && rest == whole);
        // One chunk after the other.
        for push in &whole.line {
            let chunk = [push.at[0], push.at[2]].map(|v| v.floor() as i32 >> 4);
            parts.extend(rest.take(|at| [at[0] >> 4, at[2] >> 4] == chunk, |_| true));
        }
        let ids: std::collections::HashSet<i32> = parts.iter().map(|part| part.id).collect();
        assert!(rest.line.is_empty() && ids.len() == parts.len() && ids.iter().all(|id| *id > 0));
        let flow = |tides: Vec<Tide>, at: Spot| Waters { tides, now: whole.from + 300, ..Waters::default() }.flow(at.map(f64::from));
        assert!(whole.line.iter().all(|push| flow(parts.clone(), push.at) == flow(vec![whole.clone()], push.at)));
    }
}

#[test]
fn water_runs_in_its_bed_as_in_a_river() {
    let line: Vec<Push> = (0..5).map(|n| Push { at: [n as f32 * 4., 0., 0.], flow: [2., 0., 0.] }).collect();
    let speed = |at: Spot| strongest(&line, CAVE, at).map_or(0., |flow| flow[0]);
    let [wide, beside] = CAVE;
    // As fast between two points as on them, and nearly half as fast along the wall.
    assert!((speed([8., 0., 0.]) - 2.).abs() < 1e-3 && (speed([6., 0., 0.]) - 2.).abs() < 1e-3);
    assert!((speed([8., wide, 0.]) - 0.9).abs() < 1e-3 && (speed([6., 0., wide]) - 0.9).abs() < 1e-3);
    let across: Vec<f32> = (0..30).map(|n| speed([7., n as f32 * 0.25, 0.])).collect();
    assert!(across.windows(2).all(|pair| pair[0] >= pair[1]) && speed([7., wide + beside, 0.]) == 0.);
}
