//! Draws one Fern Garden from a seed: two halls with side caves, a river, waterfalls, trees and plants.
//! Nothing here knows about the game. y = 0 is the first block above the water, the river runs along z.
use super::trees::{AZALEA, Part, WILLOW};
use std::{f64::consts::TAU, ops::Range};
use crate::place::{Dice as Rolls, Version};

pub const X: Range<i32> = -44..41;
pub const Y: Range<i32> = -5..27;
pub const Z: Range<i32> = -43..80;
pub type At = [i32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Air,
    /// Plain rock. The world's own rock and ores may stay in its place.
    Stone,
    Tuff,
    Cobble,
    Moss,
    Mud,
    Clay,
    Water,
    Falling,
    /// Water that runs over a step of a brook.
    Cascade,
    Fern,
    Grass,
    Carpet,
    Azalea,
    LilyPad,
    CaveVine {
        tip: bool,
        lit: bool,
    },
    GlowVine {
        tip: bool,
    },
    Glowcaps,
    Lamp,
    RiverFern {
        part: &'static str,
        turn: u8,
    },
    /// A tree fern is built from whole blocks, like every tree.
    FernLog,
    FernLeaves,
    /// The end of a frond, which hangs from the crown.
    FernTip,
    /// Young fronds that are still rolled up.
    Fiddleheads {
        turn: u8,
    },
    /// Grows out of a wall, which is on this side of it.
    RockFern {
        wall: u8,
    },
    WillowLeaves,
    Strand {
        tip: bool,
    },
    Leaves,
    Flowering,
    Blooming,
    DarkLog,
    DarkWood,
    OakLog,
    OakWood,
}
use Tile::*;

impl Tile {
    pub fn plain(self) -> bool {
        matches!(self, Stone | Tuff)
    }
    pub fn rock(self) -> bool {
        self.plain() || matches!(self, Cobble | Moss | Mud | Clay)
    }
    /// Every tile there is, with one stand-in for all ferns.
    pub fn every() -> impl Iterator<Item = Self> {
        let both = [false, true];
        let vines = both
            .into_iter()
            .flat_map(move |tip| both.map(|lit| CaveVine { tip, lit }));
        let strands = both
            .into_iter()
            .flat_map(|tip| [GlowVine { tip }, Strand { tip }]);
        [
            Air,
            Stone,
            Tuff,
            Cobble,
            Moss,
            Mud,
            Clay,
            Water,
            Falling,
            Cascade,
            Fern,
            Grass,
            Carpet,
            Azalea,
            LilyPad,
            Glowcaps,
            Lamp,
            WillowLeaves,
            Leaves,
            Flowering,
            Blooming,
            DarkLog,
            DarkWood,
            OakLog,
            OakWood,
            RiverFern {
                part: "short_bottom",
                turn: 0,
            },
        ]
        .into_iter()
        .chain(vines)
        .chain(strands)
        .chain([FernLog, FernLeaves, FernTip])
        .chain((0..4).flat_map(|n| [Fiddleheads { turn: n }, RockFern { wall: n }]))
    }
    /// Whether a strand of light or leaves can hang from it.
    fn carries(self) -> bool {
        self.rock()
            || matches!(self, WillowLeaves | Leaves | Flowering | Blooming)
            || matches!(self, DarkLog | DarkWood | OakLog | OakWood)
    }
    fn hangs(self) -> bool {
        matches!(self, Strand { .. } | GlowVine { .. })
    }
    fn end(self) -> Self {
        match self {
            Strand { .. } => Strand { tip: true },
            GlowVine { .. } => GlowVine { tip: true },
            other => other,
        }
    }
}

struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(self.0) / 4294967296.
    }
    fn below(&mut self, n: i32) -> i32 {
        (self.next() * f64::from(n)) as i32
    }
    fn pick<const N: usize>(&mut self, from: [Tile; N]) -> Tile {
        from[self.below(N as i32) as usize]
    }
}

#[derive(Clone, Copy)]
struct Column {
    /// The first open block and the first one of the ceiling.
    floor: i32,
    roof: i32,
    /// The highest block that is water if it is open.
    water: i32,
    /// How far it is from the wall. Negative inside the rock.
    deep: f64,
}

pub struct Layout {
    columns: Vec<Option<Column>>,
    tiles: Vec<Tile>,
}

fn floor(v: f64) -> i32 {
    v.floor() as i32
}
fn far(x: f64, z: f64) -> f64 {
    x.hypot(z)
}
fn over(x: i32, z: i32) -> usize {
    ((z - Z.start) * (X.end - X.start) + x - X.start) as usize
}

