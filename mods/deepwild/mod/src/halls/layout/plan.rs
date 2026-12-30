use super::*;
use crate::place::{Dice, Version};

/// Paths use x, z, and the height of the first free block.
pub(super) struct Plan {
    pub ring: At,
    pub cliff: i32,
    pub foot: i32,
    pub den: [i32; 2],
    pub chamber: At,
    pub ways: Vec<Vec<[f64; 3]>>,
    pub gallery: Vec<[f64; 3]>,
    pub original: bool,
    domes: Vec<[f64; 4]>,
}

impl Plan {
    pub fn new(seed: u64, version: Version) -> Self {
        if version == Version::Original {
            return Self {
                ring: RING,
                cliff: CLIFF,
                foot: FOOT,
                den: DEN,
                chamber: CHAMBER,
                ways: WAYS.iter().map(|w| w.to_vec()).collect(),
                gallery: GALLERY.to_vec(),
                original: true,
                domes: Vec::new(),
            };
        }
        let mut dice = Dice(seed);
        let ring = [dice.roll(32, 45), 9, dice.roll(25, 50)];
        let cliff = dice.roll(11, 20);
        let foot = dice.roll(38, 59);
        let south = dice.roll(0, 1) == 1;
        let den = [
            dice.roll(61, 67),
            if south {
                dice.roll(22, 38)
            } else {
                dice.roll(36, 50)
            },
        ];
        let chamber = [
            dice.roll(71, 81),
            4,
            if south {
                dice.roll(66, 78)
            } else {
                dice.roll(1, 10)
            },
        ];
        let [a, b] = den.map(f64::from);
        let [x, _, z] = chamber.map(f64::from);
        let gallery = vec![
            [a, b, 6.],
            [a + 11., b, 5.],
            [f64::from(dice.roll(80, 85)), b * 0.6 + z * 0.4, 4.],
            [f64::from(dice.roll(76, 84)), b * 0.25 + z * 0.75, 4.],
            [x, z, 4.],
        ];
        let mut roll = |lo, hi| f64::from(dice.roll(lo, hi));
        let mut ways = vec![
            vec![
                [40., 55., 9.],
                [roll(28, 51), 72., 11.],
                [roll(15, 58), 87., roll(8, 15)],
            ],
            vec![
                [32., 19., 9.],
                [roll(15, 39), 7., 11.],
                [roll(-8, 40), -8., roll(7, 14)],
            ],
        ];
        let mut domes = vec![
            [40., 37., roll(31, 37), roll(29, 36)],
            [f64::from(cliff + 4), f64::from(foot - 10), 17., 19.],
            [a, b, 15., 15.],
        ];
        // A blind gallery, or a loop returning to a tunnel outside the
        // main hall. Other spurs can have their own high mushroom room.
        if roll(0, 1) != 0. {
            let at = if south {
                [44., 70., 11.]
            } else {
                [36., 7., 10.]
            };
            ways.push(vec![at, [(x + at[0]) / 2., z, 7.], [x, z, 4.]]);
        }
        if roll(0, 2) != 0. {
            let z = if south { roll(4, 12) } else { roll(63, 76) };
            let x = roll(52, 65);
            domes.push([x, z, roll(10, 15), roll(10, 15)]);
            ways.push(vec![
                [49., 37., 9.],
                [x, z, 9.],
                [87., z + roll(-5, 6), 11.],
            ]);
        }
        Self {
            ring,
            cliff,
            foot,
            den,
            chamber,
            ways,
            gallery,
            domes,
            original: false,
        }
    }

    pub fn way(&self, x: i32, z: i32) -> (f64, f64) {
        self.ways
            .iter()
            .map(|p| along(p, x, z))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    }

    pub fn path(&self, x: i32, z: i32) -> f64 {
        if self.original {
            return path(x, z);
        }
        let [a, _, b] = self.ring.map(f64::from);
        let [c, d] = self.den.map(f64::from);
        let foot = [f64::from(self.cliff + 2), f64::from(self.foot), 9.];
        [foot, [c, d, 6.], self.ways[0][0], self.ways[1][0]]
            .into_iter()
            .map(|end| along(&[[a, b, 9.], end], x, z).0)
            .fold(f64::INFINITY, f64::min)
    }

    pub fn chamber_distance(&self, x: i32, z: i32) -> f64 {
        away(x, z, [self.chamber[0], self.chamber[2]])
    }

    pub fn gallery(&self, x: i32, z: i32) -> f64 {
        let chamber = self.chamber_distance(x, z) - CHAMBER_WIDE + GALLERY_WIDE;
        along(&self.gallery, x, z).0.min(chamber)
    }

    pub fn step(&self, z: i32) -> i32 {
        self.ring[1] + (self.foot - z).div_euclid(2)
    }

    pub fn dome(&self, x: f64, z: f64) -> f64 {
        self.domes
            .iter()
            .map(|&[a, b, w, l]| ((x - a) / w).powi(2) + ((z - b) / l).powi(2))
            .fold(f64::INFINITY, f64::min)
    }
}
