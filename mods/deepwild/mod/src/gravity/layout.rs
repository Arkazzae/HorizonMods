//! Draws a cave from a seed: a crack under an ordinary cave, the hall on the bedrock, the torn Ring in its middle, islands
//! that hang in the air, and the end of a mine that dug too deep.
use crate::{Pos, place::Dice};
use std::f64::consts::TAU;

/// The box of the cave. Its lowest layer is the lowest one of the world.
pub const SIZE: Pos = [112, 68, 58];
/// The middle of the Ring, where the Heart is.
pub const RING: Pos = [58, 25, 28];
/// What is higher is only the way in.
pub const ROOF: i32 = 46;
const HALL: [f64; 3] = [58., 24., 28.];
const UPPER: [f64; 6] = [19., 55., 26., 15., 6., 11.];
const MINE: [f64; 6] = [94., 25., 28., 10., 8., 10.];
/// The crack between an ordinary cave and the hall.
const WAY: [[f64; 3]; 4] = [[25., 50., 27.], [30., 46., 28.], [34., 41., 27.], [39., 36., 28.]];
/// Islands: a place, and how far each way. They are as rough below as above, because down isn't always down.
const ISLANDS: [[f64; 6]; 10] = [
    [37., 20., 23., 6., 2.6, 5.],
    [44., 33., 34., 5., 2.2, 4.],
    [75., 33., 24., 6.5, 2.8, 5.],
    [79., 17., 33., 5., 2.3, 5.],
    [50., 14., 41., 5.5, 2.2, 4.],
    [66., 11., 17., 5., 2., 4.],
    [47., 37., 16., 4., 1.8, 4.],
    [67., 38., 38., 4., 1.8, 4.],
    [33., 29., 36., 3.4, 1.8, 3.4],
    [84., 26., 20., 3., 1.6, 3.],
];
pub const SIX: [Pos; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];

/// How long wood has been in the air of the cave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wood {
    Oak,
    Fading,
    Turning,
    Turned,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Air,
    Noctite,
    Dusty,
    /// Between the rock of the world and that of the cave.
    Edge,
    Ore,
    Umbrite,
    Hollow,
    DustyUmbrite,
    Broken,
    Heart,
    Threads { hangs: bool },
    Planks(Wood),
    Log(Wood),
    Fence,
    Rail,
    Lantern,
    Torch,
    Cobweb,
    Chest,
    Rubble,
}

impl Tile {
    pub const ALL: [Self; 27] = [
        Self::Air,
        Self::Noctite,
        Self::Dusty,
        Self::Edge,
        Self::Ore,
        Self::Umbrite,
        Self::Hollow,
        Self::DustyUmbrite,
        Self::Broken,
        Self::Heart,
        Self::Threads { hangs: false },
        Self::Threads { hangs: true },
        Self::Planks(Wood::Oak),
        Self::Planks(Wood::Fading),
        Self::Planks(Wood::Turning),
        Self::Planks(Wood::Turned),
        Self::Log(Wood::Oak),
        Self::Log(Wood::Fading),
        Self::Log(Wood::Turning),
        Self::Log(Wood::Turned),
        Self::Fence,
        Self::Rail,
        Self::Lantern,
        Self::Torch,
        Self::Cobweb,
        Self::Chest,
        Self::Rubble,
    ];
    /// The rock that the cave is cut from.
    pub fn rock(self) -> bool {
        matches!(self, Self::Noctite | Self::Dusty | Self::Edge)
    }
    /// Whether it changes with the way things fall.
    pub fn leans(self) -> bool {
        matches!(self, Self::Hollow | Self::DustyUmbrite | Self::Threads { .. })
    }
}

/// Random numbers and noise that belong to a place in one cave.
struct Grain(u32);

