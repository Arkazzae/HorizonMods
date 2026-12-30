//! Draws a branching nest from a crack in the deepslate down to the hall of the mother. Nothing
//! here knows about the game. The preview in `design/brood-warrens/view/nest.js` shows the first draft of it.
use std::f64::consts::TAU;
use super::bugs::Kind;
use crate::place::Version;
mod plan;
use plan::Plan;

pub const W: i32 = 104;
pub const H: i32 = 46;
pub const L: i32 = 100;
/// The way in, and the place where the mother lies.
pub const CRACK: [i32; 3] = [12, 27, 84];
pub const BED: [i32; 3] = [42, 8, 40];
/// How far the eggs stay away from her.
const BED_ROOM: f64 = 9.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    /// The rock around the nest: it stays, but water, lava and gravel turn into deepslate.
    Shell,
    /// Bare rock in the walls, so holes in it are closed.
    Rock,
    Air,
    Flesh,
    Bumps,
    Vein,
    Slime,
    Stones,
    Chitin,
    Rib(Axis),
    Acid,
    /// Acid that falls from a source in the roof.
    Fall,
    /// 1, 2 or 4 eggs, or 0 for shells that something came out of.
    Eggs(u8),
    Feelers,
    Fringe,
    Gland,
    Cocoon,
    /// A strand under the roof: 0 where it is thick, 2 where it is thin.
    Sinew(u8),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}
use Tile::*;

impl Tile {
    pub fn every() -> impl Iterator<Item = Tile> {
        [Shell, Rock, Air, Flesh, Bumps, Vein, Slime, Stones, Chitin, Rib(Axis::Y), Acid, Fall]
            .into_iter()
            .chain([Eggs(1), Feelers, Fringe, Gland, Cocoon, Sinew(0)])
    }
    pub fn soft(self) -> bool {
        matches!(self, Flesh | Bumps | Vein | Slime | Stones)
    }
    /// What stands on the floor or hangs from the roof.
    pub fn grown(self) -> bool {
        matches!(self, Eggs(_) | Feelers | Fringe | Gland | Cocoon)
    }
    pub fn solid(self) -> bool {
        self.soft() || matches!(self, Shell | Rock | Chitin | Rib(_) | Sinew(_))
    }
}

/// A chamber: the middle of its floor, how far it reaches to the sides and up, and how much of it is flesh.
#[derive(Clone, Copy)]
struct Room {
    pub at: [i32; 3],
    size: [f64; 3],
    ripe: f64,
}
const fn room(at: [i32; 3], size: [f64; 3], ripe: f64) -> Room {
    Room { at, size, ripe }
}
/// The room profiles also supply the exact drawing for unversioned starts.
const ROOMS: [Room; 6] = [
    room(CRACK, [6., 6., 6.], 0.12),
    room([30, 22, 80], [10., 7., 9.], 0.45),
    room([57, 18, 80], [14., 9., 11.], 0.8),
    room([86, 12, 64], [13., 13., 16.], 0.8),
    room([87, 13, 31], [9., 8., 9.], 0.9),
    room([44, 8, 36], [27., 19., 21.], 0.8),
];
const FIRST: usize = 1;
const EGGS: usize = 2;
const LAKE: usize = 3;
const LARDER: usize = 4;
const HALL: usize = 5;

/// A tunnel between two chambers through a point on the way.
struct Way {
    ends: [usize; 2],
    by: [i32; 3],
    wide: f64,
    door: bool,
}
/// Connections for unversioned starts only.
const WAYS: [Way; 6] = [
    Way { ends: [0, FIRST], by: [20, 25, 88], wide: 2.6, door: false },
    Way { ends: [FIRST, EGGS], by: [43, 20, 74], wide: 3., door: false },
    Way { ends: [EGGS, LAKE], by: [72, 16, 84], wide: 2.8, door: false },
    Way { ends: [LAKE, LARDER], by: [95, 13, 46], wide: 2.8, door: false },
    Way { ends: [LARDER, HALL], by: [76, 11, 22], wide: 3.2, door: false },
    Way { ends: [EGGS, HALL], by: [53, 14, 66], wide: 2.2, door: true },
];
/// The door stands here on its way, and the tunnel is narrow around it.
const DOOR: f64 = 0.51;

const SIX: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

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
    /// Smooth noise with bumps `size` blocks wide. `s` picks another field.
    fn smooth(&self, [x, y, z]: [i32; 3], size: f64, s: i32) -> f64 {
        let spot = [x, y, z].map(|v| f64::from(v) / size);
        let cell = spot.map(f64::floor);
        let ease: [f64; 3] = std::array::from_fn(|i| {
            let t = spot[i] - cell[i];
            t * t * (3. - 2. * t)
        });
        let [i, j, k] = cell.map(|v| v as i32);
        (0..8)
            .map(|n| {
                let on = [n & 1, n >> 1 & 1, n >> 2];
                let share: f64 = (0..3).map(|i| if on[i] == 1 { ease[i] } else { 1. - ease[i] }).product();
                self.at(i + on[0] + s * 57, j + on[1], k + on[2]) * share
            })
            .sum()
    }
}

/// Where a rib of shell holds a tunnel open.
struct Rib {
    at: [f64; 3],
    along: [f64; 3],
    wide: f64,
}

pub(super) fn chambers(seed: u64) -> Vec<[i32; 3]> {
    Plan::new(seed, Version::Current).rooms.into_iter().map(|room| room.at).collect()
}

