//! A box of blocks to draw in, and the crystal trees that hang in it. The hall and a growing sapling share them.
//! Nothing here knows about the game.
use std::collections::HashSet;
use std::f64::consts::TAU;

pub type At = [i32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hue {
    Violet,
    Rose,
    Honey,
}
pub const HUES: [Hue; 3] = [Hue::Violet, Hue::Rose, Hue::Honey];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}
pub const AXES: [Axis; 3] = [Axis::X, Axis::Y, Axis::Z];

/// The crystals that grow on others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Growth {
    Bud,
    Cluster,
    Drops,
    Spear,
}
pub const GROWTHS: [Growth; 4] = [Growth::Bud, Growth::Cluster, Growth::Drops, Growth::Spear];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Air,
    Water,
    /// Plain rock. The world's own rock and ores may stay in its place.
    Stone,
    Cobble,
    Tuff,
    Basalt,
    Calcite,
    Gravel,
    Log(Hue, Axis),
    Crystal(Hue),
    /// It points to a side of `SIX`.
    Small(Growth, Hue, u8),
    /// The same two, giving light to what is around them.
    Lit(Hue),
    LitSmall(Growth, Hue, u8),
    /// Splits the light of the noon sun.
    Prism,
    Diamond,
    Bone(Axis),
    Barrel,
    Gold,
}
use Tile::*;

impl Tile {
    pub fn plain(self) -> bool {
        matches!(self, Stone | Tuff)
    }
    pub fn rock(self) -> bool {
        self.plain() || matches!(self, Cobble | Basalt | Calcite | Gravel)
    }
    pub fn every() -> Vec<Self> {
        let mut all =
            vec![Air, Water, Stone, Cobble, Tuff, Basalt, Calcite, Gravel, Prism, Diamond, Barrel, Gold];
        all.extend(AXES.map(Bone));
        for hue in HUES {
            all.extend([Crystal(hue), Lit(hue)]);
            all.extend(AXES.map(|axis| Log(hue, axis)));
            let small = |g| (0..6).flat_map(move |way| [Small(g, hue, way), LitSmall(g, hue, way)]);
            all.extend(GROWTHS.into_iter().flat_map(small));
        }
        all
    }
    /// The same crystal without its light.
    pub fn dark(self) -> Self {
        match self {
            Lit(hue) => Crystal(hue),
            LitSmall(what, hue, way) => Small(what, hue, way),
            tile => tile,
        }
    }
    fn kindled(self) -> Option<Self> {
        match self {
            Crystal(hue) => Some(Lit(hue)),
            Small(what, hue, way) => Some(LitSmall(what, hue, way)),
            _ => None,
        }
    }
}

/// Lights one crystal in every six blocks each way. All of them would be more lamps than shaders can take from one place,
/// and which of them they take would show as a line on the walls.
#[derive(Default)]
pub struct Kindling(HashSet<At>);
impl Kindling {
    pub fn light(&mut self, at: At, tile: Tile) -> Option<Tile> {
        let lit = tile.kindled()?;
        self.0.insert(at.map(|n| n.div_euclid(6))).then_some(lit)
    }
}

