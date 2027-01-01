//! Draws one crystal hall from a seed: a lake, the trees that hang from its roof, and a shaft up to the sky.
//! Nothing here knows about the game.
use super::plan::Plan;
use super::room::{At, Axis, Growth, Hue, Kindling, Luck, Room, SIX, Tile, Tree, mix, smooth};
use Tile::*;
use std::collections::BTreeMap;

const SIZE: At = [140, 62, 160];
/// The highest block of the lake.
pub const LAKE: i32 = 8;
/// Reference point for locating and turning the hall.
pub const MIDDLE: At = [70, 24, 66];
/// The shaft is drawn up to here. The ground ends it earlier.
pub const SHAFT_TOP: i32 = 150;
const SHAFT_RADIUS: f64 = 2.7;
const SHAFT_WALL: f64 = 5.2;
/// How thick the drawn rock around the hall is.
const SHELL: u8 = 3;
const OUTSIDE: u8 = u8::MAX;

pub struct Layout {
    /// Numbers of tiles in `Tile::every`, or `OUTSIDE`.
    cells: Vec<u8>,
    tiles: Vec<Tile>,
    luck: Luck,
    pub shaft: [i32; 2],
}

struct Crown {
    hue: Hue,
    x: f64,
    z: f64,
    r: f64,
}
/// A big clear crystal with something inside.
struct Tomb {
    hue: Hue,
    at: [i32; 2],
    size: At,
    inner: Vec<(Tile, At)>,
}

struct Hall {
    room: Room,
    plan: Option<Plan>,
    crowns: Vec<Crown>,
    grown: Vec<(At, Tile)>,
}

fn way(z: f64) -> f64 {
    58. + ((z - 108.) * 0.09).sin() * 5.
}
fn at_floor(v: At) -> [f64; 3] {
    v.map(f64::from)
}

impl Hall {
    /// How far a point is from the middle of the lake, 1 at the shore.
    fn shore(&self, x: f64, z: f64) -> f64 {
        let distance = self.plan.as_ref().map_or_else(
            || ((x - 70.) / 45.).hypot((z - 66.) / 42.),
            |plan| plan.basin(x, z, true).sqrt(),
        );
        distance + (self.room.luck.noise([x / 9., 0., z / 9.], 2) - 0.5) * 0.34
    }
    fn floor(&self, x: f64, z: f64) -> f64 {
        let luck = self.room.luck;
        let lake = f64::from(LAKE);
        let d = self.shore(x, z);
        let mut y = if d < 1. {
            mix(lake - 4., lake - 0.4, smooth((d - 0.6) / 0.4))
        } else {
            let rough = (luck.noise([x / 5., 0., z / 5.], 3) - 0.4) * 2.4 * smooth((d - 1.) * 4.);
            lake + 0.3 + smooth((d - 1.) / 0.5) * 6. + rough
        };
        if let Some(plan) = &self.plan {
            let bay = smooth((plan.bay(x, z) - 6.) / 5.);
            let path = smooth((plan.path(x, z) - 3.) / 4.);
            return mix(lake + 0.2, y, bay.min(path));
        }
        // A tongue of rock to stand on, and the way in.
        let spit = (x - 57. - (z - 90.) * 0.12).abs()
            + (86. - z).max(0.) * 2.
            + (luck.noise([x / 2., 0., z / 2.], 4) - 0.5) * 1.6;
        if z < 116. && spit < 2.6 {
            y = y.max(lake + 0.1);
        }
        let bay = ((x - 40.) / 17.).hypot((z - 106.) / 10.);
        if z > 97. && bay < 1.1 {
            y = mix(lake + 0.1, y, smooth((bay - 0.8) / 0.3));
        }
        let aside = (x - way(z)).abs();
        if z > 106. && aside < 7. {
            y = mix(lake + 0.4, y, smooth((aside - 3.) / 4.));
        }
        y
    }
    /// Which colour the cave has here: violet on one side, honey on the other.
    fn hue(&self, x: i32, z: i32) -> Hue {
        let v = f64::from(x)
            + (self.room.luck.noise([f64::from(x) / 8., 1., f64::from(z) / 8.], 5) - 0.5) * 16.;
        if z > 122 || v < 48. {
            Hue::Violet
        } else if v > 92. {
            Hue::Honey
        } else {
            Hue::Rose
        }
    }

