//! Draws one crevasse from a seed: a frozen lake between two leaning walls, a shelf that leads down to it, and what
//! grows there. Most of its walls are the rock of the world. Nothing here knows about the game.
mod whale;

use super::{
    bed::{BEDS, Bed},
    plan::{Fall, Plan},
};
use crate::crystal::room::{At, Axis, Luck, SIX, mix, smooth};
use Tile::*;
use std::collections::{BTreeMap, HashSet, VecDeque};

pub const SIZE: At = [152, 58, 68];
/// The ice over the lake.
pub const LAKE: i32 = 12;
/// Reference point for locating and turning the crevasse.
pub const MIDDLE: At = [76, 20, 34];
/// How thick the drawn rock around the crevasse is.
const SHELL: u8 = 3;
const OUTSIDE: u8 = u8::MAX;
/// The light of an ice crystal lamp. Real ice stays frozen beside it.
const LIGHT: u8 = 11;
/// Icicles melt where it is brighter than this.
const COLD: u8 = 4;
const DOWN: At = [0, -1, 0];

/// Ice gets denser with depth: packed ice, blue ice, echo ice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Age {
    Young,
    Old,
    Oldest,
}
use Age::*;
const AGES: [Age; 3] = [Young, Old, Oldest];

/// One block of an icicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spike {
    Base,
    Middle,
    Frustum,
    Tip,
}
const SPIKES: [Spike; 4] = [Spike::Base, Spike::Middle, Spike::Frustum, Spike::Tip];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Air,
    Water,
    /// Clear ice.
    Sheet,
    /// The rock of the world, whatever it is. Only packed ice ages.
    Wall(Age),
    /// The same where somebody walks, so that no cave breaks through.
    Ledge(Age),
    /// Ice or calcite, whatever the world has there. Plants need it.
    Soil(Age),
    /// Always ice.
    Ice(Age),
    Lamp,
    Bone(Axis),
    /// The block that holds a whole whale and draws it.
    Whale(Bed),
    /// Part of its body, which nobody walks through up to this many quarters of the block.
    Hide(u8),
    /// A piece of an icicle, and whether it is the one at the roof.
    Icicle(Spike, bool),
    /// A crystal that stands or hangs.
    Crystal(bool),
    Snow(u8),
    Moss,
    Flower,
    Fern,
    Mimosa,
    Heart,
    /// It grows out of a wall towards a side of `SIX`.
    Blossom(u8),
}

impl Tile {
    pub fn every() -> Vec<Self> {
        let mut all = vec![Air, Water, Sheet, Lamp, Crystal(false), Crystal(true), Moss, Flower, Fern, Mimosa, Heart];
        all.extend(AGES.into_iter().flat_map(|age| [Wall(age), Ledge(age), Soil(age), Ice(age)]));
        all.extend([Axis::X, Axis::Y, Axis::Z].map(Bone));
        all.extend(SPIKES.into_iter().flat_map(|part| [Icicle(part, false), Icicle(part, true)]));
        all.extend((1..=4).flat_map(|n| [Snow(n), Hide(n)]));
        all.extend(BEDS.map(Whale));
        all.extend((2..6).map(Blossom));
        all
    }
    /// The rock around the crevasse.
    pub fn rock(self) -> bool {
        matches!(self, Wall(_) | Ledge(_) | Soil(_))
    }
    pub fn solid(self) -> bool {
        self.rock() || matches!(self, Ice(_) | Lamp | Bone(_) | Sheet)
    }
    /// The way from what a block grows on to the block.
    pub fn grows(self) -> Option<At> {
        match self {
            Icicle(..) | Crystal(false) => Some(DOWN),
            Crystal(true) | Snow(_) | Moss | Flower | Fern | Mimosa | Heart => Some(SIX[0]),
            Blossom(way) => Some(SIX[usize::from(way)]),
            _ => None,
        }
    }
    fn plant(self) -> bool {
        matches!(self, Moss | Flower | Fern | Mimosa | Heart | Blossom(_))
    }
    fn aged(self, age: Age) -> Self {
        match self {
            Wall(_) => Wall(age),
            Ledge(_) => Ledge(age),
            Soil(_) => Soil(age),
            tile => tile,
        }
    }
}

pub struct Layout {
    /// Numbers of tiles in `Tile::every`, or `OUTSIDE`.
    cells: Vec<u8>,
    tiles: Vec<Tile>,
}

fn index([x, y, z]: At) -> Option<usize> {
    let [w, h, l] = SIZE;
    let inside = (0..w).contains(&x) && (0..h).contains(&y) && (0..l).contains(&z);
    inside.then(|| ((y * l + z) * w + x) as usize)
}
fn every_place() -> impl Iterator<Item = At> {
    let [w, h, l] = SIZE;
    (0..h).flat_map(move |y| (0..l).flat_map(move |z| (0..w).map(move |x| [x, y, z])))
}
fn step(at: At, side: At) -> At {
    std::array::from_fn(|i| at[i] + side[i])
}
fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}

