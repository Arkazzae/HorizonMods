//! Draws one Hot Spring from a seed: a hall with terraces of warm pools, a chimney that is open to the snow and a tunnel
//! that winds around the hall up to the surface. Nothing here knows about the game. The first open block above the floor
//! of the hall is y = 5, and the chimney stands over the spring.
use super::plan::Plan;
use crate::place::Version;
use std::f64::consts::{PI, TAU};

pub const W: i32 = 64;
pub const L: i32 = 68;
/// The spring, and the exit used by unversioned starts.
pub const SPRING: [i32; 2] = [31, 23];
pub(super) const EXIT: [i32; 2] = [41, 9];
const FLOOR: i32 = 4;
pub(super) const HALL: [f64; 2] = [32., 34.];
/// How far the tunnel runs from the middle of the hall, and the angles where it starts and ends.
pub(super) const RING: f64 = 27.;
pub(super) const WAY: [f64; 2] = [PI * 0.5, PI * 1.611];
/// What is cleared above the ground at the chimney and the exit.
pub const CLEAR: i32 = 9;
/// How high the ground may be above y = 0 of the layout.
pub const RISE: std::ops::RangeInclusive<i32> = 36..=60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    /// The rock around the cave: it stays, but water and gravel turn into stone.
    Shell,
    /// Rock that something stands on, so holes in it are closed.
    Rock,
    Air,
    Water,
    /// The boiling middle of the spring, on soul sand.
    Boil,
    Soul,
    /// The mouth of the geyser in the middle of the soul sand.
    Geyser,
    Magma,
    Travertine,
    /// The lip of a pool, with drips on its open sides (north, east, south, west) and maybe water that runs over it.
    Rim { sides: u8, wet: bool },
    /// A mat of the colour of its heat, and the same as a film in the water.
    Mat(Heat),
    Film(Heat),
    Lily,
    /// Whether there is more of it above and below.
    Horsetail { above: bool, below: bool },
    Embercup,
    /// Pointed travertine that hangs from the roof, or stands on the floor.
    Pointed { up: bool, part: Part },
    Snow,
}
/// The parts of pointed dripstone, from its root to its tip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Base,
    Middle,
    Frustum,
    Tip,
}
impl Part {
    /// The part at a place in a stalactite of a length, as the game picks it.
    fn of(place: i32, long: i32) -> Self {
        match long - place {
            1 => Part::Tip,
            2 => Part::Frustum,
            _ if place == 0 => Part::Base,
            _ => Part::Middle,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Heat {
    Rust,
    Ochre,
    Algae,
    /// White as a mat, blue as a film.
    Scalding,
}
use Tile::*;

impl Tile {
    pub fn every() -> impl Iterator<Item = Tile> {
        let heats = [Heat::Rust, Heat::Ochre, Heat::Algae, Heat::Scalding];
        [Shell, Rock, Air, Water, Boil, Soul, Geyser, Magma, Travertine, Rim { sides: 0, wet: false }]
            .into_iter()
            .chain([Lily, Horsetail { above: false, below: false }, Embercup, Pointed { up: false, part: Part::Tip }, Snow])
            .chain(heats.into_iter().flat_map(|heat| [Mat(heat), Film(heat)]))
    }
    fn wet(self) -> bool {
        matches!(self, Water | Boil | Film(_) | Lily)
    }
    fn open(self) -> bool {
        self == Air || self.wet()
    }
}

/// North, east, south and west, as the bits of a rim.
pub const SIDES: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];
const AROUND: [[i32; 2]; 8] =
    [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];

struct Noise(i32);
impl Noise {
    fn at(&self, x: i32, y: i32, z: i32) -> f64 {
        let h = x
            .wrapping_mul(374761393)
            .wrapping_add(y.wrapping_mul(668265263))
            .wrapping_add(z.wrapping_mul(1274126177))
            ^ self.0;
        let h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
        f64::from((h ^ ((h as u32) >> 16) as i32) as u32) / 4294967296.
    }
    /// Smooth noise. `s` picks another field.
    fn smooth(&self, x: f64, y: f64, z: f64, s: i32) -> f64 {
        let cell = [x, y, z].map(f64::floor);
        let ease = |v: f64, floor: f64| (v - floor).powi(2) * (3. - 2. * (v - floor));
        let [a, b, c] = [ease(x, cell[0]), ease(y, cell[1]), ease(z, cell[2])];
        let [i, j, k] = cell.map(|v| v as i32);
        let mut sum = 0.;
        for n in 0..8 {
            let (u, v, w) = (n & 1, n >> 1 & 1, n >> 2);
            let part = |on: i32, t: f64| if on == 1 { t } else { 1. - t };
            sum += self.at(i + u + s * 57, j + v, k + w) * part(u, a) * part(v, b) * part(w, c);
        }
        sum
    }
}

fn far(x: f64, z: f64) -> f64 {
    x.hypot(z)
}
fn plan(x: i32, z: i32) -> usize {
    (z * W + x) as usize
}

pub struct Layout {
    height: i32,
    cells: Vec<Option<Tile>>,
    /// Which terrace a column belongs to. The spring is 0.
    tiers: Vec<i32>,
    noise: Noise,
    plan: Plan,
    top: i32,
}

impl Layout {
    /// `rise` and `exit` are the heights of the first free block above the ground at the chimney and at the exit.
    pub(super) fn build(seed: u64, rise: i32, exit: i32, version: Version) -> Self {
        let plan = Plan::new(seed, version);
        let height = rise.max(exit) + CLEAR;
        let mut layout = Self {
            height,
            top: FLOOR + plan.levels,
            plan,
            cells: vec![None; (W * L * height) as usize],
            tiers: vec![-1; (W * L) as usize],
            noise: Noise((seed ^ (seed >> 32)) as i32),
        };
        layout.carve(rise, exit);
        layout.terraces();
        layout.pools();
        layout.walls();
        layout.snow(rise);
        layout.rims();
        layout.plants();
        layout.shell();
        layout
    }
    /// Points on the floor of the tunnel that should still have rock above them.
    pub(super) fn tunnel(plan: &Plan, exit: i32) -> Vec<[i32; 3]> {
        let low = f64::from(FLOOR + 1);
        [0.15, 0.3, 0.45, 0.6, 0.75]
            .map(|along| {
                let [x, z] = plan.point(along).map(|v| v.round() as i32);
                let y = low + (f64::from(exit) - low) * ((along - 0.04) / 0.92);
                [x, y.round() as i32, z]
            })
            .into()
    }
    #[cfg(test)]
    fn height(&self) -> i32 {
        self.height
    }
    pub fn tile(&self, [x, y, z]: [i32; 3]) -> Option<Tile> {
        let inside = (0..W).contains(&x) && (0..L).contains(&z) && (0..self.height).contains(&y);
        if inside { self.cells[self.index(x, y, z)] } else { None }
    }
    /// The columns that the cave touches, with their lowest and highest block.
    pub fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        (0..L)
            .flat_map(|z| (0..W).map(move |x| [x, z]))
            .filter_map(|[x, z]| {
                let mut used = (0..self.height).filter(|&y| self.tile([x, y, z]).is_some());
                let low = used.next()?;
                Some(([x, z], [low, used.next_back().unwrap_or(low)]))
            })
            .collect()
    }

    fn index(&self, x: i32, y: i32, z: i32) -> usize {
        ((y * L + z) * W + x) as usize
    }
    fn set(&mut self, x: i32, y: i32, z: i32, tile: Tile) {
        if (0..W).contains(&x) && (0..L).contains(&z) && (0..self.height).contains(&y) {
            let index = self.index(x, y, z);
            self.cells[index] = Some(tile);
        }
    }
    fn is(&self, x: i32, y: i32, z: i32, tile: Tile) -> bool {
        self.tile([x, y, z]) == Some(tile)
    }
    fn air(&self, x: i32, y: i32, z: i32) -> bool {
        self.is(x, y, z, Air)
    }
    fn wet(&self, x: i32, y: i32, z: i32) -> bool {
        self.tile([x, y, z]).is_some_and(Tile::wet)
    }
    fn tier(&self, x: i32, z: i32) -> i32 {
        if (0..W).contains(&x) && (0..L).contains(&z) { self.tiers[plan(x, z)] } else { -1 }
    }
    fn columns() -> impl Iterator<Item = [i32; 2]> {
        (1..L - 1).flat_map(|z| (1..W - 1).map(move |x| [x, z]))
    }

    fn carve(&mut self, rise: i32, exit: i32) {
        let [spring_x, spring_z] = SPRING.map(f64::from);
        for [x, z] in Self::columns() {
            let (fx, fz) = (f64::from(x), f64::from(z));
            let from_spring = far(fx - spring_x, fz - spring_z);
            let (dx, dz) = (fx - HALL[0], fz - HALL[1]);
            let way = self.way(dx, dz, exit)
                .filter(|_| self.plan.original || (2..W - 2).contains(&x));
            let path = self.plan.passage(fx, fz);
            let [rx, rz] = self.plan.radius;
            let flat = far(dx / rx, dz / rz).powi(2);
            let bath = self.plan.pools.iter().map(|pool| {
                let [a, b] = pool.center;
                (far(fx - a, fz - b) / pool.radius).powi(2)
            }).fold(f64::INFINITY, f64::min);
            for y in FLOOR + 1..self.height {
                let fy = f64::from(y);
                let hall = (flat + ((fy - 6.) / 16.).powi(2)).min(bath + ((fy - 6.) / 10.).powi(2));
                let gate = if self.plan.original {
                    z > 50 && z < 65 && far(fx - HALL[0], (fy - 8.) * 1.1) < 6.5
                } else {
                    far(path, fy - 7.) < 4.8
                };
                let shaft = y > 8 && y < rise + CLEAR && from_spring < 9.;
                if (y > 26 || hall > 1.4) && !gate && !shaft {
                    continue;
                }
                let rough = self.noise.smooth(fx / 5., fy / 5., fz / 5., 0) - 0.5
                    + 0.5 * (self.noise.smooth(fx / 2.3, fy / 2.3, fz / 2.3, 1) - 0.5);
                let wide = (3.5 + (fy - 24.).max(0.) * 0.05 + rough * 2.2).max(3.2);
                if (hall + rough * 0.45 < 1.)
                    || (gate && if self.plan.original {
                        far(fx - HALL[0], (fy - 8.) * 1.1) < 4.8 + rough * 2.
                    } else {
                        far(path, fy - 7.) < 3.9 + rough
                    })
                    || (shaft && from_spring < wide)
                {
                    self.set(x, y, z, Air);
                }
            }
            // The tunnel comes last: its floor also runs where it opens into the hall.
            if let Some((ground, off)) = way {
                let rough = self.noise.smooth(fx / 3., 0., fz / 3., 2) - 0.5;
                if off < 2.3 + rough * 1.6 {
                    let roof = ground + if off < 1.4 { 4 } else { 3 };
                    // Close to the surface it opens up to the sky.
                    let roof = if ground > exit - 3 { exit + CLEAR } else { roof };
                    for y in ground..roof {
                        self.set(x, y, z, Air);
                    }
                    if !self.air(x, ground - 1, z) || ground > FLOOR + 1 {
                        self.set(x, ground - 1, z, Rock);
                    }
                }
            }
        }
    }
    /// The floor of the tunnel at a column, and how far the column is from the middle of the tunnel.
    fn way(&self, dx: f64, dz: f64, exit: i32) -> Option<(i32, f64)> {
        let angle = dz.atan2(dx).rem_euclid(TAU);
        let [start, end] = self.plan.angle;
        let along = (angle - start) / (end - start);
        if !(-0.02..=1.0).contains(&along) {
            return None;
        }
        let off = if self.plan.original {
            (far(dx, dz) - RING - 1.2 * (along * 14.).sin()).abs()
        } else {
            (far(dx, dz) - self.plan.distance(along)).abs()
        };
        // Level at both ends, so that nobody falls in or bumps against the exit.
        let up = ((along - 0.04) / 0.92).clamp(0., 1.);
        let low = f64::from(FLOOR + 1);
        Some(((low + (f64::from(exit) - low) * up).round() as i32, off))
    }

    fn terraces(&mut self) {
        let [spring_x, spring_z] = SPRING;
        for [x, z] in Self::columns() {
            let (dx, dz) = (f64::from(x - spring_x), f64::from(z - spring_z));
            let angle = dz.atan2(dx);
            let wobble = self.noise.smooth(f64::from(x) / 4., 3., f64::from(z) / 4., 7) - 0.5;
            let out = far(dx, dz * self.plan.slope)
                + 0.9 * (angle * 5. + 1.).sin()
                + 0.5 * (angle * 9. + 2.).sin()
                + 1.6 * wobble;
            // The spring is never smaller than the chimney above it.
            let mut tier = if far(dx, dz) < 4.6 { 0 } else { (((out - 0.6) / 4.3).floor() as i32).max(0) };
            for pool in &self.plan.pools {
                let [a, b] = pool.center;
                if far(f64::from(x) - a, f64::from(z) - b) + wobble < pool.radius * 0.6 {
                    tier = tier.min(pool.tier);
                }
            }
            if tier < self.plan.levels && self.air(x, self.top + 1, z) {
                self.tiers[plan(x, z)] = tier;
            }
        }
        for [x, z] in Self::columns() {
            let tier = self.tier(x, z);
            let (fx, fz) = (f64::from(x), f64::from(z));
            if tier < 0 {
                // The floor of the hall, with rusty streaks where water ran.
                if self.air(x, FLOOR + 1, z) {
                    let rusty = self.noise.smooth(fx / 3., 0., fz / 3., 4) > 0.56;
                    let coated = self.noise.smooth(fx / 4., 1., fz / 4., 5) > 0.5;
                    let bare = if coated { Travertine } else { Rock };
                    self.set(x, FLOOR, z, if rusty { Mat(Heat::Rust) } else { bare });
                }
                continue;
            }
            let top = self.top - tier;
            let near = AROUND.map(|[a, b]| self.tier(x + a, z + b));
            for y in FLOOR - 1..=top {
                self.set(x, y, z, Travertine);
            }
            for y in top + 1..self.top + 3 {
                if near.iter().all(|&n| n >= 0) {
                    self.set(x, y, z, Air);
                }
            }
            if near.iter().any(|&n| n != tier && n != tier - 1) {
                let angle = f64::from(z - spring_z).atan2(f64::from(x - spring_x));
                let wet = near[..4].contains(&(tier + 1))
                    && (angle * 4. + f64::from(tier) * 2.1).sin() > 0.88;
                self.set(x, top, z, Rim { sides: 0, wet });
                continue;
            }
            let middle = far(f64::from(x - spring_x), f64::from(z - spring_z));
            let deep = if tier == 0 && middle < 4. { 3 } else { 1 };
            let boils = middle < 1.5;
            for y in top - deep + 1..=top {
                self.set(x, y, z, if boils { Boil } else { Water });
            }
            let bed = if tier == 0 { Mat(Heat::Scalding) } else { Travertine };
            let vent = if [x, z] == SPRING { Geyser } else { Soul };
            self.set(x, top - deep, z, if boils { vent } else { bed });
            // Magma under the bed keeps the water warm without its bubbles.
            if tier < 4 && !boils && self.noise.at(x, 71, z) < 0.3 {
                self.set(x, top - deep - 1, z, Magma);
            }
        }
    }

    /// Water cools at the outer lip, so every pool has a ring there: green, yellow, then rust.
    fn pools(&mut self) {
        for [x, z] in Self::columns() {
            let tier = self.tier(x, z);
            let top = self.top - tier;
            if tier < 0 || !self.is(x, top, z, Water) {
                continue;
            }
            let outer = SIDES.iter().any(|[a, b]| {
                matches!(self.tile([x + a, top, z + b]), Some(Rim { .. }))
                    && self.air(x + a, top + 1, z + b)
            });
            if outer {
                let heat = [Heat::Algae, Heat::Ochre, Heat::Rust, Heat::Rust, Heat::Rust][tier as usize];
                let bed = (0..top).rev().find(|&y| !self.wet(x, y, z)).unwrap_or(0);
                self.set(x, bed, z, Mat(heat));
                self.set(x, top, z, Film(heat));
            } else if tier == 0 {
                // Water with something in it doesn't freeze, which matters under the open chimney.
                self.set(x, top, z, Film(Heat::Scalding));
            }
        }
    }

    /// Travertine on the walls near the water, pillars, and pointed travertine on the roof and the floor.
    fn walls(&mut self) {
        let pillars: Vec<[f64; 3]> = (0..7)
            .map(|i| {
                let angle = (f64::from(i) + self.noise.at(i, 40, 1)) / 7. * TAU;
                let out = 15.5 + 3.5 * self.noise.at(i, 41, 2);
                [HALL[0] + angle.cos() * out, HALL[1] + angle.sin() * out, self.noise.at(i, 42, 3)]
            })
            // None under the chimney, and none in front of the gate, where the terraces should be seen first.
            .filter(|[x, z, size]| {
                let [spring_x, spring_z] = SPRING.map(f64::from);
                let gate = (x - HALL[0]).abs() < 9. && *z > HALL[1];
                self.plan.passage(*x, *z) > 5. && *size > 0.35 && !gate && far(x - spring_x, z - spring_z) > 10.
            })
            .collect();
        for [x, z] in Self::columns() {
            let (fx, fz) = (f64::from(x), f64::from(z));
            for y in FLOOR..30 {
                let fy = f64::from(y);
                let pillar = pillars.iter().any(|[px, pz, size]| {
                    far(fx - px, fz - pz) < 0.7 + size + ((fy - 11.) / 6.).powi(2) * 0.8
                });
                if y < 24 && pillar && self.air(x, y, z) {
                    self.set(x, y, z, Travertine);
                }
                let bare = matches!(self.tile([x, y, z]), None | Some(Rock));
                if !bare || !self.beside_air(x, y, z) {
                    continue;
                }
                let coat = self.noise.smooth(fx / 4., fy / 7., fz / 4., 9);
                if coat > 0.2 + fy * 0.03 {
                    self.set(x, y, z, Travertine);
                }
            }
        }
        let [spring_x, spring_z] = SPRING.map(f64::from);
        let mut upright = 0;
        let mut dry_spots = Vec::new();
        for [x, z] in Self::columns() {
            let from_spring = far(f64::from(x) - spring_x, f64::from(z) - spring_z);
            // They grow in groups, like those of a dripstone cave, and are longest in the middle of a group.
            let (fx, fz) = (f64::from(x), f64::from(z));
            let group = (self.noise.smooth(fx / 4.5, 0., fz / 4.5, 13) - 0.56) / 0.28;
            if !self.plan.original && self.plan.passage(fx, fz) > 4. && from_spring > 10.
                && self.tier(x, z) < 0 && (1..=6).all(|i| self.air(x, FLOOR + i, z)) {
                dry_spots.push((group, x, z));
            }
            if from_spring < 7. || self.plan.passage(fx, fz) < 2.5 || group < 0. || self.noise.at(x, 5, z) > 0.2 + 0.3 * group {
                continue;
            }
            let long = |salt: i32, most: f64| 1 + (group.min(1.) * most * (0.35 + 0.65 * self.noise.at(x, salt, z))) as i32;
            let Some(roof) = (13..27).find(|&y| self.air(x, y, z) && !self.air(x, y + 1, z)) else {
                continue;
            };
            // Nobody should bump against them, so they need a high roof.
            if !(1..9).all(|i| self.air(x, roof - i, z)) {
                continue;
            }
            let hangs = long(6, 7.);
            let stands = long(7, 4.);
            self.set(x, roof + 1, z, Travertine);
            for i in 0..hangs {
                self.set(x, roof - i, z, Pointed { up: false, part: Part::of(i, hangs) });
            }
            // What drips grows from the floor again. The way from the gate to the terraces stays free.
            let gate = (fx - HALL[0]).abs() < 8. && fz > HALL[1];
            let dry = self.air(x, FLOOR + 1, z) && self.tier(x, z) < 0;
            if dry && !gate && !self.is(x, FLOOR, z, Snow) && self.noise.at(x, 8, z) < 0.6 {
                for i in 0..stands {
                    self.set(x, FLOOR + 1 + i, z, Pointed { up: true, part: Part::of(i, stands) });
                }
                upright += 1;
            }
        }
        // In low side chambers there may be little dry floor directly
        // beneath a stalactite. Use the best remaining patches there.
        if upright < 4 {
            dry_spots.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, x, z) in dry_spots {
                if self.air(x, FLOOR + 1, z) && self.air(x, FLOOR + 2, z) {
                    self.set(x, FLOOR + 1, z, Pointed { up: true, part: Part::Tip });
                    upright += 1;
                    if upright >= 4 { break; }
                }
            }
        }
    }
    fn beside_air(&self, x: i32, y: i32, z: i32) -> bool {
        SIDES.iter().any(|[a, b]| self.air(x + a, y, z + b))
            || self.air(x, y - 1, z)
            || self.air(x, y + 1, z)
    }

