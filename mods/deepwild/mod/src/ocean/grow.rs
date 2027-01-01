//! What stands and hangs in the finished sea and its caves: chimneys on the bottom, star kelp on the shelf, and ribbons,
//! bells and dripstone in the caves. It comes last, takes away what the game left in the water, and only changes its chunk.
use super::{
    carve::{Old, SILT, World, dripping, old},
    chart::{BOTTOM, Chart, Sea, TOP, WATER},
    net::{self, WIDE},
    noise::{chance, noise},
    stream::{Push, pushes, strongest},
};
use crate::Pos;

const TALL: usize = (TOP - BOTTOM + 2) as usize;
const WET: &str = "minecraft:water";
const VENT: [&str; 2] = ["deepwild:vent[open=false,axis=y]", "deepwild:vent[open=true,axis=y]"];
const RISING: &str = "minecraft:bubble_column[drag=false]";
const KELP: [&str; 2] = ["deepwild:star_kelp[root=true,waterlogged=true]", "deepwild:star_kelp[root=false,waterlogged=true]"];
const BUD: &str = "deepwild:star_bud[lit=true,waterlogged=true]";
const WORMS: &str = "deepwild:tube_worms[waterlogged=true]";
/// Ribbons: still, and leaning to the south, west, north and east.
const RIBBONS: [[&str; 2]; 5] = [
    ["deepwild:ribbon_weed[half=lower,flow=none,waterlogged=true]", "deepwild:ribbon_weed[half=upper,flow=none,waterlogged=true]"],
    ["deepwild:ribbon_weed[half=lower,flow=south,waterlogged=true]", "deepwild:ribbon_weed[half=upper,flow=south,waterlogged=true]"],
    ["deepwild:ribbon_weed[half=lower,flow=west,waterlogged=true]", "deepwild:ribbon_weed[half=upper,flow=west,waterlogged=true]"],
    ["deepwild:ribbon_weed[half=lower,flow=north,waterlogged=true]", "deepwild:ribbon_weed[half=upper,flow=north,waterlogged=true]"],
    ["deepwild:ribbon_weed[half=lower,flow=east,waterlogged=true]", "deepwild:ribbon_weed[half=upper,flow=east,waterlogged=true]"],
];
const BELL: &str = "deepwild:air_bell[air=3,waterlogged=true]";
const STEMS: [&str; 2] = ["deepwild:air_bell_stem[buds=false,waterlogged=true]", "deepwild:air_bell_stem[buds=true,waterlogged=true]"];
/// From the tip to the foot, hanging and standing.
const DRIPS: [[&str; 4]; 2] = [
    [
        "minecraft:pointed_dripstone[thickness=tip,vertical_direction=down,waterlogged=true]",
        "minecraft:pointed_dripstone[thickness=frustum,vertical_direction=down,waterlogged=true]",
        "minecraft:pointed_dripstone[thickness=middle,vertical_direction=down,waterlogged=true]",
        "minecraft:pointed_dripstone[thickness=base,vertical_direction=down,waterlogged=true]",
    ],
    [
        "minecraft:pointed_dripstone[thickness=tip,vertical_direction=up,waterlogged=true]",
        "minecraft:pointed_dripstone[thickness=frustum,vertical_direction=up,waterlogged=true]",
        "minecraft:pointed_dripstone[thickness=middle,vertical_direction=up,waterlogged=true]",
        "minecraft:pointed_dripstone[thickness=base,vertical_direction=up,waterlogged=true]",
    ],
];
pub fn blocks() -> impl Iterator<Item = &'static str> {
    let few = [WET, RISING, BUD, WORMS, BELL, SILT, "minecraft:gravel"];
    few.into_iter().chain(VENT).chain(KELP).chain(STEMS).chain(RIBBONS.into_iter().flatten()).chain(DRIPS.into_iter().flatten())
}

