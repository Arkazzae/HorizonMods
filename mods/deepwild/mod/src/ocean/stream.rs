//! Moving water as both sides of the game know it: points on a line that each push whatever is near. Currents of the
//! caves always run, those of the open sea come and go by themselves.
use super::{
    chart::{Sea, WATER},
    net::{Net, WIDE},
    noise::{Spot, chance},
};
use std::collections::HashMap;

/// A point in the middle of a current, and how the water moves there, in blocks a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    pub at: Spot,
    pub flow: Spot,
}
/// The strongest push at a place. It fades towards the rim of the current.
pub fn strongest(pushes: &[Push], wide: f32, at: Spot) -> Option<Spot> {
    let mut best: Option<(f32, Spot)> = None;
    for push in pushes {
        let off = (0..3).map(|a| (at[a] - push.at[a]).powi(2)).sum::<f32>();
        if off > wide * wide {
            continue;
        }
        let share = 1. - off / (wide + 0.4).powi(2);
        let speed = share * push.flow.iter().map(|v| v * v).sum::<f32>();
        if best.is_none_or(|(old, _)| speed > old) {
            best = Some((speed, push.flow.map(|v| v * share)));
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
/// The squares of the sea, and how far a current reaches from its middle.
const SQUARE: i32 = 76;
pub const BROAD: f32 = 5.5;
impl Tide {
    pub fn strength(&self, now: i64) -> f32 {
        ((now - self.from).min(self.until - now) as f32 / SWELL as f32).clamp(0., 1.)
    }
    pub fn is_near(&self, at: [f64; 3], reach: f32) -> bool {
        self.line.iter().step_by(3).any(|push| (0..3).all(|a| (push.at[a] - at[a] as f32).abs() < reach))
    }
}
/// The currents that begin in one turn of a sea.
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
    let (mut way, bend, speed) = (roll(5) * std::f32::consts::TAU, (roll(6) - 0.5) * 0.24, 2.8 + 1.6 * roll(7));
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
        let run = self.runs.get(&[at[0], at[2]].map(|v| v.floor() as i32 >> 4)).and_then(|pushes| strongest(pushes, WIDE, spot));
        let tides = self.tides.iter().filter(|tide| tide.is_near(at, BROAD + 9.));
        let tides = tides.filter_map(|tide| strongest(&tide.line, BROAD, spot).map(|flow| flow.map(|v| v * tide.strength(self.now))));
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
        data.extend(push.flow.map(|v| (v * 20.).round() as i8 as u8));
    }
    data
}
pub fn unpack(data: &[u8], [x, z]: [i32; 2]) -> Vec<Push> {
    let base = [x as f32 * 16., 0., z as f32 * 16.];
    let all = data.chunks_exact(9).map(|part| Push {
        at: std::array::from_fn(|i| f32::from(i16::from_le_bytes([part[i * 2], part[i * 2 + 1]])) / 8. + base[i]),
        flow: std::array::from_fn(|i| f32::from(part[6 + i] as i8) / 20.),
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
    assert!(slopes.clone().any(|v| v > 1.) && slopes.clone().any(|v| v < -1.) && slopes.clone().any(|v| v == 0.));
    for tide in &all {
        assert!(tide.until - tide.from >= 1200 && tide.strength(tide.from) == 0. && tide.strength(tide.from + 300) == 1.);
        let middle = tide.line[4];
        let waters = Waters { tides: vec![tide.clone()], now: tide.from + 300, ..Waters::default() };
        assert!(length(waters.flow(middle.at.map(f64::from)).unwrap()) > 2.5);
        let chunk = [middle.at[0], middle.at[2]].map(|v| v as i32 >> 4);
        let back = unpack(&pack(&tide.line, chunk), chunk);
        assert!(back.iter().zip(&tide.line).all(|(a, b)| (0..3).all(|i| (a.at[i] - b.at[i]).abs() < 0.1 && (a.flow[i] - b.flow[i]).abs() < 0.03)));
    }
}