    fn carve(&mut self) {
        let [w, h, l] = SIZE;
        for x in 4..w - 4 {
            for z in 4..l - 4 {
                let [fx, fz] = [x, z].map(f64::from);
                let floor = self.floor(fx, fz);
                let (flat, aside, cove) = if let Some(plan) = &self.plan {
                    (plan.basin(fx, fz, false), plan.path(fx, fz), (plan.bay(fx, fz) / 11.).powi(2))
                } else {
                    (
                        ((fx - 70.) / 65.).powi(2) + ((fz - 66.) / 62.).powi(2),
                        if z > 108 { fx - way(fz) } else { f64::INFINITY },
                        ((fx - 40.) / 17.).powi(2) + ((fz - 105.) / 10.).powi(2),
                    )
                };
                if flat > 1.4 && aside.abs() > 9. && cove > 1.3 {
                    continue;
                }
                for y in (floor + 0.5).floor() as i32 + 1..h - 3 {
                    let fy = f64::from(y);
                    let luck = self.room.luck;
                    let n = luck.noise([fx / 11., fy / 9., fz / 11.], 0) - 0.5
                        + 0.4 * (luck.noise([fx / 4., fy / 4., fz / 4.], 1) - 0.5);
                    let hall = flat + ((fy - 8.).max(0.) / 46.).powf(2.7) + n * 0.36 < 1.;
                    let tunnel = (aside / 6.5).powi(2) + ((fy - 13.) / 6.5).powi(2) + n * 0.8 < 1.;
                    // A quiet bay on the shore for the crystals with something inside.
                    let bay = cove
                        + ((fy - 9.).max(0.) / 12.).powi(2)
                        + n * 0.25
                        < 1.;
                    if hall || tunnel || bay {
                        self.room.set([x, y, z], Air);
                    }
                }
            }
        }
    }

    /// Gives the rock near the hall its kinds, and lets crystal come through it in patches.
    fn paint(&mut self) {
        let [w, h, l] = SIZE;
        let luck = self.room.luck;
        let mut veins = Vec::new();
        for (y, z, x) in (1..h - 1).flat_map(|y| (1..l - 1).flat_map(move |z| (1..w - 1).map(move |x| (y, z, x)))) {
            let at = [x, y, z];
            if self.room.open(at) {
                continue;
            }
            let beside = |k: usize| std::array::from_fn(|i| at[i] + SIX[k][i]);
            if !(0..6).any(|k| self.room.open(beside(k))) {
                continue;
            }
            let [fx, fy, fz] = at_floor(at);
            let n = luck.noise([fx / 7., fy / 4., fz / 7.], 3);
            let band = luck.noise([fx / 16., fy / 5., fz / 16.], 6);
            let mut tile = match (band, n) {
                (band, _) if band > 0.7 => Calcite,
                (band, _) if band > 0.62 => Basalt,
                (_, n) if n > 0.68 => Tuff,
                (_, n) if n < 0.27 => Cobble,
                _ => Stone,
            };
            if self.room.open([x, y + 1, z]) && y <= 22 {
                tile = if y <= LAKE && self.shore(fx, fz) < 1.12 {
                    if n > 0.5 { Gravel } else { Basalt }
                } else if luck.noise([fx / 5., 3., fz / 5.], 9) > 0.6 {
                    Calcite
                } else if luck.noise([fx / 4., 5., fz / 4.], 9) > 0.62 {
                    Tuff
                } else {
                    Basalt
                };
            }
            let vein = luck.noise([fx / 5., fy / 6., fz / 5.], 11);
            if y > LAKE && vein > if z > 112 { 0.76 } else { 0.83 } {
                veins.push((at, Crystal(self.hue(x, z))));
            }
            self.room.set(at, tile);
        }
        for (at, tile) in veins {
            self.room.set(at, tile);
        }
    }