    /// Snow on the ledges of the chimney and in the upper part of the tunnel.
    fn snow(&mut self, rise: i32) {
        let [spring_x, spring_z] = SPRING.map(f64::from);
        for [x, z] in Self::columns() {
            let out = far(f64::from(x) - spring_x, f64::from(z) - spring_z);
            for y in 14..self.height.min(rise + 2) {
                let tile = self.tile([x, y, z]);
                if !matches!(tile, None | Some(Rock)) {
                    continue;
                }
                let above = self.air(x, y + 1, z);
                let face = SIDES.iter().any(|[a, b]| self.air(x + a, y, z + b));
                let cold = f64::from(y - 18) / f64::from(rise - 18);
                let ledge = above && out < 9.;
                let wall = out < 9. && face && self.noise.at(x, y, z) < cold * 0.75;
                let path = above
                    && tile == Some(Rock)
                    && self.noise.smooth(f64::from(x) / 3., 0., f64::from(z) / 3., 12) < cold * 1.2 - 0.2;
                if ledge || wall || path {
                    self.set(x, y, z, Snow);
                }
            }
        }
    }

    fn rims(&mut self) {
        for [x, z] in Self::columns() {
            let top = self.top - self.tier(x, z);
            if let Some(Rim { wet, .. }) = self.tile([x, top, z]) {
                let sides = (0..4)
                    .filter(|&i| self.air(x + SIDES[i][0], top, z + SIDES[i][1]))
                    .fold(0, |bits, i| bits | 1 << i);
                self.set(x, top, z, Rim { sides, wet: wet && sides != 0 });
            }
        }
    }

