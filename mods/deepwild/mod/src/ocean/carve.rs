//! Carves the sea and its caves, one chunk at a time. A feature does it before structures, ores and plants come, so that
//! those already find the water. Every chunk only changes itself and never looks further than a few blocks over its edge.
use super::{
    chart::{BOTTOM, Chart, Column, Sea, TOP, WATER},
    net,
    noise::{chance, noise, patch},
};
use crate::{Pos, place::deep};
use std::sync::Arc;

/// Blocks around the chunk that are drawn too, so that walls know about the water on the other side.
const MARGIN: i32 = 3;
const WIDE: usize = (16 + 2 * MARGIN) as usize;
/// The highest block of a well, and how high the ground over one may be.
const SKY: i32 = 92;
const WELL: [i32; 2] = [64, 88];
const TALL: usize = (TOP - BOTTOM + 1) as usize;
/// Rock that stays between the caves and the ground.
const COVER: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fill {
    Rock,
    Water,
    Air,
    /// Air of a well, which is open to the sky.
    Sky,
}
/// What is in the world before the sea.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Old {
    Air,
    Water,
    /// Water that rises over a hot block.
    Bubbles,
    Magma,
    /// What clings to rock and would be a hole in the water.
    Lichen,
    Lava,
    Rock,
    /// Sand and gravel, which would fall into the water.
    Heap,
    /// Grass, and earth under it.
    Ground,
    Bedrock,
    Other,
}
pub fn old(name: &str) -> Old {
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "air" | "cave_air" | "void_air" => Old::Air,
        "water" => Old::Water,
        "bubble_column" => Old::Bubbles,
        "magma_block" => Old::Magma,
        "glow_lichen" | "sculk_vein" => Old::Lichen,
        "lava" => Old::Lava,
        "bedrock" => Old::Bedrock,
        "sand" | "red_sand" | "gravel" | "suspicious_sand" | "suspicious_gravel" => Old::Heap,
        "dirt" | "grass_block" | "coarse_dirt" | "podzol" | "mud" | "clay" | "snow_block" | "moss_block" => Old::Ground,
        "stone" | "deepslate" | "granite" | "diorite" | "andesite" | "tuff" | "calcite" | "dripstone_block" | "smooth_basalt" => Old::Rock,
        "deepwild:silt" => Old::Ground,
        "prismarine" | "dark_prismarine" | "deepwild:river_stone" | "deepwild:stone_prismarine_ore" | "deepwild:deepslate_prismarine_ore" => Old::Rock,
        name if name.ends_with("_ore") => Old::Rock,
        _ => Old::Other,
    }
}