    /// Exact tree positions for unversioned starts.
    fn original_trees(&self) -> Vec<Tree> {
        use Hue::*;
        const TREES: [(Hue, i32, i32, f64, f64); 17] = [
            // The great tree hangs over the middle of the lake.
            (Rose, 70, 60, 33., 17.),
            (Violet, 36, 50, 33., 9.5),
            (Violet, 27, 72, 25., 7.),
            (Violet, 44, 26, 29., 8.),
            (Violet, 41, 88, 21., 6.),
            (Violet, 20, 54, 17., 5.),
            (Violet, 53, 40, 19., 5.),
            (Honey, 105, 54, 31., 9.),
            (Honey, 112, 78, 28., 8.),
            (Honey, 93, 30, 25., 7.5),
            (Honey, 96, 94, 23., 7.),
            (Rose, 71, 22, 22., 8.),
            (Rose, 90, 72, 15., 5.),
            (Rose, 52, 66, 13., 4.5),
            (Violet, 64, 100, 11., 3.5),
            (Honey, 80, 104, 12., 4.),
            (Violet, 24, 92, 14., 4.),
        ];
        let luck = self.room.luck;
        TREES.into_iter().enumerate().map(|(i, (hue, x, z, long, size))| {
            let dice = |n| luck.at(i as i32, n, 77);
            let shift = |n| (dice(n) * 7.) as i32 - 3;
            let grow = 0.9 + dice(2) * 0.2;
            Tree { hue, x: x + shift(0), z: z + shift(1), long: long * grow, size: size * grow }
        }).collect()
    }

    fn forest(&mut self) -> Vec<At> {
        let trees = match &mut self.plan {
            Some(plan) => plan.trees(&self.room),
            None => self.original_trees(),
        };
        let mut limbs = Vec::new();
        for (i, tree) in trees.into_iter().enumerate() {
            let hue = tree.hue;
            let (_, clouds) = self.room.tree(&tree, 20);
            if i == 0 {
                limbs = clouds;
            }
            self.crowns.push(Crown { hue, x: f64::from(tree.x) + 0.5, z: f64::from(tree.z) + 0.5, r: tree.size });
        }
        limbs
    }

    /// The first block below the roof that is not air, over a point.
    fn first(&self, [x, z]: [i32; 2]) -> i32 {
        let roof = (LAKE..SIZE[1]).rev().find(|&y| !self.room.get([x, y, z]).rock()).unwrap_or(LAKE);
        (LAKE..=roof).rev().find(|&y| !self.room.open([x, y, z])).unwrap_or(LAKE)
    }

    /// Opens a shaft over one of the clouds of the great tree. At noon the sun looks down it at the prism in the cloud.
    fn shaft(&mut self, clouds: &[At]) -> [i32; 2] {
        let hidden = |[x, y, z]: &At| self.first([*x, *z]) - y;
        let [x, y, z] = *clouds.iter().min_by_key(|cloud| hidden(cloud)).unwrap_or(&MIDDLE);
        for above in y + 3..SIZE[1] {
            for (a, b) in (-4..=4).flat_map(|a| (-4..=4).map(move |b| (a, b))) {
                let at = [x + a, above, z + b];
                let far = f64::from(a).hypot(f64::from(b));
                let rock = self.room.get(at).rock();
                // Twigs and drops of other trees keep out of the narrow beam in the middle.
                if far <= if rock || above > y + 14 { SHAFT_RADIUS } else { 1.5 } {
                    self.room.set(at, Air);
                }
            }
        }
        let top = (LAKE..=y + 2).rev().find(|&v| self.room.crystal([x, v, z])).unwrap_or(y);
        self.room.set([x, top, z], Prism);
        [x, z]
    }