/// The squares of the map with one group of chimneys.
const VENTS: i32 = 46;
/// Chimneys only stand on ground that is deeper than this.
const DEEP: f32 = -33.;
pub struct Chimney {
    /// The ground below its middle.
    pub at: Pos,
    pub high: i32,
    wide: f32,
}
/// The chimneys of a square. They follow from the map alone, so that every chunk can draw its part of them.
pub fn chimneys(sea: &Sea, square: [i32; 2]) -> Vec<Chimney> {
    let roll = |n: i32| chance(sea.seed ^ 51, [square[0], n, square[1]]);
    if roll(0) > 0.66 {
        return Vec::new();
    }
    let middle = [0, 1].map(|i| (square[i] as f32 + 0.2 + 0.6 * roll(i as i32 + 1)) * VENTS as f32);
    let some = [(0., 8., 1.7), (6.4, 5., 1.2), (5.6, 3., 1.)].into_iter().zip(0..).filter_map(|((off, high, wide), n)| {
        let turn = (roll(3) + n as f32 * 0.36) * std::f32::consts::TAU;
        let [x, z] = [(middle[0] + turn.cos() * off) as i32, (middle[1] + turn.sin() * off) as i32];
        let column = sea.column(x, z, 200);
        let stands = column.inside > 26. && column.floor < DEEP && column.open(sea.seed, [x, column.floor as i32 + 9, z], [9.; 2]);
        stands.then(|| Chimney { at: [x, column.floor as i32, z], high: (high + roll(4 + n) * 5.) as i32, wide })
    });
    some.collect()
}

struct Field<'a> {
    world: &'a mut dyn World,
    /// The currents of the chunk.
    runs: Vec<Push>,
    low: [i32; 2],
    kinds: Vec<Old>,
    /// Where the open sky begins.
    sky: Vec<i32>,
}
impl Field<'_> {
    fn index(&self, [x, y, z]: Pos) -> Option<usize> {
        let [a, b] = [x - self.low[0], z - self.low[1]];
        ((0..16).contains(&a) && (0..16).contains(&b) && (BOTTOM - 1..=TOP).contains(&y)).then(|| (a * 16 + b) as usize * TALL + (y - BOTTOM + 1) as usize)
    }
    fn get(&self, at: Pos) -> Option<Old> {
        self.index(at).map(|n| self.kinds[n])
    }
    fn is_wet(&self, at: Pos) -> bool {
        self.get(at) == Some(Old::Water)
    }
    fn is_solid(&self, at: Pos) -> bool {
        matches!(self.get(at), Some(Old::Rock | Old::Heap | Old::Ground | Old::Bedrock))
    }
    fn put(&mut self, at: Pos, name: &'static str) {
        if let Some(n) = self.index(at) {
            self.world.put(at, name);
            self.kinds[n] = match name.split('[').next().unwrap_or(name) {
                WET => Old::Water,
                "deepwild:vent" => Old::Rock,
                "minecraft:gravel" | SILT => Old::Ground,
                _ => Old::Other,
            };
        }
    }
    /// The blocks of water from here on, upwards or downwards.
    fn water(&self, [x, y, z]: Pos, way: i32, most: i32) -> i32 {
        (0..most).find(|n| !self.is_wet([x, y + n * way, z])).unwrap_or(most)
    }
}

pub fn grow(world: &mut dyn World, seed: i64, chunk: [i32; 2]) -> Option<bool> {
    let low = chunk.map(|v| v * 16);
    let sea = Chart::of(seed).near(low[0] + 8, low[1] + 8)?;
    let columns = || (0..256).map(|n| [low[0] + n / 16, low[1] + n % 16]);
    let inside: Vec<f32> = columns().map(|[x, z]| sea.inside(x, z)).collect();
    if inside.iter().all(|v| *v < -(net::REACH as f32)) {
        return Some(false);
    }
    let sky = columns().map(|[x, z]| world.height(x, z)).collect::<Option<Vec<_>>>()?;
    let mut field = Field { world, runs: Vec::new(), low, kinds: vec![Old::Other; 256 * TALL], sky };
    for (n, [x, z]) in columns().enumerate() {
        for y in BOTTOM - 1..field.sky[n].min(TOP + 1) {
            field.kinds[n * TALL + (y - BOTTOM + 1) as usize] = old(field.world.name([x, y, z]));
        }
    }
    clean(&mut field);
    if inside.iter().any(|v| *v > 20.) {
        smoke(&mut field, &sea);
    }
    if inside.iter().any(|v| *v < 20.) {
        field.runs = pushes(sea.net(), chunk);
    }
    for (n, [x, z]) in columns().enumerate() {
        for y in BOTTOM..field.sky[n].min(WATER + 1) {
            let at = [x, y, z];
            if !field.is_wet(at) {
                continue;
            }
            if field.is_solid([x, y - 1, z]) {
                if inside[n] > 2. { kelp(&mut field, &sea, at) } else { ribbon(&mut field, &sea, at) }
            }
            if inside[n] < 4. && field.is_wet(at) && field.is_solid([x, y + 1, z]) {
                drip(&mut field, &sea, at);
            }
        }
    }
    if inside.iter().any(|v| *v < 0.) && (chunk[0] + chunk[1]) % 2 == 0 {
        bells(&mut field, &sea);
    }
    Some(true)
}