struct Ravine {
    plan: Plan,
    luck: Luck,
    cells: Vec<Tile>,
    light: Vec<u8>,
    /// Places in the tunnels that want a light.
    lights: Vec<[f64; 3]>,
    /// Where the body of a whale reaches in, so that nothing may grow.
    taken: HashSet<At>,
}

impl Ravine {
    fn get(&self, at: At) -> Tile {
        index(at).map_or(Wall(Young), |i| self.cells[i])
    }
    fn set(&mut self, at: At, tile: Tile) {
        if let Some(i) = index(at) {
            self.cells[i] = tile;
        }
    }
    fn put(&mut self, at: At, tile: Tile) {
        if self.get(at) == Air {
            self.set(at, tile);
        }
    }
    fn lit(&self, at: At) -> u8 {
        index(at).map_or(0, |i| self.light[i])
    }
    /// Noise around zero. `size` is how big its bumps are.
    fn bump(&self, at: [f64; 3], size: [f64; 3], kind: i32) -> f64 {
        self.luck.noise(std::array::from_fn(|i| at[i] / size[i]), kind) - 0.5
    }
    fn top(&self, x: f64) -> f64 {
        self.plan.top(x) + self.luck.noise([x / 9., 0., 0.], 4) * 8.
    }
    /// How far a wall is from the middle line.
    fn half(&self, x: f64, y: f64) -> f64 {
        let bumps = self.bump([x, y, 0.], [8., 6., 1.], 5) * 4.2;
        let [start, end] = self.plan.ends;
        self.plan.half(x, y, self.top(x)) + bumps * smooth((x - start) / 9.) * smooth((end - x) / 9.)
    }
    /// Where the shelf's wall is.
    fn near(&self, x: f64, y: f64) -> f64 {
        self.plan.mid(x, y) - self.half(x, y)
    }

    fn carve(&mut self) {
        let [start, end] = self.plan.ends;
        for (x, z) in (start as i32..=end as i32).flat_map(|x| (3..SIZE[2] - 3).map(move |z| (x, z))) {
            let [fx, fz] = [x, z].map(f64::from);
            for y in LAKE + 1..(self.top(fx) as i32).min(SIZE[1] - 4) {
                let fy = f64::from(y);
                let off = (fz - self.plan.mid(fx, fy)).abs();
                if off + self.bump([fx, fy, fz], [3.; 3], 6) * 1.6 < self.half(fx, fy) {
                    self.set([x, y, z], Air);
                }
            }
            self.flood(x, z);
        }
        for i in 0..self.plan.grottoes.len() {
            let grotto = self.plan.grottoes[i];
            let low: At = std::array::from_fn(|i| (grotto.at[i] - grotto.size[i] - 1.) as i32);
            let high: At = std::array::from_fn(|i| (grotto.at[i] + grotto.size[i] + 1.) as i32);
            for (x, z) in (low[0]..=high[0]).flat_map(|x| (low[2]..=high[2]).map(move |z| (x, z))) {
                for y in grotto.at[1] as i32 + 1..=high[1] {
                    let at = [x, y, z].map(f64::from);
                    let far = (0..3).map(|i| ((at[i] - grotto.at[i]) / grotto.size[i]).powi(2)).sum::<f64>().sqrt();
                    if far + self.bump(at, [3.; 3], 6) * 0.4 < 1. {
                        self.set([x, y, z], Air);
                    }
                }
            }
            // Its mouth is open, however thick the wall is there.
            let [x, y, z] = grotto.at;
            let [a, b] = [self.plan.mid(x, y), z].map(round);
            for z in a.min(b)..=a.max(b) {
                for (x, y) in (-1..=1).flat_map(|dx| (1..=3).map(move |dy| (round(x) + dx, y as i32 + dy))) {
                    self.set([x, y, z], Air);
                }
            }
        }
    }

    /// The lake under one column. It keeps a bank wherever the wall comes close.
    fn flood(&mut self, x: i32, z: i32) {
        let [start, end] = self.plan.ends;
        let [fx, fz] = [x, z].map(f64::from);
        let mid = self.plan.mid(fx, f64::from(LAKE));
        let bank = 1.1 + self.luck.noise([fx / 5., 0., if fz > mid { 3. } else { 9. }], 7) * 2.6;
        let edge = smooth((fx - start - 8.) / 5.) * smooth((end - 7. - fx) / 5.);
        let d = (fz - mid).abs() / ((self.half(fx, f64::from(LAKE + 1)) - bank) * edge).max(0.01);
        if d >= 1. {
            return;
        }
        self.set([x, LAKE, z], Sheet);
        let bed = 4.6 + d.powi(3) * 6. + self.luck.noise([fx / 5., 1., fz / 5.], 9) * 1.8;
        for y in bed.ceil() as i32..LAKE {
            self.set([x, y, z], Water);
        }
    }