    /// Three clear crystals on the shore that grew around something.
    fn tombs(&mut self) {
        let ore = [[1, 2, 1], [2, 2, 2], [1, 1, 2], [2, 3, 2], [2, 1, 1]].map(|at| (Diamond, at));
        // A spine with two pairs of ribs.
        let mut bones: Vec<_> = (1..=5).map(|x| (Bone(Axis::X), [x, 5, 3])).collect();
        for x in [2, 4] {
            bones.extend([2, 4].map(|z| (Bone(Axis::Z), [x, 5, z])));
            bones.extend([1, 5].into_iter().flat_map(|z| [4, 3, 2].map(|y| (Bone(Axis::Y), [x, y, z]))));
        }
        let stash = vec![(Barrel, [1, 0, 1]), (Barrel, [2, 0, 1]), (Barrel, [1, 1, 1]), (Gold, [2, 0, 2])];
        let mut tombs = [
            Tomb { hue: Hue::Violet, at: [31, 106], size: [4, 7, 4], inner: ore.to_vec() },
            Tomb { hue: Hue::Rose, at: [36, 106], size: [7, 8, 7], inner: bones },
            Tomb { hue: Hue::Honey, at: [46, 106], size: [4, 6, 4], inner: stash },
        ];
        if let Some(plan) = &self.plan {
            for (tomb, [x, z]) in tombs.iter_mut().zip(plan.finds) {
                tomb.at = [x - tomb.size[0] / 2, z - tomb.size[2] / 2];
            }
        }
        for Tomb { hue, at: [x, z], size: [w, h, l], inner } in tombs {
            let y = LAKE + 1;
            for (a, b) in (-2..w + 2).flat_map(|a| (-2..l + 2).map(move |b| (a, b))) {
                for c in 0..h + 4 {
                    let at = [x + a, y + c, z + b];
                    if !self.room.crystal(at) {
                        self.room.set(at, Air);
                    }
                }
                self.room.set([x + a, y - 1, z + b], Calcite);
            }
            for (a, b) in (0..w).flat_map(|a| (0..l).map(move |b| (a, b))) {
                // The end is cut at a slant.
                for c in 0..h - if hue == Hue::Rose { b >> 1 } else { a } {
                    self.room.set([x + a, y + c, z + b], Crystal(hue));
                }
            }
            for (tile, [a, c, b]) in inner {
                self.room.set([x + a, y + c, z + b], tile);
            }
            for [a, b] in [[-1, 0], [w, l - 1], [w, 0], [-1, l - 1], [1, l]] {
                if self.room.luck.at(x + a, 3, z + b) > 0.3 {
                    let big = self.room.luck.at(x + a, 4, z + b) > 0.5;
                    let what = if big { Growth::Cluster } else { Growth::Bud };
                    self.grown.push(([x + a, y, z + b], Small(what, hue, 0)));
                }
            }
        }
    }

    /// What drips from a tree grows on the floor below it.
    fn ground(&mut self) {
        let [w, _, l] = SIZE;
        let luck = self.room.luck;
        for (x, z) in (2..w - 2).flat_map(|x| (2..l - 2).map(move |z| (x, z))) {
            let Some(y) = (3..=24).rev().find(|&y| self.room.get([x, y, z]).rock()) else { continue };
            let [fx, fz] = [x, z].map(f64::from);
            // The path and the bay stay free.
            let clear = self.plan.as_ref().map_or_else(
                || z > 104 && ((fx - way(fz)).abs() < 3. || z < 122 && x > 26 && x < 54),
                |plan| plan.path(fx, fz) < 4. || plan.bay(fx, fz) < 7.,
            );
            if y < LAKE || clear || !self.room.open([x, y + 1, z]) {
                continue;
            }
            let crown = self.crowns.iter().find(|c| (fx - c.x).hypot(fz - c.z) < c.r + 1.5);
            let hue = crown.map_or_else(|| self.hue(x, z), |c| c.hue);
            let n = luck.at(x, 21, z);
            let patch = luck.noise([fx / 5., 2., fz / 5.], 22);
            // Nothing tall hides the lake from whoever comes in.
            let sight = x > 56 && x < 92 && z > 92 && z < 116;
            if y > LAKE && patch > 0.66 && n > 0.93 && !sight {
                // An upright crystal, two to six blocks tall.
                let tall = 2 + (luck.at(x, 22, z) * if crown.is_some() { 5. } else { 3. }) as i32;
                for i in 1..=tall {
                    self.room.put([x, y + i, z], Crystal(hue));
                }
                for [a, b] in [[1, 0], [0, 1], [-1, 0]] {
                    let less = (f64::from(tall) * luck.at(x + a, 23, z + b) * 0.8) as i32;
                    // It stands on the ground, however deep that is beside it.
                    let foot = (y - 3..=y).rev().find(|&v| !self.room.open([x + a, v, z + b])).unwrap_or(y);
                    for v in foot + 1..=y + less {
                        self.room.put([x + a, v, z + b], Crystal(hue));
                    }
                }
                self.grown.push(([x, y + tall + 1, z], Small(Growth::Cluster, hue, 0)));
            } else if patch > 0.56 && n > 0.72 || n > 0.97 {
                let what = if luck.at(x, 24, z) > 0.6 { Growth::Cluster } else { Growth::Bud };
                self.grown.push(([x, y + 1, z], Small(what, hue, 0)));
            }
        }
    }

