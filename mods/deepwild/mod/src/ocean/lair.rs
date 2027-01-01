//! Where the Leviathan of a sea sleeps: on the floor of its deepest trench, where there is room for all of it.
use super::chart::Sea;
use crate::Pos;

/// Blocks from its middle to the tip of its head and to the end of its tail.
const FRONT: i32 = 12;
const BACK: i32 = 42;
/// How much room there has to be above the floor.
const HIGH: i32 = 14;
/// Blocks between two places that are looked at, and between two ways it can lie.
const STEP: usize = 9;
const WAYS: i32 = 12;
/// The land above is far away, and the roof of the sea doesn't matter down there.
const LAND: i32 = 400;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lair {
    /// The block above the floor where its middle lies.
    pub at: Pos,
    /// Where it looks.
    pub yaw: f32,
}
/// Which way somebody looks with this yaw.
pub fn ahead(yaw: f32) -> [f64; 2] {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    [-sin, cos]
}

pub fn find(sea: &Sea) -> Option<Lair> {
    let reach = super::chart::REACH - 60;
    let around = || (-reach..=reach).step_by(STEP);
    let mut deep: Vec<(i32, [i32; 2])> = Vec::new();
    for (a, b) in around().flat_map(|a| around().map(move |b| (a, b))) {
        let [x, z] = [sea.middle[0] + a, sea.middle[1] + b];
        if sea.inside(x, z) > 70. {
            deep.push((sea.column(x, z, LAND).floor as i32, [x, z]));
        }
    }
    deep.sort_unstable();
    let best = deep.iter().take(260).flat_map(|(_, at)| (0..WAYS).map(move |way| (*at, way))).filter_map(|(at, way)| {
        let yaw = way as f32 * 360. / WAYS as f32 - 180.;
        lies(sea, at, yaw).map(|(cost, y)| (cost, Lair { at: [at[0], y, at[1]], yaw }))
    });
    best.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, lair)| lair)
}
/// How good it would lie there, and how high. Less is better.
fn lies(sea: &Sea, [x, z]: [i32; 2], yaw: f32) -> Option<(f32, i32)> {
    let [dx, dz] = ahead(yaw);
    let spot = |far: i32, aside: f64| [(f64::from(x) + dx * f64::from(far) - dz * aside).round() as i32, (f64::from(z) + dz * f64::from(far) + dx * aside).round() as i32];
    let line: Vec<i32> = (-BACK..=FRONT).step_by(6).collect();
    let mut floors = Vec::new();
    for far in &line {
        let mut high = f32::MIN;
        for aside in [-4., 0., 4.] {
            let [x, z] = spot(*far, aside);
            let column = sea.column(x, z, LAND);
            let floor = column.floor.round() as i32;
            let is_open = |y: i32| column.open(sea.seed, [x, y, z], sea.bridge([x, y, z]));
            if column.inside < 40. || !(floor + 4..floor + HIGH).step_by(3).all(is_open) {
                return None;
            }
            high = high.max(column.floor);
        }
        floors.push(high);
    }
    // Its head and chest rest on the ground, and the tail may sink in a little or float above it.
    let chest = line.iter().zip(&floors).filter(|(far, _)| **far >= -14).map(|(_, floor)| *floor).fold(f32::MIN, f32::max);
    let uneven = floors.iter().map(|floor| (floor - chest).abs()).fold(0., f32::max);
    (uneven < 7.).then(|| (chest + uneven * 2.5, chest.ceil() as i32 + 1))
}