    /// The shelf goes along one wall from the tunnel down to the ice. Where the wall turns sharply it cuts the corner.
    fn shelf(&mut self) {
        let [start, end] = self.plan.ends;
        let mut line: Option<f64> = None;
        for x in start as i32..end as i32 {
            let fx = f64::from(x);
            let Some(level) = self.plan.shelf(fx) else { continue };
            let near = self.near(fx, f64::from(level));
            let edge = line.map_or(near, |last| near.clamp(last - 1.2, last + 1.2));
            line = Some(edge);
            let wide = edge + 3.1 + self.luck.noise([fx / 4., 2., 0.], 10) * 1.5;
            for (y, z) in (level - 3..=level).flat_map(|y| (1..SIZE[2] - 1).map(move |z| (y, z))) {
                let fz = f64::from(z);
                let back = edge.min(self.near(fx, f64::from(y))) - 2.;
                if fz > back && fz < wide - f64::from(level - y) * 0.9 {
                    self.set([x, y, z], Ledge(Young));
                }
            }
            // Bumps of the wall may not close the way.
            for (y, z) in (level + 1..=level + 3).flat_map(|y| (1..SIZE[2] - 1).map(move |z| (y, z))) {
                if f64::from(z) > edge + 0.6 && f64::from(z) < wide {
                    self.set([x, y, z], Air);
                }
            }
        }
    }

    fn bridges(&mut self) {
        for i in 0..self.plan.bridges.len() {
            let bridge = &self.plan.bridges[i];
            let (x0, y0, wide) = (bridge.x, bridge.y, bridge.wide);
            let [fx, fy] = [x0, y0].map(f64::from);
            // The first one starts where the shelf ends, the others in the wall.
            let low = self.near(fx, fy) + if i == 0 { 2. } else { -1.5 };
            let high = self.plan.mid(fx, fy) + self.half(fx, fy) + 1.5;
            let (mid, half) = ((low + high) / 2., (high - low) / 2.);
            for (z, x) in (1..SIZE[2] - 1).flat_map(|z| (0..wide).map(move |x| (z, x))) {
                let f = (f64::from(z) - mid) / half;
                if f.abs() > 1. {
                    continue;
                }
                let along = x0 + x + round((f64::from(z) * 0.5 + fx).sin() * 0.8);
                let mut y = round(fy + 2.4 * (1. - f * f));
                if i == 0 {
                    // It rises from the edge of the shelf, one step at a time.
                    let shelf = |z: i32| (y0 - 2..=y0 + 1).rev().find(|y| matches!(self.get([along, *y, z]), Ledge(_)));
                    match (1..SIZE[2]).rev().find_map(|z| Some((z, shelf(z)?))) {
                        Some((edge, _)) if z <= edge => continue,
                        Some((edge, top)) => y = y.min(top + z - edge),
                        None => {}
                    }
                }
                // One edge is worn thin in the middle.
                let worn = i32::from(x == wide - 1 && f.abs() < 0.6);
                for k in 0..2 + round(f.abs().powi(3) * 4.) - worn {
                    self.put([along, y - k, z], Ice(if k == 0 { Young } else { Old }));
                }
                // The arch may be higher than the mouth of the grotto behind it.
                for up in 1..=if i == 0 { 3 } else { 0 } {
                    self.set([along, y + up, z], Air);
                }
            }
        }
    }

    /// Opens the tunnels. Their ground holds, whatever caves are below.
    fn tunnels(&mut self) {
        for way in 0..2 {
            let line = std::mem::take(&mut self.plan.tunnels[way]);
            // The first one ends on the shelf, wherever the bumps of the wall moved that.
            let [x, y, z] = line[0];
            let aside = if way == 0 { self.near(x, y) + 1.8 - z } else { 0. };
            // Each column belongs to the closest point of the line, so that the ground has no high steps.
            let mut columns = BTreeMap::<[i32; 2], (f64, i32, i32, bool)>::new();
            for (i, [x, y, z]) in line.iter().copied().enumerate() {
                let t = i as f64 / line.len() as f64;
                if i % 9 == 7 {
                    self.lights.push([x, y + 3., z + if i % 2 == 0 { 2. } else { -2. }]);
                }
                let z = z + aside * (1. - smooth((i as f64 - 3.) / 10.));
                let wide = mix(2.5, 1.3, t) + self.luck.noise([x / 4., f64::from(way as i32), 0.], 16) * 0.9;
                let tall = mix(4.4, 3., t) + self.luck.noise([x / 3., f64::from(way as i32), 9.], 17) * 1.4;
                for (a, b) in (-4..=4).flat_map(|a| (-4..=4).map(move |b| (a, b))) {
                    let at = [round(x) + a, round(z) + b];
                    let far = (f64::from(at[0]) - x).hypot(f64::from(at[1]) - z) / wide;
                    if far < 1. && columns.get(&at).is_none_or(|(d, ..)| far < *d) {
                        let high = round(tall * (1. - far * far * 0.55)).max(2);
                        columns.insert(at, (far, round(y), high, way == 0 && i < 9));
                    }
                }
            }
            for ([x, z], (_, floor, high, mouth)) in columns {
                for y in 1..=high {
                    self.set([x, floor + y, z], Air);
                }
                // The mouth of the first one may hang over the edge, but not over the shelf.
                let above = self.plan.shelf(f64::from(x)).is_none_or(|level| level >= floor);
                if matches!(self.get([x, floor, z]), Wall(_)) || mouth && above {
                    self.set([x, floor, z], Ledge(Young));
                }
                // Where it crosses a grotto, its ground rises from the ground there.
                if above && let Some(low) = (floor - 4..floor).rev().find(|y| self.get([x, *y, z]).rock()) {
                    for y in low + 1..=floor {
                        self.put([x, y, z], Ledge(Young));
                    }
                }
            }
        }
    }