    /// Crystals need something to grow on. What a later step took away falls.
    fn settle(&mut self) {
        for (at, tile) in std::mem::take(&mut self.grown) {
            self.room.put(at, tile);
        }
        let [w, h, l] = SIZE;
        for (x, y, z) in (0..w).flat_map(|x| (0..h).flat_map(move |y| (0..l).map(move |z| (x, y, z)))) {
            let Small(_, _, way) = self.room.get([x, y, z]) else { continue };
            let [a, b, c] = SIX[usize::from(way)];
            if !firm(self.room.get([x - a, y - b, z - c])) {
                self.room.set([x, y, z], Air);
            }
        }
    }
}

/// Whether a crystal can grow on it.
fn firm(tile: Tile) -> bool {
    !matches!(tile, Air | Water | Small(..))
}

impl Layout {
    /// The last halls that were drawn before the geodes.
    #[allow(dead_code)]
    pub fn new(seed: u64) -> Self {
        Self::build(seed, crate::place::Version::Current)
    }
    pub(super) fn build(seed: u64, version: crate::place::Version) -> Self {
        let luck = Luck((seed ^ seed >> 32) as i32);
        let plan = (version == crate::place::Version::Current).then(|| Plan::new(seed));
        let mut hall = Hall { plan, room: Room::new(SIZE, Stone, luck), crowns: Vec::new(), grown: Vec::new() };
        hall.carve();
        hall.paint();
        let clouds = hall.forest();
        let shaft = hall.shaft(&clouds);
        hall.tombs();
        if let Some(plan) = &hall.plan {
            let [x, z] = plan.center();
            hall.room.fallen(Hue::Rose, [x + 12, LAKE, z + 3], Axis::Z, 10, 2);
            hall.room.fallen(Hue::Honey, [x - 15, LAKE, z - 10], Axis::X, 7, 1);
            hall.room.fallen(Hue::Violet, [x - 9, LAKE, z + 17], Axis::X, 6, 1);
        } else {
            hall.room.fallen(Hue::Rose, [82, LAKE, 90], Axis::Z, 10, 2);
            hall.room.fallen(Hue::Honey, [90, LAKE + 1, 99], Axis::X, 7, 1);
            hall.room.fallen(Hue::Violet, [49, LAKE + 1, 101], Axis::X, 6, 1);
        }
        hall.ground();
        hall.room.fringe();
        // Twigs and new crystal drops may not interrupt the noon beam.
        if hall.plan.is_some() {
            let [x, z] = shaft;
            for y in (LAKE..SIZE[1]).rev() {
                if hall.room.get([x, y, z]) == Prism {
                    break;
                }
                hall.room.set([x, y, z], Air);
            }
        }
        hall.settle();
        Self::kept(hall.room, shaft)
    }

    /// Floods the lake and forgets the rock that is far from the hall.
    fn kept(room: Room, shaft: [i32; 2]) -> Self {
        let tiles = Tile::every();
        let numbers: BTreeMap<_, _> = tiles.iter().enumerate().map(|(i, t)| (format!("{t:?}"), i as u8)).collect();
        let number = |tile: Tile| numbers[&format!("{tile:?}")];
        let mut known = std::collections::HashMap::new();
        let [w, h, l] = SIZE;
        let mut cells = vec![OUTSIDE; (w * h * l) as usize];
        let mut edge = Vec::new();
        for (y, z, x) in (0..h).flat_map(|y| (0..l).flat_map(move |z| (0..w).map(move |x| (y, z, x)))) {
            let at = [x, y, z];
            let tile = match room.get(at) {
                Air if y <= LAKE => Water,
                tile => tile,
            };
            if !tile.rock() {
                cells[room.index(at).unwrap()] = *known.entry(tile).or_insert_with(|| number(tile));
                edge.push(at);
            }
        }
        for _ in 0..SHELL {
            let mut next = Vec::new();
            for at in edge {
                for side in SIX {
                    let at: At = std::array::from_fn(|i| at[i] + side[i]);
                    let Some(i) = room.index(at) else { continue };
                    if cells[i] == OUTSIDE {
                        let tile = room.get(at);
                        cells[i] = *known.entry(tile).or_insert_with(|| number(tile));
                        next.push(at);
                    }
                }
            }
            edge = next;
        }
        let mut kindling = Kindling::default();
        for (y, z, x) in (0..h).flat_map(|y| (0..l).flat_map(move |z| (0..w).map(move |x| (y, z, x)))) {
            // Deep inside a crown the light would be lost.
            let open = |side: At| matches!(room.get([x + side[0], y + side[1], z + side[2]]), Air | Small(..));
            let at = [x, y, z];
            if SIX.into_iter().any(open)
                && let Some(lit) = kindling.light(at, room.get(at))
            {
                cells[room.index(at).unwrap()] = *known.entry(lit).or_insert_with(|| number(lit));
            }
        }
        Self { cells, tiles, luck: room.luck, shaft }
    }