/// Brooks from the side caves to the river. Each starts two blocks above it and drops by one at both given x,
/// always along x: only behind a straight edge does running water stay as it is drawn.
type Brook = (&'static [[f64; 2]], [i32; 2]);
const BROOKS: [Brook; 2] = [
    (
        &[
            [-36., 14.],
            [-30., 13.],
            [-22., 10.],
            [-13., 9.],
            [-5., 9.],
            [2., 6.],
        ],
        [-24, -14],
    ),
    (
        &[
            [32., 17.],
            [28., 23.],
            [22., 25.5],
            [16., 27.],
            [13., 33.],
            [9., 38.],
            [4., 40.],
        ],
        [19, 13],
    ),
];
/// Distance from the nearest brook, negative in it, and the height of its water.
fn brook(x: i32, z: i32) -> (f64, i32) {
    let (fx, fz) = (f64::from(x), f64::from(z));
    BROOKS
        .iter()
        .map(|(points, drops)| {
            let line = points.windows(2).map(|pair| {
                let [[a, b], [to_a, to_b]] = [pair[0], pair[1]];
                let (u, v) = (to_a - a, to_b - b);
                let t = (((fx - a) * u + (fz - b) * v) / (u * u + v * v)).clamp(0., 1.);
                far(fx - a - t * u, fz - b - t * v)
            });
            let above = drops.iter().filter(|drop| (x < **drop) == (**drop < 0));
            let wide = 1.7 + 0.4 * (fx * 0.7 + fz * 0.4).sin();
            (
                line.fold(f64::MAX, f64::min) - wide,
                above.count() as i32 - 1,
            )
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
}

/// Middle, half width, half length and height in unversioned gardens.
const ROOMS: [[f64; 5]; 4] = [
    [-1., 0., 21., 19., 19.],
    [-1., 43., 20., 16., 18.],
    [-28., 17., 11., 12., 11.],
    [24., 18., 11., 11., 13.],
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wood {
    Willow,
    Azalea,
    /// A tree fern with a trunk of this many blocks.
    Fern(i32),
}
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub kind: Wood,
    pub x: i32,
    pub z: i32,
    /// The height of the ground under it.
    pub base: i32,
}
/// Where the trees stood before every garden chose its own places.
const TREES: [(Wood, i32, i32); 5] = [
    (Wood::Willow, -7, 0),
    (Wood::Azalea, 11, 0),
    (Wood::Azalea, -9, 45),
    (Wood::Willow, 11, 46),
    (Wood::Azalea, 23, 19),
];
/// The big waterfall of a hall: how far it is from its usual place, how high and how wide.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub shift: [i32; 2],
    pub high: i32,
    pub wide: i32,
}
const FALLS: [Fall; 2] = [Fall { shift: [0; 2], high: 13, wide: 3 }, Fall { shift: [0; 2], high: 11, wide: 3 }];
/// Drawings with zones of plants, tree ferns and trees in places of their own.
fn zoned(version: Version) -> bool {
    version == Version::Zoned
}
/// Smooth noise from 0 to 1. `wide` is the size of a patch in blocks.
fn patch(x: f64, z: f64, wide: f64, salt: u32) -> f64 {
    let (x, z) = (x / wide, z / wide);
    let (i, j) = (x.floor(), z.floor());
    let ease = |t: f64| t * t * (3. - 2. * t);
    let (s, t) = (ease(x - i), ease(z - j));
    let at = |a: i32, b: i32| {
        let mut h = ((i as i32 + a) as u32).wrapping_mul(0x9E37_79B1) ^ ((j as i32 + b) as u32).wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        f64::from(h ^ (h >> 15)) / 4294967296.
    };
    (at(0, 0) * (1. - s) + at(1, 0) * s) * (1. - t) + (at(0, 1) * (1. - s) + at(1, 1) * s) * t
}
type Way = (&'static [[f64; 2]], f64, f64);
const WAYS: [Way; 4] = [
    (
        &[
            [-10., -33.],
            [-6., -27.],
            [-7., -18.],
            [-2., -10.],
            [1., 0.],
        ],
        5.,
        8.,
    ),
    (
        &[
            [-6., 1.],
            [-12., 8.],
            [-21., 9.],
            [-27., 16.],
            [-26., 24.],
            [-17., 28.],
            [-12., 35.],
            [-9., 40.],
        ],
        4.6,
        7.2,
    ),
    (
        &[
            [11., 4.],
            [19., 10.],
            [25., 15.],
            [22., 23.],
            [16., 26.],
            [14., 34.],
            [10., 42.],
        ],
        4.,
        7.,
    ),
    (&[[0., 40.], [-2., 55.], [-10., 64.], [-10., 69.]], 5.2, 8.),
];

pub(super) fn probes(seed: u64) -> Vec<At> {
    let plan = Plan::new(seed, Version::Zoned);
    let mut probes: Vec<_> = plan.rooms.iter().map(|&[x, z, ..]| [x as i32, 5, z as i32]).collect();
    for (points, _, _) in &plan.ways[2..] {
        let [x, z] = points.last().unwrap().map(|n| n as i32);
        probes.push([x, 4, z]);
    }
    for z in [22, -20, 54, 2, 40] {
        if probes.len() == 11 {
            break;
        }
        probes.push([plan.curve(f64::from(z)).round() as i32, 4, z]);
    }
    probes
}

/// The places of trees and waterfalls as JSON, for the preview.
#[allow(dead_code)]
pub fn told(seed: u64, version: Version) -> String {
    let plan = Plan::new(seed, version);
    let trees: Vec<_> = plan.trees.iter().map(|t| format!("[\"{:?}\",{},{}]", t.kind, t.x, t.z)).collect();
    format!("{{\"trees\":[{}],\"falls\":{:?},\"rooms\":{:?}}}", trees.join(","), plan.feet(), plan.rooms)
}

struct Plan {
    rooms: Vec<[f64; 5]>,
    ways: Vec<(Vec<[f64; 2]>, f64, f64)>,
    bends: Vec<[f64; 3]>,
    trees: Vec<Tree>,
    falls: [Fall; 2],
}

impl Plan {
    fn new(seed: u64, version: Version) -> Self {
        let trees = TREES.map(|(kind, x, z)| Tree { kind, x, z, base: 2 }).to_vec();
        if version == Version::Original {
            return Self {
                trees,
                falls: FALLS,
                rooms: ROOMS.to_vec(),
                ways: WAYS.iter().map(|&(p, w, h)| (p.to_vec(), w, h)).collect(),
                bends: Vec::new(),
            };
        }
        let mut dice = Rolls(seed);
        let mut pick = |lo, hi| f64::from(dice.roll(lo, hi));
        let bends = vec![
            [-33., -6., pick(-11, 12)],
            [14., 34., pick(-7, 7)],
            [49., 79., pick(-13, 12)],
        ];
        let mut rooms = vec![
            [pick(-6, 5), pick(-5, 3), pick(19, 25), pick(17, 22), pick(17, 22)],
            [pick(-5, 5), pick(40, 47), pick(18, 24), pick(16, 21), pick(16, 21)],
            [pick(-29, -23), pick(10, 21), pick(9, 12), pick(9, 15), pick(10, 16)],
            [pick(21, 26), pick(15, 23), pick(9, 12), pick(9, 14), pick(11, 17)],
        ];
        let mut ways = Vec::new();
        // Both springs already have routes to the river along the brooks.
        // Grow galleries from them to other halls or the nearest entrance.
        for (i, side) in [(2, -1.), (3, 1.)] {
            let [x, z, ..] = rooms[i];
            let south = pick(0, 1) == 1.;
            let mut path = vec![[x, z], [side * pick(19, 30), if south { 33. } else { -5. }]];
            if pick(0, 2) != 0. {
                let b = if south { pick(45, 54) } else { pick(-20, -11) };
                let a = side * pick(22, 27);
                rooms.push([a, b, pick(8, 11), pick(8, 13), pick(9, 15)]);
                path.push([a, b]);
            }
            if pick(0, 2) != 0. {
                path.push([side * 9., if south { 45. } else { 0. }]);
            }
            ways.push((path, pick(4, 6), pick(7, 10)));
        }
        for (i, z) in [(0, -33.), (1, 69.)] {
            let [a, b, ..] = rooms[i];
            let path = vec![
                [a, b],
                [pick(-12, 12), b * 0.45 + z * 0.55],
                [pick(-25, 23), z],
            ];
            ways.push((path, pick(4, 6), pick(7, 10)));
        }
        let mut plan = Self { rooms, ways, bends, trees, falls: FALLS };
        if zoned(version) {
            plan.falls = [
                Fall { shift: [dice.roll(-2, 3), dice.roll(-2, 3)], high: dice.roll(10, 15), wide: dice.roll(2, 5) },
                Fall { shift: [dice.roll(-2, 1), dice.roll(-1, 2)], high: dice.roll(8, 13), wide: dice.roll(2, 5) },
            ];
            plan.plant(&mut dice);
        }
        plan
    }
    /// The middle of every waterfall, at its foot.
    fn feet(&self) -> [[f64; 2]; 5] {
        let [a, b] = self.falls;
        let at = |x: i32, z: i32| [f64::from(x), f64::from(z)];
        [
            at(9 + a.shift[0] + a.wide / 2, 7 + a.shift[1]),
            at(-10 + b.shift[0], 37 + b.shift[1] + b.wide / 2),
            [6., -33.],
            [-36., 14.],
            [32., 17.],
        ]
    }
    /// How far a point is from the mound behind the first waterfall. Up to 1.3 it lies on it.
    fn mound(&self, x: i32, z: i32) -> f64 {
        let [a, b] = self.falls[0].shift;
        far(f64::from(x - 11 - a) / 6.7, f64::from(z - 13 - b) / 6.1)
    }
    /// Chooses places for the trees: one or two willows, one or two azaleas, and groups of tree ferns around them.
    fn plant(&mut self, dice: &mut Rolls) {
        self.trees.clear();
        let mut wanted = vec![Wood::Willow, Wood::Azalea];
        wanted.extend((0..dice.roll(1, 2)).map(|i| if i == 0 { Wood::Willow } else { Wood::Azalea }));
        for kind in wanted {
            // Both halls get a crown before one of them gets a second.
            let hall = self.trees.len() % 2;
            for _ in 0..300 {
                let [a, b, w, l, _] = self.rooms[hall];
                let (turn, out) = (dice.unit() * TAU, dice.unit().sqrt() * 0.8);
                let at = [a + turn.cos() * out * w, b + turn.sin() * out * l].map(|v| v.round() as i32);
                if self.room_for(at, kind) {
                    self.trees.push(Tree { kind, x: at[0], z: at[1], base: 2 });
                    break;
                }
            }
        }
        for _ in 0..dice.roll(4, 6) {
            let mut first: Option<[i32; 2]> = None;
            for _ in 0..160 {
                let at = match first {
                    None => {
                        let [a, b, w, l, _] = self.rooms[dice.roll(0, self.rooms.len() as i32 - 1) as usize];
                        let (turn, out) = (dice.unit() * TAU, dice.unit().sqrt() * 0.85);
                        [a + turn.cos() * out * w, b + turn.sin() * out * l].map(|v| v.round() as i32)
                    }
                    Some([x, z]) => [x + dice.roll(-7, 7), z + dice.roll(-7, 7)],
                };
                // The first of a group is the tallest.
                let kind = Wood::Fern(if first.is_none() { dice.roll(5, 7) } else { dice.roll(3, 5) });
                if self.room_for(at, kind) {
                    self.trees.push(Tree { kind, x: at[0], z: at[1], base: 2 });
                    if first.is_some() && dice.unit() < 0.55 {
                        break;
                    }
                    first = first.or(Some(at));
                }
            }
        }
    }
    fn room_for(&self, [x, z]: [i32; 2], kind: Wood) -> bool {
        let big = !matches!(kind, Wood::Fern(_));
        let pick = |a: f64, b: f64| if big { a } else { b };
        let (fx, fz) = (f64::from(x), f64::from(z));
        let inside = self.rooms.iter().map(|&[a, b, w, l, _]| (1. - far((fx - a) / w, (fz - b) / l)) * w.min(l)).fold(f64::MIN, f64::max);
        let path = (10..38).contains(&z) && (fx - f64::from(self.path(z)) - 0.5).abs() < pick(4.5, 2.5);
        inside > pick(5.5, 3.5)
            && self.bank(x, z) > pick(4.4, 2.2)
            && brook(x, z).0 > pick(4.6, 2.4)
            && !path
            && self.mound(x, z) > pick(2., 1.6)
            && self.feet().iter().all(|[a, b]| far(a - fx, b - fz) > pick(8., 4.))
            && self.trees.iter().all(|tree| {
                let other = !matches!(tree.kind, Wood::Fern(_));
                far(f64::from(tree.x) - fx, f64::from(tree.z) - fz) > if big && other { 14. } else if big || other { 9. } else { 5. }
            })
    }
    /// The middle of the river.
    fn curve(&self, z: f64) -> f64 {
        // Anchor the sources and waterfall mouths. Between them the river
        // can swing to either bank, independently above and below each hall.
        let bend = self.bends.iter().map(|&[a, b, amount]| {
            let t = ((z - a) / (b - a)).clamp(0., 1.);
            amount * (1. - (t * TAU).cos()) * 0.5
        }).sum::<f64>();
        bend + 2.1 * (z * 0.153 - 0.52).sin() + 1.3 * (z * 0.31).sin() + 0.03 * z + 2.7
            - 5. * (-(z - 23.).powi(2) / 54.).exp()
    }
    /// Distance from the water, with the pools beside the river. Negative in it.
    fn bank(&self, x: i32, z: i32) -> f64 {
        let (x, z) = (f64::from(x), f64::from(z));
        let river = (x - self.curve(z)).abs()
            - (2.9
                + 0.5 * (z * 0.47).cos()
                + 0.3 * (z * 0.95).sin()
                + 3.2 * (1. - far(x - 3., z - 3.) / 10.).max(0.)
                + 2. * (1. - far(x + 2., z - 42.) / 12.).max(0.));
        let [[a, b], [c, d]] = self.falls.map(|fall| fall.shift.map(f64::from));
        river
            .min(far(x - 8. - a, (z - 7. - b) * 1.3) - 4.5)
            .min(far(x + 8. - c, z - 38. - d) - 4.8)
            .min((x + 4.).abs() - 1.9 + ((z - 40.).abs() - 1.).max(0.))
    }
    /// The path beside the river between the halls.
    fn path(&self, z: i32) -> i32 {
        self.curve(f64::from(z)).round() as i32 - 6
    }

    /// Steps along the ways and the river: x, z, half width and height.
    fn steps(&self) -> Vec<[f64; 4]> {
        let mut all = Vec::new();
        let brooks = BROOKS.map(|(points, _)| (points, 4.2, 6.));
        let ways = self.ways.iter().map(|(points, wide, high)| (points.as_slice(), *wide, *high));
        for (points, wide, high) in ways.chain(brooks) {
            for (i, pair) in points.windows(2).enumerate() {
                let [[x, z], [to_x, to_z]] = [pair[0], pair[1]];
                let long = far(to_x - x, to_z - z);
                let mut j = 0.;
                while j <= long {
                    all.push([
                        x + (to_x - x) * j / long,
                        z + (to_z - z) * j / long,
                        wide + 0.6 * (j * 0.61 + i as f64).sin(),
                        high + 0.8 * (j * 0.53 + i as f64).cos(),
                    ]);
                    j += 0.65;
                }
            }
        }
        all.extend((-32..=73).map(|z| {
            let z = f64::from(z);
            // At its end the river leaves under a low arch.
            let arch = (z - 59.).max(0.) / 14.;
            [
                self.curve(z) - 1.2 * (1. - arch),
                z,
                7.2 + 0.8 * (z * 0.58).cos() - 3.8 * arch,
                9. + 0.9 * (z * 0.89).sin() - 7.5 * arch,
            ]
        }));
        all
    }
}

/// A tree fern of whole blocks that stands on the origin. The end of a frond comes right after the leaf it hangs from.
pub fn tree_fern(high: i32) -> Vec<(At, Tile)> {
    let tall = high > 4;
    let mut leaves = vec![[0, 0, 0]];
    if tall {
        leaves.push([0, 1, 0]);
    }
    for [a, b] in [[1, 0], [0, 1], [-1, 0], [0, -1]] {
        leaves.extend([[a, 0, b], [2 * a, 0, 2 * b]]);
        if tall {
            leaves.extend([[a, 1, b], [a - b, 0, b + a], [3 * a, 0, 3 * b], [3 * a, -1, 3 * b], [2 * (a - b), -1, 2 * (b + a)]]);
        } else {
            leaves.push([a - b, -1, b + a]);
        }
    }
    let mut tree: Vec<_> = (0..high).map(|y| ([0, y, 0], FernLog)).collect();
    for [a, k, b] in leaves {
        tree.push(([a, high + k, b], FernLeaves));
        if k < 0 || !tall && a.abs() + b.abs() == 2 {
            tree.push(([a, high + k - 1, b], FernTip));
        }
    }
    tree
}

/// Everything that is still being drawn.
struct Draft {
    plan: Plan,
    garden: Layout,
    dice: Dice,
    /// Columns with a crown above them.
    shaded: Vec<bool>,
    zoned: bool,
    /// Moves the ripples of the rock, so that no two gardens have the same walls.
    ripple: [f64; 2],
}

impl Layout {
    pub fn new(seed: u64) -> Self {
        Self::build(seed, crate::place::Version::Zoned)
    }
    pub fn build(seed: u64, version: crate::place::Version) -> Self {
        let mut dice = Dice((seed ^ (seed >> 32)) as u32);
        for _ in 0..4 {
            dice.next();
        }
        let ripple = [dice.next(), dice.next()].map(|v| v * 40. * TAU);
        let size = ((X.end - X.start) * (Z.end - Z.start)) as usize;
        let mut draft = Draft {
            plan: Plan::new(seed, version),
            garden: Self {
                columns: vec![None; size],
                tiles: vec![Air; size * (Y.end - Y.start) as usize],
            },
            dice,
            shaded: vec![false; size],
            zoned: zoned(version),
            ripple,
        };
        draft.carve();
        draft.springs();
        draft.trees();
        draft.plants();
        if draft.zoned {
            draft.walls();
        }
        draft.garden
    }

    fn slot([x, y, z]: At) -> Option<usize> {
        (X.contains(&x) && Y.contains(&y) && Z.contains(&z))
            .then(|| over(x, z) * (Y.end - Y.start) as usize + (y - Y.start) as usize)
    }
    fn column(&self, x: i32, z: i32) -> Option<Column> {
        (X.contains(&x) && Z.contains(&z)).then(|| self.columns[over(x, z)])?
    }
    pub fn tile(&self, [x, y, z]: At) -> Option<Tile> {
        self.column(x, z)?;
        Some(self.tiles[Self::slot([x, y, z])?])
    }
    fn is(&self, at: At, tile: Tile) -> bool {
        self.tile(at) == Some(tile)
    }
    fn set(&mut self, at: At, tile: Tile) {
        if self.column(at[0], at[2]).is_some()
            && let Some(slot) = Self::slot(at)
        {
            self.tiles[slot] = tile;
        }
    }
    /// Every column that belongs to the garden, its walls included.
    pub fn outline(&self) -> impl Iterator<Item = [i32; 2]> {
        let known = |&[x, z]: &[i32; 2]| self.column(x, z).is_some();
        Z.flat_map(|z| X.map(move |x| [x, z])).filter(known)
    }
    /// Rock that holds nothing up. A cave of the world may break through it.
    pub fn loose(&self, at: At) -> bool {
        let [x, y, z] = at;
        let rock = |at| self.tile(at).is_none_or(Tile::rock);
        let bare = |at| self.tile(at).is_none_or(|t| t.rock() || t == Air);
        rock(at)
            && rock([x, y + 1, z])
            && rock([x, y + 2, z])
            && [
                [x - 1, y, z],
                [x + 1, y, z],
                [x, y - 1, z],
                [x, y, z - 1],
                [x, y, z + 1],
            ]
            .into_iter()
            .all(bare)
    }
}

impl Draft {
    fn rock(&mut self, [x, y, z]: At) -> Tile {
        let [x, y, z] = [
            f64::from(x) + self.ripple[0],
            f64::from(y),
            f64::from(z) + self.ripple[1],
        ];
        let t = (0.38 * x + 0.23 * z + 0.53 * y).sin()
            + (y * 0.94 + 0.22 * x - 0.41 * z).cos()
            + (y * 0.34 + z * 0.13).sin()
            + self.dice.next() * 0.45;
        match t {
            t if t < -0.24 => Tuff,
            _ => Stone,
        }
    }

    /// The face of the rock. Moss thins out over mossy cobblestone and tuff into bare rock,
    /// in patches and not block by block. `damp` moves all of it towards moss.
    fn face(&mut self, at: At, damp: f64) -> Tile {
        let [x, y, z] = at.map(f64::from);
        let (u, v) = (x + self.ripple[0], z + self.ripple[1]);
        let t = (u * 0.41 + y * 0.33).sin()
            + (v * 0.37 - y * 0.29).cos()
            + 0.6 * (u * 0.77 - v * 0.69 + y * 0.56).sin()
            + self.dice.next() * 0.4
            + damp;
        match t {
            t if t > 0.6 => Moss,
            t if t > 0. => Cobble,
            t if t > -0.6 => Tuff,
            _ => self.rock(at),
        }
    }

    /// The bed of the river and its pools: mud, and tuff around some clay for the axolotls.
    fn bed(&mut self, [u, v]: [f64; 2]) -> Tile {
        let t = (u * 0.57 + v * 0.21).sin() + (v * 0.38 - u * 0.17).cos() + self.dice.next() * 0.3;
        match t {
            t if t > 1.45 => Clay,
            t if t > 0.5 => Tuff,
            _ => Mud,
        }
    }

    fn carve(&mut self) {
        let grow: Vec<_> = self.plan.rooms.iter().map(|_| 0.93 + self.dice.next() * 0.16).collect();
        let steps = self.plan.steps();
        for z in Z {
            for x in X {
                self.dig(x, z, &grow, &steps);
            }
        }
    }

    fn dig(&mut self, x: i32, z: i32, grow: &[f64], steps: &[[f64; 4]]) {
        let (fx, fz) = (f64::from(x), f64::from(z));
        // The ripples, in their own place.
        let (u, v) = (fx + self.ripple[0], fz + self.ripple[1]);
        let (mut inside, mut high) = (-100_f64, -5_f64);
        for ([a, b, w, l, h], grow) in self.plan.rooms.iter().copied().zip(grow) {
            let f = far((fx - a) / (w * grow), (fz - b) / (l * grow));
            inside = inside.max((1. - f) * w);
            if f < 1.15 {
                high = high.max(h * (1. - f * f * 0.83).max(0.02).sqrt());
            }
        }
        for &[a, b, w, h] in steps {
            let f = far(fx - a, fz - b);
            inside = inside.max(w - f);
            if f < w + 0.8 {
                high = high.max(h * (1. - f * f / (w * w) * 0.83).max(0.1).sqrt());
            }
        }
        let deep = inside
            + 1.28 * (0.6 * u + 0.38 * v).sin()
            + 0.61 * (0.91 * v - 0.22 * u).cos()
            + self.dice.next() * 0.52;
        if deep < -4. {
            return;
        }
        let mut roof = floor(
            high + 1.05 * (u * 0.49 + v * 0.54).sin()
                + 1.2 * (v * 0.57 - u * 0.13).cos()
                + 0.6 * (u * 1.14 - v * 0.42).sin()
                + self.dice.next() * 0.9,
        );
        let shore = self.plan.bank(x, z);
        let hills = floor(
            1.34 + 0.87 * (u * 0.42 + v * 0.47).sin()
                + 0.64 * (u * 0.59 - v * 0.5).cos()
                + 0.28 * (v * 1.3 + u * 0.67).sin()
                + self.dice.next() * 0.45,
        );
        let mut ground = if shore < 0. {
            -1 - floor((-shore * 0.59).min(1.8))
        } else if shore < 1. {
            floor(0.32 + 0.8 * self.dice.next())
        } else {
            hills.max(1)
        };
        if deep < 3.6 && shore > 1. {
            ground += floor(((3. - deep) * (1. + 0.36 * (u * 0.5 + 0.51 * v).sin())).max(0.));
        }
        if deep < 0.8 {
            roof -= floor((0.8 - deep) * 3.);
        }
        if deep <= 0. {
            ground = 99;
        }
        for &Tree { kind, x: tree_x, z: tree_z, base } in &self.plan.trees {
            let f = far(f64::from(tree_x) - fx, f64::from(tree_z) - fz);
            if let Wood::Fern(high) = kind {
                if f < 4.4 && deep > 0. {
                    roof = roof.max(base + high + 3);
                }
                if f < 1.6 && deep > 0. {
                    ground = base;
                }
                continue;
            }
            if f < 7. && deep > 0. {
                roof = roof.max(14 + floor(0.6 * (1.4 * v + u).sin()));
            }
            if f < 3.9 && deep > 0. {
                ground = base;
            }
        }
        if (13..=34).contains(&z) && (self.plan.path(z)..=self.plan.path(z) + 1).contains(&x) {
            ground = 1;
            roof = roof.max(6);
        }
        let mut water = -1;
        if shore >= 0. && deep > 0. {
            let (edge, level) = brook(x, z);
            if edge < 0. {
                (ground, water) = (level, level);
                roof = roof.max(level + 4);
            } else {
                // The banks are higher than the water.
                for (x, z) in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                    let (edge, level) = brook(x, z);
                    if edge < 0. && self.plan.bank(x, z) >= 0. {
                        ground = ground.max(level + 1);
                    }
                }
            }
        }
        roof = roof.min(Y.end - 3);
        self.garden.columns[over(x, z)] = Some(Column {
            floor: ground,
            roof,
            water,
            deep,
        });
        for y in Y {
            let tile = self.layer([x, y, z], [u, v]);
            self.garden.set([x, y, z], tile);
        }
    }

    /// One block of a column before anything grows in it.
    fn layer(&mut self, at: At, ripples: [f64; 2]) -> Tile {
        let y = at[1];
        let Some(Column {
            floor: ground,
            roof,
            water,
            deep,
        }) = self.garden.column(at[0], at[2])
        else {
            return Air;
        };
        if y == ground - 1 {
            return match ground {
                _ if ground <= water => self.bed(ripples),
                0 if self.dice.next() < 0.2 => Mud,
                _ => Moss,
            };
        }
        if (ground..roof).contains(&y) {
            return if y <= water { Water } else { Air };
        }
        if y == roof && ground < roof {
            return self.face(at, 0.4);
        }
        let skin = (ground - 3..ground - 1).contains(&y)
            || (-1.65..1.25).contains(&deep)
            || (roof + 1..=roof + 2).contains(&y);
        if skin {
            self.face(at, 0.2)
        } else {
            self.rock(at)
        }
    }

    /// Water falls out of the wall in front of `x, z` into water at the height `foot`. Leaves hang over its edge and keep it from running sideways.
    fn waterfall(&mut self, [x, z]: [i32; 2], [dx, dz]: [i32; 2], foot: i32, high: i32, wide: i32) {
        for y in foot - 1..=high + 1 {
            for side in -2..wide + 2 {
                let falls = (0..wide).contains(&side);
                let top = high - i32::from(side == 0);
                for i in -1..4 {
                    let at = [x + dz * side + dx * i, y, z - dx * side + dz * i];
                    if i < 0 {
                        if falls && y > foot {
                            let lip = y == top || y == high;
                            let leaves = self.dice.pick([Leaves, Flowering, Blooming]);
                            self.garden.set(at, if lip { leaves } else { Air });
                        }
                    } else if i == 0 && falls {
                        let tile = match y {
                            _ if y <= foot || y == top => Water,
                            _ if y < top => Falling,
                            _ => Moss,
                        };
                        self.garden.set(at, tile);
                    } else if y <= top {
                        let tile = self.face(at, 0.5);
                        self.garden.set(at, tile);
                    } else if y == top + 1 {
                        self.garden.set(at, Moss);
                    }
                }
            }
        }
    }

    fn springs(&mut self) {
        // A mound around the spring of the first hall. The rock above the river stays open.
        let [fall, other] = self.plan.falls;
        let [a, b] = fall.shift;
        for z in 7 + b..Z.end {
            for x in 7 + a..X.end {
                let Some(column) = self.garden.column(x, z) else {
                    continue;
                };
                let q = self.plan.mound(x, z);
                if q > 1.3 {
                    continue;
                }
                let bumps = 1.4 * (f64::from(x) * 0.85 + f64::from(z) * 0.61).sin();
                let high = floor(15. * (1.34 - q * 0.94) + bumps).min(column.roof);
                if high < 1 {
                    continue;
                }
                for y in -2..high {
                    let tile = if y == high - 1 {
                        Moss
                    } else {
                        self.face([x, y, z], 0.5)
                    };
                    self.garden.set([x, y, z], tile);
                }
                if self.garden.is([x, high, z], Air) {
                    let plant = self.dice.pick([Glowcaps, Fern, Fern, Lamp]);
                    self.garden.set([x, high, z], plant);
                }
            }
        }
        self.brim();
        self.ford(-10);
        self.ford(53);
        self.waterfall([9 + a, 8 + b], [0, 1], -1, fall.high, fall.wide);
        self.waterfall([-11 + other.shift[0], 37 + other.shift[1]], [-1, 0], -1, other.high, other.wide);
        // The river and the brooks begin here.
        self.waterfall([5, -34], [0, -1], -1, 8, 4);
        self.waterfall([-37, 13], [-1, 0], 1, 8, 3);
        self.waterfall([33, 18], [1, 0], 1, 8, 3);
        // Steps of rock at the foot of the first waterfall.
        for (x, z, high, plant) in [
            (7, 7, 3, Lamp),
            (8, 7, 6, Glowcaps),
            (12, 7, 7, Fern),
            (13, 7, 4, Fern),
            (12, 6, 2, Glowcaps),
            (8, 6, 2, Glowcaps),
            (13, 6, 2, Glowcaps),
        ] {
            let (x, z) = (x + a + if x > 9 { fall.wide - 3 } else { 0 }, z + b);
            for y in -2..high {
                let tile = match high - y {
                    1 => Moss,
                    2 => Cobble,
                    _ => Tuff,
                };
                self.garden.set([x, y, z], tile);
            }
            self.garden.set([x, high, z], plant);
            // What grew on the mound before the step was cut into it.
            if self.zoned && matches!(self.garden.tile([x, high + 1, z]), Some(Fern | Glowcaps | Lamp)) {
                self.garden.set([x, high + 1, z], Air);
            }
        }
        for (x, z, top) in [
            (7, 7, 11),
            (13, 7, 11),
            (12, 7, 12),
            (8, 7, 13),
            (12, 8, 14),
        ] {
            let (x, z) = (x + a + if x > 9 { fall.wide - 3 } else { 0 }, z + b);
            self.strand([x, top + fall.high - 13, z], 3, GlowVine { tip: false });
        }
    }

    /// Lets the brooks run over their steps.
    fn brim(&mut self) {
        for (x, z) in Z.flat_map(|z| X.map(move |x| (x, z))) {
            for y in 0..3 {
                let beside = [x - 1, x + 1].map(|x| self.garden.is([x, y, z], Water));
                if beside != [false; 2]
                    && self.garden.is([x, y, z], Air)
                    && self.garden.is([x, y - 1, z], Water)
                {
                    self.garden.set([x, y, z], Cascade);
                }
            }
        }
    }

    /// Stepping stones through the river near `z`.
    fn ford(&mut self, z: i32) {
        for x in X.step_by(2) {
            let z = z + i32::from(self.dice.next() < 0.4);
            if self.garden.is([x, -1, z], Water) && self.garden.is([x, 0, z], Air) {
                for y in (Y.start..0).rev() {
                    if self.garden.is([x, y, z], Water) {
                        self.garden.set([x, y, z], Cobble);
                    }
                }
            }
        }
    }

    /// Hangs up to `long` pieces from `at` downwards and ends them with a tip. There has to be something above.
    fn strand(&mut self, [x, y, z]: At, long: i32, kind: Tile) {
        if !self.garden.tile([x, y + 1, z]).is_some_and(Tile::carries) {
            return;
        }
        let free = (0..long)
            .take_while(|k| self.garden.is([x, y - k, z], Air))
            .count() as i32;
        for k in 0..free {
            let tile = if k == free - 1 { kind.end() } else { kind };
            self.garden.set([x, y - k, z], tile);
        }
    }

    fn trees(&mut self) {
        for Tree { kind, x, z, base: y } in self.plan.trees.clone() {
            if let Wood::Fern(high) = kind {
                self.tree_fern([x, y, z], high);
                continue;
            }
            let willow = kind == Wood::Willow;
            let flip = self.dice.next() < 0.5;
            let blocks: &[_] = if willow { &WILLOW } else { &AZALEA };
            for &(a, up, b, part) in blocks {
                let at = [
                    x + if x > 0 { -a } else { a },
                    y + up,
                    z + if flip { -b } else { b },
                ];
                let tile = match part {
                    Part::Log if willow => [DarkLog, DarkWood][usize::from(up > 2)],
                    Part::Log => [OakLog, OakWood][usize::from(up > 2)],
                    Part::Leaves if willow => WillowLeaves,
                    Part::Leaves => Leaves,
                    Part::Flowering => Flowering,
                    Part::Blooming => self.dice.pick([Flowering, Blooming]),
                    Part::Strand => Strand { tip: false },
                    Part::Vine => GlowVine { tip: false },
                };
                // A crown that touches the rock grows around it.
                if (tile.hangs() || self.zoned && part != Part::Log) && !self.garden.is(at, Air) {
                    continue;
                }
                self.garden.set(at, tile);
                if self.garden.column(at[0], at[2]).is_some() {
                    self.shaded[over(at[0], at[2])] = true;
                }
            }
            if willow {
                self.curtain([x, y, z]);
            }
        }
    }

    /// A straight trunk and a low dome of leaves, whose arms bend down at their ends. A small one has short arms.
    fn tree_fern(&mut self, [x, y, z]: At, high: i32) {
        if !(y..=y + high).all(|y| self.garden.is([x, y, z], Air)) || !self.garden.is([x, y - 1, z], Moss) {
            return;
        }
        for ([a, k, b], tile) in tree_fern(high) {
            let at = [x + a, y + k, z + b];
            let hangs = || self.garden.is([at[0], at[1] + 1, at[2]], FernLeaves) && self.garden.is([at[0], at[1] - 1, at[2]], Air);
            if self.garden.is(at, Air) && (tile != FernTip || hangs()) {
                self.garden.set(at, tile);
            }
        }
        let tip = y + if high > 4 { high + 2 } else { high + 1 };
        if self.garden.is([x, tip, z], Air) && self.garden.is([x, tip - 1, z], FernLeaves) {
            let turn = self.dice.below(4) as u8;
            self.garden.set([x, tip, z], Fiddleheads { turn });
        }
    }

    /// Lets strands hang from the edge of a willow.
    fn curtain(&mut self, [mid_x, base, mid_z]: At) {
        for x in mid_x - 7..=mid_x + 7 {
            for z in mid_z - 7..=mid_z + 7 {
                for y in (base + 3..=base + 9).rev() {
                    let leaf = self.garden.is([x, y, z], WillowLeaves);
                    if !leaf || !self.garden.is([x, y - 1, z], Air) {
                        continue;
                    }
                    let edge = far(f64::from(x - mid_x), f64::from(z - mid_z)) > 3.;
                    if self.dice.next() > if edge { 0.62 } else { 0.2 } {
                        continue;
                    }
                    let vine = self.dice.next() < 0.12;
                    let kind = if vine {
                        GlowVine { tip: false }
                    } else {
                        Strand { tip: false }
                    };
                    let long = 1 + self.dice.below(if edge { 5 } else { 2 });
                    self.strand([x, y - 1, z], long.min(y - base - 2), kind);
                }
                // Strands of the tree itself have no ends yet, and some lost what they hung on.
                for y in (base..base + 12).rev() {
                    let Some(tile) = self.garden.tile([x, y, z]).filter(|t| t.hangs()) else {
                        continue;
                    };
                    let above = self.garden.tile([x, y + 1, z]);
                    if !above.is_some_and(|t| t.carries() || t.hangs()) {
                        self.garden.set([x, y, z], Air);
                    } else if !self.garden.tile([x, y - 1, z]).is_some_and(Tile::hangs) {
                        self.garden.set([x, y, z], tile.end());
                    }
                }
            }
        }
    }

    fn fern(&mut self, [x, y, z]: At, tall: bool) {
        let parts: &[_] = if tall {
            &["tall_bottom", "tall_middle", "tall_top"]
        } else {
            &["short_bottom", "short_top"]
        };
        if (0..parts.len() as i32).all(|k| self.garden.is([x, y + k, z], Air)) {
            let turn = self.dice.below(4) as u8;
            for (k, &part) in (0..).zip(parts) {
                self.garden.set([x, y + k, z], RiverFern { part, turn });
            }
        }
    }

    fn plants(&mut self) {
        // Lamps lead along the path.
        for z in (12..=34).step_by(6) {
            let x = self.plan.path(z) - 1;
            if let Some(Column { floor: y, .. }) = self.garden.column(x, z)
                && self.garden.is([x, y - 1, z], Moss)
                && self.garden.is([x, y, z], Air)
            {
                self.garden.set([x, y, z], Lamp);
            }
        }
        for z in Z {
            for x in X {
                if let Some(column) = self.garden.column(x, z)
                    && column.floor < column.roof
                    && column.deep >= 0.6
                {
                    self.ceiling([x, z], column);
                    self.ground([x, z], column);
                }
            }
        }
        if self.zoned {
            return;
        }
        // The best places always have a fern.
        for (x, z, tall) in [
            (-4, -6, false),
            (-5, -6, true),
            (6, -4, false),
            (5, -4, true),
            (7, 15, false),
        ] {
            if let Some(Column {
                floor: y @ 1..4, ..
            }) = self.garden.column(x, z)
                && self.garden.is([x, y - 1, z], Moss)
            {
                for k in 0..3 {
                    self.garden.set([x, y + k, z], Air);
                }
                self.fern([x, y, z], tall);
            }
        }
    }

    fn ceiling(
        &mut self,
        [x, z]: [i32; 2],
        Column {
            floor: ground,
            roof,
            ..
        }: Column,
    ) {
        let rock = self.garden.tile([x, roof, z]).is_some_and(Tile::rock);
        // Vines hang in groups, turquoise bells in some and glow berries in others.
        let (often, bells) = if self.zoned {
            let [u, v] = self.ripples(x, z);
            let n = patch(u, v, 6.5, 11);
            (if n > 0.56 { 0.24 } else { 0.022 }, if patch(u, v, 15., 12) > 0.5 { 0.9 } else { 0.12 })
        } else {
            (0.096, 0.5)
        };
        if self.dice.next() >= often
            || roof - ground <= 4
            || !rock
            || !self.garden.is([x, roof - 1, z], Air)
        {
            return;
        }
        let high = f64::from(roof);
        let mut long = 1 + floor(self.dice.next().powf(1.91) * (high * 0.65).min(8.));
        long = long.min(roof - ground.max(0) - 3);
        // Nothing hangs into the way or through a crown.
        let river = (f64::from(x) - self.plan.curve(f64::from(z))).abs() < 4.;
        if river || self.shaded[over(x, z)] {
            long = long.min(2);
        }
        // Turquoise light rules, berries and lamps are the warm spots in it.
        let lit = self.dice.next() < 0.22;
        if self.dice.next() < bells {
            self.strand([x, roof - 1, z], long, GlowVine { tip: false });
            return;
        }
        for k in 1..=long {
            let at = [x, roof - k, z];
            if !self.garden.is(at, Air) {
                break;
            }
            let tip = k == long || !self.garden.is([x, roof - k - 1, z], Air);
            let lit = lit && (tip || self.dice.next() < 0.28);
            self.garden.set(at, CaveVine { tip, lit });
        }
    }

    fn ripples(&self, x: i32, z: i32) -> [f64; 2] {
        [f64::from(x) + self.ripple[0], f64::from(z) + self.ripple[1]]
    }

    /// What grows on a block of moss. Every place has its own mix, and the noise frays the edges between them.
    fn zone(&mut self, at: At, deep: f64) {
        let [x, _, z] = at;
        let (fx, fz) = (f64::from(x), f64::from(z));
        let [u, v] = self.ripples(x, z);
        let wet = self.plan.bank(x, z).min(brook(x, z).0);
        let fall = self.plan.feet().iter().map(|[a, b]| far(a - fx, b - fz)).fold(f64::MAX, f64::min);
        let grove = self.plan.trees.iter().filter(|t| matches!(t.kind, Wood::Fern(_))).map(|t| far(f64::from(t.x) - fx, f64::from(t.z) - fz)).fold(f64::MAX, f64::min);
        let (wide, fine) = (patch(u, v, 8., 1), patch(u, v, 3.2, 2));
        let fray = (self.dice.next() - 0.5) * 0.9;
        let luck = self.dice.next();
        let roomy = deep > 1.3;
        let turn = self.dice.below(4) as u8;
        // One group of lamps in a square of nine blocks, where the ground is open.
        let cell = [u, v].map(|n| (n / 9.).floor());
        let spot = [0, 1].map(|i| cell[i] * 9. + 1.5 + 6. * patch(cell[0] * 7.3, cell[1] * 5.9, 0.37, 21 + i as u32));
        let lamp = far(u - spot[0], v - spot[1]);

        // Tall ferns crowd the water and leave gaps to look through.
        if wet + fray < 1.6 + 4.2 * wide && patch(u, v, 5., 3) > 0.34 {
            match luck {
                l if l < 0.5 && roomy => {
                    let tall = wet > 1.2 && fine > 0.38;
                    self.fern(at, tall);
                }
                l if l < 0.58 => self.garden.set(at, Fiddleheads { turn }),
                l if l < 0.8 => self.garden.set(at, Fern),
                l if l < 0.88 => self.garden.set(at, Carpet),
                _ => {}
            }
        } else if fall + fray < 7. {
            match luck {
                l if l < 0.16 && roomy => self.fern(at, false),
                l if l < 0.27 => self.garden.set(at, Fiddleheads { turn }),
                l if l < 0.5 => self.garden.set(at, Carpet),
                l if l < 0.62 => self.garden.set(at, Glowcaps),
                _ => {}
            }
        } else if self.shaded[over(x, z)] {
            // Dark and quiet below a crown: circles of glowcaps on bare moss.
            match luck {
                l if fine + fray * 0.2 > 0.5 && l < 0.55 => self.garden.set(at, Glowcaps),
                l if l < 0.16 => self.garden.set(at, Carpet),
                l if l < 0.2 => self.garden.set(at, Fiddleheads { turn }),
                _ => {}
            }
        } else if grove + fray < 3.6 {
            match luck {
                l if l < 0.14 => self.garden.set(at, Fiddleheads { turn }),
                l if l < 0.5 => self.garden.set(at, Fern),
                l if l < 0.62 => self.garden.set(at, Carpet),
                l if l < 0.66 && roomy => self.fern(at, false),
                // A lamp or two light the crown from below.
                l if l > 0.92 && grove < 2.8 => self.garden.set(at, Lamp),
                _ => {}
            }
        } else if lamp < 1.6 && luck < 0.42 {
            self.garden.set(at, Lamp);
        } else if wide + fray * 0.12 < 0.52 {
            // A glade: moss to walk on, with a little grass at its edge.
            match luck {
                l if l < 0.05 => self.garden.set(at, Carpet),
                l if l < 0.05 + 0.3 * (wide - 0.34).max(0.) => self.garden.set(at, Grass),
                _ => {}
            }
        } else if patch(u, v, 4.5, 4) > 0.68 {
            match luck {
                l if l < 0.3 => self.garden.set(at, Azalea),
                l if l < 0.5 => self.garden.set(at, Carpet),
                _ => {}
            }
        } else {
            match luck {
                l if l < 0.34 => self.garden.set(at, Grass),
                l if l < 0.34 + 0.4 * fine => self.garden.set(at, Fern),
                _ => {}
            }
        }
    }

    /// Ferns on the rock: many in the spray of a waterfall, a few along the water.
    fn walls(&mut self) {
        let feet = self.plan.feet();
        for at @ [x, y, z] in Z.flat_map(|z| X.flat_map(move |x| (1..16).map(move |y| [x, y, z]))) {
            if !self.garden.is(at, Air) {
                continue;
            }
            let Some(Column { floor, .. }) = self.garden.column(x, z) else { continue };
            let sides = [[0, -1], [1, 0], [0, 1], [-1, 0]];
            let Some(wall) = sides.iter().position(|[a, b]| self.garden.tile([x + a, y, z + b]).is_some_and(Tile::rock)) else { continue };
            let fall = feet.iter().map(|[a, b]| far(a - f64::from(x), b - f64::from(z))).fold(f64::MAX, f64::min);
            let wet = self.plan.bank(x, z).min(brook(x, z).0);
            let [u, v] = self.ripples(x, z);
            let often = (0.3 * (1. - fall / 9.)).max(if wet < 4. && patch(u, v + f64::from(y), 5., 6) > 0.55 { 0.1 } else { 0. });
            if self.dice.next() < often && y > floor && self.garden.is([x, y - 1, z], Air) {
                self.garden.set(at, RockFern { wall: wall as u8 });
            }
        }
    }

    fn ground(&mut self, [x, z]: [i32; 2], Column { floor: y, deep, .. }: Column) {
        let at = [x, y, z];
        let way = (13..35).contains(&z) && (self.plan.path(z)..=self.plan.path(z) + 1).contains(&x);
        if y >= 0 && self.garden.is(at, Air) && self.garden.is([x, y - 1, z], Moss) && !way {
            if self.zoned {
                self.zone(at, deep);
                return;
            }
            let roomy = deep > 1.3 && (deep < 4. || far(f64::from(x - 5), f64::from(z - 5)) > 4.);
            match self.dice.next() {
                v if v < 0.016 => self.garden.set(at, Lamp),
                v if v < 0.066 => self.garden.set(at, Glowcaps),
                v if v < 0.16 && roomy => {
                    let tall = self.plan.bank(x, z) >= 2. && self.dice.next() >= 0.62;
                    self.fern(at, tall);
                }
                v if v < 0.35 => self.garden.set(at, Fern),
                v if v < 0.56 => self.garden.set(at, Grass),
                v if v < 0.67 => self.garden.set(at, Carpet),
                v if v < 0.71 => self.garden.set(at, Azalea),
                _ => {}
            }
        } else if y < 0
            && self.garden.is([x, 0, z], Air)
            && self.garden.is([x, -1, z], Water)
            && self.dice.next() < 0.037
        {
            self.garden.set([x, 0, z], LilyPad);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> impl Iterator<Item = At> {
        Z.flat_map(|z| X.flat_map(move |x| Y.map(move |y| [x, y, z])))
    }
    fn near([x, y, z]: At) -> [At; 6] {
        [
            [x + 1, y, z],
            [x - 1, y, z],
            [x, y + 1, z],
            [x, y - 1, z],
            [x, y, z + 1],
            [x, y, z - 1],
        ]
    }
    fn wet(tile: Tile) -> bool {
        matches!(tile, Water | Falling | Cascade)
    }
    fn gardens() -> impl Iterator<Item = (u64, Layout)> {
        (0..40)
            .map(|i| i * 0x9E37_79B9_7F4A)
            .map(|seed| (seed, Layout::new(seed)))
    }

    #[test]
    fn the_same_seed_draws_the_same_garden() {
        assert!(Layout::new(7).tiles == Layout::new(7).tiles);
        assert!(Layout::new(7).tiles != Layout::new(8).tiles);
    }

    #[test]
    fn bends_and_branches_are_chosen_before_carving() {
        let mut rooms = std::collections::HashSet::new();
        let mut crossings = std::collections::HashSet::new();
        for seed in 0..24 {
            let plan = Plan::new(seed, Version::Zoned);
            rooms.insert(plan.rooms.len());
            crossings.insert([-20, 24, 61].map(|z| plan.path(z)));
        }
        assert!(rooms.len() > 2 && crossings.len() > 12);
    }

    #[test]
    fn water_stays_in_its_bed() {
        for (seed, garden) in gardens() {
            for at in all().filter(|at| garden.is(*at, Water)) {
                for next in near(at).into_iter().filter(|n| n[1] <= at[1]) {
                    let tile = garden.tile(next);
                    // A column that is missing is the untouched rock around the garden.
                    let holds = tile.is_none_or(|t| {
                        t.rock() || wet(t) || matches!(t, Leaves | Flowering | Blooming)
                    });
                    assert!(holds, "{seed}: {at:?} runs into {next:?} {tile:?}");
                    assert!(!garden.loose(next), "{seed}: {next:?} holds water");
                }
            }
            // Running water that the game would leave as it is: it ends in water, and two still blocks
            // beside it would make it still as well.
            for at @ [x, y, z] in all() {
                let Some(tile @ (Falling | Cascade)) = garden.tile(at) else {
                    continue;
                };
                let still = near(at)
                    .into_iter()
                    .filter(|n| n[1] == y && garden.is(*n, Water));
                let fed = garden.tile([x, y + 1, z]).is_some_and(wet);
                assert!(
                    garden.tile([x, y - 1, z]).is_some_and(wet),
                    "{seed}: {at:?} runs on"
                );
                assert_eq!(fed, tile == Falling, "{seed}: {at:?}");
                let count = still.count();
                assert!(count < 2 && (fed || count == 1), "{seed}: {at:?} {count}");
            }
        }
    }

    #[test]
    fn all_water_belongs_to_one_river() {
        for (seed, garden) in gardens() {
            let mut seen = std::collections::HashSet::new();
            let plan = Plan::new(seed, Version::Zoned);
            let mut todo = vec![[plan.curve(24.).round() as i32, -1, 24]];
            while let Some(at) = todo.pop() {
                if garden.tile(at).is_some_and(wet) && seen.insert(at) {
                    todo.extend(near(at));
                }
            }
            for (points, _) in BROOKS {
                let [x, z] = points[0].map(|v| v as i32);
                assert!(
                    seen.contains(&[x, 1, z]),
                    "{seed}: the brook from {x}, {z} ends early"
                );
            }
            for z in -33..64 {
                let mut river = X.map(|x| [x, -1, z]);
                assert!(river.any(|at| seen.contains(&at)), "{seed}: ends at {z}");
                // With the stepping stones.
                let bed = |x: &i32| garden.column(*x, z).is_some_and(|c| c.floor < 0);
                let wide = X.filter(bed).count();
                assert!(wide >= 4, "{seed}: {wide} blocks of river at {z}");
            }
        }
    }

    #[test]
    fn plants_have_something_to_hold_on_to() {
        for (seed, garden) in gardens() {
            for at @ [x, y, z] in all() {
                let Some(tile) = garden.tile(at) else {
                    continue;
                };
                let (above, below) = (garden.tile([x, y + 1, z]), garden.tile([x, y - 1, z]));
                let ok = match tile {
                    Fern | Grass | Azalea | Glowcaps | Lamp => below == Some(Moss),
                    Fiddleheads { .. } => matches!(below, Some(Moss | FernLeaves)),
                    FernLog => matches!(below, Some(Moss | FernLog)),
                    FernTip => above == Some(FernLeaves),
                    RockFern { wall } => {
                        let [a, b] = [[0, -1], [1, 0], [0, 1], [-1, 0]][usize::from(wall)];
                        garden.tile([x + a, y, z + b]).is_some_and(Tile::rock)
                    }
                    LilyPad => below == Some(Water),
                    RiverFern { part, turn } => {
                        let under = |part| below == Some(RiverFern { part, turn });
                        match part {
                            "short_top" => under("short_bottom"),
                            "tall_middle" => under("tall_bottom"),
                            "tall_top" => under("tall_middle"),
                            _ => below == Some(Moss),
                        }
                    }
                    CaveVine { .. } => {
                        above.is_some_and(|t| t.rock() || matches!(t, CaveVine { tip: false, .. }))
                    }
                    Strand { .. } | GlowVine { .. } => {
                        above.is_some_and(|t| t.carries() || t.hangs() && t != t.end())
                    }
                    _ => true,
                };
                assert!(
                    ok,
                    "{seed}: {tile:?} at {at:?} between {above:?} and {below:?}"
                );
            }
        }
    }

    #[test]
    fn you_can_walk_from_hall_to_hall() {
        for (seed, garden) in gardens() {
            let plan = Plan::new(seed, Version::Zoned);
            let free = |at: At| {
                garden.tile(at).is_some_and(|t| {
                    !t.rock() && !matches!(t, DarkLog | DarkWood | OakLog | OakWood | FernLog | FernLeaves | Leaves | WillowLeaves | Flowering | Blooming)
                })
            };
            // One-block steps in either direction and two clear blocks,
            // including the option of crossing at the water's surface.
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![[plan.path(24), 1, 24]];
            while let Some(at @ [x, y, z]) = todo.pop() {
                if !seen.insert(at) { continue; }
                for [a, _, b] in near(at).into_iter().filter(|n| n[1] == y) {
                    for h in y - 1..=y + 1 {
                        let ground = [a, h - 1, b];
                        if free([a, h, b]) && free([a, h + 1, b])
                            && (h <= y || free([x, y + 2, z]))
                            && (h >= y || free([a, h + 2, b]))
                            && (!free(ground) || garden.tile(ground).is_some_and(wet))
                        {
                            todo.push([a, h, b]);
                        }
                    }
                }
            }
            for [a, b, ..] in plan.rooms {
                assert!(
                    seen.iter().any(|&[x, _, z]| far(f64::from(x) - a, f64::from(z) - b) < 5.),
                    "{seed}: no way to {a}, {b}"
                );
            }
        }
    }

    #[test]
    fn every_garden_has_all_its_plants() {
        for (seed, garden) in gardens() {
            let count = |test: fn(Tile) -> bool| {
                all()
                    .filter(|at| garden.tile(*at).is_some_and(test))
                    .count()
            };
            assert!(
                count(|t| matches!(
                    t,
                    RiverFern {
                        part: "tall_top" | "short_top",
                        ..
                    }
                )) > 100,
                "{seed}"
            );
            assert!(
                count(|t| t == Glowcaps) > 40 && count(|t| t == Lamp) > 40,
                "{seed}"
            );
            assert!(
                count(|t| matches!(t, GlowVine { tip: true })) > 40,
                "{seed}"
            );
            assert!(count(|t| t == Falling) > 60, "{seed}");
        }
    }

    #[test]
    fn every_garden_chooses_its_own_trees() {
        let mut places = std::collections::HashSet::new();
        for (seed, garden) in gardens() {
            let plan = Plan::new(seed, Version::Zoned);
            let count = |kind| plan.trees.iter().filter(|t| t.kind == kind).count();
            let crowns = all().filter(|at| garden.is(*at, FernLog) && !garden.is([at[0], at[1] + 1, at[2]], FernLog)).count();
            assert!(count(Wood::Willow) > 0 && count(Wood::Azalea) > 0, "{seed}: {:?}", plan.trees);
            assert!(crowns > 3, "{seed}: {crowns} tree ferns");
            places.insert((plan.trees[0].x, plan.trees[0].z));
        }
        assert!(places.len() > 30, "{}", places.len());
    }
}