    /// The lowest roof over a place in the air.
    fn roof(&self, [x, y, z]: At) -> Option<i32> {
        (self.get([x, y, z]) == Air).then(|| (y..SIZE[1]).find(|&y| self.get([x, y, z]) != Air)).flatten()
    }
    /// The free blocks under a roof.
    fn room(&self, [x, roof, z]: At) -> i32 {
        (1..).take_while(|n| self.get([x, roof - n, z]) == Air).count() as i32
    }

    /// Large icicles, as the game grows them.
    fn icicles(&mut self) {
        let [start, end] = self.plan.ends;
        let luck = self.luck;
        let mut x = start + 9. + luck.at(0, 1, 0) * 8.;
        while x < end - 9. {
            let n = x as i32;
            let high = self.top(x) - 9.;
            let z = self.plan.mid(x, high) + (luck.at(n, 2, 0) - 0.5) * self.half(x, high) * 1.3;
            let big = luck.at(n, 3, 0);
            let at = [n, high as i32, round(z)];
            if let Some(roof) = self.roof(at) {
                // Somebody has to fit below it, on the shelf and on the bridges.
                let level = self.plan.shelf(x).filter(|level| z - self.near(x, f64::from(*level)) < 8.);
                let bridges = self.plan.bridges.iter().filter(|b| (b.x + 1 - n).abs() < 7).map(|b| b.y + 3);
                let low = bridges.chain(level).max().unwrap_or(LAKE);
                let room = self.room([at[0], roof, at[2]]).min(roof - low);
                let long = mix(7., 17., big).min(f64::from(room) * 0.5) as i32;
                if long >= 5 {
                    self.icicle([at[0], roof, at[2]], long, mix(1.5, 3.5, big).min(f64::from(long) * 0.3));
                }
            }
            x += 7. + luck.at(n, 4, 0) * 10.;
        }
    }
    fn icicle(&mut self, [x, roof, z]: At, long: i32, wide: f64) {
        for k in -4..long {
            let r = wide * (1. - f64::from(k.max(0)) / f64::from(long)).powf(0.75);
            for (a, b) in (-4..=4).flat_map(|a| (-4..=4).map(move |b| (a, b))) {
                let edge = (self.luck.at(x + a, 3, z + b) - 0.5) * 0.5;
                if f64::from(a).hypot(f64::from(b)) < r + edge {
                    self.put([x + a, roof - k, z + b], Ice(Young));
                }
            }
        }
    }

    /// Water that froze on its way down a wall, with lights in it.
    fn fall(&mut self) {
        let Some(Fall { at: [x0, z0], way: [a, b], wide, peak }) = self.plan.fall else { return };
        let luck = self.luck;
        let mut front = Vec::new();
        for k in -wide..=wide {
            let f = f64::from(k) / f64::from(wide);
            let peak = f64::from(LAKE + peak) - f * f * 9. - luck.at(k, 5, 0) * 2.;
            for y in LAKE..peak as i32 {
                let lean = (f64::from(y - LAKE) * self.plan.lean) as i32;
                let from = [x0 + k * b, y, z0 + k * a + lean];
                if !matches!(self.get(from), Air | Sheet) {
                    continue;
                }
                let back = (0..24).map(|i| [from[0] - a * i, y, from[2] - b * i]).find(|at| self.get(*at).rock());
                let Some(back) = back else { continue };
                let fold = (f64::from(k) * 1.9).sin() * 1.1;
                let out = round(1.8 + fold + (peak - f64::from(y)) * 0.11 + luck.at(k, y >> 3, 6) * 0.9).max(1);
                for i in 1..=out {
                    let at = [back[0] + a * i, y, back[2] + b * i];
                    if matches!(self.get(at), Air | Sheet) {
                        let clear = i == out && k.rem_euclid(3) == 1;
                        self.set(at, if clear { Sheet } else { Ice(Old) });
                    }
                }
                front.push([back[0] + a * out, y, back[2] + b * out]);
            }
        }
        for n in 0..4 {
            let i = (luck.at(n, 7, 0) * front.len() as f64) as usize;
            if let Some(&at) = front.get(i) {
                self.vein(at, 3 + n as usize % 2, n + 60);
            }
        }
    }