impl Grain {
    fn at(&self, [x, y, z]: Pos) -> f64 {
        let parts = [(x, 374_761_393_u32), (y, 668_265_263), (z, 1_274_126_177)];
        let sum = parts.iter().fold(self.0, |sum, (n, by)| sum.wrapping_add((*n as u32).wrapping_mul(*by)));
        let hash = (sum ^ (sum >> 13)).wrapping_mul(1_274_126_177);
        f64::from(hash ^ (hash >> 16)) / 4_294_967_296.
    }
    /// Smooth noise from 0 to 1. `size` is how wide its lumps are each way.
    fn smooth(&self, at: [f64; 3], size: [f64; 3], layer: i32) -> f64 {
        let at: [f64; 3] = std::array::from_fn(|i| at[i] / size[i]);
        let low = at.map(f64::floor);
        let part: [f64; 3] = std::array::from_fn(|i| { let f = at[i] - low[i]; f * f * (3. - 2. * f) });
        let [i, j, k] = low.map(|n| n as i32);
        let row = |y: i32, z: i32| {
            let x = i + layer * 57;
            self.at([x, y, z]) * (1. - part[0]) + self.at([x + 1, y, z]) * part[0]
        };
        let side = |z: i32| row(j, z) * (1. - part[1]) + row(j + 1, z) * part[1];
        side(k) * (1. - part[2]) + side(k + 1) * part[2]
    }
}

fn add(a: Pos, b: Pos, times: i32) -> Pos {
    std::array::from_fn(|i| a[i] + b[i] * times)
}
fn index([x, y, z]: Pos) -> Option<usize> {
    let inside = [x, y, z].iter().zip(SIZE).all(|(n, size)| (0..size).contains(n));
    inside.then(|| ((y * SIZE[2] + z) * SIZE[0] + x) as usize)
}
fn middle(at: Pos) -> [f64; 3] {
    at.map(f64::from)
}
/// Degrees between two directions.
fn apart(a: f64, b: f64) -> f64 {
    ((a - b + 540.).rem_euclid(360.) - 180.).abs()
}
fn degrees(x: i32, y: i32) -> f64 {
    f64::from(y).atan2(f64::from(x)).to_degrees().rem_euclid(360.)
}

pub struct Layout {
    cells: Vec<Option<Tile>>,
    /// How far each place is from the middle of the hall or the mine. Below 1 it is open.
    near: Vec<f32>,
    grain: Grain,
    /// Where something changes with the way things fall.
    pub leaning: Vec<Pos>,
}

impl Layout {
    pub fn new(seed: u64) -> Self {
        let size = SIZE.iter().product::<i32>() as usize;
        let mut dice = Dice(seed ^ 0x6772_6176_6974_7921);
        let grain = Grain((dice.unit() * 4_294_967_295.) as u32);
        let mut cave = Self { cells: vec![None; size], near: vec![9.; size], grain, leaning: Vec::new() };
        let hall = [32. + 3. * dice.unit(), 17. + 2. * dice.unit(), 23. + 2.5 * dice.unit()];
        cave.hollow(HALL, hall, 0.42, true);
        cave.hollow([MINE[0], MINE[1], MINE[2]], [MINE[3], MINE[4], MINE[5]], 0.5, true);
        cave.hollow([UPPER[0], UPPER[1], UPPER[2]], [UPPER[3], UPPER[4], UPPER[5]], 0.6, false);
        for (part, ends) in WAY.windows(2).enumerate() {
            for step in 0..=12 {
                let t = f64::from(step) / 12.;
                let at = std::array::from_fn(|i| ends[0][i] + (ends[1][i] - ends[0][i]) * t);
                cave.hollow(at, [1.9 + f64::from(step % 3) * 0.2, 2.4, 2.6], 0.5, part > 0);
            }
        }
        cave.line();
        cave.islands(&mut dice);
        cave.ring(&mut dice);
        cave.spikes(&mut dice);
        cave.lumps(&mut dice);
        cave.mine();
        cave.threads(&mut dice);
        cave.leaning = every().filter(|at| cave.tile(*at).is_some_and(Tile::leans)).collect();
        cave
    }