/// The world as the sea needs it, so that tests can do without the game.
pub trait World {
    fn height(&mut self, x: i32, z: i32) -> Option<i32>;
    fn name(&mut self, at: Pos) -> &'static str;
    fn put(&mut self, at: Pos, name: &'static str);
}

/// What a chunk of the sea looks like: everything that is open in it, and a few blocks around.
pub struct Plan {
    pub sea: Arc<Sea>,
    low: [i32; 2],
    pub columns: Vec<Column>,
    ground: Vec<i32>,
    cells: Vec<Fill>,
    /// A crack in the wall with room for one eel.
    pub den: Option<Den>,
}
/// The outer block of a crack, and the way out of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Den {
    pub at: Pos,
    pub out: [i32; 2],
}
impl Plan {
    /// `None` where no sea is near.
    pub fn new(seed: i64, chunk: [i32; 2], mut height: impl FnMut(i32, i32) -> Option<i32>) -> Option<Self> {
        let sea = Chart::of(seed).near(chunk[0] * 16 + 8, chunk[1] * 16 + 8)?;
        let low = chunk.map(|v| v * 16 - MARGIN);
        let all = || (0..WIDE as i32).flat_map(move |x| (0..WIDE as i32).map(move |z| [low[0] + x, low[1] + z]));
        // Nothing of it reaches this far in most chunks at the rim.
        let inside: Vec<f32> = all().map(|[x, z]| sea.inside(x, z)).collect();
        if inside.iter().all(|v| *v < -(net::REACH as f32)) {
            return None;
        }
        let ground: Vec<i32> = all().map(|[x, z]| height(x, z)).collect::<Option<_>>()?;
        let lowest = |n: usize| {
            let (x, z) = ((n / WIDE) as i32, (n % WIDE) as i32);
            let near = [[0, 0], [-3, 0], [3, 0], [0, -3], [0, 3]].map(|[a, b]| [(x + a).clamp(0, WIDE as i32 - 1), (z + b).clamp(0, WIDE as i32 - 1)]);
            near.iter().map(|[x, z]| ground[*x as usize * WIDE + *z as usize]).min().unwrap_or_default()
        };
        let columns: Vec<Column> = all().enumerate().map(|(n, [x, z])| sea.column(x, z, lowest(n))).collect();
        let mut plan = Self { sea, low, columns, ground, cells: vec![Fill::Rock; WIDE * WIDE * TALL], den: None };
        plan.open();
        plan.wells(height)?;
        plan.pockets();
        plan.crack(chunk);
        Some(plan)
    }
    fn at(&self, [x, y, z]: Pos) -> Option<usize> {
        let [i, k] = [x - self.low[0], z - self.low[1]];
        let fits = (0..WIDE as i32).contains(&i) && (0..WIDE as i32).contains(&k) && (BOTTOM..=TOP).contains(&y);
        fits.then(|| (i as usize * WIDE + k as usize) * TALL + (y - BOTTOM) as usize)
    }
    /// What a block becomes. Everything outside of the drawing is rock.
    pub fn get(&self, at: Pos) -> Fill {
        self.at(at).map_or(Fill::Rock, |n| self.cells[n])
    }
    pub fn column(&self, x: i32, z: i32) -> &Column {
        &self.columns[((x - self.low[0]) as usize) * WIDE + (z - self.low[1]) as usize]
    }
    fn open(&mut self) {
        let (sea, low) = (self.sea.clone(), self.low);
        let high = low.map(|v| v + WIDE as i32 - 1);
        let near = self.columns.iter().any(|c| c.inside > -(net::REACH as f32) && c.inside < 20.);
        let patch = near.then(|| sea.net().patch(low, high));
        let bridges = self.columns.iter().any(|c| c.inside > 10.).then(|| Bridges::new(&sea, low));
        for (n, column) in self.columns.iter().enumerate() {
            let [x, z] = [low[0] + (n / WIDE) as i32, low[1] + (n % WIDE) as i32];
            let cells = &mut self.cells[n * TALL..(n + 1) * TALL];
            let mut set = |y: i32| cells[(y - BOTTOM) as usize] = if y <= WATER { Fill::Water } else { Fill::Air };
            if column.inside > 0. {
                for y in (column.floor as i32 - 2).max(BOTTOM)..=(column.roof as i32).min(TOP) {
                    let bridge = bridges.as_ref().map_or([9.; 2], |b| b.at([x, y, z]));
                    if column.open(sea.seed, [x, y, z], bridge) {
                        set(y);
                    }
                }
            }
            if let Some(patch) = &patch
                && column.inside < 20.
            {
                for y in net::LOW..net::HIGH.min(self.ground[n] - COVER) {
                    if sea.net().open(patch, [x, y, z], [column.inside, column.lid]) {
                        set(y);
                    }
                }
            }
        }
    }
    /// Holes in the ground that lead down into a tunnel.
    fn wells(&mut self, mut height: impl FnMut(i32, i32) -> Option<i32>) -> Option<()> {
        let sea = self.sea.clone();
        let chunk = self.low.map(|v| v + MARGIN + 8);
        for [x, y, z] in sea.net().wells.iter().filter(|[x, _, z]| (x - chunk[0]).abs() < 24 && (z - chunk[1]).abs() < 24) {
            // Every chunk it reaches asks for the height of the same column.
            let ground = height(*x, *z)?;
            if !(WELL[0]..=WELL[1]).contains(&ground) {
                continue;
            }
            for n in 0..WIDE * WIDE {
                let at = [self.low[0] + (n / WIDE) as i32, self.low[1] + (n % WIDE) as i32];
                let off = ((at[0] - x) as f32).hypot((at[1] - z) as f32);
                if off > 13. {
                    continue;
                }
                for up in y - 2..=SKY {
                    let rim = 4.4 + (up - ground + 5).max(0) as f32 * 0.5;
                    let rough = (noise(sea.seed ^ 81, [at[0] as f32 / 4., up as f32 / 4., at[1] as f32 / 4.]) - 0.5) * 3.;
                    if off + rough < rim.min(10.) {
                        self.cells[n * TALL + (up - BOTTOM) as usize] = if up <= WATER { Fill::Water } else { Fill::Sky };
                    }
                }
            }
        }
        Some(())
    }
    /// Air that is caught under the roof.
    fn pockets(&mut self) {
        let sea = self.sea.clone();
        let chunk = self.low.map(|v| v + MARGIN + 8);
        for pocket in &sea.net().pockets {
            let [x, y, z] = pocket.at;
            if (x - chunk[0]).abs() > 20 || (z - chunk[1]).abs() > 20 {
                continue;
            }
            for (a, b) in (-5..=5).flat_map(|a| (-5..=5).map(move |b| (a, b))) {
                let Some(n) = self.at([x + a, y, z + b]) else { continue };
                let under = self.ground[n / TALL] - COVER;
                for up in 0..5 {
                    let size = [a as f32 / pocket.wide, (up as f32 - 0.3) / 4.2, b as f32 / pocket.wide];
                    let rough = (chance(sea.seed ^ 82, [x + a, y + up, z + b]) - 0.5) * 0.16;
                    if size.iter().map(|v| v * v).sum::<f32>().sqrt() + rough < 1. && y + up < under && self.cells[n + up as usize] == Fill::Rock {
                        self.cells[n + up as usize] = Fill::Air;
                    }
                }
            }
        }
    }
}