pub struct Layout {
    rooms: Vec<Room>,
    version: Version,
    cells: Vec<Option<Tile>>,
    ripe: Vec<f32>,
    ribs: Vec<Rib>,
    /// The middles of the tunnels.
    paths: Vec<Vec<[f64; 3]>>,
    /// The corner of the hole that a keeper plugs, two blocks wide and high.
    pub gate: [i32; 3],
    gate_room: [i32; 3],
    noise: Noise,
}

impl Layout {
    pub(super) fn build(seed: u64, version: Version) -> Self {
        let Plan { rooms, ways } = Plan::new(seed, version);
        let size = (W * H * L) as usize;
        let mut nest = Self {
            rooms,
            version,
            cells: vec![None; size],
            ripe: vec![0.; size],
            ribs: Vec::new(),
            paths: Vec::new(),
            gate: [0; 3],
            gate_room: [0; 3],
            noise: Noise((seed ^ (seed >> 32)) as i32),
        };
        for i in 0..nest.rooms.len() {
            nest.room(nest.rooms[i]);
        }
        for way in &ways {
            nest.way(way);
        }
        nest.skin();
        if version == Version::Original {
            nest.tread();
            nest.arches();
        } else {
            // Grade the passage after adding the ribs so an arch can't
            // turn an uphill step into a two-block wall.
            nest.arches();
            nest.tread();
        }
        nest.lakes();
        nest.mounds();
        nest.strands();
        nest.door();
        nest.furnish();
        nest.larder();
        nest.lure(ways[0].by);
        nest.shell();
        nest
    }

    pub fn tile(&self, pos: [i32; 3]) -> Option<Tile> {
        Self::inside(pos).then(|| self.cells[Self::index(pos)]).flatten()
    }

    /// Whether something stands on this block or hangs from it.
    pub fn holds(&self, [x, y, z]: [i32; 3]) -> bool {
        [y - 1, y + 1].iter().any(|&y| self.tile([x, y, z]).is_some_and(Tile::grown))
    }