    /// The deeper, the older: packed ice turns into blue ice and then into echo ice.
    fn age(&mut self) {
        for at in every_place() {
            let tile = self.get(at);
            if !tile.rock() {
                continue;
            }
            let fine = at.map(f64::from);
            let deep = fine[1] + self.bump(fine, [7., 5., 7.], 11) * 9.;
            let age = match deep {
                ..15.5 if self.bump(fine, [6., 4., 6.], 12) > -0.06 => Oldest,
                ..21. => Old,
                _ => continue,
            };
            // Beside the lake ice has grown over the bare stone as well.
            let frozen = deep < 18.5 && self.bump(fine, [7., 5., 7.], 18) > -0.1;
            self.set(at, if frozen && matches!(tile, Wall(_)) { Soil(age) } else { tile.aged(age) });
        }
    }

    /// The closest rock with an open side.
    fn wall(&self, at: At) -> Option<At> {
        let near = |r: i32| (-r..=r).flat_map(move |a| (-3..=3).flat_map(move |b| (-r..=r).map(move |c| [a, b, c])));
        near(8)
            .filter(|off| {
                let at = step(at, *off);
                self.get(at).rock() && SIX.iter().any(|side| self.get(step(at, *side)) == Air)
            })
            .min_by_key(|[a, b, c]| a * a + b * b * 3 + c * c)
            .map(|off| step(at, off))
    }
    /// Lamps that grow out of a wall, next to each other.
    fn vein(&mut self, at: At, count: usize, kind: i32) {
        let mut cells = vec![at];
        let pick = |i: i32, n: i32, of: usize| (self.luck.at(kind, i, n + 30) * of as f64) as usize;
        for i in 0..400 {
            if cells.len() >= count {
                break;
            }
            let to = step(cells[pick(i, 1, cells.len())], SIX[pick(i, 2, 6)]);
            let shown = SIX.iter().any(|side| matches!(self.get(step(to, *side)), Air | Water));
            let firm = self.get(to).rock() || matches!(self.get(to), Ice(_));
            if firm && shown && !cells.contains(&to) {
                cells.push(to);
            }
        }
        for at in cells {
            self.set(at, Lamp);
        }
    }
    /// Lights where there is something to see or to walk on. Between them it is dark.
    fn lamps(&mut self) {
        let [start, end] = self.plan.ends;
        let luck = self.luck;
        let mut wanted = Vec::new();
        let mut x = start + 7.;
        let mut side = 1.;
        while x < end - 4. {
            let n = x as i32;
            let low = luck.at(n, 11, 0) < 0.45;
            let y = match self.plan.shelf(x) {
                Some(level) if side < 0. => f64::from(level) + 3.,
                _ if low => f64::from(LAKE) + mix(2., 7., luck.at(n, 12, 0)),
                _ => mix(f64::from(LAKE) + 10., self.top(x) - 8., luck.at(n, 12, 0)),
            };
            wanted.push([x, y, self.plan.mid(x, y) + side * self.half(x, y)]);
            side = -side;
            x += 3.5 + luck.at(n, 13, 0) * 3.5;
        }
        for bridge in &self.plan.bridges {
            let [x, y] = [bridge.x, bridge.y].map(f64::from);
            wanted.push([x + 3., y + 3., self.plan.mid(x, y) + self.half(x, y)]);
        }
        for grotto in &self.plan.grottoes {
            let ([x, y, z], [wide, tall, deep]) = (grotto.at, grotto.size);
            let back = (z - self.plan.mid(x, y)).signum();
            wanted.push([x - wide * 0.7, y + 2.5, z + back * deep * 0.6]);
            wanted.push([x + wide * 0.4, y + tall * 0.8, z + back * deep * 0.5]);
        }
        wanted.extend(self.lights.iter().copied());
        for (i, at) in wanted.into_iter().enumerate() {
            if let Some(at) = self.wall(at.map(round)) {
                self.vein(at, 4 + (luck.at(i as i32, 14, 0) * 4.) as usize, i as i32);
            }
        }
        // More of them in the bed of the lake, which shine through the ice.
        let mut x = start + 14.;
        while x < end - 12. {
            let n = x as i32;
            let z = self.plan.mid(x, f64::from(LAKE)) + (luck.at(n, 15, 0) - 0.5) * 12.;
            let at = |y| [n, y, round(z)];
            if self.get(at(LAKE - 2)) == Water
                && let Some(bed) = (1..LAKE).rev().find(|y| self.get(at(*y)) != Water)
                && self.get(at(bed)).rock()
            {
                self.vein(at(bed), 3 + (luck.at(n, 16, 0) * 4.) as usize, n + 100);
            }
            x += 2.5 + luck.at(n, 17, 0) * 3.;
        }
        // And some that the ice has closed in.
        let mut x = start + 16. + luck.at(0, 18, 0) * 8.;
        while x < end - 14. {
            let n = x as i32;
            let z = round(self.plan.mid(x, f64::from(LAKE)) + (luck.at(n, 19, 0) - 0.5) * 10.);
            let mut at = [n, LAKE, z];
            for i in 0..2 + (luck.at(n, 20, 0) * 3.) as i32 {
                if self.get(at) == Sheet {
                    self.set(at, Lamp);
                }
                at = step(at, SIX[2 + (luck.at(n, 21, i) * 4.) as usize]);
            }
            x += 8. + luck.at(n, 22, 0) * 8.;
        }
    }

