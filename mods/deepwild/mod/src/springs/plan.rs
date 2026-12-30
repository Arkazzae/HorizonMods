//! Draw both the terrain probes and the actual stairwell from one curve.
use super::layout::{EXIT, HALL, RING, WAY};
use crate::place::{Dice, Version};

pub(super) struct Pool {
    pub center: [f64; 2],
    pub radius: f64,
    pub tier: i32,
}

pub(super) struct Plan {
    pub pools: Vec<Pool>,
    paths: Vec<[[f64; 2]; 2]>,
    pub radius: [f64; 2],
    pub levels: i32,
    pub slope: f64,
    pub angle: [f64; 2],
    phase: f64,
    wave: f64,
    pub original: bool,
}

impl Plan {
    pub fn new(seed: u64, version: Version) -> Self {
        let mut plan = Self {
            paths: Vec::new(),
            pools: Vec::new(),
            radius: [23., 22.],
            levels: 5,
            slope: 0.92,
            angle: WAY,
            phase: 0.,
            wave: 1.2,
            original: version == Version::Original,
        };
        if plan.original {
            return plan;
        }
        let mut dice = Dice(seed);
        plan.levels = dice.roll(3, 5);
        plan.radius = [16. + dice.unit() * 5., 19. + dice.unit() * 4.];
        plan.angle = [1.32 + dice.unit() * 0.45, 4.87 + dice.unit() * 0.72];
        plan.slope = 0.76 + dice.unit() * 0.44;
        plan.wave = 1.2 + dice.unit() * 1.2;
        plan.phase = dice.unit() * std::f64::consts::TAU;
        plan.paths.push([HALL, plan.point(0.)]);
        // A chain on the far side of the hall, with gaps, loops and
        // occasional independent baths on the other side of the spring.
        let skip = dice.roll(0, 3);
        for (i, [x, z]) in [[51, 11], [54, 32], [49, 54], [13, 11]]
            .into_iter()
            .enumerate()
        {
            if i as i32 == skip || (dice.unit() < 0.36 && !plan.pools.is_empty()) {
                continue;
            }
            let center = [x, z].map(|n| f64::from(n + dice.roll(-2, 2)));
            let radius = 6. + dice.unit() * 2.4;
            let tier = plan.levels - 1;
            let mut spoke = true;
            if let Some(last) = plan.pools.last()
                && i != 3
                && dice.unit() < 0.7
            {
                plan.paths.push([last.center, center]);
                spoke = dice.unit() < 0.4;
            }
            if spoke {
                plan.paths.push([HALL, center]);
            }
            plan.pools.push(Pool {
                center,
                radius,
                tier,
            });
        }
        plan
    }

    pub fn passage(&self, x: f64, z: f64) -> f64 {
        self.paths
            .iter()
            .map(|&[[a, b], [c, d]]| {
                let (dx, dz) = (c - a, d - b);
                let f = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                (x - a - dx * f).hypot(z - b - dz * f)
            })
            .fold(f64::INFINITY, f64::min)
    }

    pub fn distance(&self, along: f64) -> f64 {
        RING + self.wave * (along * 14. + self.phase).sin()
    }

    pub fn point(&self, along: f64) -> [f64; 2] {
        let [start, end] = self.angle;
        let (sin, cos) = (start + (end - start) * along).sin_cos();
        let r = self.distance(along);
        [HALL[0] + cos * r, HALL[1] + sin * r]
    }

    pub fn exit(&self) -> [i32; 2] {
        if self.original {
            EXIT
        } else {
            self.point(1.).map(|v| v.round() as i32)
        }
    }
}