    /// Every column with something in it, and its lowest and highest block.
    pub fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        (0..L)
            .flat_map(|z| (0..W).map(move |x| [x, z]))
            .filter_map(|[x, z]| {
                let mut used = (0..H).filter(|&y| self.tile([x, y, z]).is_some());
                let low = used.next()?;
                Some(([x, z], [low, used.next_back().unwrap_or(low)]))
            })
            .collect()
    }

    fn inside([x, y, z]: [i32; 3]) -> bool {
        (0..W).contains(&x) && (0..H).contains(&y) && (0..L).contains(&z)
    }
    fn index([x, y, z]: [i32; 3]) -> usize {
        ((y * L + z) * W + x) as usize
    }
    /// The outermost blocks stay free for the shell.
    fn set(&mut self, pos: [i32; 3], tile: Tile) {
        let [x, y, z] = pos;
        if (1..W - 1).contains(&x) && (1..H - 1).contains(&y) && (1..L - 1).contains(&z) {
            self.cells[Self::index(pos)] = Some(tile);
        }
    }
    fn is(&self, pos: [i32; 3], tile: Tile) -> bool {
        self.tile(pos) == Some(tile)
    }
    fn air(&self, pos: [i32; 3]) -> bool {
        self.is(pos, Air)
    }
    fn ripen(&mut self, pos: [i32; 3], ripe: f64) {
        if Self::inside(pos) {
            let cell = &mut self.ripe[Self::index(pos)];
            *cell = cell.max(ripe as f32);
        }
    }
    fn every() -> impl Iterator<Item = [i32; 3]> {
        (1..H - 1).flat_map(|y| (1..L - 1).flat_map(move |z| (1..W - 1).map(move |x| [x, y, z])))
    }
    fn floor(&self, x: i32, z: i32, from: i32) -> i32 {
        (2..=from).rev().find(|&y| !self.air([x, y - 1, z])).unwrap_or(1)
    }
    fn roof(&self, x: i32, z: i32, from: i32) -> i32 {
        (from..H).find(|&y| !self.air([x, y + 1, z])).unwrap_or(H - 1)
    }

    fn room(&mut self, Room { at, size, ripe }: Room) {
        for pos in Self::every() {
            let [x, y, z]: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i] - at[i]));
            if x.abs() > size[0] * 2. || z.abs() > size[2] * 2. {
                continue;
            }
            let rough = (self.noise.smooth(pos, 5., 0) - 0.5) * 0.55 + (self.noise.smooth(pos, 2.2, 1) - 0.5) * 0.18;
            // A flat floor under a dome.
            let up = if y < 0. { -y / 2.2 } else { y / size[1] };
            let far = (x / size[0]).hypot(up).hypot(z / size[2]) + rough;
            if far < 1. {
                self.set(pos, Air);
            }
            if far < 1.6 {
                self.ripen(pos, ripe);
            }
        }
    }

    fn way(&mut self, way: &Way) {
        const STEPS: usize = 90;
        let [from, to] = way.ends.map(|i| self.rooms[i]);
        let spots = [from.at, way.by, to.at].map(|[x, y, z]| [f64::from(x), f64::from(y) + way.wide * 0.8, f64::from(z)]);
        let point = |t: f64| -> [f64; 3] {
            // A curve through three points.
            let share = [2. * (t - 0.5) * (t - 1.), 4. * t * (1. - t), 2. * t * (t - 0.5)];
            std::array::from_fn(|k| (0..3).map(|i| spots[i][k] * share[i]).sum())
        };
        let (mut last, mut walked) = (point(0.), 0.);
        for i in 0..=STEPS {
            let t = i as f64 / STEPS as f64;
            let p = point(t);
            let ripe = from.ripe * (1. - t) + to.ripe * t;
            let narrow = way.door && (t - DOOR).abs() < 0.09;
            let wide = way.wide * if narrow { 0.62 } else { 1. };
            let [cx, cy, cz] = p.map(|v| v.round() as i32);
            for y in cy - 6..=cy + 6 {
                for z in cz - 6..=cz + 6 {
                    for x in cx - 6..=cx + 6 {
                        let off = [x, y, z].map(f64::from);
                        let far = (off[0] - p[0]).hypot(off[1] - p[1]).hypot(off[2] - p[2]);
                        let rough = (self.noise.smooth([x, y, z], 3., 2) - 0.5) * if way.door { 0.6 } else { 1.6 };
                        if far - rough < wide {
                            self.set([x, y, z], Air);
                        }
                        if far - rough < wide + 3. {
                            self.ripen([x, y, z], ripe);
                        }
                    }
                }
            }
            let along: [f64; 3] = std::array::from_fn(|k| p[k] - last[k]);
            walked += along[0].hypot(along[1]).hypot(along[2]);
            // Ribs stand only where the tunnel has left the chambers.
            let free = self.rooms.iter().all(|room| {
                let [x, z] = [0, 2].map(|k| (p[k] - f64::from(room.at[k])) / room.size[k]);
                x.hypot(z) > 1.12
            });
            let near_door = way.door && (t - DOOR).abs() < 0.15;
            if walked > 4.2 && ripe > 0.3 && free && !near_door {
                self.ribs.push(Rib { at: p, along, wide });
                walked = 0.;
            }
            last = p;
        }
        if !way.door {
            self.paths.push((0..=STEPS).map(|i| point(i as f64 / STEPS as f64)).collect());
        } else {
            let [x, y, z] = point(DOOR).map(|v| v.round() as i32);
            self.gate = [x, y - 2, z];
            self.gate_room = from.at;
        }
    }

    /// Stone turns into flesh the closer it is to the mother.
    fn skin(&mut self) {
        let walls: Vec<_> = Self::every()
            .filter(|&pos| self.tile(pos).is_none() && SIX.iter().any(|side| self.air(add(pos, *side))))
            .collect();
        for pos in walls {
            let [x, y, z] = pos;
            let ripe = f64::from(self.ripe[Self::index(pos)]);
            // Around the mother there is no bare stone.
            let bed = if y < BED[1] + 4 && flat(pos, BED) < 12. { 0.3 } else { 0. };
            let n = self.noise.smooth(pos, 4.5, 3) * 0.9 + self.noise.at(x, y, z) * 0.1 - bed;
            let floor = self.air([x, y + 1, z]);
            let tile = if n > 0.14 + ripe * 0.56 {
                Rock
            } else if !floor && self.noise.at(x + 9, y, z) > 0.55 && self.noise.smooth(pos, 3.2, 11) > 0.73 {
                Stones
            } else if self.noise.at(x, y + 40, z) > 0.5 && self.noise.smooth(pos, 3., 4) > 0.68 - ripe * 0.03 {
                Vein
            } else if floor && self.noise.smooth([x, 1, z], 3.4, 5) > 0.66 {
                Slime
            } else if self.noise.smooth(pos, 4.5, 9) > 0.6 {
                Bumps
            } else {
                Flesh
            };
            self.set(pos, tile);
        }
    }

    /// Levels the middle of every tunnel, so that nobody has to climb more than one block on the way out.
    fn tread(&mut self) {
        for path in std::mem::take(&mut self.paths) {
            // Assign the grade by column. A bend can visit the same
            // column several times, including from the next row over.
            let (start, end) = (path[0], path[path.len() - 1]);
            let axis = if (end[0] - start[0]).abs() > (end[2] - start[2]).abs() { 0 } else { 2 };
            let ramp = |x, z| {
                let t = (f64::from([x, 0, z][axis]) - start[axis]) / (end[axis] - start[axis]);
                (start[1] + t.clamp(0., 1.) * (end[1] - start[1])).round() as i32 - 3
            };
            let mut spots: Vec<_> = path.into_iter().map(|p| p.map(|v| v.round() as i32)).collect();
            spots.dedup_by_key(|[x, _, z]| [*x, *z]);
            // Old tunnels followed the rock as measured before leveling it.
            let mut foot = None;
            let old = (self.version == Version::Original).then(|| {
                spots.iter().map(|&[x, y, z]| {
                    let ground = self.floor(x, z, y + 1);
                    let level = foot.map_or(ground, |foot: i32| ground.clamp(foot - 1, foot + 1));
                    foot = Some(level);
                    level
                }).collect::<Vec<_>>()
            });
            for (i, [x, y, z]) in spots.into_iter().enumerate() {
                for [x, z] in [[x, z], [x + 1, z], [x, z + 1], [x + 1, z + 1]] {
                    let level = old.as_ref().map_or_else(|| ramp(x, z), |old| old[i]);
                    let ground = self.floor(x, z, y + 1);
                    let tile = self.tile([x, ground - 1, z]).filter(|tile| tile.solid()).unwrap_or(Flesh);
                    for y in ground..level {
                        self.set([x, y, z], tile);
                    }
                    for up in 0..3 {
                        self.set([x, level + up, z], Air);
                    }
                    if self.version == Version::Current && (tile == Slime || self.is([x, level - 1, z], Slime)) {
                        self.set([x, level - 1, z], Flesh);
                    } else if self.tile([x, level - 1, z]).is_none_or(|tile| !tile.solid()) {
                        self.set([x, level - 1, z], tile);
                    }
                }
            }
        }
    }

    fn arches(&mut self) {
        for Rib { at, along, wide } in std::mem::take(&mut self.ribs) {
            let long = along[0].hypot(along[2]).max(1e-6);
            let (across_x, across_z) = (-along[2] / long, along[0] / long);
            // An arch that stands on the floor across the tunnel.
            let points = (-20..=200).step_by(3).map(|angle| {
                let (sin, cos) = f64::from(angle).to_radians().sin_cos();
                let reach = wide - 0.35;
                [at[0] + across_x * cos * reach, at[1] + sin * reach, at[2] + across_z * cos * reach].map(|v| v.round() as i32)
            });
            self.rib(points.collect());
        }
        // The hall has ribs too: from the floor up along the walls towards the middle of the roof.
        let Room { at, size, .. } = self.rooms[HALL];
        for i in 0..14 {
            let (sin, cos) = (f64::from(i) / 14. * TAU).sin_cos();
            let mut points = Vec::new();
            for k in (0..if i % 2 == 0 { 40 } else { 49 }).map(|k| f64::from(k) * 1.5) {
                let (up, out) = k.to_radians().sin_cos();
                // Follow the wall: go outwards until it is hit.
                points.extend((20..50).map(|f| f64::from(f) * 0.03).find_map(|f| {
                    let p = [cos * out * size[0] * f, up * size[1] * f, sin * out * size[2] * f];
                    let p = std::array::from_fn(|k| at[k] + p[k].round() as i32);
                    (!self.air(p)).then_some(p)
                }));
            }
            self.rib(points);
        }
    }
    /// A row of ribs from point to point. Every piece touches the next one.
    fn rib(&mut self, points: Vec<[i32; 3]>) {
        for pair in points.windows(2) {
            let (mut p, to) = (pair[0], pair[1]);
            while p != to {
                let k = (0..3).max_by_key(|&k| (to[k] - p[k]).abs()).unwrap_or(0);
                let axis = [Axis::X, Axis::Y, Axis::Z][k];
                self.set(p, Rib(axis));
                p[k] += (to[k] - p[k]).signum();
                self.set(p, Rib(axis));
            }
        }
    }

    /// Pools fill what lies below a level, and streams run from the roof into them.
    fn lakes(&mut self) {
        let [first, lake, hall] = [FIRST, LAKE, HALL].map(|i| self.rooms[i].at);
        // The small pool cannot cross the graded approach to the gate.
        let z = first[2] + if self.version == Version::Original { 3 } else { 6 };
        self.pool([first[0] + 3, 19, z], [3.4, 2.6], 1.);
        let shore = [lake[0], 10, lake[2] + 1];
        self.pool(shore, [9.5, 11.], 3.);
        if self.version == Version::Current {
            // The approaches can reach the lake from either side. Give
            // the entire irregular shore a dry ledge at water level.
            for x in shore[0] - 14..=shore[0] + 14 {
                for z in shore[2] - 16..=shore[2] + 16 {
                    let r = (f64::from(x - shore[0]) / 9.5).hypot(f64::from(z - shore[2]) / 11.);
                    if !(0.7..=1.44).contains(&r) { continue; }
                    if !self.is([x, 10, z], Acid) {
                        self.set([x, 10, z], Flesh);
                    }
                    for y in 11..=14 {
                        self.set([x, y, z], Air);
                    }
                }
            }
        }
        self.pool([hall[0] - 17, 6, hall[2] - 6], [6., 9.], 2.);
        self.pool([hall[0] + 16, 6, hall[2] + 8], [7., 6.], 2.);
        for ([x, z], level) in [
            ([lake[0] - 2, lake[2] - 11], 10), ([lake[0] - 1, lake[2] - 11], 10),
            ([lake[0], lake[2] - 11], 10), ([hall[0] - 17, hall[2] - 13], 6),
            ([hall[0] - 16, hall[2] - 13], 6), ([hall[0] + 19, hall[2] + 10], 6),
        ] {
            if !self.is([x, level, z], Acid) {
                continue;
            }
            let top = self.roof(x, z, level + 1);
            for y in level + 1..=top {
                self.set([x, y, z], Fall);
            }
            // A source in the open would spread along the roof, so it sits in the flesh.
            let source = [x, top + 1, z];
            self.set(source, Acid);
            for side in SIX.into_iter().filter(|side| side[1] >= 0) {
                let next = add(source, side);
                if !self.is(next, Acid) && !self.tile(next).is_some_and(Tile::solid) {
                    self.set(next, Flesh);
                }
            }
        }
    }
    fn pool(&mut self, [cx, level, cz]: [i32; 3], [rx, rz]: [f64; 2], deep: f64) {
        for z in cz - rz as i32 - 3..=cz + rz as i32 + 3 {
            for x in cx - rx as i32 - 3..=cx + rx as i32 + 3 {
                let far = (f64::from(x - cx) / rx).hypot(f64::from(z - cz) / rz);
                let far = far + (self.noise.smooth([x, 2, z], 3., 6) - 0.5) * 0.5;
                if far > 1.25 {
                    continue;
                }
                for y in level + 1..level + 4 {
                    if far < 1.1 && !matches!(self.tile([x, y, z]), Some(Rib(_))) {
                        self.set([x, y, z], Air);
                    }
                }
                if far > 1. {
                    if !self.tile([x, level, z]).is_some_and(Tile::solid) {
                        self.set([x, level, z], Flesh);
                    }
                    continue;
                }
                let bottom = level - (deep * (1. - far)).round() as i32;
                for y in bottom..=level {
                    self.set([x, y, z], Acid);
                }
                let bed = if self.noise.smooth([x, 3, z], 2.6, 12) > 0.56 {
                    Rock
                } else if self.noise.at(x, 3, z) > 0.7 {
                    Chitin
                } else {
                    Bumps
                };
                self.set([x, bottom - 1, z], bed);
            }
        }
        self.dam(level);
    }
    /// Closes every hole through which acid could run away, below or beside a pool.
    fn dam(&mut self, level: i32) {
        let wet: Vec<_> = Self::every().filter(|p| p[1] <= level && self.is(*p, Acid)).collect();
        for pos in wet {
            for side in SIX {
                let next = add(pos, side);
                if side[1] <= 0 && !self.is(next, Acid) && !self.tile(next).is_some_and(Tile::solid) {
                    self.set(next, Flesh);
                }
            }
        }
    }

    /// Heaps of flesh around the mother, with her eggs on them.
    fn mounds(&mut self) {
        for i in 0..11 {
            let pick = |s| self.noise.at(i, s, 7);
            let angle = f64::from(i) / 11. * TAU + pick(31) * 0.3;
            let far = 11. + pick(32) * 6.;
            let (r, high) = (2.4 + pick(33) * 2., 1.6 + pick(34) * 2.2);
            let (cx, cz) = (f64::from(BED[0]) + angle.cos() * far * 1.25, f64::from(BED[2]) + angle.sin() * far);
            for z in (cz - r).floor() as i32..=(cz + r) as i32 {
                for x in (cx - r).floor() as i32..=(cx + r) as i32 {
                    let off = (f64::from(x) - cx).hypot(f64::from(z) - cz) / r;
                    let up = (high * (1. - off * off)).round() as i32;
                    if up < 1 || !self.air([x, 13, z]) {
                        continue;
                    }
                    let y = self.floor(x, z, 13);
                    if !(5..11).contains(&y) || !self.tile([x, y - 1, z]).is_some_and(Tile::solid) {
                        continue;
                    }
                    for k in 0..up {
                        self.set([x, y + k, z], if self.noise.at(x, k, z) > 0.4 { Bumps } else { Flesh });
                    }
                }
            }
        }
    }

    /// Strands of flesh that hang from the roof over the mother, each with a light at its end.
    fn strands(&mut self) {
        for [dx, dz, up] in [[1, -1, 6], [-5, 3, 5], [5, 4, 7], [-4, -6, 8], [7, -4, 4]] {
            let [x, low, z] = [BED[0] + dx, BED[1] + up, BED[2] + dz];
            if !self.air([x, low, z]) {
                continue;
            }
            let roof = self.roof(x, z, low);
            // The upper third is a lump of the roof, below it the strand gets thinner towards the light.
            let long = roof - low;
            for y in low + 1..=roof {
                let down = roof - y;
                if down * 3 >= long {
                    self.set([x, y, z], Sinew(((down * 3 - long) * 3 / (long * 2).max(1)).clamp(0, 2) as u8));
                    continue;
                }
                self.set([x, y, z], Flesh);
                for (i, side) in SIX.iter().enumerate().filter(|(_, side)| side[1] == 0) {
                    let near = add([x, y, z], *side);
                    let here = f64::from(down) * 3. / f64::from(long) + self.noise.at(x, i as i32, z) * 0.6;
                    if here < 0.9 && self.air(near) {
                        self.set(near, Flesh);
                    }
                }
            }
            self.set([x, low, z], Gland);
        }
    }

    /// A straight piece two blocks wide and two high, with a rim of shell that a keeper fits.
    fn door(&mut self) {
        let [x, y, z] = self.gate;
        for k in -4..=5 {
            for i in -2..=3 {
                for j in -1..=4 {
                    let hole = (0..2).contains(&i) && (0..2).contains(&j);
                    // Higher outside, so that the keeper can climb the first step.
                    let front = k > 1 && (-1..3).contains(&i) && (0..if k > 3 { 4 } else { 3 }).contains(&j);
                    let tile = if hole || front {
                        Air
                    } else if k == 1 {
                        Chitin
                    } else {
                        Flesh
                    };
                    self.set([x + i, y + j, z + k], tile);
                }
            }
        }
        // Behind it there is room for the keeper to step aside.
        for k in -8..=-5 {
            self.dig([x - 4, y, z + k], 10, 3, Flesh);
        }
        // Continue to the clear fighting space. The natural floor in the
        // hall can be two blocks below BED, too far to climb back in one step.
        if self.version == Version::Current {
            // Blend into whichever room leads to this shortcut. Offset
            // each slice by at most one block so a keeper can turn.
            let [a, b, c] = self.gate_room;
            let length = c - z - 5;
            for k in 1..=length {
                let t = f64::from(k) / f64::from(length);
                let lateral = ((f64::from(a - x) * t).round() as i32).clamp(-k, k);
                let step = (f64::from(b - 1 - y) * t).round() as i32;
                self.dig([x - 1 + lateral, y + step, z + 5 + k], 4, 4, Flesh);
            }
            for down in 1..=z - 8 - (BED[2] + 4) {
                self.dig([x - 1, (y - down).max(BED[1] - 1), z - 8 - down], 4, 4, Chitin);
            }
        } else {
            // Outside the way follows the ground, a step at a time, and steps go down to the hall.
            let mut foot = y;
            for k in 6..15 {
                let solid = |up: i32| [x, x + 1].map(|x| self.tile([x, foot + up, z + k]).is_none_or(Tile::solid));
                if solid(0) != [false; 2] {
                    foot += 1;
                } else if solid(-1) == [false; 2] {
                    foot -= 1;
                }
                self.dig([x - 1, foot, z + k], 4, 4, Flesh);
            }
            for down in 1..12 {
                let at = [x - 1, (y - down).max(BED[1]), z - 8 - down];
                if at[1] == BED[1] && self.level(at) {
                    break;
                }
                self.dig(at, 4, 4, Chitin);
            }
        }
    }
    /// Whether somebody four blocks wide could stand there.
    fn level(&self, at: [i32; 3]) -> bool {
        (0..4).all(|i| {
            let foot = add(at, [i, 0, 0]);
            (0..3).all(|j| self.air(add(foot, [0, j, 0]))) && self.tile(add(foot, [0, -1, 0])).is_some_and(Tile::solid)
        })
    }
    /// Makes a slice of a passage: air over a floor that stands on something, and flesh around it.
    fn dig(&mut self, at: [i32; 3], wide: i32, high: i32, floor: Tile) {
        for i in -1..=wide {
            for j in -1..=high {
                let pos = add(at, [i, j, 0]);
                if (0..wide).contains(&i) && (0..high).contains(&j) {
                    self.set(pos, Air);
                } else if self.tile(pos).is_none() {
                    self.set(pos, Flesh);
                }
            }
        }
        for i in 0..wide {
            self.set(add(at, [i, -1, 0]), floor);
            let mut under = add(at, [i, -2, 0]);
            while under[1] > 1 && self.air(under) {
                self.set(under, Flesh);
                under[1] -= 1;
            }
        }
    }

    fn furnish(&mut self) {
        let gate = self.gate;
        for pos in Self::every().collect::<Vec<_>>() {
            // Nothing stands in the way to the gate, or its keeper couldn't come out.
            let lane = (gate[0]..gate[0] + 2).contains(&pos[0]) && (gate[2]..gate[2] + 15).contains(&pos[2]);
            if !self.air(pos) || lane || flat(pos, gate) < 6. {
                continue;
            }
            let [x, y, z] = pos;
            let ripe = f64::from(self.ripe[Self::index(pos)]);
            let [under, over] = [y - 1, y + 1].map(|y| self.tile([x, y, z]).is_some_and(Tile::soft));
            let n = self.noise.at(x, y * 7 + 3, z);
            let patch = self.noise.smooth(pos, 5., 7);
            if under && !(y < BED[1] + 6 && flat(pos, BED) < BED_ROOM) {
                // Her own chamber is full of eggs, up to the walls, with a few ways through.
                let hers = self.hers(pos) && patch > 0.4 && n > 0.3;
                if hers || patch > 0.63 && n > 0.78 - ripe * 0.15 {
                    self.set(pos, Eggs(if n > 0.95 { 0 } else if n > 0.72 { 4 } else if n > 0.52 { 2 } else { 1 }));
                } else if patch < 0.36 && n > 0.86 {
                    self.set(pos, Feelers);
                }
            } else if over && ripe > 0.3 {
                if n > 0.968 - f64::from(y - 10) * 0.0012 {
                    self.set(pos, Gland);
                } else if n > 0.8 && patch > 0.4 {
                    self.set(pos, Fringe);
                } else if n < 0.012 && self.air([x, y - 1, z]) && self.air([x, y - 2, z]) {
                    self.set(pos, Cocoon);
                }
            }
        }
    }
    fn hers(&self, [x, y, z]: [i32; 3]) -> bool {
        let Room { at, size, .. } = self.rooms[HALL];
        y < at[1] + 8 && (f64::from(x - at[0]) / size[0]).hypot(f64::from(z - at[2]) / size[2]) < 1.05
    }

    /// The larder is full of cocoons.
    fn larder(&mut self) {
        let [cx, cy, cz] = self.rooms[LARDER].at;
        for i in 0..18 {
            let [x, z] = [(cx, 21), (cz, 22)].map(|(c, s)| c + ((self.noise.at(i, s, 3) - 0.5) * 13.).round() as i32);
            let y = self.roof(x, z, cy + 2);
            if self.air([x, y, z]) && self.tile([x, y + 1, z]).is_some_and(Tile::solid) {
                self.set([x, y, z], Cocoon);
            }
        }
    }

    /// Two lights in the first tunnel, so that somebody in the cave outside sees that there is something, and two that
    /// show who sits in the gate.
    fn lure(&mut self, [a, _, b]: [i32; 3]) {
        let lamps = if self.version == Version::Original {
            [[17, 87], [22, 87]]
        } else {
            // Follow the bend instead of leaving both glands inside rock.
            [[a, b], [a + 2, b]]
        };
        for [x, z] in lamps {
            if !self.air([x, CRACK[1], z]) && (self.version == Version::Original || x != a) {
                continue;
            }
            let y = self.roof(x, z, CRACK[1]);
            self.set([x, y, z], Gland);
            self.set([x, y + 1, z], Flesh);
        }
        // One on each side of the gate, like torches beside a door.
        let [x, y, z] = self.gate;
        for x in [x - 1, x + 2] {
            self.set([x, y + 3, z + 5], Gland);
            self.set([x, y + 4, z + 5], Flesh);
        }
        self.set([x - 4, y + 2, z - 8], Gland);
    }

    /// Who lives here when the nest is new: the place of its feet and, for the keeper, the side that it looks to.
    pub fn dwellers(&self) -> Vec<(Kind, [f64; 3])> {
        let [x, y, z] = self.gate.map(f64::from);
        let bed = [BED[0], self.floor(BED[0], BED[2], BED[1] + 6), BED[2]];
        let middle = |pos: [i32; 3]| [f64::from(pos[0]) + 0.5, f64::from(pos[1]), f64::from(pos[2]) + 0.5];
        let mut found = vec![(Kind::Keeper, [x + 1., y, z + 4.]), (Kind::Mother, middle(bed))];
        let free = |pos: [i32; 3]| {
            let wide = [-1, 0, 1].iter().all(|i| self.air(add(pos, [*i, 0, 0])) && self.air(add(pos, [0, 0, *i])));
            let floor = self.tile(add(pos, [0, -1, 0])).is_some_and(Tile::soft);
            wide && floor && self.air(add(pos, [0, 1, 0])) && flat(pos, CRACK) > 13. && flat(pos, BED) > 11. && flat(pos, self.gate) > 6.
        };
        let places: Vec<_> = Self::every().filter(|pos| free(*pos)).collect();
        for (n, kind, count, apart) in [(0, Kind::Larva, 12, 5.), (1, Kind::Spitter, 5, 16.), (2, Kind::Burrower, 5, 16.)] {
            let mut own: Vec<[i32; 3]> = Vec::new();
            for i in 0..count * 12 {
                let pos = places[(self.noise.at(i, 91, n) * places.len() as f64) as usize % places.len()];
                if own.len() < count as usize && own.iter().all(|other| flat(*other, pos) > apart) {
                    own.push(pos);
                }
            }
            found.extend(own.into_iter().map(|pos| (kind, middle(pos))));
        }
        found
    }

    /// One layer of rock around everything that is open or wet.
    fn shell(&mut self) {
        for pos in (0..H).flat_map(|y| (0..L).flat_map(move |z| (0..W).map(move |x| [x, y, z]))) {
            if self.tile(pos).is_none()
                && SIX.iter().any(|side| self.tile(add(pos, *side)).is_some_and(|tile| tile != Shell))
            {
                self.cells[Self::index(pos)] = Some(Shell);
            }
        }
    }
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}
/// How far two places are apart on the map.
fn flat(a: [i32; 3], b: [i32; 3]) -> f64 {
    f64::from(a[0] - b[0]).hypot(f64::from(a[2] - b[2]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn some() -> impl Iterator<Item = &'static Layout> {
        static NESTS: std::sync::LazyLock<Vec<Layout>> = std::sync::LazyLock::new(|| {
            // Include the tight approaches where early layouts cut the
            // pool through the stairs or left a two-block step at a bend.
            [0u64, 1, 2, 3, 4, 7, 12, 19, 29, 41, 44, 48, 50, 51, 52, 54, 152].into_iter()
                .map(|seed| Layout::build(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), Version::Current))
                .collect()
        });
        NESTS.iter()
    }
    fn open(nest: &Layout, pos: [i32; 3]) -> bool {
        nest.tile(pos).is_some_and(|tile| !tile.solid())
    }

    #[test]
    fn side_chambers_loops_and_gate_approaches_vary() {
        let mut counts = HashSet::new();
        let mut edges = HashSet::new();
        let mut gates = HashSet::new();
        for seed in 0..32 {
            let plan = Plan::new(seed, Version::Current);
            counts.insert(plan.rooms.len());
            edges.insert(plan.ways.iter().filter(|w| !w.door).map(|w| w.ends).collect::<Vec<_>>());
            let mut doors = plan.ways.iter().filter(|w| w.door);
            gates.insert(doors.next().unwrap().ends[0]);
            assert!(doors.next().is_none());
        }
        assert!(counts.len() > 2 && edges.len() > counts.len() && gates.len() > 1);
        let draw = || Layout::build(79, Version::Current);
        assert!(draw().cells == draw().cells);
        assert!(draw().cells != Layout::build(79, Version::Original).cells);
    }

    #[test]
    fn every_chamber_can_be_reached_from_the_crack() {
        for nest in some() {
            let start = [CRACK[0], CRACK[1] + 1, CRACK[2]];
            assert!(open(nest, start));
            let (mut seen, mut next) = (HashSet::from([start]), vec![start]);
            while let Some(pos) = next.pop() {
                for side in SIX {
                    let to = add(pos, side);
                    // Two blocks high, so that a player fits.
                    if open(nest, to) && open(nest, add(to, [0, 1, 0])) && seen.insert(to) {
                        next.push(to);
                    }
                }
            }
            for room in &nest.rooms {
                let near = (0..6).any(|up| seen.contains(&add(room.at, [0, up, 0])));
                assert!(near, "{:?}", room.at);
            }
        }
    }

    /// Where somebody `wide` blocks wide and two high gets on foot: up one block and down three.
    fn walk(nest: &Layout, from: [i32; 3], wide: i32) -> HashSet<[i32; 3]> {
        let corners = move |pos: [i32; 3]| (0..wide * wide).map(move |i| add(pos, [i % wide, 0, i / wide]));
        let clear = |pos| corners(pos).all(|pos| open(nest, pos) && !nest.is(pos, Acid));
        let fits = |pos| clear(pos) && clear(add(pos, [0, 1, 0]));
        let stands = |pos| corners(add(pos, [0, -1, 0])).any(|pos| nest.tile(pos).is_some_and(Tile::solid));
        let (mut seen, mut next) = (HashSet::from([from]), vec![from]);
        while let Some(pos) = next.pop() {
            for side in SIX.into_iter().filter(|side| side[1] == 0) {
                let mut to = add(pos, side);
                if !fits(to) {
                    to[1] += 1;
                    if !clear(add(pos, [0, 2, 0])) || !fits(to) {
                        continue;
                    }
                }
                while !stands(to) && fits(add(to, [0, -1, 0])) {
                    to[1] -= 1;
                }
                if pos[1] - to[1] <= 3 && stands(to) && seen.insert(to) {
                    next.push(to);
                }
            }
        }
        seen
    }
    fn foot([x, y, z]: [i32; 3], nest: &Layout) -> [i32; 3] {
        [x, nest.floor(x, z, y + 4), z]
    }

    #[test]
    fn a_player_can_walk_in_and_out_again() {
        for (i, nest) in some().enumerate() {
            let crack = foot(CRACK, nest);
            let inside = walk(nest, crack, 1);
            for room in &nest.rooms {
                let near = |seen: &HashSet<[i32; 3]>, at: [i32; 3]| seen.iter().any(|pos| flat(*pos, at) < 11. && (pos[1] - at[1]).abs() < 7);
                assert!(near(&inside, room.at), "nest {i} in to {:?}", room.at);
                let from = *inside.iter().min_by_key(|&&p| {
                    ((p[0] - room.at[0]).pow(2) + (p[2] - room.at[2]).pow(2), p)
                }).unwrap();
                let back = walk(nest, from, 1);
                assert!(near(&back, crack), "nest {i} out of {:?} from {from:?} gate {:?}, seen {}", room.at, nest.gate, back.len());
            }
        }
    }

    #[test]
    fn a_keeper_can_leave_its_gate_on_both_sides() {
        for (i, nest) in some().enumerate() {
            let [x, y, z] = nest.gate;
            let seen = walk(nest, [x, y, z + 3], 2);
            // The two places where it steps aside, depending on how the nest is turned, the chamber outside and the hall.
            for at in [[x - 4, y, z - 7], [x + 3, y, z - 7]] {
                assert!(seen.contains(&at), "{at:?}");
            }
            assert!(seen.iter().any(|pos| pos[2] > z + 13), "nest {i} out");
            assert!(seen.iter().any(|pos| flat(*pos, BED) < 8.), "nest {i} in");
            let innermost = seen.iter().min_by_key(|&&p| ((p[0] - BED[0]).pow(2) + (p[2] - BED[2]).pow(2), p)).unwrap();
            assert!(walk(nest, *innermost, 2).contains(&[x, y, z + 3]), "nest {i} back");
        }
    }

    #[test]
    fn acid_stays_in_its_pool() {
        for nest in some() {
            for pos in Layout::every().filter(|pos| nest.is(*pos, Acid)) {
                for side in SIX.into_iter().filter(|side| side[1] <= 0) {
                    let next = nest.tile(add(pos, side));
                    let falls = side[1] < 0 && next == Some(Fall);
                    assert!(falls || next.is_some_and(|tile| tile.solid() || tile == Acid), "{pos:?} {next:?}");
                }
            }
        }
    }

    #[test]
    fn a_keeper_fits_its_gate() {
        for nest in some() {
            let [x, y, z] = nest.gate;
            for k in -4..=5 {
                assert!((0..4).all(|i| nest.air([x + i % 2, y + i / 2, z + k])), "{k}");
            }
            let rim = [[-1, 0], [2, 0], [-1, 1], [2, 1], [0, 2], [1, 2], [0, -1], [1, -1]];
            assert!(rim.iter().all(|[i, j]| nest.is([x + i, y + j, z + 1], Chitin)));
        }
    }

    #[test]
    fn the_mother_has_room_and_many_eggs() {
        for nest in some() {
            for y in BED[1] + 2..BED[1] + 6 {
                assert!((-3..=3).all(|i| nest.air([BED[0] + i, y, BED[2]]) && nest.air([BED[0], y, BED[2] + i])));
            }
            let eggs = Layout::every().filter(|pos| nest.hers(*pos) && matches!(nest.tile(*pos), Some(Eggs(_)))).count();
            assert!(eggs > 150, "{eggs}");
        }
    }

    #[test]
    fn bugs_have_room_where_they_live() {
        for nest in some() {
            let all = nest.dwellers();
            for (kind, least) in [(Kind::Keeper, 1), (Kind::Mother, 1), (Kind::Larva, 8), (Kind::Spitter, 3), (Kind::Burrower, 3)] {
                assert!(all.iter().filter(|(k, _)| *k == kind).count() >= least, "{kind:?}");
            }
            for (kind, at) in all {
                let [x, y, z] = at.map(|v| v.floor() as i32);
                assert!(nest.air([x, y, z]) && nest.air([x, y + 1, z]), "{kind:?} {at:?} {:?}", nest.tile([x, y, z]));
                assert!(nest.tile([x, y - 1, z]).is_some_and(Tile::solid), "{kind:?} {at:?}");
            }
        }
    }

    #[test]
    fn a_light_shows_the_way_in() {
        for nest in some() {
            let near = Layout::every().filter(|pos| nest.is(*pos, Gland) && flat(*pos, CRACK) < 14.);
            assert!(near.count() > 0);
        }
    }

    #[test]
    fn every_part_is_there() {
        for nest in some() {
            let found: HashSet<_> = nest.cells.iter().flatten().map(std::mem::discriminant).collect();
            for tile in Tile::every() {
                assert!(found.contains(&std::mem::discriminant(&tile)), "{tile:?}");
            }
        }
    }
}