    pub fn tile(&self, at: Pos) -> Option<Tile> {
        self.cells[index(at)?]
    }
    fn set(&mut self, at: Pos, tile: Tile) {
        if let Some(i) = index(at) {
            self.cells[i] = Some(tile);
        }
    }
    fn open(&self, at: Pos) -> bool {
        self.tile(at) == Some(Tile::Air)
    }
    fn is_rock(&self, at: Pos) -> bool {
        self.tile(at).is_some_and(Tile::rock)
    }
    /// Whether things fall here the way the cave wants.
    pub fn sways(&self, at: Pos) -> bool {
        at[1] < ROOF && index(at).is_some_and(|i| self.near[i] < 1.15)
    }
    /// Natural caves open into this one through its plain walls, but not at the bottom, where the lava is.
    pub fn loose(&self, at: Pos) -> bool {
        at[1] > 14 && self.is_rock(at) && index(at).is_some_and(|i| self.near[i] >= 1.)
            && SIX.iter().all(|side| !matches!(self.tile(add(at, *side, 1)), Some(Tile::Threads { .. } | Tile::Umbrite)))
    }
    /// Every column with its lowest and its highest block.
    pub fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        let columns = (0..SIZE[0]).flat_map(|x| (0..SIZE[2]).map(move |z| [x, z]));
        let column = |[x, z]: [i32; 2]| {
            let mut all = (0..SIZE[1]).filter(|y| self.tile([x, *y, z]).is_some());
            let low = all.next()?;
            Some(([x, z], [low, all.next_back().unwrap_or(low)]))
        };
        columns.filter_map(column).collect()
    }

    /// Cuts an uneven ball out of the rock. `dressed` is whether the rock around it belongs to the cave.
    fn hollow(&mut self, at: [f64; 3], size: [f64; 3], rough: f64, dressed: bool) {
        let low: Pos = std::array::from_fn(|i| ((at[i] - size[i] * 1.7).floor() as i32).max(1));
        let high: Pos = std::array::from_fn(|i| ((at[i] + size[i] * 1.7) as i32).min(SIZE[i] - 2));
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                for x in low[0]..=high[0] {
                    let p = middle([x, y, z]);
                    let flat = (0..3).map(|i| ((p[i] - at[i]) / size[i]).powi(2)).sum::<f64>().sqrt();
                    if flat > 1.8 {
                        continue;
                    }
                    let big = self.grain.smooth(p, [7., 5., 7.], 1) - 0.5;
                    let small = self.grain.smooth(p, [2.6, 2.2, 2.6], 2) - 0.5;
                    // The walls close before the box ends.
                    let edge = [x, z].into_iter().zip([SIZE[0], SIZE[2]]).map(|(n, size)| n.min(size - 1 - n)).min().unwrap_or_default();
                    let far = flat + big * rough + small * rough * 0.35 + f64::from((5 - edge).max(0)) * 0.3;
                    let Some(i) = index([x, y, z]) else { continue };
                    if dressed {
                        self.near[i] = self.near[i].min(far as f32);
                    }
                    if far < 1. {
                        self.cells[i] = Some(Tile::Air);
                    }
                }
            }
        }
    }
    fn stuff(&self, at: Pos) -> Tile {
        if self.grain.smooth(middle(at), [3., 2.4, 3.], 5) > 0.74 { Tile::Dusty } else { Tile::Noctite }
    }
    /// The rock around the hall turns to noctite.
    fn line(&mut self) {
        for at in every() {
            let Some(i) = index(at).filter(|i| self.cells[*i].is_none()) else { continue };
            let far = f64::from(self.near[i]) + (self.grain.smooth(middle(at), [4.; 3], 7) - 0.5) * 0.3;
            let bare = self.near[i] < 9. && SIX.iter().any(|side| self.open(add(at, *side, 1)));
            if far < 1.4 || bare {
                self.cells[i] = Some(if far < 1.3 { self.stuff(at) } else { Tile::Edge });
            }
        }
    }
    fn islands(&mut self, dice: &mut Dice) {
        for (k, island) in ISLANDS.iter().enumerate() {
            let [cx, cy, cz, rx, ry, rz] = *island;
            let moved = [cx, cy, cz].map(|n| n + f64::from(dice.roll(-1, 1)));
            let grown = 0.9 + 0.25 * dice.unit();
            let [rx, ry, rz] = [rx, ry, rz].map(|n| n * grown);
            let reach = [rx + 1., ry * 2. + 1., rz + 1.];
            let low: Pos = std::array::from_fn(|i| (moved[i] - reach[i]).floor() as i32);
            let high: Pos = std::array::from_fn(|i| (moved[i] + reach[i]) as i32);
            for x in low[0]..=high[0] {
                for z in low[2]..=high[2] {
                    for y in low[1]..=high[1] {
                        let p = middle([x, y, z]);
                        let up = p[1] - moved[1];
                        let flat = ((p[0] - moved[0]) / rx).hypot((p[2] - moved[2]) / rz);
                        let peak = self.grain.smooth([p[0], k as f64, p[2]], [1.9, 1., 1.9], if up > 0. { 11 } else { 12 });
                        let rough = (self.grain.smooth(p, [3., 2., 3.], 13) - 0.5) * 0.4;
                        if flat + up.abs() / (ry * (0.55 + peak * 1.25)) + rough < 1. {
                            let stuff = self.stuff([x, y, z]);
                            self.set([x, y, z], stuff);
                        }
                    }
                    // Dust lies on top of it.
                    let top = (low[1]..=high[1]).rev().find(|y| self.is_rock([x, *y, z]) && self.open([x, y + 1, z]));
                    if let Some(y) = top
                        && self.grain.smooth([f64::from(x), 2., f64::from(z)], [2., 1., 2.], 15) > 0.26
                    {
                        self.set([x, y, z], Tile::Dusty);
                    }
                }
            }
        }
    }

    /// The Ring: a plain circle of foreign rock, two blocks deep, torn in three places. The torn pieces hang close by.
    fn ring(&mut self, dice: &mut Dice) {
        let turn = f64::from(dice.roll(0, 3)) * 7. - 10.;
        let torn: Vec<([f64; 2], Pos)> = [([14., 46.], [5, 3, 1]), ([146., 170.], [-4, 3, -2]), ([262., 296.], [3, -4, 2])]
            .into_iter()
            .map(|([from, to], away)| ([from + turn, to + turn], away))
            .collect();
        for x in -16..=16 {
            for y in -16..=16 {
                let r = f64::from(x).hypot(f64::from(y));
                let a = degrees(x, y);
                let gap = torn.iter().find(|([from, to], _)| a > *from && a < *to);
                let end = torn.iter().flat_map(|(ends, _)| ends.map(|end| apart(a, end))).fold(f64::MAX, f64::min);
                // Close to a tear the outer row ends first, as steps do.
                let [low, top] = match end {
                    end if end < 5. => [12.5, 13.5],
                    end if end < 10. => [11.5, 13.5],
                    _ => [11.5, 14.5],
                };
                if r < low || r >= top || gap.is_some() && end < 4. {
                    continue;
                }
                let away = gap.map_or([0; 3], |(_, away)| *away);
                let hole = (12.5..13.5).contains(&r) && [0., 60., 90., 120., 180., 225., 315.].iter().any(|h| apart(a, *h) < 2.3);
                let tile = match gap {
                    _ if end < if gap.is_some() { 7. } else { 4. } => Tile::Broken,
                    None if hole => Tile::Hollow,
                    _ if y.abs() > 11 && r < 12.5 => Tile::DustyUmbrite,
                    _ => Tile::Umbrite,
                };
                for z in 0..2 {
                    self.set(add(add(RING, [x, y, -z], 1), away, 1), tile);
                }
            }
        }
        // Short horns where the circle is whole.
        for (foot, way) in [([-15, 0], [-1, 0]), ([15, 0], [1, 0]), ([0, 15], [0, 1])] {
            if torn.iter().any(|([from, to], _)| { let a = degrees(foot[0], foot[1]); a > from - 6. && a < to + 6. }) {
                continue;
            }
            for z in [-1, 0] {
                for i in -1..=1 {
                    self.set(add(RING, [foot[0] + way[1] * i, foot[1] + way[0] * i, z], 1), Tile::Umbrite);
                }
                for i in 1..3 {
                    self.set(add(RING, [foot[0] + way[0] * i, foot[1] + way[1] * i, z], 1), Tile::Umbrite);
                }
            }
        }
        // A second, thin circle lies flat around the Heart. One half of it has slipped a block lower.
        for x in -9..=9 {
            for z in -9..=9 {
                let r = f64::from(x).hypot(f64::from(z));
                let a = degrees(x, z);
                let between = |from: f64, to: f64| a > from && a < to;
                if !(6.5..8.2).contains(&r) || between(62., 92.) || between(212., 236.) {
                    continue;
                }
                let tile = if [62., 92., 212., 236.].iter().any(|v| apart(a, *v) < 8.) {
                    Tile::Broken
                } else if r > 7.2 && [20., 135., 180., 270., 320.].iter().any(|h| apart(a, *h) < 4.) {
                    Tile::Hollow
                } else {
                    Tile::Umbrite
                };
                let y = if (92. ..=212.).contains(&a) { -1 } else { 0 };
                self.set(add(RING, [x, y, z], 1), tile);
            }
        }
        const CRUMBS: [Pos; 12] = [
            [13, 5, 0], [10, 7, -2], [12, 9, 1], [-11, 8, 1], [-13, 4, -2], [1, -12, 1], [-1, -14, -1], [4, -11, -2],
            [5, 0, 7], [3, 1, 7], [-5, -1, -5], [-4, 1, -7],
        ];
        for crumb in CRUMBS {
            self.set(add(RING, crumb, 1), Tile::Broken);
        }
        self.set(RING, Tile::Heart);
    }

    /// Spikes grow from the floor, the roof and the walls, and every one of them points to the Heart.
    fn spikes(&mut self, dice: &mut Dice) {
        let mut feet: Vec<Pos> = Vec::new();
        for i in 0..400 {
            if feet.len() == 12 {
                break;
            }
            let way = SIX[[1, 0, 1, 0, 3, 2, 5, 4][i % 8]];
            let axis = way.iter().position(|n| *n != 0).unwrap_or_default();
            let from: Pos = std::array::from_fn(|k| if k == axis { RING[k] } else { RING[k] + dice.roll(-20, 20) });
            let [x, y, z] = std::array::from_fn(|k| from[k] - RING[k]);
            let side = f64::from(x * x + y * y + z * z).sqrt();
            let in_ring = z.abs() < 7 && x.abs() < 19;
            if side < 4. || in_ring || f64::from(from[0]) > MINE[0] - 8. || !self.open(from) {
                continue;
            }
            let far = (1..50).find(|d| !self.open(add(from, way, *d))).unwrap_or(50);
            let foot = add(from, way, far);
            let close = |other: &Pos| (0..3).map(|k| (other[k] - foot[k]).pow(2)).sum::<i32>() < 81;
            if far < 14 || !self.is_rock(foot) || feet.iter().any(close) {
                continue;
            }
            feet.push(foot);
            let (long, thick) = (dice.roll(7, 11), dice.roll(3, 4));
            self.spike(foot, way.map(|n| -n), long, thick);
        }
    }
    /// A spike in clean steps, `thick` blocks across at its foot and one at its tip.
    fn spike(&mut self, foot: Pos, way: Pos, long: i32, thick: i32) {
        for i in 0..long {
            let wide = (f64::from(thick) * (1. - f64::from(i) / f64::from(long))).ceil().max(1.) as i32;
            let from = -((wide - 1) / 2);
            for a in 0..wide {
                for b in 0..wide {
                    // The corners of a thick part stay free, which makes it round enough.
                    let rim = |n: i32| n == 0 || n == wide - 1;
                    if wide > 2 && rim(a) && rim(b) {
                        continue;
                    }
                    let [u, v] = [from + a, from + b];
                    let aside = if way[1] != 0 { [u, 0, v] } else if way[0] != 0 { [0, u, v] } else { [u, v, 0] };
                    let at = add(add(foot, way, i), aside, 1);
                    if self.open(at) || self.is_rock(at) {
                        self.set(at, Tile::Umbrite);
                    }
                }
            }
        }
    }

    fn lumps(&mut self, dice: &mut Dice) {
        let mut left = 26;
        for _ in 0..4000 {
            let at = [dice.roll(24, 99), dice.roll(5, 42), dice.roll(4, 51)];
            if left == 0 {
                break;
            }
            if !self.is_rock(at) || !SIX.iter().any(|side| self.open(add(at, *side, 1))) {
                continue;
            }
            left -= 1;
            for _ in 0..7 {
                let near = add(at, [0; 3].map(|_: i32| dice.roll(-1, 1)), 1);
                if self.is_rock(near) {
                    self.set(near, Tile::Ore);
                }
            }
        }
    }

    /// A mine that reached the hall. What was its end hangs in the air now.
    fn mine(&mut self) {
        let [mx, my, mz] = [MINE[0] as i32, 23, MINE[2] as i32];
        let last = SIZE[0] - 2;
        let oak = Tile::Planks(Wood::Oak);
        for x in mx + 5..=last {
            for z in mz - 1..=mz + 1 {
                for y in my..my + 3 {
                    self.set([x, y, z], if x >= last - 1 { Tile::Rubble } else { Tile::Air });
                }
                if x < mx + 9 {
                    self.set([x, my - 1, z], oak);
                }
            }
            if x < last - 1 {
                self.set([x, my, mz], Tile::Rail);
            }
        }
        for x in [mx + 7, mx + 12] {
            for z in mz - 1..=mz + 1 {
                self.set([x, my + 2, z], oak);
                for y in my..my + 2 {
                    if z != mz {
                        self.set([x, y, z], Tile::Fence);
                    }
                }
            }
        }
        // Pieces of its floor, each a little further out of place.
        const DRIFTING: [Pos; 20] = [
            [97, 22, 27], [97, 22, 28], [97, 22, 29], [96, 22, 28], [96, 22, 27], [92, 24, 28], [93, 24, 28], [93, 24, 29], [92, 24, 27],
            [88, 21, 30], [88, 21, 31], [89, 21, 31], [95, 29, 31], [96, 29, 31], [97, 29, 31], [91, 30, 25], [92, 30, 25], [87, 27, 32], [86, 27, 32], [99, 26, 33],
        ];
        for at in DRIFTING {
            self.set(at, oak);
        }
        for y in 28..31 {
            self.set([90, y, 25], Tile::Log(Wood::Oak));
        }
        for at in [[97, 23, 28], [96, 23, 28], [93, 25, 28], [92, 25, 28]] {
            self.set(at, Tile::Rail);
        }
        for (at, tile) in [
            ([92, 29, 25], Tile::Lantern),
            ([97, 23, 29], Tile::Torch),
            ([104, 25, 27], Tile::Cobweb),
            ([88, 22, 30], Tile::Chest),
            ([106, 24, 28], Tile::Lantern),
        ] {
            self.set(at, tile);
        }
        self.set([106, 25, 28], oak);
        // The further from the shaft, the longer the wood has been in the air of the cave.
        for x in 84..SIZE[0] {
            for y in my - 4..my + 10 {
                for z in mz - 5..mz + 6 {
                    let at = [x, y, z];
                    let age = f64::from(x) + (self.grain.smooth(middle(at), [1.5; 3], 14) - 0.5) * 3.4;
                    let wood = match age {
                        age if age > 103.4 => Wood::Oak,
                        age if age > 99.6 => Wood::Fading,
                        age if age > 94.6 => Wood::Turning,
                        _ => Wood::Turned,
                    };
                    match self.tile(at) {
                        Some(Tile::Planks(_)) => self.set(at, Tile::Planks(wood)),
                        Some(Tile::Log(_)) => self.set(at, Tile::Log(wood)),
                        _ => {}
                    }
                }
            }
        }
    }

    fn threads(&mut self, dice: &mut Dice) {
        let mut left = 170;
        for _ in 0..26000 {
            let at = [dice.roll(22, 101), dice.roll(3, 44), dice.roll(3, 52)];
            if left == 0 {
                break;
            }
            let hangs = self.is_rock(add(at, [0, 1, 0], 1));
            let stands = self.is_rock(add(at, [0, -1, 0], 1));
            if self.open(at) && hangs != stands && self.sways(at) && self.grain.smooth(middle(at), [5.; 3], 33) > 0.52 {
                self.set(at, Tile::Threads { hangs });
                left -= 1;
            }
        }
    }
}