impl Plan {
    /// Cuts a crack into the wall beside a current, one block wide and two deep. It lies well inside of the chunk, so that
    /// its neighbours don't have to know of it.
    fn crack(&mut self, chunk: [i32; 2]) {
        let sea = self.sea.clone();
        if !self.columns.iter().any(|c| c.inside < -12.) || chance(sea.seed ^ 83, [chunk[0], 0, chunk[1]]) > 0.7 {
            return;
        }
        let fits = |[x, _, z]: Pos| [x - chunk[0] * 16, z - chunk[1] * 16].iter().all(|v| (2..14).contains(v));
        let mut best: Option<(i32, Den)> = None;
        for (point, way) in sea.net().runs(chunk) {
            let [x, y, z] = point.map(|v| v.floor() as i32);
            for ([a, b], up) in [[1, 0], [-1, 0], [0, 1], [0, -1]].into_iter().flat_map(|out| [0, 1, -1, 2].map(|up| (out, up))) {
                if (a as f32 * way[0] + b as f32 * way[2]).abs() > 0.55 || y + up > WATER - 3 {
                    continue;
                }
                let at = |deep: i32, rise: i32, side: i32| [x - a * deep + b * side, y + up + rise, z - b * deep + a * side];
                let Some(wall) = (0..8).find(|n| self.get(at(*n, 0, 0)) != Fill::Water) else { continue };
                let solid = (0..4).all(|n| [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].iter().all(|[rise, side]| self.get(at(wall + n, *rise, *side)) == Fill::Rock));
                let den = Den { at: at(wall, 0, 0), out: [a, b] };
                if wall >= 2 && solid && fits(den.at) && fits(at(wall + 1, 0, 0)) && best.is_none_or(|(old, _)| wall < old) {
                    best = Some((wall, den));
                }
            }
        }
        let Some((_, den)) = best else { return };
        for deep in 0..2 {
            let n = self.at([den.at[0] - den.out[0] * deep, den.at[1], den.at[2] - den.out[1] * deep]);
            self.cells[n.expect("a crack lies in its chunk")] = Fill::Water;
        }
        self.den = Some(den);
    }
}

