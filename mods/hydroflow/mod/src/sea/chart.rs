//! Where the sea is open. Waves die out over shallow ground and close to the shore, to a pier or to ice, so each corner of
//! the surface carries a number from 0, still as a pond, to `MOST`, the high sea.

use super::coast::{Coast, coast};

/// Blocks of water under each column of a chunk, 0 where no sea is or something lies close above it.
pub type Depths = [u8; 256];
/// Six bits: two in each colour of a vertex, which the eye cannot tell.
pub const MOST: u8 = 63;
/// Depth beyond this makes no difference.
pub const SEEN: u8 = 24;

pub(super) const SIDE: usize = 80;
/// Distances are counted in twelfths of a block. Whole numbers come out the same for both chunks along a border.
pub(super) const STEP: u16 = 12;
const SLANT: u16 = 17;
const FAR: u16 = 64 * STEP;

/// How open the sea is at the corners of a chunk's blocks, and how waves reach its shore.
#[derive(Clone, PartialEq)]
pub struct Chart(pub [[u8; 17]; 17], pub Option<Box<Coast>>);

fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Chart {
    /// Reads the chunk and two more on each side, `around[z][x]`. What is not known yet counts as high sea.
    pub fn new(around: [[Option<&Depths>; 5]; 5]) -> Self {
        let deep = |x: usize, z: usize| around[z / 16][x / 16].map_or(SEEN, |d| d[z % 16 * 16 + x % 16]);
        if around[2][2].is_some_and(|own| own.iter().all(|&d| d == 0)) {
            return Self([[0; 17]; 17], None);
        }
        // Distance to the nearest column without sea, by two sweeps over the square (Borgefors, 1986).
        let mut shore = vec![FAR; SIDE * SIDE];
        for z in 0..SIDE {
            for x in 0..SIDE {
                let mut near = if deep(x, z) == 0 { 0 } else { FAR };
                if x > 0 {
                    near = near.min(shore[z * SIDE + x - 1] + STEP);
                }
                if z > 0 {
                    for (dx, far) in [(0, SLANT), (1, STEP), (2, SLANT)] {
                        if (1..=SIDE).contains(&(x + dx)) {
                            near = near.min(shore[(z - 1) * SIDE + x + dx - 1] + far);
                        }
                    }
                }
                shore[z * SIDE + x] = near;
            }
        }
        for z in (0..SIDE).rev() {
            for x in (0..SIDE).rev() {
                let mut near = shore[z * SIDE + x];
                if x + 1 < SIDE {
                    near = near.min(shore[z * SIDE + x + 1] + STEP);
                }
                if z + 1 < SIDE {
                    for (dx, far) in [(0, SLANT), (1, STEP), (2, SLANT)] {
                        if (1..=SIDE).contains(&(x + dx)) {
                            near = near.min(shore[(z + 1) * SIDE + x + dx - 1] + far);
                        }
                    }
                }
                shore[z * SIDE + x] = near;
            }
        }
        // At the corner before a column, from 0 to 1. Columns -4 to 3 count, so that one hole in the bed does not dent the
        // surface.
        let open = |x: usize, z: usize| {
            let mut water = 0.;
            let mut near = FAR;
            for dz in 0..8 {
                for dx in 0..8 {
                    let (x, z) = ((x + dx).saturating_sub(4).min(SIDE - 1), (z + dz).saturating_sub(4).min(SIDE - 1));
                    water += f32::from(deep(x, z));
                    if (3..5).contains(&dx) && (3..5).contains(&dz) {
                        near = near.min(shore[z * SIDE + x]);
                    }
                }
            }
            ease(1., 28., f32::from(near) / f32::from(STEP)) * ease(1., 12., water / 64.)
        };
        let corners = std::array::from_fn(|z| {
            std::array::from_fn(|x| (open(x + 32, z + 32) * f32::from(MOST)).round() as u8)
        });
        Self(corners, coast(&deep, &shore, &open))
    }

    /// Between the corners, `x` and `z` in blocks from the chunk's own.
    pub fn open(&self, x: f64, z: f64) -> f32 {
        let (i, j) = ((x as usize).min(15), (z as usize).min(15));
        let (u, v) = ((x - i as f64) as f32, (z - j as f64) as f32);
        let at = |i: usize, j: usize| f32::from(self.0[j][i]);
        let row = |j| at(i, j) * (1. - u) + at(i + 1, j) * u;
        (row(j) * (1. - v) + row(j + 1) * v) / f32::from(MOST)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    fn chart(depth: impl Fn(i32, i32) -> u8) -> Chart {
        chart_at([0, 0], depth)
    }
    pub fn chart_at([cx, cz]: [i32; 2], depth: impl Fn(i32, i32) -> u8) -> Chart {
        let chunks: Vec<Depths> = (0..25)
            .map(|c| std::array::from_fn(|i| depth((cx + c % 5 - 2) * 16 + i as i32 % 16, (cz + c / 5 - 2) * 16 + i as i32 / 16)))
            .collect();
        Chart::new(std::array::from_fn(|z| std::array::from_fn(|x| Some(&chunks[z * 5 + x]))))
    }

    #[test]
    fn the_high_sea_is_open_and_the_shore_is_calm() {
        assert!(chart(|_, _| 24).0.as_flattened().iter().all(|&o| o == MOST));
        let beach = chart(|x, _| (x.max(0) / 2) as u8);
        assert!(beach.0.iter().all(|row| row[0] == 0 && row[2] == 0 && row[16] > 5));
        assert!(beach.0.iter().all(|row| row.is_sorted()));
        // A river mouth and a small lake never get the waves of the sea.
        assert!(chart(|x, _| if (0..14).contains(&x) { 9 } else { 0 }).0.as_flattened().iter().all(|&o| o < 9));
    }

    #[test]
    fn neighbours_agree_on_their_shared_corners() {
        let bed = |x: i32, z: i32| ((x * x + 3 * z * z) / 90 % 25) as u8;
        let (west, east) = (chart_at([0, 0], bed), chart_at([1, 0], bed));
        for z in 0..17 {
            assert_eq!(west.0[z][16], east.0[z][0]);
        }
    }

    #[test]
    fn a_pier_calms_the_water_beside_it() {
        let pier = chart(|x, z| if x == 8 && z > 0 { 0 } else { 24 });
        assert_eq!(pier.0[12][8], 0);
        assert!(pier.0[12][0] < MOST / 3);
    }
}