pub fn every() -> impl Iterator<Item = Pos> {
    (0..SIZE[1]).flat_map(|y| (0..SIZE[2]).flat_map(move |z| (0..SIZE[0]).map(move |x| [x, y, z])))
}

/// Points in the open that say whether a place has the right land above it.
pub fn probes() -> Vec<Pos> {
    let around = (0..6).map(|i| {
        let (sin, cos) = (f64::from(i) / 6. * TAU).sin_cos();
        [RING[0] + (cos * 24.) as i32, 24, RING[2] + (sin * 17.) as i32]
    });
    around.chain([[19, 55, 26], RING]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    const SEEDS: [u64; 4] = [1, 7, 20_270_101, u64::MAX / 3];

    /// Everywhere a body of two blocks gets to, whichever way things fall.
    fn reached(cave: &Layout, from: Pos) -> HashSet<Pos> {
        let free = |at: Pos| matches!(cave.tile(at), Some(Tile::Air | Tile::Threads { .. } | Tile::Rail | Tile::Torch));
        let fits = |at: Pos| free(at) && free(add(at, [0, 1, 0], 1));
        let mut seen = HashSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(at) = queue.pop_front() {
            for side in SIX {
                let next = add(at, side, 1);
                if fits(next) && seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    #[test]
    fn the_crack_leads_to_the_heart_and_to_the_mine() {
        for seed in SEEDS {
            let cave = Layout::new(seed);
            let seen = reached(&cave, [19, 55, 26]);
            let close = |to: Pos| seen.iter().any(|at| (0..3).map(|i| (at[i] - to[i]).abs()).sum::<i32>() < 4);
            assert!(close(RING), "{seed}: the Heart is shut in");
            assert!(close([103, 23, 29]) && close([88, 22, 30]), "{seed}: the mine is shut in");
            assert!(seen.len() > 30_000, "{seed}: only {} open blocks", seen.len());
        }
    }

    #[test]
    fn every_cave_has_all_its_parts() {
        for seed in SEEDS {
            let cave = Layout::new(seed);
            let count = |tile: Tile| cave.cells.iter().filter(|cell| **cell == Some(tile)).count();
            assert_eq!([Tile::Heart, Tile::Chest].map(count), [1, 1], "{seed}");
            assert!(count(Tile::Ore) > 60 && count(Tile::Ore) < 190, "{seed}: {} ore", count(Tile::Ore));
            assert!(count(Tile::Hollow) >= 14 && count(Tile::DustyUmbrite) > 4, "{seed}");
            assert!(count(Tile::Umbrite) > 500, "{seed}: {} umbrite", count(Tile::Umbrite));
            for wood in [Wood::Oak, Wood::Fading, Wood::Turning, Wood::Turned] {
                assert!(count(Tile::Planks(wood)) > 0, "{seed}: no {wood:?}");
            }
            assert!(cave.leaning.len() > 100 && cave.leaning.len() < 400, "{seed}: {}", cave.leaning.len());
        }
    }

    #[test]
    fn caves_differ_and_stay_the_same() {
        let [a, b, c] = [1, 1, 2].map(Layout::new);
        assert!(a.cells == b.cells && a.cells != c.cells);
    }

    #[test]
    fn nothing_hangs_from_the_air() {
        for seed in SEEDS {
            let cave = Layout::new(seed);
            for at in every() {
                let holds = |way: i32| !matches!(cave.tile(add(at, [0, way, 0], 1)), None | Some(Tile::Air | Tile::Threads { .. }));
                match cave.tile(at) {
                    Some(Tile::Threads { hangs }) => assert!(holds(if hangs { 1 } else { -1 }), "{seed}: {at:?}"),
                    Some(Tile::Rail | Tile::Torch) => assert!(holds(-1) || at[0] > 102, "{seed}: {at:?}"),
                    Some(Tile::Lantern) => assert!(holds(1), "{seed}: {at:?}"),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn probes_lie_in_the_open_and_the_walls_close_the_hall() {
        for seed in SEEDS {
            let cave = Layout::new(seed);
            assert!(probes().into_iter().filter(|at| !cave.is_rock(*at)).count() >= 7, "{seed}");
            for at in every().filter(|at| cave.open(*at) && at[1] < ROOF && at[1] > 1) {
                assert!(SIX.iter().all(|side| cave.tile(add(at, *side, 1)).is_some() || at[0] < 34 || at[0] > 98), "{seed}: {at:?}");
            }
        }
    }
}
