//! Draws one Mushroom Hall from a seed: a high cave under giant mushrooms with a fairy ring in the middle, a cliff with
//! stairs of shelf mushrooms in the west and a dark den full of mold in the east. Nothing here knows about the game.
use std::ops::Range;
use crate::place::Version;
mod plan;
use plan::Plan;

pub const X: Range<i32> = -14..94;
pub const Y: Range<i32> = 0..44;
pub const Z: Range<i32> = -12..92;
type At = [i32; 3];

/// North, east, south and west, the order of the bits in a tile.
pub const SIDES: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];
const EAST: u8 = 1;
/// The bit of a film under a ceiling.
pub const UP: u8 = 16;

/// Coordinates of unversioned halls, kept for starts already saved.
const RING: At = [39, 9, 38];
const RING_WIDE: f64 = 6.;
const DEN: [i32; 2] = [63, 33];
const DEN_WIDE: f64 = 12.;
/// The first open block in front of the cliff, the first one above it, and the z of the lowest step.
const CLIFF: i32 = 15;
const LEDGE: i32 = 19;
const FOOT: i32 = 54;

/// Light in which mold can't grow any more, and light that kills it.
pub const DIM: i32 = 2;
pub const LIT: i32 = 7;
/// Small mushrooms that glow have so many blocks between them. A heap of them would light no more ground, and shaders take
/// only so many lamps from one place.
const SPARSE: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Air,
    /// Plain rock. The world's own rock and ores may stay in its place.
    Stone,
    Tuff,
    Cobble,
    Basalt,
    Mycelium,
    Podzol,
    Dirt,
    Coarse,
    Rooted,
    Stem,
    /// Hats of the game's own mushrooms. The bits are the sides with skin, the others show pores.
    Red(u8),
    Brown(u8),
    /// What those hats show from below.
    RedGills(Way),
    BrownGills(Way),
    Inkcap,
    /// The edge of an inkcap. The bits are the sides with melting skin, the others show gills. With none of them it is the
    /// roof below the hat.
    Hem(u8, Way),
    /// These two shine where they are lit.
    Chanterelle(bool, Way),
    Lamp,
    Gills(bool, Way),
    Small(Small),
    /// On a wall. The number is the side it looks to.
    Wall(Wall, u8),
    Hyphae,
    /// How old it is, and what is on its four sides: 0 for no mold, 1 for younger mold, 2 for a wall or mold as old.
    Mold(u8, [u8; 4]),
    /// Mold on walls and ceilings. The bits are the sides it lies on.
    Film(u8),
}
/// Where the gills below a hat run: along x or along z, away from the stem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    X,
    Z,
}
impl Way {
    fn from(a: i32, b: i32) -> Self {
        if a.abs() > b.abs() { Self::X } else { Self::Z }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Small {
    Red,
    Brown,
    Crimson,
    Warped,
    Chanterelle,
    Inkcap,
    Coral,
    Glowcaps,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wall {
    /// The game's shelf mushrooms, small and big.
    Shelf,
    BigShelf,
    Mane,
    Oyster,
}
use Tile::*;

impl Small {
    pub const ALL: [Self; 8] =
        [Self::Red, Self::Brown, Self::Crimson, Self::Warped, Self::Chanterelle, Self::Inkcap, Self::Coral, Self::Glowcaps];
}
impl Tile {
    /// One of every block, for a list of their names.
    pub fn every() -> impl Iterator<Item = Self> {
        [Air, Stone, Tuff, Cobble, Basalt, Mycelium, Podzol, Dirt, Coarse, Rooted, Stem, Red(0), Brown(0), RedGills(Way::X), BrownGills(Way::X)]
            .into_iter()
            .chain([Inkcap, Hem(0, Way::X), Chanterelle(true, Way::X), Lamp, Gills(true, Way::X), Hyphae, Mold(0, [0; 4]), Film(0)])
            .chain(Small::ALL.map(Small))
            .chain([Wall::Shelf, Wall::Mane, Wall::Oyster].map(|w| Wall(w, 0)))
    }
    pub fn plain(self) -> bool {
        matches!(self, Stone | Tuff)
    }
    pub fn rock(self) -> bool {
        self.plain() || self.soil() || matches!(self, Cobble | Basalt)
    }
    pub fn soil(self) -> bool {
        matches!(self, Mycelium | Podzol | Dirt | Coarse | Rooted)
    }
    fn giant(self) -> bool {
        matches!(self, Stem | Red(_) | Brown(_) | RedGills(_) | BrownGills(_) | Inkcap | Hem(..) | Chanterelle(..) | Lamp | Gills(..))
    }
    pub fn solid(self) -> bool {
        self.rock() || self.giant()
    }
    fn shines(self) -> i32 {
        match self {
            Gills(true, _) => 14,
            Small(Small::Glowcaps) => 8,
            Chanterelle(true, _) => 7,
            Small(Small::Chanterelle) => 5,
            _ => 0,
        }
    }
}

/// Numbers that depend on a place and on the seed.
#[derive(Clone, Copy)]
struct Noise(i32);

impl Noise {
    fn at(self, x: i32, y: i32, z: i32) -> f64 {
        let h = x.wrapping_mul(374761393)
            ^ y.wrapping_mul(668265263)
            ^ z.wrapping_mul(1274126177)
            ^ self.0.wrapping_mul(1103515245);
        let h = (h ^ (h as u32 >> 13) as i32).wrapping_mul(1274126177);
        let h = (h ^ (h as u32 >> 15) as i32).wrapping_mul(1540483477);
        f64::from((h ^ (h as u32 >> 16) as i32) as u32) / 4294967296.
    }
    /// Smooth bumps between 0 and 1 that are about one unit wide. Every `kind` has its own.
    fn bumps(self, at: [f64; 3], kind: i32) -> f64 {
        let cell = at.map(|v| v.floor());
        let [a, b, c] = [0, 1, 2].map(|i| {
            let t = at[i] - cell[i];
            t * t * (3. - 2. * t)
        });
        let [x, y, z] = cell.map(|v| v as i32);
        (0..8)
            .map(|n| {
                let part = |bit: i32, t: f64| if n & bit == 0 { 1. - t } else { t };
                let corner = self.at(x + (n & 1) + kind * 577, y + (n >> 1 & 1), z + (n >> 2));
                corner * part(1, a) * part(2, b) * part(4, c)
            })
            .sum()
    }
    fn wide(self, [x, y, z]: At, [w, h]: [f64; 2], kind: i32) -> f64 {
        self.bumps([f64::from(x) / w, f64::from(y) / h, f64::from(z) / w], kind)
    }
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn away(x: i32, z: i32, [a, b]: [i32; 2]) -> f64 {
    f64::from(x - a).hypot(f64::from(z - b))
}
fn next([x, y, z]: At, side: usize) -> At {
    [x + SIDES[side][0], y, z + SIDES[side][1]]
}
fn near([x, y, z]: At) -> [At; 6] {
    [[x, y + 1, z], [x, y - 1, z], [x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]
}

/// Tunnels out of the hall: x, z and the height of their floor.
const WAYS: [&[[f64; 3]]; 3] = [
    &[[42., 60., 9.], [44., 70., 12.], [39., 80., 15.], [43., 90., 14.]],
    &[[24., 14., 9.], [12., 6., 11.], [0., 4., 9.], [-12., -4., 7.]],
    &[[66., 18., 9.], [78., 12., 11.], [92., 15., 13.]],
];
const WAY_WIDE: f64 = 4.4;
/// The gallery of mold: a blind tunnel behind the den that winds down to a chamber. No light grows in it.
const GALLERY: [[f64; 3]; 5] = [[70., 33., 5.], [80., 35., 4.], [86., 44., 3.5], [82., 55., 4.], [80., 66., 4.]];
const GALLERY_WIDE: f64 = 2.9;
/// The first open block in the middle of the chamber.
const CHAMBER: At = [80, 4, 70];
const CHAMBER_WIDE: f64 = 7.;

/// How far a column is from a line of points, and the height of the line there.
fn along(points: &[[f64; 3]], x: i32, z: i32) -> (f64, f64) {
    let (fx, fz) = (f64::from(x), f64::from(z));
    points
        .windows(2)
        .map(|pair| {
            let [[a, b, low], [to_a, to_b, high]] = [pair[0], pair[1]];
            let (u, v) = (to_a - a, to_b - b);
            let t = (((fx - a) * u + (fz - b) * v) / (u * u + v * v)).clamp(0., 1.);
            ((fx - a - t * u).hypot(fz - b - t * v), low + (high - low) * t)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
}

/// The path from the big tunnel through the ring to the back of the hall, and from there to the den.
fn path(x: i32, z: i32) -> f64 {
    let (fx, fz) = (f64::from(x), f64::from(z));
    let middle = if z > RING[2] {
        39. + ((fz - 38.) * 0.14).sin() * 4.
    } else {
        39. - (fz - 38.) * 0.25 + (fz * 0.3).sin() * 1.5
    };
    let main = if (14..=62).contains(&z) { (fx - middle).abs() } else { 99. };
    let side = if (31..44).contains(&z) && x > 44 { (fz - 38. + (fx - 44.) * 0.18).abs() } else { 99. };
    main.min(side)
}

pub(super) fn ring(seed: u64, version: Version) -> At {
    Plan::new(seed, version).ring
}

pub(super) fn probes(seed: u64) -> Vec<At> {
    let plan = Plan::new(seed, Version::Current);
    let mut probes = vec![
        [40, 12, 37], plan.ring, [plan.cliff + 1, 13, plan.foot],
        [plan.den[0], 8, plan.den[1]], plan.chamber, [plan.cliff, 21, plan.foot - 18],
    ];
    for way in &plan.ways {
        let [x, z, h] = way[1].map(|n| n as i32);
        probes.push([x, h + 1, z]);
    }
    probes
}

pub struct Layout(Vec<Option<Tile>>);

impl Layout {
    pub fn new(seed: u64) -> Self {
        Self::build(seed, crate::place::Version::Current)
    }
    pub(super) fn build(seed: u64, version: crate::place::Version) -> Self {
        let size = X.len() * Y.len() * Z.len();
        let mut draft = Draft {
            plan: Plan::new(seed, version),
            noise: Noise((seed ^ (seed >> 32)) as i32),
            hall: Self(vec![None; size]),
            light: Vec::new(),
        };
        draft.carve();
        draft.giants();
        draft.ring();
        draft.plants();
        draft.kindle();
        draft.shine();
        draft.rot();
        draft.knit();
        draft.walls();
        draft.hall
    }
    fn slot([x, y, z]: At) -> Option<usize> {
        (X.contains(&x) && Y.contains(&y) && Z.contains(&z)).then(|| {
            (((z - Z.start) as usize * X.len()) + (x - X.start) as usize) * Y.len() + (y - Y.start) as usize
        })
    }
    /// `None` is the world outside, which stays as it is.
    pub fn tile(&self, at: At) -> Option<Tile> {
        self.0[Self::slot(at)?]
    }
    fn set(&mut self, at: At, tile: Tile) {
        if let Some(slot) = Self::slot(at) {
            self.0[slot] = Some(tile);
        }
    }
    fn is(&self, at: At, tile: Tile) -> bool {
        self.tile(at) == Some(tile)
    }
    fn rock(&self, at: At) -> bool {
        self.tile(at).is_none_or(Tile::rock)
    }
    /// Every column of the hall with its lowest and its highest block.
    pub fn outline(&self) -> impl Iterator<Item = ([i32; 2], [i32; 2])> {
        Z.flat_map(|z| X.map(move |x| [x, z])).filter_map(|[x, z]| {
            let mut own = Y.filter(|y| self.tile([x, *y, z]).is_some());
            let low = own.next()?;
            Some(([x, z], [low, own.next_back().unwrap_or(low)]))
        })
    }
    /// Rock that holds nothing up. A cave of the world may break through it.
    pub fn loose(&self, at @ [x, y, z]: At) -> bool {
        self.rock(at)
            && (1..=2).all(|up| self.rock([x, y + up, z]))
            && near(at).into_iter().all(|n| self.rock(n) || self.is(n, Air))
    }
}

/// A hall that is still being drawn.
struct Draft {
    plan: Plan,
    noise: Noise,
    hall: Layout,
    light: Vec<i32>,
}

impl Draft {
    /// The height of the ground, not yet in whole blocks.
    fn floor(&self, x: i32, z: i32) -> f64 {
        if !self.plan.original && away(x, z, [self.plan.ring[0], self.plan.ring[2]]) < 7.5 {
            return 8.;
        }
        let hill = 8. + (self.noise.wide([x, 0, z], [9., 1.], 2) - 0.45) * 7.;
        let level = f64::from(self.plan.ring[1] - 1);
        let mut y = level + (hill - level) * ease((away(x, z, [self.plan.ring[0], self.plan.ring[2]]) - 7.) / 7.);
        y += (5. - y) * ease((DEN_WIDE + 2. - away(x, z, self.plan.den)) / 7.);
        // Level ground at the foot of the cliff.
        let foot = ease((f64::from(self.plan.cliff + 9 - x)) / 5.);
        y += (level - y) * foot;
        // The tunnels bring their own floor.
        let (far, low) = self.plan.way(x, z);
        let out = ease((f64::from(x - 40).hypot(f64::from(z - 37)) - 31.) / 5.);
        y += (low - 1. - y) * out * ease((WAY_WIDE + 3. - far) / 3.);
        let (_, low) = along(&self.plan.gallery, x, z);
        let out = if self.plan.original { out } else { 1. };
        y + (low - 1. - y) * out * ease((GALLERY_WIDE + 3. - self.plan.gallery(x, z)) / 3.)
    }

    fn open(&self, [x, y, z]: At, floor: f64) -> bool {
        let n = self.noise.wide([x, y, z], [7., 6.], 0) - 0.5
            + 0.45 * (self.noise.wide([x, y, z], [2.8, 2.6], 1) - 0.5);
        let [fx, fy, fz] = [x, y, z].map(f64::from);
        if fy <= floor + 0.5 {
            return false;
        }
        let stairs = (self.plan.step(self.plan.foot - 18) - LEDGE..=3).contains(&(y - self.plan.step(z))) && (self.plan.foot - 20..=self.plan.foot + 2).contains(&z);
        if stairs && y <= LEDGE + 3 && (self.plan.cliff - 4..self.plan.cliff + 4).contains(&x) {
            return x >= self.plan.cliff || y >= LEDGE;
        }
        if !self.plan.original && (self.plan.foot - 22..=self.plan.foot + 3).contains(&z)
            && (self.plan.cliff - 6..=self.plan.cliff + 5).contains(&x) && y < LEDGE + 4
        {
            return x >= self.plan.cliff || y >= LEDGE;
        }
        if fx < f64::from(self.plan.cliff) + n * 1.5 && y < LEDGE && (15..60).contains(&z) {
            return false;
        }
        let hall = if self.plan.original {
            ((fx - 40.) / 36.).powi(2) + ((fy - 7.) / 29.).powi(2) + ((fz - 37.) / 34.).powi(2)
        } else {
            self.plan.dome(fx, fz) + ((fy - 7.) / 29.).powi(2)
        };
        let (far, low) = self.plan.way(x, z);
        let part = 1. - (far / (WAY_WIDE + n * 2.2)).powi(2);
        let (far, down) = along(&self.plan.gallery, x, z);
        let blind = 1. - (far / (GALLERY_WIDE + n * 1.6)).powi(2);
        let chamber = away(x, z, [self.plan.chamber[0], self.plan.chamber[2]]).hypot((fy - f64::from(self.plan.chamber[1])) * 1.1) / CHAMBER_WIDE;
        hall + n * 0.42 < 1.
            || part > 0. && fy < low + 1. + 5.5 * part.sqrt()
            || blind > 0. && fy < down + 0.8 + 3.6 * blind.sqrt()
            || chamber + n * 0.35 < 1.
    }

    fn carve(&mut self) {
        let mut open = vec![false; self.hall.0.len()];
        for (x, z) in Z.flat_map(|z| X.map(move |x| (x, z))) {
            let floor = self.floor(x, z);
            // The outermost blocks stay closed, so that every cave has its walls.
            if x < X.start + 2 || x >= X.end - 2 || z < Z.start + 2 || z >= Z.end - 2 {
                continue;
            }
            for y in Y.start + 3..Y.end - 3 {
                open[Layout::slot([x, y, z]).unwrap()] = self.open([x, y, z], floor);
            }
        }
        let free = |at: At| Layout::slot(at).is_some_and(|slot| open[slot]);
        for (x, z) in Z.flat_map(|z| X.map(move |x| (x, z))) {
            for y in Y {
                let at = [x, y, z];
                if free(at) {
                    self.hall.set(at, Air);
                } else if (-2..=2).any(|a: i32| {
                    (-2..=2).any(|b: i32| (-2..=2).any(|c: i32| a.abs() + b.abs() + c.abs() < 4 && free([x + a, y + b, z + c])))
                }) {
                    self.hall.set(at, self.stone(at, free([x, y + 1, z]), (2..4).any(|up| free([x, y + up, z]))));
                }
            }
        }
    }

    /// Rock or soil, depending on what lies above.
    fn stone(&self, at @ [x, y, z]: At, top: bool, below: bool) -> Tile {
        if y < 26 && top {
            // Soils mix where they meet.
            let mix = self.noise.at(x, 5, z) - 0.5;
            return if self.plan.path(x, z) + (self.noise.wide([x, 3, z], [3., 1.], 8) - 0.5) * 2.2 + mix < 1.1 && y < LEDGE - 1 {
                if self.noise.at(x, 2, z) > 0.45 { Coarse } else { Rooted }
            } else if self.noise.wide(at, [5., 5.], 9) + mix * 0.14 > 0.76 {
                Podzol
            } else {
                Mycelium
            };
        }
        if y < 26 && below {
            return if self.noise.at(x, y, z) > 0.75 { Rooted } else { Dirt };
        }
        let n = self.noise.wide(at, [6., 4.], 3);
        match n {
            n if n > 0.66 => Tuff,
            n if n < 0.3 => Cobble,
            _ if self.noise.wide(at, [4., 5.], 7) > 0.72 => Basalt,
            _ => Stone,
        }
    }

    /// The first open block above the ground of a column. Ledges higher than `from` don't count.
    fn ground(&self, x: i32, z: i32, from: i32) -> Option<i32> {
        let mut y = (Y.start..=from).rev().find(|y| self.hall.is([x, *y, z], Air))?;
        while !self.hall.tile([x, y, z])?.rock() {
            y -= 1;
        }
        Some(y + 1)
    }

    /* ---------------------------------------------------------- giants */

    fn stem(&mut self, [x, y, z]: At, tall: i32, wide: i32) {
        for up in 0..=tall {
            for a in -wide..=wide {
                for b in -wide..=wide {
                    let at = [x + a, y + up, z + b];
                    if (a.abs() + b.abs() < 2 || up < 1) && self.hall.is(at, Air) {
                        self.hall.set(at, Stem);
                    }
                }
            }
        }
        // Soil under a mushroom is dirt. No stem stands in the air.
        for a in -wide..=wide {
            for b in -wide..=wide {
                if self.hall.is([x + a, y, z + b], Stem) {
                    for down in 1..4 {
                        let at = [x + a, y - down, z + b];
                        if self.hall.is(at, Air) {
                            self.hall.set(at, Stem);
                        } else if self.hall.tile(at).is_some_and(Tile::soil) {
                            self.hall.set(at, Dirt);
                        }
                    }
                }
            }
        }
    }
    /// Part of a hat. The sides that look to the stem show the inside.
    fn skin(&mut self, at @ [x, _, z]: At, [cx, cz]: [i32; 2], kind: fn(u8) -> Tile) {
        if self.hall.is(at, Air) {
            let out = |side: usize| (x - cx) * SIDES[side][0] + (z - cz) * SIDES[side][1] >= 0;
            let bits = (0..4).filter(|side| out(*side)).map(|side| 1 << side).sum();
            let tile = match kind(bits) {
                Hem(bits, _) => Hem(bits, Way::from(x - cx, z - cz)),
                tile => tile,
            };
            self.hall.set(at, tile);
        }
    }
    /// `rows` are radii from the bottom of a hat up. A row is hollow where the next one covers it.
    fn dome(&mut self, [cx, y, cz]: At, rows: &[f64], kind: impl Fn(usize) -> fn(u8) -> Tile) {
        for (i, r) in rows.iter().enumerate() {
            let cover = rows.get(i + 1).copied();
            let wide = r.ceil() as i32;
            for a in -wide..=wide {
                for b in -wide..=wide {
                    let far = f64::from(a).hypot(f64::from(b));
                    if far <= r + 0.3 && cover.is_none_or(|cover| far > cover - 0.8) {
                        self.skin([cx + a, y + i as i32, cz + b], [cx, cz], kind(i));
                    }
                }
            }
        }
    }

    /// What a hat shows from below: gills that run away from the stem.
    fn gills(&mut self, [cx, y, cz]: At, wide: f64, kind: impl Fn(Way) -> Tile) {
        let r = wide as i32;
        for (a, b) in (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))) {
            let at = [cx + a, y, cz + b];
            if f64::from(a).hypot(f64::from(b)) <= wide && matches!(self.hall.tile(at), Some(Air | Lamp | Inkcap | Red(_))) {
                self.hall.set(at, kind(Way::from(a, b)));
            }
        }
    }

    fn giants(&mut self) {
        let spots = if self.plan.original { self.original_giants() } else { self.spots() };
        for (kind, x, z, tall, size) in spots {
            self.giant(kind, x, z, tall, size);
        }
    }

    fn spots(&self) -> Vec<(char, i32, i32, i32, f64)> {
        let mut spots = Vec::new();
        // Rejection sampling under the actual roof. Keep the route up
        // the shelf, the ring and the dark gallery free of stems.
        let mut kinds = ['r', 'i', 'b', 'k', 'g', 'i', 'g'].into_iter().cycle();
        let wanted = 16 + (self.noise.at(0, 12, 73) * 7.) as usize;
        for i in 0..1100 {
            let roll = |n| self.noise.at(i, n, 73);
            let x = 14 + (roll(0) * 56.) as i32;
            let z = 4 + (roll(1) * 67.) as i32;
            if x < self.plan.cliff + 9 || self.plan.path(x, z) < 3.
                || away(x, z, [self.plan.ring[0], self.plan.ring[2]]) < 9.
                || away(x, z, self.plan.den) < 11. || self.plan.gallery(x, z) < 8.
                || spots.iter().any(|&(_, a, b, _, _)| away(x, z, [a, b]) < 8.) {
                continue;
            }
            let Some(y) = self.ground(x, z, LEDGE) else { continue };
            if !(y..y + 15).all(|h| self.hall.is([x, h, z], Air)) {
                continue;
            }
            let kind = kinds.next().unwrap();
            let (tall, size) = match kind {
                'b' => (10, 5. + roll(3) * 2.),
                'g' => (7, 3. + roll(3) * 1.4),
                'i' => (14, 0.95 + roll(3) * 0.25),
                _ => (10, 0.88 + roll(3) * 0.24),
            };
            spots.push((kind, x, z, tall + (5. * roll(2)) as i32, size));
            if spots.len() == wanted { break; }
        }
        spots
    }

    /// Only for pieces of halls started before the procedural layout.
    fn original_giants(&self) -> Vec<(char, i32, i32, i32, f64)> {
        let mut spots: Vec<(char, i32, i32, i32, f64)> = vec![
            ('r', 27, 42, 14, 1.12),
            ('k', 54, 47, 11, 1.),
            ('r', 56, 14, 11, 1.),
            ('b', 26, 21, 12, 7.),
            ('i', 39, 13, 20, 1.2),
            ('r', 66, 54, 9, 0.8),
            ('b', 53, 26, 9, 5.),
            ('b', 25, 57, 8, 5.),
            ('i', 46, 10, 15, 1.),
            ('i', 32, 9, 12, 0.85),
            ('i', 21, 30, 13, 0.9),
            ('k', 31, 51, 7, 0.62),
            ('g', 30, 31, 10, 4.),
            ('g', 47, 31, 7, 3.),
            ('g', 39, 23, 12, 4.),
            ('g', 50, 60, 8, 3.),
            ('g', 20, 48, 6, 3.),
            ('g', 26, 12, 8, 3.),
        ];
        // The big ones trade places, and every one moves a little.
        for (i, j) in [(0, 1), (2, 3), (3, 4), (5, 6), (6, 7)] {
            if self.noise.at(i, j, 71) > 0.5 {
                let (a, b) = (spots[i as usize], spots[j as usize]);
                spots[i as usize] = (b.0, a.1, a.2, b.3, b.4);
                spots[j as usize] = (a.0, b.1, b.2, a.3, a.4);
            }
        }
        (0..).zip(spots).map(|(i, (kind, x, z, tall, size))| {
            let roll = |n: i32, k: i32| (self.noise.at(i, k, 72) * f64::from(2 * n + 1)) as i32 - n;
            (kind, x + roll(1, 0), z + roll(1, 1), tall + roll(1, 2), size)
        }).collect()
    }

    fn giant(&mut self, kind: char, x: i32, z: i32, tall: i32, size: f64) {
        let Some(y) = self.ground(x, z, LEDGE) else { return };
        let roof = (y..Y.end).find(|y| self.hall.rock([x, *y, z])).unwrap_or(Y.end);
        // How far the hat reaches above the stem.
        let above = match kind {
            'r' => 4,
            'k' => 0,
            'g' => 5,
            _ => 3,
        };
        let tall = tall.min(roof - y - above - 2);
        if tall < 5 {
            return;
        }
        match kind {
            'r' => {
                self.stem([x, y, z], tall, i32::from(size > 1.));
                let rows = [5.4, 5.8, 5.4, 4.5, 3.].map(|r| r * size);
                // The lowest row is a rim with skin all around, and gills close the hat above it.
                self.dome([x, y + tall - 2, z], &rows, |row| if row == 0 { |_| Red(15) } else { Red });
                self.gills([x, y + tall - 1, z], rows[1] - 0.8, RedGills);
            }
            'b' => {
                self.stem([x, y, z], tall, i32::from(size > 6.));
                self.dome([x, y + tall, z], &[size, size - 1.6], |_| Brown);
                // Its edge hangs down here and there.
                let wide = size.ceil() as i32;
                for (a, b) in (-wide..=wide).flat_map(|a| (-wide..=wide).map(move |b| (a, b))) {
                    let far = f64::from(a).hypot(f64::from(b));
                    if far <= size + 0.2 && far > size - 1. && self.noise.at(x + a, 1, z + b) > 0.45 {
                        self.skin([x + a, y + tall - 1, z + b], [x, z], |_| Brown(15));
                    }
                }
                self.gills([x, y + tall - 1, z], size - 1., BrownGills);
            }
            'i' => {
                self.stem([x, y, z], tall, 0);
                let bell = [3.6, 3.2, 3., 3., 2.8, 2.5, 2., 1.2].map(|r| r * size);
                self.dome([x, y + tall - 7, z], &bell, |row| if row == 0 { |bits| Hem(bits, Way::X) } else { |_| Inkcap });
                self.gills([x, y + tall - 6, z], bell[1] - 0.8, |way| Hem(0, way));
            }
            'k' => self.funnel([x, y, z], size),
            _ => {
                self.stem([x, y, z], tall, 0);
                self.dome([x, y + tall, z], &[size, size - 0.2, size - 1.2, size - 2.6], |_| |_| Lamp);
                self.gills([x, y + tall, z], size - 0.7, |way| Gills(false, way));
            }
        }
    }
    /// A chanterelle: a stem that opens into a wavy bowl.
    fn funnel(&mut self, [x, y, z]: At, size: f64) {
        let rows = [1.6, 1.3, 1.2, 1.3, 1.5, 1.9, 2.5, 3.3, 4.3, 5.4].map(|r| r * size);
        for (up, a, b) in (0..=10).flat_map(|up| (-8..=8).flat_map(move |a| (-8..=8).map(move |b| (up, a, b)))) {
            let angle = f64::from(b).atan2(f64::from(a));
            let wave = (angle * 5. + f64::from(x)).sin() * 0.7 + (angle * 3.).sin() * 0.5;
            let r = rows[(up as usize).min(9)] + if up > 6 { wave * f64::from(up - 6) * 0.3 } else { 0. };
            let far = f64::from(a).hypot(f64::from(b));
            let part = match up {
                10 => far <= r + 0.5 && far > r - 0.9 && wave > -0.2,
                9 => far <= r && far > r - 2.6,
                _ => far <= r,
            };
            let at = [x + a, y + up, z + b];
            if part && self.hall.is(at, Air) {
                self.hall.set(at, Chanterelle(false, Way::from(a, b)));
            }
        }
        // The bottom of the bowl glows. Seen from below the mushroom is dark.
        for [a, b] in [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]] {
            let at = [x + a, y + 8, z + b];
            if let Some(Chanterelle(_, way)) = self.hall.tile(at)
                && self.hall.is([at[0], at[1] + 1, at[2]], Air)
            {
                self.hall.set(at, Chanterelle(true, way));
            }
        }
        // It stands on the ground with its whole foot.
        for (a, b) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            for down in 1..4 {
                let at = [x + a, y - down, z + b];
                if matches!(self.hall.tile([x + a, y, z + b]), Some(Chanterelle(..))) && self.hall.is(at, Air) {
                    self.hall.set(at, Chanterelle(false, Way::Z));
                }
            }
        }
    }

    /* ---------------------------------------------------------- plants */

    fn sow(&mut self, [x, y, z]: At, kind: Small) {
        if self.hall.is([x, y, z], Air) && matches!(self.hall.tile([x, y - 1, z]), Some(Mycelium | Podzol)) {
            self.hall.set([x, y, z], Small(kind));
        }
    }
    /// One of every kind, over and over, around a light to dance at.
    fn ring(&mut self) {
        let [cx, y, cz] = self.plan.ring;
        let mut last = None;
        let mut kinds = Small::ALL.into_iter().cycle();
        for i in 0..28 {
            let a = f64::from(i) / 28. * std::f64::consts::TAU;
            let at = [cx + (a.cos() * RING_WIDE).round() as i32, y, cz + (a.sin() * RING_WIDE).round() as i32];
            if last.replace(at) == Some(at) || !self.hall.is(at, Air) {
                continue;
            }
            self.hall.set([at[0], y - 1, at[2]], Mycelium);
            self.sow(at, kinds.next().unwrap());
        }
        self.hall.set([cx, y - 1, cz], Mycelium);
        self.sow(self.plan.ring, Small::Glowcaps);
    }
    fn plants(&mut self) {
        for (x, z) in Z.flat_map(|z| X.map(move |x| (x, z))) {
            if away(x, z, [self.plan.ring[0], self.plan.ring[2]]) < RING_WIDE + 1.2 || self.plan.path(x, z) < 1.8 || away(x, z, self.plan.den) < 9. || self.plan.gallery(x, z) < 5. {
                continue;
            }
            let Some(y) = self.ground(x, z, 26) else { continue };
            // Fewer and fewer out in the tunnels.
            let out = f64::from(x - 40).hypot(f64::from(z - 37)) - 33.;
            let n = self.noise.at(x, 31, z) - ease(out / 30.) * 0.24;
            let patch = |wide: f64, kind: i32| self.noise.wide([x, 0, z], [wide, 1.], kind);
            let ground = |i: f64| Small::ALL[(i * 7.) as usize % 7];
            let mut beside = (-SPARSE..=SPARSE).flat_map(|a| (-SPARSE..=SPARSE).flat_map(move |b| (-2..=2).map(move |c| [x + a, y + c, z + b])));
            let crowded = beside.any(|at| self.hall.tile(at).is_some_and(|t| t.shines() > 0));
            let kind = if patch(5., 22) > 0.58 && n > 0.3 && !crowded {
                Small::Glowcaps
            } else if patch(4., 20) > 0.5 && n > 0.72 {
                ground(patch(7., 21) * 2.6)
            } else if n > 0.97 {
                ground(self.noise.at(x, 4, z))
            } else {
                continue;
            };
            if kind == Small::Chanterelle && crowded {
                continue;
            }
            self.sow([x, y, z], kind);
        }
    }

    /// Lights a few blocks of every hat with gills. All of them would be more lamps than shaders can take from one place, and
    /// which of them they take would show as a line on the walls.
    fn kindle(&mut self) {
        for (x, y, z) in Z.flat_map(|z| X.flat_map(move |x| Y.map(move |y| (x, y, z)))) {
            let Some(Gills(_, way)) = self.hall.tile([x, y, z]) else { continue };
            let mut around = (-3..=3).flat_map(|a| (-3..=3).map(move |b| [x + a, y, z + b]));
            if !around.any(|n| matches!(self.hall.tile(n), Some(Gills(true, _)))) {
                self.hall.set([x, y, z], Gills(true, way));
            }
        }
    }

    /// Spreads the light of everything that glows, one step per block, as the game does.
    fn shine(&mut self) {
        self.light = vec![0; self.hall.0.len()];
        let mut todo = Vec::new();
        for (x, y, z) in Z.flat_map(|z| X.flat_map(move |x| Y.map(move |y| (x, y, z)))) {
            let shines = self.hall.tile([x, y, z]).map_or(0, Tile::shines);
            if shines > 0 {
                self.light[Layout::slot([x, y, z]).unwrap()] = shines;
                todo.push([x, y, z]);
            }
        }
        while let Some(at) = todo.pop() {
            let level = self.light[Layout::slot(at).unwrap()] - 1;
            for n in near(at) {
                if let Some(slot) = Layout::slot(n)
                    && self.hall.tile(n).is_some_and(|t| !t.solid())
                    && self.light[slot] < level
                {
                    self.light[slot] = level;
                    todo.push(n);
                }
            }
        }
    }
    fn lit(&self, at: At) -> i32 {
        Layout::slot(at).map_or(0, |slot| self.light[slot])
    }

    /// Mold takes what the light leaves, thicker towards the middle of its den.
    fn rot(&mut self) {
        for (x, y, z) in Z.flat_map(|z| X.flat_map(move |x| (3..17).map(move |y| (x, y, z)))) {
            let at = [x, y, z];
            if !self.hall.is(at, Air) || self.lit(at) > DIM {
                continue;
            }
            // The gallery is full of it from end to end.
            let far = away(x, z, self.plan.den).hypot(f64::from(y - 6) * 0.9).min(self.plan.gallery(x, z).max(0.) * 0.9);
            let far = far + (self.noise.wide(at, [3., 3.], 12) - 0.5) * 8.;
            let depth = 1.5 - far / 8.5 - f64::from(self.lit(at)) * 0.07;
            if depth < 0.12 + self.noise.at(x, y, z) * 0.12 {
                continue;
            }
            if self.hall.tile([x, y - 1, z]).is_some_and(Tile::rock) {
                let age = match self.noise.at(x, 41, z) {
                    n if depth > 0.68 && n > 0.55 => 2,
                    n if depth > 0.4 && n > 0.3 => 1,
                    _ => 0,
                };
                self.hall.set(at, Mold(age, [0; 4]));
            } else if depth > 0.37 && self.noise.wide(at, [4., 3.], 13) > 0.46 {
                let mut on: u8 = (0..4).filter(|side| self.hall.tile(next(at, *side)).is_some_and(Tile::rock)).map(|side| 1 << side).sum();
                if self.hall.tile([x, y + 1, z]).is_some_and(Tile::rock) {
                    on |= UP;
                }
                if on != 0 {
                    self.hall.set(at, Film(on));
                }
            }
        }
    }

    /// Mold is old only in the middle of a patch, and so it passes into the soil around it.
    fn knit(&mut self) {
        let floor = Z.flat_map(|z| X.flat_map(move |x| (3..17).map(move |y| [x, y, z])));
        let moldy: Vec<_> = floor.filter(|at| matches!(self.hall.tile(*at), Some(Mold(..)))).collect();
        let beside = |hall: &Layout, at: At| [0, 1, 2, 3].map(|side| hall.tile(next(at, side)));
        for least in 0..2 {
            let young: Vec<_> = moldy.iter().copied().filter(|at| {
                let old = matches!(self.hall.tile(*at), Some(Mold(age, _)) if age > least);
                old && beside(&self.hall, *at).into_iter().any(|tile| match tile {
                    Some(Mold(age, _)) => age < least,
                    tile => !tile.is_some_and(Tile::rock),
                })
            }).collect();
            for at in young {
                self.hall.set(at, Mold(least, [0; 4]));
            }
        }
        for at in moldy {
            let Some(Mold(own, _)) = self.hall.tile(at) else { continue };
            let joins = beside(&self.hall, at).map(|tile| match tile {
                Some(Mold(age, _)) if age < own => 1,
                Some(Mold(..)) => 2,
                tile => if tile.is_some_and(Tile::rock) { 2 } else { 0 },
            });
            self.hall.set(at, Mold(own, joins));
        }
    }

    /// Hangs something on the wall behind `at` when it looks to `side`. Only on a real wall, never on a step in the floor.
    fn hang(&mut self, at @ [x, y, z]: At, what: Wall, side: u8) -> bool {
        let wall = next(at, (usize::from(side) + 2) % 4);
        let real = (-1..=1).all(|up| {
            self.hall.tile([wall[0], wall[1] + up, wall[2]]).is_some_and(Tile::rock) && self.hall.is([x, y + up, z], Air)
        });
        if real {
            self.hall.set(at, Wall(what, side));
        }
        real
    }

    fn walls(&mut self) {
        // The stairs up the cliff: each step is a jump away from the last.
        for z in (self.plan.foot - 18..=self.plan.foot).step_by(2) {
            self.hall.set([self.plan.cliff, self.plan.step(z), z], Wall(Wall::BigShelf, EAST));
        }
        for (x, y, z) in Z.flat_map(|z| X.flat_map(move |x| (7..32).map(move |y| (x, y, z)))) {
            let at = [x, y, z];
            if !self.hall.is(at, Air) {
                continue;
            }
            // Nothing in the way of whoever climbs the stairs.
            let stairs = x < self.plan.cliff + 2 && (self.plan.foot - 20..=self.plan.foot + 1).contains(&z) && (-1..5).contains(&(y - self.plan.step(z)));
            if stairs {
                continue;
            }
            let den = away(x, z, self.plan.den) < 13. && y < 14 || self.plan.gallery(x, z) < 6.;
            let zone = self.noise.wide(at, [5., 4.], 30);
            for side in 0..4_u8 {
                let n = self.noise.at(x * 3 + i32::from(side), y, z * 3);
                let what = match zone {
                    zone if zone > 0.72 && n > 0.62 => Wall::Mane,
                    zone if zone < 0.24 && n > 0.45 => Wall::Oyster,
                    zone if (0.47..0.53).contains(&zone) && n > 0.93 => Wall::BigShelf,
                    zone if (0.47..0.53).contains(&zone) && n > 0.86 => Wall::Shelf,
                    _ => continue,
                };
                // Manes keep their distance.
                let crowded = what == Wall::Mane && near(at).into_iter().any(|n| matches!(self.hall.tile(n), Some(Wall(..))));
                if !den && !crowded && self.hang(at, what, side) {
                    break;
                }
            }
            let ceiling = self.hall.tile([x, y + 1, z]).is_some_and(Tile::rock);
            if ceiling
                && y > 15
                && self.hall.is([x, y - 1, z], Air)
                && self.hall.is(at, Air)
                && self.noise.wide([x, 2, z], [4., 1.], 31) > 0.74
                && self.noise.at(x, y, z) > 0.4
            {
                self.hall.set(at, Hyphae);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashSet, sync::LazyLock};

    fn all() -> impl Iterator<Item = At> {
        Z.flat_map(|z| X.flat_map(move |x| Y.map(move |y| [x, y, z])))
    }
    /// Drawn once for all tests.
    static HALLS: LazyLock<Vec<(u64, Layout)>> = LazyLock::new(|| {
        std::thread::scope(|scope| {
            let draw = |seed| scope.spawn(move || (seed, Layout::new(seed)));
            let halls: Vec<_> = (0..16).map(|i| draw(i * 0x9E37_79B9_7F4A)).collect();
            halls.into_iter().map(|hall| hall.join().unwrap()).collect()
        })
    });
    fn light(hall: &Layout) -> Draft {
        let mut draft = Draft { plan: Plan::new(0, Version::Current), noise: Noise(0), hall: Layout(hall.0.clone()), light: Vec::new() };
        draft.shine();
        draft
    }
    /// Everywhere a player gets on foot from `at`, jumping up one block and falling down three.
    fn walk(hall: &Layout, at: At) -> HashSet<At> {
        let free = |at: At| hall.tile(at).is_some_and(|t| !t.solid());
        let stands = |[x, y, z]: At| free([x, y, z]) && free([x, y + 1, z]) && !free([x, y - 1, z]);
        let mut seen = HashSet::from([at]);
        let mut todo = vec![at];
        while let Some([x, y, z]) = todo.pop() {
            for [dx, dz] in SIDES {
                for up in -3..=1 {
                    let to = [x + dx, y + up, z + dz];
                    let clear = if up > 0 { free([x, y + 2, z]) } else { (y + up..y + 2).all(|y| free([to[0], y, to[2]])) };
                    if stands(to) && clear && seen.insert(to) {
                        todo.push(to);
                    }
                }
            }
        }
        seen
    }

    #[test]
    fn the_same_seed_draws_the_same_hall() {
        assert!(Layout::new(7).0 == Layout::new(7).0);
        assert!(Layout::new(7).0 != Layout::new(8).0);
    }

    #[test]
    fn ring_cliff_mold_galleries_and_groves_move_independently() {
        let mut routes = HashSet::new();
        let mut signs = HashSet::new();
        let mut stems = HashSet::new();
        for (seed, hall) in HALLS.iter() {
            let plan = Plan::new(*seed, Version::Current);
            assert!(hall.is(plan.ring, Small(Small::Glowcaps)));
            routes.insert(plan.ways.len());
            signs.insert((plan.ring, plan.cliff, plan.den, plan.chamber));
            stems.insert(all().filter(|p| hall.is(*p, Stem)).map(|[x, _, z]| [x, z]).collect::<Vec<_>>());
        }
        assert!(routes.len() > 2 && signs.len() == HALLS.len() && stems.len() == HALLS.len());
    }

    #[test]
    fn everything_has_something_to_hold_on_to() {
        for (seed, hall) in HALLS.iter() {
            for at @ [x, y, z] in all() {
                let Some(tile) = hall.tile(at) else { continue };
                let below = hall.tile([x, y - 1, z]);
                let ok = match tile {
                    Small(_) => matches!(below, Some(Mycelium | Podzol)),
                    Mold(..) => below.is_some_and(Tile::rock),
                    Wall(_, side) => hall.tile(next(at, (usize::from(side) + 2) % 4)).is_some_and(Tile::rock),
                    Hyphae => hall.tile([x, y + 1, z]).is_some_and(Tile::rock),
                    Film(on) => {
                        on != 0
                            && (0..4).all(|side| on >> side & 1 == 0 || hall.tile(next(at, side)).is_some_and(Tile::rock))
                            && (on & UP == 0 || hall.tile([x, y + 1, z]).is_some_and(Tile::rock))
                    }
                    // Every open block has the walls of the hall around it.
                    Air => near(at).into_iter().all(|n| hall.tile(n).is_some()),
                    _ => true,
                };
                assert!(ok, "{seed}: {tile:?} at {at:?} over {below:?}");
                if tile != Air && !tile.rock() {
                    let held = near(at).into_iter().find(|n| hall.loose(*n) && hall.tile(*n).is_some());
                    assert_eq!(held, None, "{seed}: {tile:?} at {at:?} could lose its hold");
                }
            }
        }
    }

    #[test]
    fn you_can_walk_everywhere() {
        for (seed, hall) in HALLS.iter() {
            let plan = Plan::new(*seed, Version::Current);
            let seen = walk(hall, [plan.ring[0] + 1, plan.ring[1], plan.ring[2]]);
            let near = |x: i32, z: i32, far: f64| seen.iter().any(|at| away(at[0], at[2], [x, z]) < far);
            assert!(near(plan.den[0], plan.den[1], 3.), "{seed}: no way to the den");
            assert!(near(plan.cliff + 1, plan.foot, 2.), "{seed}: no way to the stairs");
            assert!(near(plan.chamber[0], plan.chamber[2], 2.), "{seed}: no way to the chamber");
            for points in plan.ways {
                let [x, z, _] = points[points.len() - 1].map(|v| v as i32);
                assert!(near(x, z, 5.), "{seed}: no way out at {x}, {z}");
            }
        }
    }

    #[test]
    fn the_stairs_lead_up_the_cliff() {
        for (seed, hall) in HALLS.iter() {
            let plan = Plan::new(*seed, Version::Current);
            let steps: Vec<_> = (plan.foot - 18..=plan.foot).rev().step_by(2).map(|z| [plan.cliff, plan.step(z), z]).collect();
            assert_eq!((steps[0][1], steps[9][1]), (plan.ring[1], LEDGE - 1));
            for [x, y, z] in steps {
                assert!(hall.is([x, y, z], Wall(Wall::BigShelf, EAST)), "{seed}: {y}");
                assert!((1..4).all(|up| hall.is([x, y + up, z], Air)), "{seed}: no room over {y}");
                assert!((1..3).all(|up| hall.is([x, y + up, z - 1], Air)), "{seed}: {y}");
            }
            let top = [plan.cliff - 1, LEDGE, plan.foot - 18];
            assert!(hall.tile(top).is_some_and(|t| !t.solid()) && hall.rock([top[0], LEDGE - 1, top[2]]), "{seed}");
            assert!(walk(hall, top).len() > 25, "{seed}: a small ledge");
        }
    }

    #[test]
    fn mold_keeps_to_the_dark() {
        for (seed, hall) in HALLS.iter() {
            let plan = Plan::new(*seed, Version::Current);
            let draft = light(hall);
            let mut ages = [0; 3];
            for at in all() {
                match draft.hall.tile(at) {
                    Some(Mold(age, _)) => ages[usize::from(age)] += 1,
                    Some(Film(_)) => {}
                    _ => continue,
                }
                assert!(draft.lit(at) <= DIM, "{seed}: mold in the light at {at:?}");
            }
            assert!(ages.iter().all(|n| *n > 25), "{seed}: {ages:?}");
            // Nobody walks through the gallery without a step on mold.
            for points in plan.gallery[1..].windows(2) {
                let [x, z] = [0, 1].map(|i| ((points[0][i] + points[1][i]) / 2.) as i32);
                let across = (-4..=4).flat_map(|a| (-4..=4).map(move |b| [x + a, z + b]));
                let floor = |[x, z]: [i32; 2]| (2..9).find(|y| draft.hall.tile([x, *y, z]).is_some_and(|t| !t.solid())).map(|y| [x, y, z]);
                let (moldy, all) = across.filter_map(floor).fold((0, 0), |(moldy, all), at| {
                    (moldy + i32::from(matches!(draft.hall.tile(at), Some(Mold(..)))), all + 1)
                });
                assert!(all > 20 && moldy * 10 > all * 8, "{seed}: {moldy} of {all} at {x}, {z}");
            }
            for i in 0..16 {
                let a = f64::from(i) / 8. * std::f64::consts::PI;
                let at = [plan.ring[0] + (a.cos() * 3.).round() as i32, plan.ring[1], plan.ring[2] + (a.sin() * 3.).round() as i32];
                assert!(draft.lit(at) > DIM, "{seed}: the ring is dark at {at:?}");
            }
        }
    }

    #[test]
    fn every_hall_has_all_its_mushrooms() {
        for (seed, hall) in HALLS.iter() {
            let count = |test: &dyn Fn(Tile) -> bool| all().filter(|at| hall.tile(*at).is_some_and(test)).count();
            for kind in Small::ALL {
                assert!(count(&|t| t == Small(kind)) >= 5, "{seed}: {kind:?}");
            }
            for (name, least, test) in [
                ("red", 150, &(|t| matches!(t, Red(_))) as &dyn Fn(Tile) -> bool),
                ("brown", 100, &|t| matches!(t, Brown(_))),
                ("inkcap", 150, &|t| t == Inkcap),
                ("hem", 30, &|t| matches!(t, Hem(..))),
                ("chanterelle", 150, &|t| matches!(t, Chanterelle(..))),
                ("gills", 60, &|t| matches!(t, Gills(..))),
                ("manes", 8, &|t| matches!(t, Wall(Wall::Mane, _))),
                ("oysters", 8, &|t| matches!(t, Wall(Wall::Oyster, _))),
                ("hyphae", 30, &|t| t == Hyphae),
            ] {
                let found = count(test);
                assert!(found >= least, "{seed}: {found} of {name}");
            }
        }
    }
}
