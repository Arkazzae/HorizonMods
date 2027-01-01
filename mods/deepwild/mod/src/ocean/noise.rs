//! The noises that the sea and its caves are drawn with. They only depend on a seed and a place.
use crate::Pos;

pub type Spot = [f32; 3];

fn hash(seed: u32, [x, y, z]: Pos) -> u32 {
    let mut v = seed ^ (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    v = (v ^ v >> 15).wrapping_mul(0x2c1b_3c6d);
    v = (v ^ v >> 12).wrapping_mul(0x297a_2d39);
    v ^ v >> 15
}
/// A number from 0 to 1 for a block.
pub fn chance(seed: u32, at: Pos) -> f32 {
    (hash(seed, at) >> 8) as f32 / (1u32 << 24) as f32
}
/// From 0 to 1 and flat at both ends.
pub fn ease(v: f32) -> f32 {
    let v = v.clamp(0., 1.);
    v * v * (3. - 2. * v)
}
pub fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}
fn split(at: Spot) -> (Pos, Spot) {
    let low = at.map(f32::floor);
    (low.map(|v| v as i32), std::array::from_fn(|i| at[i] - low[i]))
}
/// Smooth noise from 0 to 1 with one bump for every step of 1.
pub fn noise(seed: u32, at: Spot) -> f32 {
    let ([x, y, z], part) = split(at);
    let [u, v, w] = part.map(ease);
    let row = |j: i32, k: i32| mix(chance(seed, [x, y + j, z + k]), chance(seed, [x + 1, y + j, z + k]), u);
    mix(mix(row(0, 0), row(1, 0), v), mix(row(0, 1), row(1, 1), v), w)
}
/// The same for the map, where height doesn't matter. `size` is the size of a bump in blocks.
pub fn patch(seed: u32, x: i32, z: i32, size: f32) -> f32 {
    let (a, b) = (x as f32 / size, z as f32 / size);
    let (low_a, low_b) = (a.floor(), b.floor());
    let [u, w] = [a - low_a, b - low_b].map(ease);
    let at = |i: i32, k: i32| chance(seed, [low_a as i32 + i, 0, low_b as i32 + k]);
    mix(mix(at(0, 0), at(1, 0), u), mix(at(0, 1), at(1, 1), u), w)
}
/// Noise around 0 that turns smoothly, mostly between -0.7 and 0.7. Where two of them are both near 0 they make tunnels.
pub fn swirl(seed: u32, at: Spot) -> f32 {
    let (cell, [a, b, c]) = split(at);
    let [u, v, w] = [a, b, c].map(|t| t * t * t * (t * (t * 6. - 15.) + 10.));
    let corner = |i: i32, j: i32, k: i32| {
        let [a, b, c] = [a - i as f32, b - j as f32, c - k as f32];
        match hash(seed, [cell[0] + i, cell[1] + j, cell[2] + k]) >> 28 {
            0 | 12 => a + b,
            1 | 13 => b - a,
            2 => a - b,
            3 => -a - b,
            4 => a + c,
            5 => c - a,
            6 => a - c,
            7 => -a - c,
            8 | 14 => b + c,
            9 | 15 => c - b,
            10 => b - c,
            _ => -b - c,
        }
    };
    let row = |j, k| mix(corner(0, j, k), corner(1, j, k), u);
    mix(mix(row(0, 0), row(1, 0), v), mix(row(0, 1), row(1, 1), v), w)
}