/// Hot blocks, their bubbles and lichen of the game would stand out.
fn clean(field: &mut Field) {
    for n in 0..field.kinds.len() {
        let at @ [x, y, z] = [field.low[0] + (n / TALL / 16) as i32, BOTTOM - 1 + (n % TALL) as i32, field.low[1] + (n / TALL % 16) as i32];
        match field.kinds[n] {
            Old::Bubbles => field.put(at, WET),
            Old::Magma if matches!(field.get([x, y + 1, z]), Some(Old::Water | Old::Bubbles)) => field.put(at, if y < -30 { SILT } else { "minecraft:gravel" }),
            Old::Lichen if y <= WATER && super::carve::SIX.iter().any(|by| field.is_wet(std::array::from_fn(|i| at[i] + by[i]))) => field.put(at, WET),
            _ => {}
        }
    }
}

fn smoke(field: &mut Field, sea: &Sea) {
    let square = |v: i32| v.div_euclid(VENTS);
    let [x, z] = field.low;
    let squares = (square(x - 12)..=square(x + 28)).flat_map(|a| (square(z - 12)..=square(z + 28)).map(move |b| [a, b]));
    for chimney in squares.flat_map(|at| chimneys(sea, at)) {
        let [x, from, z] = chimney.at;
        let top = from + chimney.high;
        for y in from - 3..top {
            let wide = chimney.wide * (1.25 - 0.5 * (y - from) as f32 / chimney.high as f32) + (chance(sea.seed ^ 52, [x, y, z]) - 0.5) * 0.5;
            for (a, b) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
                let at = [x + a, y, z + b];
                if (a as f32).hypot(b as f32) <= wide.max(0.5) && matches!(field.get(at), Some(Old::Water | Old::Rock | Old::Heap | Old::Ground)) {
                    field.put(at, VENT[usize::from(y == top - 1 && a == 0 && b == 0)]);
                }
            }
        }
        let mut y = top;
        while field.is_wet([x, y, z]) {
            field.put([x, y, z], RISING);
            y += 1;
        }
        for n in 0..9 {
            let turn = n as f32 * 0.7 + x as f32;
            let off = chimney.wide + 1.5 + chance(sea.seed ^ 53, [x, n, z]) * 2.4;
            let [p, q] = [x + (turn.cos() * off).round() as i32, z + (turn.sin() * off).round() as i32];
            if let Some(y) = (from - 5..from + 6).find(|y| field.is_wet([p, *y, q]) && field.is_solid([p, y - 1, q])) {
                field.put([p, y, q], WORMS);
            }
        }
    }
}

/// Star kelp on the shelf, up to forty blocks high, each with a bud at its end.
fn kelp(field: &mut Field, sea: &Sea, [x, y, z]: Pos) {
    let luck = |x: i32, z: i32| chance(sea.seed ^ 54, [x, 8, z]);
    let here = luck(x, z);
    if y < 8 || here < 0.974 - 0.05 * noise(sea.seed ^ 55, [x as f32 / 9., 8., z as f32 / 9.]) {
        return;
    }
    // Two of them never stand side by side.
    let crowded = (-1..=1).any(|a| (-1..=1).any(|b| luck(x + a, z + b) > here));
    let high = (11 + (chance(sea.seed ^ 56, [x, 9, z]) * 27.) as i32).min(field.water([x, y, z], 1, 42) - 2).min(WATER - 4 - y);
    if crowded || high < 6 {
        return;
    }
    for up in 0..high {
        field.put([x, y + up, z], KELP[usize::from(up > 0)]);
    }
    field.put([x, y + high, z], BUD);
}