/// Up, down, east, west, south, north.
pub const SIX: [At; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
pub const DOWN: u8 = 1;

/// Chance that is the same for the same place in the same cave.
#[derive(Clone, Copy)]
pub struct Luck(pub i32);
impl Luck {
    pub fn at(self, x: i32, y: i32, z: i32) -> f64 {
        let h = x
            .wrapping_mul(374761393)
            .wrapping_add(y.wrapping_mul(668265263))
            .wrapping_add(z.wrapping_mul(1274126177))
            .wrapping_add(self.0);
        let h = (h ^ (h as u32 >> 13) as i32).wrapping_mul(1274126177) as u32;
        f64::from(h ^ (h >> 16)) / 4294967296.
    }
    /// Smooth noise, 0 to 1. `kind` keeps different uses apart.
    pub fn noise(self, at: [f64; 3], kind: i32) -> f64 {
        let low = at.map(f64::floor);
        let [a, b, c] = std::array::from_fn(|i| smooth(at[i] - low[i]));
        let [i, j, k] = low.map(|v| v as i32);
        (0..8).fold(0., |sum, n| {
            let part = |bit: i32, t: f64| if n & bit == 0 { 1. - t } else { t };
            let corner = self.at(i + (n & 1) + kind * 57, j + (n >> 1 & 1), k + (n >> 2));
            sum + corner * part(1, a) * part(2, b) * part(4, c)
        })
    }
}
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}
fn between(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

/// Where a tree hangs. `long` is how far it comes down and `size` the radius of its crown.
#[derive(Clone, Copy)]
pub struct Tree {
    pub hue: Hue,
    pub x: i32,
    pub z: i32,
    pub long: f64,
    pub size: f64,
}

pub struct Room {
    pub size: At,
    pub luck: Luck,
    cells: Vec<Tile>,
}

impl Room {
    pub fn new(size: At, fill: Tile, luck: Luck) -> Self {
        let cells = vec![fill; size.iter().product::<i32>() as usize];
        Self { size, luck, cells }
    }
    pub fn index(&self, [x, y, z]: At) -> Option<usize> {
        let [w, h, l] = self.size;
        let inside = (0..w).contains(&x) && (0..h).contains(&y) && (0..l).contains(&z);
        inside.then(|| ((y * l + z) * w + x) as usize)
    }
    pub fn get(&self, at: At) -> Tile {
        self.index(at).map_or(Stone, |i| self.cells[i])
    }
    pub fn set(&mut self, at: At, tile: Tile) {
        if let Some(i) = self.index(at) {
            self.cells[i] = tile;
        }
    }
    pub fn open(&self, at: At) -> bool {
        self.get(at) == Air
    }
    pub fn crystal(&self, at: At) -> bool {
        matches!(self.get(at), Crystal(_))
    }
    /// Fills air only.
    pub fn put(&mut self, at: At, tile: Tile) {
        if self.open(at) {
            self.set(at, tile);
        }
    }
    /// The lowest rock over a point.
    fn roof(&self, x: f64, z: f64, from: i32) -> i32 {
        let [x, z] = [x, z].map(round);
        (from..self.size[1]).find(|&y| self.get([x, y, z]).rock()).unwrap_or(self.size[1])
    }

    fn lay(&mut self, at: [f64; 3], hue: Hue, axis: Axis) {
        let at = at.map(round);
        if matches!(self.get(at), Air | Crystal(_)) {
            self.set(at, Log(hue, axis));
        }
    }
    /// A trunk that has come down.
    pub fn fallen(&mut self, hue: Hue, [x, y, z]: At, axis: Axis, long: i32, wide: i32) {
        for i in 0..long {
            for (a, b) in (0..wide).flat_map(|a| (0..wide).map(move |b| (a, b))) {
                let at = if axis == Axis::X { [x + i, y + b, z + a] } else { [x + a, y + b, z + i] };
                self.lay(at.map(f64::from), hue, axis);
            }
        }
    }
    /// Bark between two points, thinner at the end.
    fn limb(&mut self, a: [f64; 3], b: [f64; 3], [r0, r1]: [f64; 2], hue: Hue) {
        let far: [f64; 3] = std::array::from_fn(|i| (b[i] - a[i]).abs());
        let n = (far[0].hypot(far[1]).hypot(far[2]) * 2.).ceil().max(1.) as i32;
        let axis = if far[1] >= far[0].max(far[2]) * 0.8 {
            Axis::Y
        } else if far[0] > far[2] {
            Axis::X
        } else {
            Axis::Z
        };
        for i in 0..=n {
            let t = f64::from(i) / f64::from(n);
            let (c, r) = (between(a, b, t), mix(r0, r1, t));
            let e = r.ceil() as i32;
            for x in -e..=e {
                for y in -e..=e {
                    for z in -e..=e {
                        let off = [x, y, z].map(f64::from);
                        if off[0].hypot(off[1]).hypot(off[2]) <= r + 0.15 {
                            self.lay(std::array::from_fn(|i| c[i] + off[i]), hue, axis);
                        }
                    }
                }
            }
        }
    }
    /// Roots run along the roof and dive into it here and there.
    fn roots(&mut self, tree: &Tree, from: i32, wide: f64) {
        let Tree { hue, x, z, size, .. } = *tree;
        let luck = self.luck;
        let reach = 3. + size * 0.75;
        let n = 5 + (luck.at(x, 5, z) * 3.) as i32;
        for i in 0..n {
            let mut a = (f64::from(i) + luck.at(x, i, z) * 0.6) / f64::from(n) * TAU;
            let [mut p, mut q] = [x, z].map(f64::from);
            let long = reach * (0.7 + luck.at(x, i, z + 9) * 0.6);
            let mut s = 0.;
            while s < long {
                a += (luck.noise([s / 3., f64::from(i), f64::from(x)], 0) - 0.5) * 0.5;
                p += a.cos() * 0.7;
                q += a.sin() * 0.7;
                let y = self.roof(p, q, from);
                let thick = if s >= long * 0.35 { 0 } else if wide > 0.9 { 2 } else { 1 };
                let axis = if a.cos().abs() > 0.7 { Axis::X } else { Axis::Z };
                for d in 1..=1 + thick {
                    self.lay([p, f64::from(y - d), q], hue, axis);
                }
                s += 0.7;
            }
        }
    }

    /// Draws a tree under the lowest rock above `from`. Returns where its roots are and the clouds of a rose tree.
    pub fn tree(&mut self, tree: &Tree, from: i32) -> (i32, Vec<At>) {
        let top = self.roof(f64::from(tree.x), f64::from(tree.z), from);
        let wide = if tree.size > 11. {
            1.6
        } else if tree.size > 6.5 {
            1.
        } else {
            0.4
        };
        let clouds = match tree.hue {
            Hue::Violet => self.spruce(tree, top, wide),
            Hue::Rose => self.cherry(tree, top, wide),
            Hue::Honey => self.acacia(tree, top, wide),
        };
        self.roots(tree, from, wide);
        (top, clouds)
    }
    /// A spruce upside down. Its shelves get smaller towards the point at the bottom.
    fn spruce(&mut self, tree: &Tree, top: i32, wide: f64) -> Vec<At> {
        let Tree { x, z, long, size, .. } = *tree;
        let [fx, fy, fz] = [x, top, z].map(f64::from);
        self.limb([fx, fy, fz], [fx, fy - long + 3., fz], [wide, 0.4], Hue::Violet);
        let start = round(long * 0.24);
        let end = long as i32;
        for i in start..=end {
            let f = f64::from(i - start) / (long - f64::from(start));
            let step = [1., 0.78, 0.55, 0.34][(i - start) as usize % 4];
            let r = (size * (1. - f).max(0.).powf(0.85) + 0.5) * step;
            let e = r.ceil() as i32;
            for (a, b) in (-e..=e).flat_map(|a| (-e..=e).map(move |b| (a, b))) {
                let rough = (self.luck.at(x + a, i, z + b) - 0.5) * 0.9;
                if f64::from(a).hypot(f64::from(b)) <= r + rough {
                    self.put([x + a, top - i, z + b], Crystal(Hue::Violet));
                }
            }
        }
        self.put([x, top - end - 1, z], Crystal(Hue::Violet));
        Vec::new()
    }
    /// A crown that is round below.
    fn cloud(&mut self, [x, y, z]: At, r: f64, deep: f64) {
        let e = r.ceil() as i32;
        for a in -e..=e {
            for b in -e..=e {
                for c in -(deep.ceil() as i32) - 1..=2 {
                    let at = [x + a, y + c, z + b];
                    let h = if c > 0 { f64::from(c) / 1.7 } else { f64::from(c) / deep };
                    let rough = (self.luck.noise(at.map(|v| f64::from(v) / 2.6), 4) - 0.5) * 0.55
                        + (self.luck.at(at[0], at[1], at[2]) - 0.5) * 0.18;
                    if (f64::from(a).hypot(f64::from(b)) / r).powi(2) + h * h + rough < 0.95 {
                        self.put(at, Crystal(Hue::Rose));
                    }
                }
            }
        }
    }
    /// A cherry upside down. The limbs part and swing out, and each carries a cloud.
    fn cherry(&mut self, tree: &Tree, top: i32, wide: f64) -> Vec<At> {
        let Tree { x, z, long, size, .. } = *tree;
        let [fx, fy, fz] = [x, top, z].map(f64::from);
        let hue = Hue::Rose;
        let fork = fy - long * 0.38;
        self.limb([fx, fy + 1., fz], [fx, fork, fz], [wide * 1.25, wide], hue);
        let n = if size > 11. {
            8
        } else if size > 6. {
            5
        } else {
            3
        };
        let mut clouds = Vec::new();
        for i in 0..n {
            let a = (f64::from(i) + self.luck.at(x, i, z) * 0.3) / f64::from(n) * TAU;
            // Every other limb stays short and reaches lower, so the clouds hang in two storeys with gaps between them.
            let near = i % 2 == 1;
            let out = size * if near { 0.42 } else { 0.76 };
            let down = long * (if near { 0.76 } else { 0.55 } + self.luck.at(x, i, z + 5) * 0.1);
            let at = |f: f64, y: f64| [fx + a.cos() * out * f, y, fz + a.sin() * out * f];
            let bend = at(0.62, fork + if near { -3. } else { 0.5 });
            let end = at(1., fy - down);
            let from = [fx, fork + if near { 0. } else { 3. }, fz];
            self.limb(from, bend, [wide * 0.8, wide * 0.6], hue);
            self.limb(bend, end, [wide * 0.6, 0.4], hue);
            let r = size * (0.3 + self.luck.at(x, i, z + 7) * 0.07) + 0.6;
            self.cloud(end.map(round), r, size * 0.2 + 0.8);
            if !near {
                clouds.push(end.map(round));
            }
        }
        self.limb([fx, fork, fz], [fx, fy - long * 0.88, fz], [wide * 0.8, 0.4], hue);
        self.cloud([x, round(fy - long * 0.92), z], size * 0.36 + 0.6, size * 0.24 + 0.8);
        clouds
    }
    /// An acacia upside down. Its crowns are flat on top, so they make shelves to walk on.
    fn acacia(&mut self, tree: &Tree, top: i32, wide: f64) -> Vec<At> {
        let Tree { x, z, long, size, .. } = *tree;
        let [fx, fy, fz] = [x, top, z].map(f64::from);
        let hue = Hue::Honey;
        let n = if size > 7. { 3 } else { 2 };
        let turn = self.luck.at(x, 1, z) * TAU;
        let knee = [fx + turn.cos() * long * 0.12, fy - long * 0.4, fz + turn.sin() * long * 0.12];
        self.limb([fx, fy + 1., fz], knee, [wide, wide * 0.8], hue);
        for i in 0..n {
            let share = f64::from(i);
            let a = turn + 0.6 + share / f64::from(n) * TAU;
            let end = [
                knee[0] + a.cos() * size * 0.85,
                fy - long * (1. - share * 0.17),
                knee[2] + a.sin() * size * 0.85,
            ]
            .map(round);
            let tip = end.map(f64::from);
            let elbow = [mix(knee[0], tip[0], 0.75), mix(knee[1], tip[1], 0.45), mix(knee[2], tip[2], 0.75)];
            self.limb(knee, elbow, [wide * 0.7, 0.5], hue);
            self.limb(elbow, tip, [0.5, 0.4], hue);
            let r = size * (0.78 - share * 0.1);
            let e = r.ceil() as i32;
            for (p, q) in (-e..=e).flat_map(|p| (-e..=e).map(move |q| (p, q))) {
                let rough = (self.luck.at(end[0] + p, end[1], end[2] + q) - 0.5) * 0.8;
                let far = f64::from(p).hypot(f64::from(q)) + rough;
                if far <= r {
                    self.put([end[0] + p, end[1], end[2] + q], Crystal(hue));
                }
                if far <= r - 2.2 {
                    self.put([end[0] + p, end[1] - 1, end[2] + q], Crystal(hue));
                }
            }
        }
        Vec::new()
    }

    /// Hangs crystals under the crowns and lets them stick out of their sides.
    pub fn fringe(&mut self) {
        let [w, h, l] = self.size;
        let mut grown = Vec::new();
        for y in 1..h - 1 {
            for z in 1..l - 1 {
                for x in 1..w - 1 {
                    let Crystal(hue) = self.get([x, y, z]) else { continue };
                    let beside = |k: usize| [x + SIX[k][0], y, z + SIX[k][2]];
                    if self.open([x, y - 1, z]) {
                        // Drops gather along the rim, and the planes under the crown stay free.
                        let rim = (2..6).any(|k| self.open(beside(k)));
                        let n = self.luck.at(x, y, z);
                        let free = self.open([x, y - 2, z]) && self.open([x, y - 3, z]);
                        let [spear, drops, cluster] = if rim { [0.1, 0.42, 0.5] } else { [0.03, 0.08, 0.1] };
                        let what = if free && n < spear {
                            Some(Growth::Spear)
                        } else if n < drops {
                            Some(Growth::Drops)
                        } else {
                            (n < cluster).then_some(Growth::Cluster)
                        };
                        grown.extend(what.map(|what| ([x, y - 1, z], Small(what, hue, DOWN))));
                    }
                    for k in 2..6 {
                        if self.open(beside(k)) && self.luck.at(x * 7 + k as i32, y, z) < 0.035 {
                            grown.push((beside(k), Small(Growth::Cluster, hue, k as u8)));
                        }
                    }
                }
            }
        }
        for (at, tile) in grown {
            self.put(at, tile);
        }
    }
}