    /// `None` is the world outside, which stays as it is.
    pub fn tile(&self, [x, y, z]: At) -> Option<Tile> {
        let [w, h, l] = SIZE;
        if (h - 3..=SHAFT_TOP).contains(&y) {
            return self.shaft_tile([x, y, z]);
        }
        if !(0..w).contains(&x) || !(0..h).contains(&y) || !(0..l).contains(&z) {
            return None;
        }
        let cell = self.cells[((y * l + z) * w + x) as usize];
        self.tiles.get(usize::from(cell)).copied()
    }
    /// The walls of the shaft carry crystals up to the grass, so that it gives itself away at night.
    fn shaft_tile(&self, [x, y, z]: At) -> Option<Tile> {
        let [a, b] = [x - self.shaft[0], z - self.shaft[1]];
        let wall = |a: i32, b: i32| {
            let far = f64::from(a).hypot(f64::from(b));
            (far > SHAFT_RADIUS).then(|| {
                let [fx, fy, fz] = at_floor([a, y, b]);
                match self.luck.noise([fx / 3., fy / 5., fz / 3.], 31) {
                    n if n > 0.66 => Crystal(if y % 23 < 9 { Hue::Rose } else { Hue::Violet }),
                    n if n < 0.36 => Calcite,
                    _ => Stone,
                }
            })
        };
        if f64::from(a).hypot(f64::from(b)) > SHAFT_WALL {
            return None;
        }
        if let Some(wall) = wall(a, b) {
            return Some(wall);
        }
        if self.luck.at(a, y, b) < 0.4 {
            for (way, side) in SIX.iter().enumerate().skip(2) {
                if let Some(Crystal(hue)) = wall(a - side[0], b - side[2]) {
                    let what = if self.luck.at(b, y, a) < 0.5 { Growth::Cluster } else { Growth::Bud };
                    let small = if y % 4 == 0 { LitSmall } else { Small };
                    return Some(small(what, hue, way as u8));
                }
            }
        }
        Some(Air)
    }

    /// Every column of the hall and of the shaft with its lowest and its highest block.
    pub fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        let [w, h, l] = SIZE;
        let mut all = Vec::new();
        for (z, x) in (0..l).flat_map(|z| (0..w).map(move |x| (z, x))) {
            let known = |y: &i32| self.tile([x, *y, z]).is_some();
            let Some(low) = (0..h).find(known) else { continue };
            let inside = (0..h - 3).rev().find(known).unwrap_or(low);
            let high = if self.tile([x, SHAFT_TOP, z]).is_some() { SHAFT_TOP } else { inside };
            all.push(([x, z], [low, high]));
        }
        all
    }

    /// Rock that holds nothing up and holds no water back. A cave of the world may break through it.
    pub fn loose(&self, at: At) -> bool {
        let tile = |at| self.tile(at).unwrap_or(Stone);
        let beside = |side: At| tile(std::array::from_fn(|i| at[i] + side[i]));
        at[1] > LAKE + 1
            && tile(at).rock()
            && SIX.into_iter().all(|side| beside(side).rock() || beside(side) == Air)
    }
}

/// Whether light falls straight down on a block.
#[cfg(test)]
fn sunlit(layout: &Layout, [x, y, z]: At) -> bool {
    (y + 1..=SHAFT_TOP).all(|y| layout.tile([x, y, z]) == Some(Air))
}

#[cfg(test)]
mod tests {
    use super::super::room::HUES;
    use super::*;