/// The noises of the bridges on a net of points, every fourth block.
struct Bridges {
    low: [i32; 2],
    wide: usize,
    points: Vec<[f32; 2]>,
}
const STEP: i32 = 4;
impl Bridges {
    fn new(sea: &Sea, low: [i32; 2]) -> Self {
        let low = low.map(|v| v.div_euclid(STEP));
        let wide = WIDE / STEP as usize + 3;
        let high = (TOP - BOTTOM) / STEP + 2;
        let side = || 0..wide as i32;
        let all = side().flat_map(|x| side().flat_map(move |z| (0..high).map(move |y| [(low[0] + x) * STEP, BOTTOM + y * STEP, (low[1] + z) * STEP])));
        Self { low, wide, points: all.map(|at| sea.bridge(at)).collect() }
    }
    fn at(&self, [x, y, z]: Pos) -> [f32; 2] {
        let high = ((TOP - BOTTOM) / STEP + 2) as usize;
        let [i, k] = [x.div_euclid(STEP) - self.low[0], z.div_euclid(STEP) - self.low[1]].map(|v| v as usize);
        let j = ((y - BOTTOM) / STEP) as usize;
        let [u, v, w] = [x, y - BOTTOM, z].map(|v| v.rem_euclid(STEP) as f32 / STEP as f32);
        let point = |a: usize, b: usize, c: usize| self.points[((i + a) * self.wide + k + c) * high + j + b];
        let mix = |p: [f32; 2], q: [f32; 2], t: f32| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        let line = |a, c| mix(point(a, 0, c), point(a, 1, c), v);
        mix(mix(line(0, 0), line(1, 0), u), mix(line(0, 1), line(1, 1), u), w)
    }
}

pub const SIX: [Pos; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
fn beside(at: Pos, by: Pos) -> Pos {
    std::array::from_fn(|i| at[i] + by[i])
}
const AIR: &str = "minecraft:cave_air";
pub const BLOCKS: [&str; 17] = [
    "minecraft:water", "minecraft:air", AIR, "minecraft:stone", "minecraft:deepslate", "minecraft:gravel", "minecraft:clay", "minecraft:sand",
    "minecraft:prismarine", "minecraft:dark_prismarine", "minecraft:calcite", "minecraft:dripstone_block", "minecraft:moss_block", RIVER, SILT, VEIN[0], VEIN[1],
];
const RIVER: &str = "deepwild:river_stone";
pub const SILT: &str = "deepwild:silt";
/// Prismarine in stone and in deepslate.
const VEIN: [&str; 2] = ["deepwild:stone_prismarine_ore", "deepwild:deepslate_prismarine_ore"];

/// The rock of the world at a place.
fn rock(at: Pos) -> &'static str {
    if deep(at) { "minecraft:deepslate" } else { "minecraft:stone" }
}
/// Whether the caves around a column are full of dripstone.
pub fn dripping(sea: &Sea, x: i32, z: i32) -> bool {
    patch(sea.seed ^ 93, x, z, 46.) > 0.63
}
/// What the rock becomes where it touches water. `above` is what lies on it.
fn skin(plan: &Plan, at @ [x, y, z]: Pos, above: Fill) -> Option<&'static str> {
    let seed = plan.sea.seed;
    let small = noise(seed ^ 91, at.map(|v| v as f32 / 4.));
    let wide = noise(seed ^ 92, [x as f32 / 15., y as f32 / 11., z as f32 / 15.]);
    let inside = plan.column(x, z).inside;
    if matches!(above, Fill::Air | Fill::Sky) {
        return (small > 0.45 && y >= WATER - 1).then_some("minecraft:moss_block");
    }
    let dry = inside < 0. && dripping(&plan.sea, x, z);
    if above == Fill::Water && !dry {
        return match (inside > 0., y) {
            (true, ..-30) => Some(if wide + small * 0.3 > 0.84 { "minecraft:gravel" } else { SILT }),
            (true, ..18) => Some(if wide + small * 0.3 > 0.6 { SILT } else { "minecraft:gravel" }),
            (true, _) => Some(if wide + small * 0.3 > 0.78 { "minecraft:gravel" } else { "minecraft:sand" }),
            (false, _) if wide > 0.6 => Some("minecraft:gravel"),
            (false, _) => (wide + small * 0.5 > 0.6).then_some(RIVER),
        };
    }
    if dry && small > 0.36 {
        return Some(if small > 0.62 { "minecraft:calcite" } else { "minecraft:dripstone_block" });
    }
    // The nearer the sea, the more prismarine is in the walls. Around each lump the rock has veins of it.
    let rich = 0.03 + 0.2 * (1. + inside / 160.).clamp(0., 1.);
    match wide * 0.7 + small * 0.4 - 0.86 + rich {
        v if v > 0.05 && small > 0.7 && y < 0 => Some("minecraft:dark_prismarine"),
        v if v > 0.05 => Some("minecraft:prismarine"),
        v if v > -0.03 && chance(seed ^ 94, at) < 0.6 => Some(VEIN[usize::from(deep(at))]),
        _ => None,
    }
}