    /// Spreads the light of the lamps through everything that is open.
    fn shine(&mut self) {
        let mut queue = VecDeque::new();
        for at in every_place() {
            if self.get(at) == Lamp {
                queue.extend(SIX.map(|side| (step(at, side), LIGHT - 1)));
            }
        }
        // The brightest come first, so that no place is lit twice.
        while let Some((at, level)) = queue.pop_front() {
            let Some(i) = index(at) else { continue };
            if matches!(self.cells[i], Air | Water | Sheet | Hide(_)) && self.light[i] < level {
                self.light[i] = level;
                queue.extend(SIX.map(|side| (step(at, side), level - 1)));
            }
        }
    }

    /// Plants stand in gardens around the light. Other places belong to icicles, crystals or snow, and some stay bare.
    fn grow(&mut self) {
        let luck = self.luck;
        let gardens: Vec<_> = self.plan.grottoes.iter().map(|g| (g.at, g.size)).collect();
        let mut grown = Vec::new();
        for at in every_place() {
            if self.get(at) != Air || self.taken.contains(&at) {
                continue;
            }
            let fine = at.map(f64::from);
            let [x, y, z] = at;
            let n = luck.at(x, y, z);
            let noise = |size: f64, kind: i32| luck.noise(fine.map(|v| v / size), kind);
            let below = self.get([x, y - 1, z]);
            if below.rock() || matches!(below, Ice(_)) {
                let garden = gardens.iter().any(|(at, size)| (0..3).all(|i| (fine[i] - at[i]).abs() < size[i] + 1.));
                let patch = noise(5., 13) + if garden { 0.12 } else { 0. };
                let snow = noise(6., 14);
                let light = self.lit(at);
                if light > 3 && patch > 0.54 && n < (patch - 0.42) * 2.8 {
                    let what = match luck.at(x, y, z + 99) {
                        _ if patch < 0.62 => Moss,
                        m if m < 0.05 => Mimosa,
                        m if m < 0.6 => Fern,
                        _ => Flower,
                    };
                    grown.push((at, what));
                } else if patch < 0.54 && snow > 0.58 {
                    grown.push((at, Snow(1 + ((snow - 0.58) * 20. + n) as u8 % 4)));
                } else if patch < 0.3 && n > 0.5 && matches!(below, Wall(_) | Soil(_)) {
                    // Nowhere in the way of somebody who walks.
                    grown.push((at, Crystal(true)));
                }
            }
            if self.get([x, y + 1, z]).rock() && y > LAKE + 2 {
                let patch = luck.noise([fine[0] / 4., fine[1] / 6., fine[2] / 4.], 15);
                let free = self.room([x, y + 1, z]);
                let long = (2 + ((patch - 0.66) * 12. + n * 2.) as i32).min(free - 3);
                let cold = self.lit(at).max(self.lit([x, y - long + 1, z])) <= COLD;
                if patch > 0.66 && n > 0.35 && free > 4 && cold {
                    grown.extend((0..long).map(|i| {
                        let part = match long - i {
                            1 => Spike::Tip,
                            2 => Spike::Frustum,
                            _ if i == 0 => Spike::Base,
                            _ => Spike::Middle,
                        };
                        ([x, y - i, z], Icicle(part, i == 0))
                    }));
                } else if patch < 0.24 && n > 0.6 && free > 4 {
                    grown.push((at, Crystal(false)));
                }
            }
            // Blossoms listen to the oldest ice.
            if n > 0.975 && y < LAKE + 9 {
                let way = (2..6).find(|way| matches!(self.get(step(at, SIX[*way].map(|v| -v))), Wall(Oldest) | Soil(Oldest)));
                grown.extend(way.map(|way| (at, Blossom(way as u8))));
            }
        }
        for (at, tile) in grown {
            self.put(at, tile);
        }
        // One winter heart in the last grotto beside the lake.
        let heart = gardens.last().and_then(|([x, y, z], _)| {
            let [x, y, z] = [*x, *y, *z].map(round);
            let spots = (-4..=4).flat_map(|a| (-4..=4).map(move |b| [x + a, y + 1, z + b]));
            let free = |at: &At| (self.get(*at) == Air || self.get(*at).grows().is_some()) && self.get(step(*at, DOWN)).rock();
            spots.filter(free).min_by_key(|[a, _, b]| (a - x).pow(2) + (b - z).pow(2))
        });
        if let Some(at) = heart {
            self.set(at, Heart);
        }
        // What a plant stands on may be stone in the world, where it would not hold.
        for at in every_place() {
            let tile = self.get(at);
            let Some([a, b, c]) = tile.grows() else { continue };
            let foot = [at[0] - a, at[1] - b, at[2] - c];
            match self.get(foot) {
                Wall(age) | Ledge(age) if tile.plant() => self.set(foot, Soil(age)),
                _ => {}
            }
        }
    }
}