    fn plants(&mut self) {
        let mut cups: Vec<[i32; 3]> = Vec::new();
        let mut bare: Vec<(f64, [i32; 3])> = Vec::new();
        for [x, z] in Self::columns() {
            let (fx, fz) = (f64::from(x), f64::from(z));
            let Some(ground) = (FLOOR..self.height - 1)
                .find(|&y| self.air(x, y + 1, z) && !self.air(x, y, z) && self.tile([x, y, z]).is_some())
            else {
                continue;
            };
            let tier = self.tier(x, z);
            let luck = self.noise.at(x, 31, z);
            match self.tile([x, ground, z]) {
                Some(Water | Film(Heat::Scalding)) if tier < 4 => {
                    if luck > if tier == 0 { 0.84 } else { 0.95 } {
                        self.set(x, ground, z, Lily);
                    }
                }
                Some(Rim { wet: true, .. }) => {}
                Some(tile @ (Rim { .. } | Travertine | Mat(Heat::Rust) | Rock)) => {
                    let shore = SIDES.iter().any(|[a, b]| self.wet(x + a, ground, z + b));
                    let reeds = self.noise.smooth(fx / 3., 2., fz / 3., 6);
                    let rare = match tile {
                        Mat(_) => 0.86,
                        Rim { .. } => 0.88,
                        Rock => 0.95,
                        _ => 0.96,
                    };
                    if tier > 0 && shore && reeds > 0.58 && luck > 0.35 {
                        // The middle of a patch grows highest.
                        let wish = match self.noise.at(x, 33, z) + reeds - 0.58 {
                            v if v > 0.8 => 3,
                            v if v > 0.45 => 2,
                            _ => 1,
                        };
                        let room = (1..=wish).take_while(|i| self.air(x, ground + i, z)).count() as i32;
                        for i in 1..=room {
                            self.set(x, ground + i, z, Horsetail { above: i < room, below: i > 1 });
                        }
                    } else if luck > rare && (self.plan.original || !cups.iter().any(|&[a, b, c]| {
                        (a - x).abs() + (b - ground - 1).abs() + (c - z).abs() <= 2
                    })) {
                        cups.push([x, ground + 1, z]);
                    } else if tile != Rock {
                        bare.push((luck, [x, ground + 1, z]));
                    }
                }
                _ => {}
            }
        }
        // They are the lamps of the cave, so chance must not leave a terrace dark.
        bare.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, spot) in bare {
            if !cups.iter().any(|cup| lights(*cup, spot)) {
                cups.push(spot);
            }
        }
        for [x, y, z] in cups {
            self.set(x, y, z, Embercup);
        }
    }

    fn shell(&mut self) {
        let open: Vec<bool> = self.cells.iter().map(|c| c.is_some_and(Tile::open)).collect();
        for y in 0..self.height {
            for [x, z] in Self::columns() {
                let index = self.index(x, y, z);
                if self.cells[index].is_some() {
                    continue;
                }
                let near = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
                let touches = near.iter().any(|[a, b, c]| {
                    (0..self.height).contains(&(y + b)) && open[self.index(x + a, y + b, z + c)]
                });
                if touches {
                    self.cells[index] = Some(Shell);
                }
            }
        }
    }
}

