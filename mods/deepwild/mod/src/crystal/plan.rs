//! Overlapping domes with a common water level. The main tree and the
//! sun shaft follow the deepest basin. Smaller crowns use available roof.
use super::room::{Hue, Room, Tree};
use crate::place::Dice;
use std::f64::consts::TAU;

pub(super) fn probes(seed: u64) -> Vec<[i32; 3]> {
    let plan = Plan::new(seed);
    let mut probes = vec![super::layout::MIDDLE];
    probes.extend(plan.finds.map(|[x, z]| [x, 19, z]));
    probes.extend(plan.entrances.iter().map(|way| [way[2][0] as i32, 13, 130]));
    probes.extend(plan.basins.iter().map(|b| [b.center[0] as i32, 24, b.center[1] as i32]));
    probes
}

struct Basin {
    center: [f64; 2],
    lake: [f64; 2],
    dome: [f64; 2],
}

pub(super) struct Plan {
    basins: Vec<Basin>,
    entrances: Vec<[[f64; 2]; 4]>,
    pub finds: [[i32; 2]; 3],
    dice: Dice,
}

impl Plan {
    pub fn new(seed: u64) -> Self {
        let mut dice = Dice(seed);
        let x = f64::from(dice.roll(58, 82));
        let z = f64::from(dice.roll(54, 72));
        let lake = [28. + dice.unit() * 11., 27. + dice.unit() * 11.];
        let dome = lake.map(|r| r + 16.);
        let mut basins = vec![Basin {
            center: [x, z],
            lake,
            dome,
        }];
        let n = dice.roll(2, 4);
        let angle = dice.unit() * TAU;
        for i in 0..n {
            let (s, c) =
                (angle + (f64::from(i) + dice.unit() * 0.4) * TAU / f64::from(n)).sin_cos();
            let center = [
                (x + c * 43.).clamp(24., 116.),
                (z + s * 44.).clamp(23., 111.),
            ];
            let lake = [12. + dice.unit() * 12., 12. + dice.unit() * 10.];
            let dome = lake.map(|r| r + 9. + dice.unit() * 5.);
            basins.push(Basin { center, lake, dome });
        }
        let finds = std::array::from_fn(|i| {
            let (s, c) = (angle + (i as f64 + dice.unit() * 0.55) * TAU / 3.).sin_cos();
            [
                (x + c * (lake[0] + 1.)).round() as i32,
                (z + s * (lake[1] + 1.)).round() as i32,
            ]
        });
        let mut entrances = Vec::new();
        let side = if dice.roll(0, 1) == 1 { 1. } else { -1. };
        for i in 0..dice.roll(1, 2) {
            let side = if i == 0 { side } else { -side };
            entrances.push([
                [x + side * 11., z + 18.],
                [x + side * (18. + dice.unit() * 25.), z + 40.],
                [x + side * (6. + dice.unit() * 39.), 130.],
                [x + side * (16. + dice.unit() * 30.), 155.],
            ]);
        }
        Self {
            basins,
            entrances,
            finds,
            dice,
        }
    }

    pub fn basin(&self, x: f64, z: f64, water: bool) -> f64 {
        self.basins
            .iter()
            .map(|b| {
                let [rx, rz] = if water { b.lake } else { b.dome };
                ((x - b.center[0]) / rx).powi(2) + ((z - b.center[1]) / rz).powi(2)
            })
            .fold(f64::INFINITY, f64::min)
    }

    pub fn path(&self, x: f64, z: f64) -> f64 {
        self.entrances
            .iter()
            .flat_map(|way| way.windows(2))
            .map(|pair| {
                let [[a, b], [c, d]] = [pair[0], pair[1]];
                let (u, v) = (c - a, d - b);
                let f = (((x - a) * u + (z - b) * v) / (u * u + v * v)).clamp(0., 1.);
                (x - a - u * f).hypot(z - b - v * f)
            })
            .fold(f64::INFINITY, f64::min)
    }

    pub fn bay(&self, x: f64, z: f64) -> f64 {
        self.finds
            .iter()
            .map(|&[a, b]| (x - f64::from(a)).hypot(z - f64::from(b)))
            .fold(f64::INFINITY, f64::min)
    }

    pub fn center(&self) -> [i32; 2] {
        self.basins[0].center.map(|v| v as i32)
    }

    pub fn trees(&mut self, room: &Room) -> Vec<Tree> {
        let [x, z] = self.center();
        let mut trees = vec![Tree {
            hue: Hue::Rose,
            x,
            z,
            long: 29. + self.dice.unit() * 6.,
            size: 15. + self.dice.unit() * 3.,
        }];
        let count = self.dice.roll(14, 21) as usize;
        for _ in 0..750 {
            if trees.len() >= count {
                break;
            }
            let x = self.dice.roll(13, 126);
            let z = self.dice.roll(13, 125);
            let size = 5. + self.dice.unit() * 5.;
            if self.bay(f64::from(x), f64::from(z)) < size + 3.
                || trees.iter().any(|tree| {
                    f64::from(x - tree.x).hypot(f64::from(z - tree.z)) < size + tree.size + 1.
                })
            {
                continue;
            }
            let roof = (20..60).find(|&y| room.get([x, y, z]).rock()).unwrap_or(60);
            if roof < 34 || !(20..32).all(|y| room.open([x, y, z])) {
                continue;
            }
            let long = (size * (2.5 + self.dice.unit())).min(f64::from(roof - 16));
            let hue =
                [Hue::Rose, Hue::Violet, Hue::Honey, Hue::Honey, Hue::Violet][trees.len() % 5];
            trees.push(Tree {
                hue,
                x,
                z,
                long,
                size,
            });
        }
        trees
    }
}