impl Layout {
    pub fn new(seed: u64) -> Self {
        let luck = Luck((seed ^ seed >> 32) as i32);
        let size = SIZE.iter().product::<i32>() as usize;
        let (cells, light) = (vec![Wall(Young); size], vec![0; size]);
        let mut ravine = Ravine { plan: Plan::new(seed), luck, cells, light, lights: Vec::new(), taken: HashSet::new() };
        ravine.carve();
        ravine.shelf();
        ravine.bridges();
        ravine.fall();
        ravine.tunnels();
        ravine.icicles();
        ravine.age();
        ravine.whale();
        ravine.lamps();
        ravine.shine();
        ravine.grow();
        Self::kept(&ravine)
    }

    /// Forgets the rock that is far from the crevasse.
    fn kept(ravine: &Ravine) -> Self {
        let tiles = Tile::every();
        let number = |tile: Tile| tiles.iter().position(|t| *t == tile).map_or(OUTSIDE, |i| i as u8);
        let mut cells = vec![OUTSIDE; ravine.cells.len()];
        let mut edge: Vec<_> = every_place().filter(|at| !ravine.get(*at).rock()).collect();
        for at in &edge {
            cells[index(*at).unwrap()] = number(ravine.get(*at));
        }
        for _ in 0..SHELL {
            let mut next = Vec::new();
            for at in edge.iter().flat_map(|at| SIX.map(|side| step(*at, side))) {
                if let Some(i) = index(at)
                    && cells[i] == OUTSIDE
                {
                    cells[i] = number(ravine.get(at));
                    next.push(at);
                }
            }
            edge = next;
        }
        Self { cells, tiles }
    }

    /// `None` is the world outside, which stays as it is.
    pub fn tile(&self, at: At) -> Option<Tile> {
        self.tiles.get(usize::from(self.cells[index(at)?])).copied()
    }