/// The way water runs over a block: nowhere, or to one of four sides, see `RIBBONS`.
fn leaning(field: &Field, [x, y, z]: Pos) -> usize {
    let flow = |up: f32| strongest(&field.runs, WIDE, [x as f32 + 0.5, y as f32 + up, z as f32 + 0.5]);
    match flow(0.5).or_else(|| flow(2.)) {
        None => 0,
        Some([a, _, b]) if a.abs() > b.abs() => if a > 0. { 4 } else { 2 },
        Some([.., b]) => if b > 0. { 1 } else { 3 },
    }
}
fn ribbon(field: &mut Field, sea: &Sea, at @ [x, y, z]: Pos) {
    let lush = noise(sea.seed ^ 57, at.map(|v| v as f32 / 11.));
    let luck = chance(sea.seed ^ 58, at);
    if lush < 0.52 || luck > 0.3 || field.water(at, 1, 4) < 4 || dripping(sea, x, z) {
        return;
    }
    let way = leaning(field, at);
    if way > 0 || luck < 0.12 {
        field.put(at, RIBBONS[way][0]);
        field.put([x, y + 1, z], RIBBONS[way][1]);
    }
}
/// Dripstone under a roof, and in some caves on the ground below it too.
fn drip(field: &mut Field, sea: &Sea, at @ [x, y, z]: Pos) {
    let many = dripping(sea, x, z);
    let luck = chance(sea.seed ^ 59, at);
    let room = field.water(at, -1, 24);
    if room < 4 || luck > if many { 0.17 } else { 0.014 } {
        return;
    }
    let long = (1 + (chance(sea.seed ^ 60, at) * 4.) as i32).min(room - 2);
    for down in 0..long {
        field.put([x, y - down, z], DRIPS[0][(long - 1 - down).min(3) as usize]);
    }
    let foot = [x, y - room + 1, z];
    if many && room < 24 && luck < 0.1 && room - long > 4 && field.is_solid([x, foot[1] - 1, z]) {
        let high = long.min(room - long - 3);
        for up in 0..high {
            field.put([x, foot[1] + up, z], DRIPS[1][(high - 1 - up).min(3) as usize]);
        }
    }
}
/// Bells hang in small groups where no current runs: the air of the quiet branches. A group stays in the middle of its
/// chunk, and the chunks beside it have none.
fn bells(field: &mut Field, sea: &Sea) {
    let mut last = WATER + 20;
    for y in (net::LOW..WATER - 2).rev() {
        if last - y < 16 {
            continue;
        }
        let spot = (0..100).map(|n| [field.low[0] + 3 + n / 10, y, field.low[1] + 3 + n % 10]).filter(|at @ [x, y, z]| {
            let still = || strongest(&field.runs, WIDE + 1.6, [*x as f32, *y as f32 - 1.5, *z as f32]).is_none();
            field.is_solid([*x, y + 1, *z]) && field.water(*at, -1, 4) == 4 && sea.inside(*x, *z) < -8. && !dripping(sea, *x, *z) && still()
        });
        let Some([x, _, z]) = spot.min_by(|p, q| chance(sea.seed ^ 61, *p).total_cmp(&chance(sea.seed ^ 61, *q))) else { continue };
        last = y;
        let side = || -3..=3;
        for (a, b) in side().flat_map(|a| side().map(move |b| (a, b))) {
            let roll = |n: i32| chance(sea.seed ^ 62, [x + a, n, z + b]);
            if (a as f32).hypot(b as f32) > 3.3 || (a, b) != (0, 0) && roll(y) > 0.19 {
                continue;
            }
            let Some(top) = (y - 2..=y + 2).rev().find(|y| field.is_wet([x + a, *y, z + b]) && field.is_solid([x + a, y + 1, z + b])) else { continue };
            let long = (field.water([x + a, top, z + b], -1, 7) - 3).min((roll(y + 300) * 3.4) as i32);
            if long < 0 {
                continue;
            }
            for down in 0..long {
                field.put([x + a, top - down, z + b], STEMS[usize::from(down > 0 && roll(y + 400 + down) > 0.45)]);
            }
            field.put([x + a, top - long, z + b], BELL);
        }
    }
}