/// Makes the sea in one chunk. Tells what it looks like if anything of it is there.
pub fn carve(world: &mut dyn World, seed: i64, chunk: [i32; 2]) -> Option<Plan> {
    let plan = Plan::new(seed, chunk, |x, z| world.height(x, z))?;
    let mut changed = false;
    for (a, b) in (0..16).flat_map(|a| (0..16).map(move |b| (a, b))) {
        let [x, z] = [chunk[0] * 16 + a, chunk[1] * 16 + b];
        for y in BOTTOM..=TOP {
            let at = [x, y, z];
            let fill = plan.get(at);
            if fill != Fill::Rock {
                changed = true;
                // The bedrock is rough, and its tips stand in the water.
                if y < BOTTOM + 2 && old(world.name(at)) == Old::Bedrock {
                    continue;
                }
                match fill {
                    Fill::Water => world.put(at, "minecraft:water"),
                    Fill::Sky => world.put(at, "minecraft:air"),
                    _ => world.put(at, AIR),
                }
                continue;
            }
            let near = SIX.map(|by| plan.get(beside(at, by)));
            let wet = near.contains(&Fill::Water);
            if !wet {
                // A second layer closes the corners, where water could still run through.
                let close = y <= WATER && SIX.iter().any(|by| SIX.iter().any(|on| plan.get(beside(beside(at, *by), *on)) == Fill::Water));
                let open = near.iter().any(|fill| *fill != Fill::Rock);
                if close && matches!(old(world.name(at)), Old::Air | Old::Lava) {
                    world.put(at, rock(at));
                } else if open && near[1] != Fill::Rock && old(world.name(at)) == Old::Heap {
                    world.put(at, rock(at));
                }
                continue;
            }
            match old(world.name(at)) {
                Old::Bedrock | Old::Other | Old::Ground if near[1] == Fill::Rock => {}
                Old::Bedrock => {}
                kind => {
                    let heavy = |name: &str| matches!(name, "minecraft:gravel" | "minecraft:sand") && near[1] != Fill::Rock;
                    let name = skin(&plan, at, near[0]).filter(|name| !heavy(name));
                    if let Some(name) = name.or((kind != Old::Rock).then(|| rock(at))) {
                        world.put(at, name);
                    }
                }
            }
        }
    }
    changed.then_some(plan)
}