/// Whether an embercup leaves a spot at a light level of about 5 or more.
fn lights(cup: [i32; 3], spot: [i32; 3]) -> bool {
    (0..3).map(|i| (cup[i] - spot[i]).abs()).sum::<i32>() <= 6
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    fn some() -> impl Iterator<Item = (Layout, i32, i32)> {
        (0..24u64).map(|i| {
            let (rise, exit) = (RISE.start() + (i as i32 * 5) % 24, RISE.start() + (i as i32 * 7) % 25);
            (Layout::build(i.wrapping_mul(0x9e3779b97f4a7c15), rise, exit, Version::Current), rise, exit)
        })
    }

    #[test]
    fn a_fall_through_the_chimney_ends_in_water() {
        for (layout, rise, _) in some() {
            for x in -2..=2 {
                for z in -2..=2 {
                    let hit = (0..rise)
                        .rev()
                        .map(|y| layout.tile([SPRING[0] + x, y, SPRING[1] + z]))
                        .find(|tile| *tile != Some(Air));
                    assert!(hit.flatten().is_some_and(Tile::wet), "{x} {z} {hit:?}");
                }
            }
        }
    }

    /// Someone who jumps one block high can walk from the spring to the surface.
    #[test]
    fn the_tunnel_leads_out() {
        for (i, (layout, _, exit)) in some().enumerate() {
            let free = |x, y, z| {
                matches!(
                    layout.tile([x, y, z]),
                    Some(Air | Water | Film(_) | Lily | Boil | Horsetail { .. } | Embercup)
                )
            };
            let start = [SPRING[0], layout.top + 1, SPRING[1]];
            let mut seen = HashSet::from([start]);
            let mut queue = VecDeque::from([start]);
            let mut out = false;
            while let Some([x, y, z]) = queue.pop_front() {
                if y >= exit && far(f64::from(x - layout.plan.exit()[0]), f64::from(z - layout.plan.exit()[1])) < 5. {
                    out = true;
                }
                for [a, b] in SIDES {
                    let (x, z) = (x + a, z + b);
                    let step = (y - 1..=y + 1).rev().find(|&y| {
                        free(x, y, z)
                            && free(x, y + 1, z)
                            && (!free(x, y - 1, z) || layout.wet(x, y - 1, z))
                    });
                    if let Some(y) = step
                        && layout.tile([x, y - 1, z]).is_some()
                        && seen.insert([x, y, z])
                    {
                        queue.push_back([x, y, z]);
                    }
                }
            }
            assert!(out, "layout {i} has no way out");
            for pool in &layout.plan.pools {
                let [a, b] = pool.center;
                assert!(seen.iter().any(|&[x, y, z]| y <= layout.top + 1
                    && far(f64::from(x) - a, f64::from(z) - b) <= 3.), "layout {i}, bath at {a}, {b}");
            }
        }
    }

    #[test]
    fn local_plans_vary_the_baths_levels_and_surface_route() {
        let mut baths = HashSet::new();
        let mut levels = HashSet::new();
        let mut routes = HashSet::new();
        for seed in 0..24 {
            let plan = Plan::new(seed, Version::Current);
            baths.insert(plan.pools.len());
            levels.insert(plan.levels);
            routes.insert(Layout::tunnel(&plan, 50));
        }
        assert!(baths.len() >= 3 && levels.len() >= 3 && routes.len() > 12);
        let draw = || Layout::build(105, 46, 60, Version::Current);
        assert!(draw().cells == draw().cells);
        assert!(draw().cells != Layout::build(105, 46, 60, Version::Original).cells);
    }

    #[test]
    fn water_stays_in_its_pool() {
        for (layout, ..) in some() {
            for y in 0..layout.height() {
                for [x, z] in Layout::columns() {
                    if !layout.wet(x, y, z) {
                        continue;
                    }
                    assert!(layout.tile([x, y - 1, z]).is_some_and(|t| t != Air));
                    for [a, b] in SIDES {
                        assert!(!layout.air(x + a, y, z + b), "leaks at {x} {y} {z}");
                    }
                }
            }
        }
    }

    /// Open water would freeze under the open sky while the chunk generates.
    #[test]
    fn nothing_under_the_chimney_can_freeze() {
        for (layout, rise, _) in some() {
            for [x, z] in Layout::columns() {
                let hit = (0..rise).rev().map(|y| layout.tile([x, y, z])).find(|t| *t != Some(Air));
                assert_ne!(hit, Some(Some(Water)), "{x} {z}");
            }
        }
    }

    #[test]
    fn no_terrace_is_dark() {
        for (i, (layout, ..)) in some().enumerate() {
            let all = |y: i32| Layout::columns().into_iter().map(move |[x, z]| [x, y, z]);
            let cups: Vec<_> =
                (0..layout.height()).flat_map(all).filter(|p| layout.tile(*p) == Some(Embercup)).collect();
            for [x, y, z] in (FLOOR..layout.top + 1).flat_map(all) {
                let rim = matches!(layout.tile([x, y, z]), Some(Rim { wet: false, .. }));
                if rim && layout.air(x, y + 1, z) {
                    assert!(cups.iter().any(|cup| lights(*cup, [x, y + 1, z])), "layout {i} at {x} {y} {z}");
                }
            }
            assert!(cups.len() < 170, "{} embercups", cups.len());
        }
    }

    #[test]
    fn every_part_is_there() {
        for (layout, ..) in some() {
            let has = |f: fn(Tile) -> bool| layout.cells.iter().flatten().filter(|t| f(**t)).count();
            assert!(has(|t| matches!(t, Rim { wet: true, .. })) > 0);
            assert!(has(|t| matches!(t, Horsetail { below: false, .. })) > 3);
            assert!(has(|t| t == Embercup) > 8);
            assert!(has(|t| t == Lily) > 2);
            assert!(has(|t| matches!(t, Pointed { up: false, part: Part::Tip })) > 12);
            assert!(has(|t| matches!(t, Pointed { up: true, part: Part::Tip })) > 2);
            assert_eq!(has(|t| t == Geyser), 1);
            assert!(has(|t| t == Snow) > 60);
            assert!(has(|t| matches!(t, Film(Heat::Rust))) > 20);
        }
    }
}