    /// Every column of the crevasse with its lowest and its highest block.
    pub fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        let [w, h, l] = SIZE;
        let columns = (0..l).flat_map(|z| (0..w).map(move |x| [x, z]));
        let known = |[x, z]: [i32; 2], y: i32| self.tile([x, y, z]).is_some();
        columns
            .filter_map(|at| Some((at, [(0..h).find(|y| known(at, *y))?, (0..h).rev().find(|y| known(at, *y))?])))
            .collect()
    }

    /// Rock that holds nothing up and holds no water back. A cave of the world may break through it.
    pub fn loose(&self, at: At) -> bool {
        let beside = |side: At| self.tile(step(at, side)).is_none_or(|tile| tile.rock() || tile == Air);
        at[1] > LAKE + 1 && matches!(self.tile(at), Some(Wall(_) | Soil(_))) && SIX.into_iter().all(beside)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;

    // The last eight have whole whales, in the lake and then in the wall.
    const SEEDS: [u64; 20] =
        [0, 3, 77, u64::MAX / 3, 104, 815, 12345678, 332119, 9, 31, 2024, u64::MAX, 1, 5, 7, 30, 8, 29, 74, 84];
    static ALL: LazyLock<Vec<(Plan, Layout)>> = LazyLock::new(|| {
        let threads = SEEDS.map(|seed| std::thread::spawn(move || (Plan::new(seed), Layout::new(seed))));
        threads.into_iter().map(|thread| thread.join().unwrap()).collect()
    });
    fn every(layout: &Layout) -> impl Iterator<Item = (At, Tile)> {
        every_place().filter_map(|at| layout.tile(at).map(|tile| (at, tile)))
    }

    /// Somebody can walk from the end of the first tunnel down to the lake, into every grotto and out at the far end.
    #[test]
    fn one_way_leads_through_it_all() {
        for (seed, (plan, layout)) in SEEDS.into_iter().zip(ALL.iter()) {
            let tile = |at| layout.tile(at).unwrap_or(Wall(Young));
            let free = |at| matches!(tile(at), Air | Snow(_) | Moss | Flower | Fern | Mimosa | Heart | Blossom(_));
            let stand = |at: At| free(at) && free(step(at, SIX[0])) && tile(step(at, DOWN)).solid();
            let close = |at: &At, [x, y, z]: [f64; 3], far: f64| {
                (0..3).all(|i| (f64::from(at[i]) - [x, y + 1., z][i]).abs() < far)
            };
            let [near, last] = [0, 1].map(|i| *plan.tunnels[i].last().unwrap());
            let start = every_place().find(|at| close(at, near, 2.) && stand(*at)).unwrap();
            let mut seen = HashSet::new();
            let mut todo = vec![start];
            while let Some(at) = todo.pop() {
                if !seen.insert(at) {
                    continue;
                }
                for side in &SIX[2..] {
                    for up in -1..=1 {
                        let to = step(at, [side[0], up, side[2]]);
                        let clear = match up {
                            1 => free(step(at, [0, 2, 0])),
                            -1 => free(step(to, [0, 2, 0])),
                            _ => true,
                        };
                        if clear && stand(to) {
                            todo.push(to);
                        }
                    }
                }
            }
            assert!(seen.iter().any(|at| close(at, last, 2.)), "{seed}: the far tunnel");
            for grotto in &plan.grottoes {
                assert!(seen.iter().any(|at| close(at, grotto.at, 3.)), "{seed}: a grotto at {:?}", grotto.at);
            }
            let ice = seen.iter().filter(|at| tile(step(**at, DOWN)) == Sheet).count();
            assert!(ice > 300, "{seed}: {ice} blocks of ice to walk on");
        }
    }

    #[test]
    fn everything_grows_on_something() {
        for (_, layout) in ALL.iter() {
            for (at, tile) in every(layout) {
                let Some([a, b, c]) = tile.grows() else { continue };
                let foot = layout.tile([at[0] - a, at[1] - b, at[2] - c]);
                let holds = match tile {
                    Icicle(_, false) => matches!(foot, Some(Icicle(..))),
                    Icicle(_, true) | Crystal(_) => foot.is_some_and(Tile::solid),
                    // Snow does not lie on clear ice, and frost plants need ice or calcite.
                    Snow(_) => foot.is_some_and(|f| f.rock() || matches!(f, Ice(_))),
                    _ => matches!(foot, Some(Soil(_) | Ice(_))),
                };
                assert!(holds, "{at:?} {tile:?} on {foot:?}");
                assert!(!layout.loose([at[0] - a, at[1] - b, at[2] - c]));
            }
        }
    }

    #[test]
    fn icicles_hang_where_it_is_dark() {
        for (_, layout) in ALL.iter() {
            let lamps: Vec<_> = every(layout).filter(|(_, tile)| *tile == Lamp).map(|(at, _)| at).collect();
            let tips = every(layout).filter(|(_, tile)| matches!(tile, Icicle(Spike::Tip, _)));
            for (at, _) in tips {
                // Light loses one level with each step, so it can only be this bright close by.
                let near = |lamp: &At| (0..3).map(|i| (at[i] - lamp[i]).abs()).sum::<i32>() <= i32::from(LIGHT - COLD) / 2;
                assert!(!lamps.iter().any(near), "{at:?}");
            }
        }
    }

    #[test]
    fn nothing_leaks() {
        for (_, layout) in ALL.iter() {
            for (at, tile) in every(layout) {
                let beside = |side| layout.tile(step(at, side));
                if tile == Water {
                    for side in SIX {
                        let next = beside(side);
                        assert!(next.is_some_and(|t| t == Water || t.solid()), "{at:?} flows into {next:?}");
                    }
                }
                // The world outside may hold water or lava, so the crevasse never touches it.
                if !tile.rock() {
                    assert!(SIX.into_iter().all(|side| beside(side).is_some()), "{at:?} {tile:?} touches the world");
                }
            }
        }
    }

    /// A whole whale lies in the open, where nobody walks through it, and light falls on it.
    #[test]
    fn a_whale_can_be_seen() {
        let mut found = 0;
        for (seed, (plan, layout)) in SEEDS.into_iter().zip(ALL.iter()) {
            let hearts: Vec<_> = every(layout).filter(|(_, tile)| matches!(tile, Tile::Whale(_))).collect();
            let hides = every(layout).filter(|(_, tile)| matches!(tile, Hide(_))).count();
            let Some(bed) = plan.whale.as_ref().and_then(|whale| whale.whole) else {
                assert!(hearts.is_empty() && hides == 0, "{seed}");
                continue;
            };
            let &[(heart, tile)] = &hearts[..] else { panic!("{seed}: {} whales", hearts.len()) };
            assert_eq!(tile, Tile::Whale(bed));
            let body = bed.body().iter().filter(|(_, high)| **high > 0).count();
            assert!(hides * 3 > body, "{seed} {bed:?}: {hides} of {body}");
            let near = |at: At| (0..3).map(|i| (at[i] - heart[i]).pow(2)).sum::<i32>() < 120;
            let lamps = every(layout).filter(|(at, tile)| *tile == Lamp && near(*at)).count();
            assert!(lamps > 7, "{seed} {bed:?}: {lamps} lamps");
            found += 1;
        }
        assert!(found > 7);
    }

    #[test]
    fn no_two_are_alike() {
        let kinds = |f: fn(&Plan, &Layout) -> String| ALL.iter().map(|(p, l)| f(p, l)).collect::<HashSet<_>>().len();
        let count = |l: &Layout, tile: Tile| every(l).filter(|(_, t)| *t == tile).count();
        assert!(kinds(|p, _| format!("{:?}", p.bridges.iter().map(|b| [b.x, b.y]).collect::<Vec<_>>())) == SEEDS.len());
        assert!(kinds(|p, _| format!("{:?} {}", p.fall.as_ref().map(|f| f.way), p.whale.is_some())) > 3);
        for (_, layout) in ALL.iter() {
            assert!(count(layout, Sheet) > 500 && count(layout, Water) > 2500);
            assert_eq!(count(layout, Heart), 1);
            // Horizon lists 1024 lamps around the camera for shaders.
            assert!((70..500).contains(&count(layout, Lamp)));
        }
        assert!(Layout::new(77).cells == ALL[2].1.cells);
    }
}