    const SEEDS: [u64; 8] = [0, 5, 77, u64::MAX / 3, 104, 815, 12345678, 332119];
    fn halls() -> impl Iterator<Item = &'static Layout> {
        static HALLS: std::sync::LazyLock<Vec<Layout>> = std::sync::LazyLock::new(|| {
            SEEDS.into_iter().map(Layout::new).collect()
        });
        HALLS.iter()
    }
    fn every(layout: &Layout) -> impl Iterator<Item = (At, Tile)> {
        let [w, _, l] = SIZE;
        (0..=SHAFT_TOP)
            .flat_map(move |y| (0..l).flat_map(move |z| (0..w).map(move |x| [x, y, z])))
            .filter_map(|at| layout.tile(at).map(|tile| (at, tile)))
    }

    #[test]
    fn new_basins_have_different_trees_shores_and_reachable_finds() {
        use std::collections::HashSet;
        let mut shafts = HashSet::new();
        let mut shores = HashSet::new();
        let mut finds = HashSet::new();
        let mut doors = HashSet::new();
        for (seed, layout) in SEEDS.into_iter().zip(halls()) {
            let plan = Plan::new(seed);
            shafts.insert(layout.shaft);
            finds.insert(plan.finds);
            let across = |z| (4..SIZE[0] - 4).filter(move |&x| layout.tile([x, LAKE, z]) == Some(Water));
            shores.insert([45, 70, 95].map(|z| across(z).count()));
            let free = |x, z| (1..=2).all(|dy| matches!(
                layout.tile([x, LAKE + dy, z]), Some(Air | Small(..) | LitSmall(..))
            ));
            // Walk the level spits and swim across the lake.
            let mut seen = HashSet::new();
            let mut todo = vec![plan.center()];
            while let Some([x, z]) = todo.pop() {
                if !seen.insert([x, z]) { continue; }
                for [a, _, b] in &SIX[2..] {
                    if free(x + a, z + b) {
                        todo.push([x + a, z + b]);
                    }
                }
            }
            for [x, z] in plan.finds {
                assert!(seen.iter().any(|[a, b]| (x - a).abs().max((z - b).abs()) < 6), "{seed} at {x},{z}");
            }
            let entries: Vec<_> = (4..SIZE[0] - 4).filter(|x| seen.contains(&[*x, 154])).collect();
            assert!(!entries.is_empty(), "{seed} has no entrance");
            doors.insert(entries);
        }
        assert!([shafts.len(), shores.len(), finds.len(), doors.len()].into_iter().all(|n| n > 4));
        assert!(Layout::new(77).cells == halls().nth(2).unwrap().cells);
    }

    #[test]
    fn the_noon_sun_reaches_the_prism() {
        for layout in halls() {
            let prisms: Vec<_> = every(layout).filter(|(_, t)| *t == Prism).map(|(at, _)| at).collect();
            assert_eq!(prisms.len(), 1);
            assert_eq!([prisms[0][0], prisms[0][2]], layout.shaft);
            assert!(sunlit(layout, prisms[0]), "{:?}", prisms[0]);
        }
    }

    #[test]
    fn crystals_grow_on_something() {
        for layout in halls() {
            for (at, tile) in every(layout) {
                if let Small(_, _, way) = tile.dark() {
                    let side = SIX[usize::from(way)];
                    let from = layout.tile(std::array::from_fn(|i| at[i] - side[i]));
                    assert!(from.is_some_and(firm), "{at:?} {tile:?} on {from:?}");
                }
            }
        }
    }

    #[test]
    fn nothing_leaks() {
        for layout in halls() {
            for (at, tile) in every(layout) {
                if tile == Water {
                    for side in SIX.into_iter().filter(|side| side[1] <= 0) {
                        let next = layout.tile(std::array::from_fn(|i| at[i] + side[i]));
                        assert!(next.is_some_and(|t| t != Air), "{at:?} flows into {next:?}");
                    }
                }
                // The world outside may hold water or lava, so the hall never touches it.
                if tile == Air && at[1] < SIZE[1] - 3 {
                    for side in SIX {
                        assert!(layout.tile(std::array::from_fn(|i| at[i] + side[i])).is_some(), "{at:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_cave_has_all_it_needs() {
        for layout in halls() {
            let count = |wanted: Tile| every(layout).filter(|(_, tile)| tile.dark() == wanted).count();
            assert!(HUES.into_iter().all(|hue| count(Crystal(hue)) > 1000));
            assert_eq!([count(Diamond), count(Barrel), count(Gold)], [5, 3, 1]);
            assert!(count(Water) > 5000);
        }
    }

    #[test]
    fn shaders_can_take_all_the_lamps() {
        for layout in halls() {
            let lamps: Vec<_> = every(layout).filter(|(_, tile)| tile.dark() != *tile).map(|(at, _)| at).collect();
            // Horizon lists 1024 around the camera, up to 64 blocks away.
            assert!((300..1024).contains(&lamps.len()), "{}", lamps.len());
        }
    }
}
