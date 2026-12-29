//! Draws one Hidden Oasis from a seed: two loops of caves that meet in the oasis, so nobody has to walk back the way
//! they came. A canyon leads down from the desert, every floor falls towards the water, and bolts of glass bring
//! daylight to every room. Nothing here knows about the game.
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    f64::consts::{PI, TAU},
};

type At = [i32; 3];
/// Width of the drawing, its middle, and the height of what is drawn block by block.
const WIDE: i32 = 236;
pub const MID: i32 = 118;
const HIGH: i32 = 118;
/// Heights in the design count from here.
const DEEP: i32 = 36;
/// The ground of the desert, as the drawing expects it.
pub const GROUND: i32 = DEEP + 64;
/// The caves with their own biome end here. What is higher only leads outside.
pub const INSIDE: i32 = DEEP + 44;
/// Glass and the well go up to here at most. They end where the ground ends.
pub const SKY: i32 = GROUND + 40;
/// Below this the bolts have corners. Above it they go straight up.
pub const STRAIGHT: i32 = GROUND - 14;
/// How much rock around the caves is painted.
const SHELL: i32 = 3;

/// The six sides in the order of the bits of a piece of glass.
pub const SIDES: [At; 6] = [[0, 1, 0], [0, -1, 0], [0, 0, -1], [0, 0, 1], [1, 0, 0], [-1, 0, 0]];
pub const UP: u8 = 1;
pub const DOWN: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Band {
    Smooth,
    Sandstone,
    RedSmooth,
    RedSandstone,
    Clay,
    Orange,
    White,
    Yellow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Air,
    Water,
    Sand,
    /// Sand in badlands. No drawing has it, the land asks for it.
    RedSand,
    Wet,
    Sprout,
    Rock(Band),
    /// Glass in the open, in a rock of the drawing, and in whatever the world has there. The bits are the sides it goes on.
    Tube(u8),
    Vein(Band, u8),
    SandVein(u8),
    Buried(u8),
    /// Glass that stands in the sand.
    Shard,
    /// Falling sand. The lowest block of it lies in a heap.
    Fall(bool),
    /// Loose sand in a funnel, in eighths of a block.
    Loose(u8),
    Stalk,
    Papyrus,
    Pear,
    Queen,
    Firefly,
    DeadBush,
    ShortGrass,
    TallGrass,
    Log,
    Leaves,
    Dates,
    Barrel,
    Planks,
    Suspicious,
    /// The edge of the old well, wherever the ground is.
    Rim,
}
use Tile::*;

impl Tile {
    /// One of every block, for a list of their names.
    pub fn every() -> impl Iterator<Item = Self> {
        [Air, Water, Sand, RedSand, Wet, Sprout, Tube(0), SandVein(0), Buried(0), Shard, Fall(true), Loose(1), Stalk, Papyrus, Pear, Queen, Firefly]
            .into_iter()
            .chain([DeadBush, ShortGrass, TallGrass, Log, Leaves, Dates, Barrel, Planks, Suspicious, Rim])
            .chain(PALE.into_iter().chain(WARM).flat_map(|band| [Rock(band), Vein(band, 0)]))
    }
    pub fn open(self) -> bool {
        matches!(self, Air | Water)
    }
    /// Whether plants of the oasis can stand on it.
    fn grows(self) -> bool {
        matches!(self, Sand | Wet | Sprout | SandVein(_))
    }
    pub fn solid(self) -> bool {
        matches!(self, Sand | Wet | Sprout | Rock(_) | Vein(..) | SandVein(_) | Buried(_) | Log | Barrel | Planks | Suspicious | Loose(_))
    }
}

// How bands of rock follow each other, from the bottom up. They are redder near the desert.
const PALE: [Band; 18] = {
    use Band::*;
    [Smooth, Sandstone, Smooth, Smooth, RedSmooth, Smooth, Sandstone, White, Smooth, Orange, Smooth, Sandstone, Smooth, Yellow, Smooth, Smooth, Clay, Sandstone]
};
const WARM: [Band; 18] = {
    use Band::*;
    [RedSmooth, Orange, RedSmooth, Smooth, RedSmooth, Clay, Orange, RedSmooth, White, Clay, RedSmooth, Smooth, Orange, RedSmooth, Yellow, RedSmooth, Clay, RedSandstone]
};

/// A number between 0 and 1 for a place.
fn rnd(x: i32, y: i32, z: i32) -> f64 {
    let h = x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(z.wrapping_mul(1274126177));
    let h = (h ^ (h as u32 >> 13) as i32).wrapping_mul(1274126177);
    f64::from((h ^ (h as u32 >> 16) as i32) as u32) / 4294967296.
}
/// Smooth bumps between 0 and 1 that are about one unit wide. Every `kind` has its own.
fn noise(at: [f64; 3], kind: i32) -> f64 {
    let cell = at.map(f64::floor);
    let [a, b, c] = [0, 1, 2].map(|i| {
        let t = at[i] - cell[i];
        t * t * (3. - 2. * t)
    });
    let [i, j, k] = cell.map(|v| v as i32);
    let i = i + kind * 57;
    let row = |v, w| rnd(i, v, w) * (1. - a) + rnd(i + 1, v, w) * a;
    let side = |w| row(j, w) * (1. - b) + row(j + 1, w) * b;
    side(k) * (1. - c) + side(k + 1) * c
}
fn ease(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}
fn floor(v: f64) -> i32 {
    v.floor() as i32
}
fn turn(angle: f64, far: f64) -> [f64; 2] {
    [angle.cos() * far, angle.sin() * far]
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn beside([x, y, z]: At, [a, b, c]: At) -> At {
    [x + a, y + b, z + c]
}

struct Dice(i32, i32);
impl Dice {
    fn new(seed: i32) -> Self {
        Self(seed, 0)
    }
    fn roll(&mut self) -> f64 {
        self.1 += 1;
        rnd(self.0, self.1, 77)
    }
    fn to(&mut self, most: f64) -> f64 {
        self.roll() * most
    }
    fn between(&mut self, a: f64, b: f64) -> f64 {
        lerp(a, b, self.roll())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Oasis,
    Glass,
    Hourglass,
    Cistern,
    Funnels,
    Caravan,
}
use Key::*;

/// A chamber: its middle, half its sizes, and its floor.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub key: Key,
    pub x: f64,
    pub z: f64,
    size: [f64; 3],
    pub y: i32,
}
impl Room {
    fn new(key: Key, [x, z]: [f64; 2]) -> Self {
        let (size, floor) = match key {
            Oasis => ([29., 24., 25.], -29),
            Cistern => ([17., 11., 15.], -27),
            Glass => ([18., 14., 16.], -19),
            Hourglass => ([12., 0., 12.], -23),
            Funnels => ([21., 10., 17.], -21),
            Caravan => ([8., 6., 7.], -13),
        };
        Self { key, x: f64::from(MID) + x, z: f64::from(MID) + z, size, y: floor + DEEP }
    }
    /// How far a column is from the middle, 1 at the wall.
    fn far(&self, x: f64, z: f64) -> f64 {
        ((x - self.x) / self.size[0]).hypot((z - self.z) / self.size[2])
    }
}
/// The roof of the hourglass, its door to the canyon, and how fast its ledge climbs.
const ROOF: i32 = DEEP + 40;
const DOOR: i32 = DEEP + 27;
const PITCH: f64 = 13.;

/// A point on the way from one room to another: how far along it is, in blocks.
#[derive(Clone, Copy)]
struct Step {
    x: f64,
    y: f64,
    z: f64,
    at: f64,
}
struct Way {
    from: Key,
    to: Key,
    steps: Vec<Step>,
    river: bool,
    blind: bool,
}
impl Way {
    fn long(&self) -> f64 {
        self.steps[self.steps.len() - 1].at
    }
    /// Its end in a room.
    fn door(&self, room: Key) -> Option<Step> {
        if self.from == room {
            Some(self.steps[0])
        } else {
            (self.to == room).then(|| self.steps[self.steps.len() - 1])
        }
    }
}

/// Where everything is, before a single block is drawn.
pub struct Plan {
    seed: i32,
    pub rooms: [Room; 6],
    ways: Vec<Way>,
    /// Points on the floor of the canyon, from the hourglass up to the desert.
    canyon: Vec<[f64; 3]>,
    hand: f64,
}
/// Points on the canyon.
const CANYON: usize = 150;

impl Plan {
    pub fn new(seed: u64) -> Self {
        let seed = ((seed ^ (seed >> 32)) % 1_000_003) as i32;
        let mut d = Dice::new(seed);
        let start = d.to(TAU);
        let hand = if d.roll() > 0.5 { 1. } else { -1. };
        let mut slot = |at: f64| {
            let angle = start + hand * (at + d.between(-0.12, 0.12));
            turn(angle, d.between(68., 80.))
        };
        let [glass, hourglass, cistern, funnels] = [-0.62, 0.62, PI - 0.64, PI + 0.64].map(&mut slot);
        let aside = start + hand * (PI + 1.62 + d.between(-0.1, 0.1));
        let caravan = turn(aside, d.between(64., 74.));
        let rooms = [
            Room::new(Oasis, [0.; 2]),
            Room::new(Glass, glass),
            Room::new(Hourglass, hourglass),
            Room::new(Cistern, cistern),
            Room::new(Funnels, funnels),
            Room::new(Caravan, caravan),
        ];
        let mut plan = Self { seed, rooms, ways: Vec::new(), canyon: Vec::new(), hand };
        let stones = plan.room(Cistern).y + 1;
        plan.way(&mut d, [Hourglass, Glass], None, [None; 2]);
        plan.way(&mut d, [Glass, Oasis], None, [None; 2]);
        plan.way(&mut d, [Oasis, Cistern], None, [None, Some(stones)]);
        plan.way(&mut d, [Cistern, Funnels], None, [Some(stones), None]);
        plan.way(&mut d, [Funnels, Oasis], None, [None; 2]);
        plan.way(&mut d, [Hourglass, Oasis], None, [None; 2]);
        plan.way(&mut d, [Funnels, Caravan], Some(5.), [None; 2]);
        // The canyon winds around the hourglass and comes out in the desert.
        let [x, z] = hourglass;
        let (begin, far) = (z.atan2(x), x.hypot(z));
        plan.canyon = (0..=CANYON)
            .map(|i| {
                let f = i as f64 / CANYON as f64;
                let [x, z] = turn(begin + hand * (0.15 + f * 1.12), far + (f * 7.).sin() * 4. + f * 7.);
                [f64::from(MID) + x, lerp(f64::from(DOOR), f64::from(GROUND), f.powf(1.05)), f64::from(MID) + z]
            })
            .collect();
        plan
    }
    pub fn room(&self, key: Key) -> &Room {
        &self.rooms[key as usize]
    }
    /// Where the canyon comes out in the desert.
    pub fn mouth(&self) -> [i32; 2] {
        let [x, _, z] = self.canyon[CANYON];
        [floor(x), floor(z)]
    }
    /// Points in the open upper part of the canyon.
    pub fn gorge(&self) -> impl Iterator<Item = [i32; 2]> {
        self.canyon.iter().skip(CANYON / 3).step_by(CANYON / 6).map(|[x, _, z]| [floor(*x), floor(*z)])
    }

    /// A dry river bed from one room to another. It bends, but never climbs more than one block in two.
    fn way(&mut self, d: &mut Dice, [from, to]: [Key; 2], bend: Option<f64>, ends: [Option<i32>; 2]) {
        let (a, b) = (*self.room(from), *self.room(to));
        let dir = (b.z - a.z).atan2(b.x - a.x);
        // It cuts through the bank of a room, down to where the floor is flat.
        let edge = |r: &Room, angle: f64| {
            let (s, c) = angle.sin_cos();
            let bank = match r.key {
                Oasis => 0.5,
                Hourglass | Cistern => 0.86,
                _ => 0.6,
            };
            let k = bank / (c / r.size[0]).hypot(s / r.size[2]);
            [r.x + c * k, r.z + s * k]
        };
        let p = edge(&a, dir + d.between(-0.2, 0.2));
        let q = edge(&b, dir + PI + d.between(-0.2, 0.2));
        let bend = bend.unwrap_or_else(|| d.between(9., 15.)) * if d.roll() > 0.5 { 1. } else { -1. };
        let (nz, nx) = (dir.cos(), -dir.sin());
        let [low, high] = [(ends[0], a.y), (ends[1], b.y)].map(|(end, y)| f64::from(end.unwrap_or(y)));
        let river = [from, to] == [Oasis, Cistern];
        let n = ((q[0] - p[0]).hypot(q[1] - p[1]) * 1.15).ceil() as usize;
        let mut steps: Vec<Step> = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let f = i as f64 / n as f64;
            let s = (f * PI).sin() * bend * if river { 0.6 } else { 1. } + (f * PI * 3.).sin() * bend * 0.22;
            let [x, z] = [lerp(p[0], q[0], f) + nx * s, lerp(p[1], q[1], f) + nz * s];
            let y = lerp(low, high, ((f - 0.05) / 0.9).clamp(0., 1.));
            let at = steps.last().map_or(0., |l| l.at + (x - l.x).hypot(z - l.z));
            steps.push(Step { x, y, z, at });
        }
        self.ways.push(Way { from, to, steps, river, blind: to == Caravan });
    }
}

/// One column of the finished drawing: its lowest block, and where its tiles begin.
#[derive(Clone, Copy, Default)]
struct Column {
    low: i32,
    from: u32,
    high: u32,
}
pub struct Layout {
    columns: Vec<Column>,
    tiles: Vec<Option<Tile>>,
    /// The columns in which a bolt comes out in the desert, with the lowest block of its straight part.
    pub bolts: Vec<At>,
}

impl Layout {
    pub fn new(seed: u64) -> Self {
        let plan = Plan::new(seed);
        let mut draft = Draft {
            d: Dice::new(plan.seed + 500),
            plan,
            cells: vec![None; (WIDE * WIDE * HIGH) as usize],
            pipes: HashMap::new(),
            tall: BTreeMap::new(),
            floors: BTreeMap::new(),
            moist: HashMap::new(),
            beams: Vec::new(),
            falls: Vec::new(),
            traps: Vec::new(),
            bolts: Vec::new(),
        };
        draft.hollow();
        draft.tunnels();
        draft.gorge();
        draft.water();
        draft.pits();
        draft.glassing();
        draft.ground();
        draft.palms();
        draft.relics();
        draft.plants();
        draft.finish()
    }
    fn column(&self, [x, z]: [i32; 2]) -> Option<Column> {
        ((0..WIDE).contains(&x) && (0..WIDE).contains(&z)).then(|| self.columns[(z * WIDE + x) as usize])
    }
    /// `None` is the world outside, which stays as it is.
    pub fn tile(&self, [x, y, z]: At) -> Option<Tile> {
        let Column { low, from, high } = self.column([x, z])?;
        let up = u32::try_from(y - low).ok()?;
        if up < high { self.tiles[(from + up) as usize] } else { None }
    }
    /// Every column with its lowest and its highest block.
    pub fn outline(&self) -> impl Iterator<Item = ([i32; 2], [i32; 2])> {
        let at = |i: usize| [i as i32 % WIDE, i as i32 / WIDE];
        let used = self.columns.iter().enumerate().filter(|(_, column)| column.high > 0);
        used.map(move |(i, c)| (at(i), [c.low, c.low + c.high as i32 - 1]))
    }
    /// Rock that holds nothing up. A cave of the world may break through it.
    pub fn loose(&self, at @ [x, y, z]: At) -> bool {
        let rock = |at| matches!(self.tile(at), None | Some(Rock(_)));
        rock(at)
            && (1..=3).all(|up| rock([x, y + up, z]))
            && SIDES.iter().all(|by| rock(beside(at, *by)) || self.tile(beside(at, *by)) == Some(Air))
    }
}

/// Caves that are still being drawn.
struct Draft {
    d: Dice,
    plan: Plan,
    /// `None` is rock nobody has touched.
    cells: Vec<Option<Tile>>,
    pipes: HashMap<At, u8>,
    /// What stands above the drawing: glass and the well, by column.
    tall: BTreeMap<[i32; 2], Tile>,
    /// The highest block of sand under a roof, by z and x.
    floors: BTreeMap<[i32; 2], i32>,
    /// How far such a block is from water.
    moist: HashMap<[i32; 2], f64>,
    /// Where light falls: the open end and the floor below.
    beams: Vec<[i32; 3]>,
    falls: Vec<[i32; 4]>,
    /// The middles of the funnels, how wide they are, and their lowest block.
    traps: Vec<([f64; 2], f64, i32)>,
    bolts: Vec<At>,
}

impl Draft {
    fn id([x, y, z]: At) -> Option<usize> {
        ((0..WIDE).contains(&x) && (0..HIGH).contains(&y) && (0..WIDE).contains(&z)).then(|| ((y * WIDE + z) * WIDE + x) as usize)
    }
    fn get(&self, at: At) -> Option<Tile> {
        Self::id(at).and_then(|id| self.cells[id])
    }
    fn set(&mut self, at: At, tile: Tile) {
        if let Some(id) = Self::id(at) {
            self.cells[id] = Some(tile);
        }
    }
    fn open(&self, at: At) -> bool {
        self.get(at).is_some_and(Tile::open)
    }
    fn air(&self, at: At) -> bool {
        self.get(at) == Some(Air)
    }
    /// Every column within `r` of a point.
    fn around(x: f64, z: f64, r: f64) -> impl Iterator<Item = [i32; 2]> {
        let range = move |v: f64| floor(v - r).max(4)..=floor(v + r).min(WIDE - 5);
        range(x).flat_map(move |i| range(z).map(move |k| [i, k]))
    }

    /// Rooms are flattened eggs with a floor of sand.
    fn hollow(&mut self) {
        for room in self.plan.rooms {
            if room.key == Hourglass {
                self.hourglass(room);
                continue;
            }
            let Room { key, x, z, y, size: [a, b, c] } = room;
            for [i, k] in Self::around(x, z, a.max(c) + 3.) {
                let (fi, fk) = (f64::from(i), f64::from(k));
                let far = room.far(fi, fk);
                if far > 1.15 {
                    continue;
                }
                let rise = if key == Oasis {
                    7. * ease((far - 0.45) / 0.55) + (noise([fi / 8., 0., fk / 8.], 51) - 0.4) * 3. * ease((far - 0.35) / 0.3)
                } else {
                    let bumps = if key == Cistern { 0. } else { noise([fi / 7., 0., fk / 7.], 52) * 1.4 - 0.6 };
                    2.5 * ease((far - 0.6) / 0.4) + bumps
                };
                let mut j = y + round(rise);
                while f64::from(j) < f64::from(y) + b * 1.25 {
                    let fj = f64::from(j);
                    let deep = far * far + ((fj - f64::from(y) - b * 0.2) / b).powi(2);
                    let rough = || noise([fi / 7., fj / 5., fk / 7.], 3) - 0.5 + 0.4 * (noise([fi / 3., fj / 2.6, fk / 3.], 4) - 0.5);
                    if deep <= 0.68 || (deep <= 1.32 && deep + rough() * 0.45 < 1.) {
                        self.set([i, j, k], Air);
                    }
                    j += 1;
                }
            }
        }
    }
    /// A tall round room: sand runs from its roof onto a dune, and a ledge winds up along the wall.
    fn hourglass(&mut self, Room { x, z, y, size: [a, ..], .. }: Room) {
        let [door_x, _, door_z] = self.plan.canyon[0];
        let door = (door_z - z).atan2(door_x - x) / TAU;
        for [i, k] in Self::around(x, z, a + 5.) {
            let (fi, fk) = (f64::from(i), f64::from(k));
            let far = (fi - x).hypot(fk - z);
            let angle = (fk - z).atan2(fi - x) / TAU;
            for j in y..ROOF {
                let fj = f64::from(j);
                let up = f64::from(j - y) / f64::from(ROOF - y);
                // Narrow in the middle, like the thing it is named after.
                let r = a * (0.74 + 0.42 * (2. * up - 0.95).powi(2)) - ease((up - 0.86) / 0.14) * 7.
                    + (noise([fi / 6., fj / 5., fk / 6.], 5) - 0.5) * 2.6;
                if far > r {
                    continue;
                }
                let heap = far < 9. && fj < f64::from(y) + 9. - far * 0.95;
                // It ends in front of the door to the canyon.
                let step = (f64::from(DOOR - 1 - j) / PITCH + (angle - door) * self.plan.hand).rem_euclid(1.);
                let ledge = far > r - 3.1 && step < 0.16 && j < DOOR;
                if !heap && !ledge {
                    self.set([i, j, k], Air);
                }
            }
        }
        self.falls.push([floor(x), y + 9, floor(z), ROOF - 1]);
    }
    /// Water once ran here, so the walls lean over and back like waves and the floor is smooth.
    fn tunnels(&mut self) {
        let ways = std::mem::take(&mut self.plan.ways);
        for way in &ways {
            for &Step { x, y, z, at } in &way.steps {
                let wide = if way.river { 4.6 } else { 3.1 } + (at * 0.16).sin() * 0.7 - if way.blind { 0.6 } else { 0. };
                let tall = if way.river { 7. } else { 6.2 } + (at * 0.11 + 2.).sin() * 1.2;
                let low = round(y);
                for [i, k] in Self::around(x, z, wide + 2.) {
                    let (fi, fk) = (f64::from(i), f64::from(k));
                    let far = (fi - x).hypot(fk - z);
                    for j in (low..).take_while(|j| f64::from(j - low) < tall) {
                        if self.air([i, j, k]) {
                            continue;
                        }
                        let up = f64::from(j - low);
                        let lean = (up * 1.15 + at * 0.12).sin() * 0.75 + (noise([fi / 4., f64::from(j) / 3., fk / 4.], 6) - 0.5) * 1.4;
                        let roof = ease((up - tall + 3.) / 3.) * wide * 0.75;
                        // Never too narrow to walk through.
                        let least = if up < 3. { 1.3 } else { 0. };
                        if far < (wide + lean - roof).max(least) {
                            self.set([i, j, k], Air);
                        }
                    }
                }
            }
        }
        self.plan.ways = ways;
    }
    /// The way in: a slot that is open to the sky for its upper half.
    fn gorge(&mut self) {
        for (n, [x, y, z]) in self.plan.canyon.clone().into_iter().enumerate() {
            let f = n as f64 / CANYON as f64;
            let wide = 2.1 + ease((f - 0.75) / 0.25) * 3.;
            let low = round(y);
            let roof = if f > 0.3 { HIGH } else { low + 7 + floor(f * 14.) };
            for [i, k] in Self::around(x, z, wide + 3.) {
                let (fi, fk) = (f64::from(i), f64::from(k));
                let far = (fi - x).hypot(fk - z);
                for j in low..roof.min(HIGH) {
                    let lean = (f64::from(j - low) * 0.55 + f * 20.).sin() * 0.9;
                    let rough = (noise([fi / 5., f64::from(j) / 5., fk / 5.], 7) - 0.5) * 1.3;
                    let narrow = if roof < HIGH { ease(f64::from(j - roof + 4) / 4.) * 1.6 } else { 0. };
                    if far < wide + lean + rough - narrow {
                        self.set([i, j, k], Air);
                    }
                }
            }
        }
    }
    fn dig(&mut self, [x, z]: [i32; 2], level: i32, deep: i32) {
        for y in level + 1..level + 3 {
            self.set([x, y, z], Air);
        }
        for y in level - deep + 1..=level {
            self.set([x, y, z], Water);
        }
    }
    fn water(&mut self) {
        let (oasis, cistern) = (*self.plan.room(Oasis), *self.plan.room(Cistern));
        for [i, k] in Self::around(oasis.x, oasis.z, 15.) {
            let (fi, fk) = (f64::from(i), f64::from(k));
            let pool = ((fi - oasis.x) / 11.).powi(2) + ((fk - oasis.z) / 8.).powi(2) + (noise([fi / 4., 1., fk / 4.], 50) - 0.5) * 0.5;
            if pool < 1. {
                self.dig([i, k], oasis.y - 1, if pool < 0.45 { 4 } else if pool < 0.8 { 3 } else { 2 });
            }
        }
        // All of the cistern is under water but for the stones across it.
        for [i, k] in Self::around(cistern.x, cistern.z, cistern.size[0] + 1.) {
            if cistern.far(f64::from(i), f64::from(k)) < 1.02 && self.air([i, cistern.y + 2, k]) {
                self.dig([i, k], cistern.y, 3);
            }
        }
        // The buried river comes down from the cistern in small steps.
        for w in 0..self.plan.ways.len() {
            if !self.plan.ways[w].river {
                continue;
            }
            for Step { x, y, z, at } in self.plan.ways[w].steps.clone() {
                let level = round(y) - 1;
                for [i, k] in Self::around(x, z, 2.) {
                    let far = (f64::from(i) - x).hypot(f64::from(k) - z);
                    if far < 1.7 + (at * 0.21).sin() * 0.4 && self.air([i, level + 1, k]) && !self.open([i, level, k]) {
                        self.set([i, level, k], Water);
                    }
                }
            }
        }
    }
    /// Funnels of antlions. There is always a way around them.
    fn pits(&mut self) {
        let room = *self.plan.room(Funnels);
        let angle = self.d.to(TAU);
        for n in 0..3 {
            let [a, c] = turn(angle + f64::from(n) * TAU / 3., 0.52);
            let [x, z] = [room.x + a * room.size[0], room.z + c * room.size[2]];
            let r = 4.6 + self.d.to(1.2);
            let mut y = room.y;
            while self.open([floor(x), y - 1, floor(z)]) {
                y -= 1;
            }
            for at in Self::around(x, z, r + 1.) {
                if let Some(low) = slope([x, z], r, y, at) {
                    for j in (low / 8.).floor() as i32..=y + 3 {
                        self.set([at[0], j, at[1]], Air);
                    }
                }
            }
            self.traps.push(([x, z], r, y));
        }
    }

    /// The lowest open block under a point.
    fn under(&self, [x, mut y, z]: At) -> i32 {
        while y > 1 && self.air([x, y - 1, z]) {
            y -= 1;
        }
        y
    }
    fn over(&self, [x, mut y, z]: At) -> i32 {
        while y < HIGH - 1 && self.air([x, y + 1, z]) {
            y += 1;
        }
        y
    }
    /// A bolt of glass from a roof up to the desert, and its light on the floor. `hang` is how far it sticks out below.
    fn bolt(&mut self, x: f64, y: i32, z: f64, seed: i32, hang: f64) -> bool {
        let [x, z] = [floor(x), floor(z)];
        let roof = self.over([x, y, z]);
        if roof > GROUND - 6 || !self.air([x, y, z]) {
            return false;
        }
        let low = self.under([x, y, z]);
        let end = (low + 3).max(roof - floor(hang));
        let mut cells = vec![[x, end, z]];
        let mut side = if rnd(seed, 1, 0) > 0.5 { 1 } else { -1 };
        let mut i = 0;
        while cells[cells.len() - 1][1] < STRAIGHT {
            let mut last = cells[cells.len() - 1];
            for _ in 0..2 + floor(rnd(seed, i, 2) * 4.) {
                last[1] += 1;
                cells.push(last);
            }
            if rnd(seed, i, 3) > 0.4 {
                side = -side;
            }
            if last[1] > roof + 1 && last[1] < STRAIGHT {
                last[if rnd(seed, i, 5) > 0.5 { 0 } else { 2 }] += side;
                cells.push(last);
            }
            i += 1;
        }
        // Two bolts never touch, and none comes near the well.
        let taken = |at: &At| {
            self.tall.contains_key(&[at[0], at[2]]) || self.pipes.contains_key(at) || SIDES.iter().any(|by| self.pipes.contains_key(&beside(*at, *by)))
        };
        if cells.iter().any(taken) {
            return false;
        }
        for (i, at) in cells.iter().enumerate() {
            let to = |other: Option<&At>| {
                let side = other.and_then(|other| SIDES.iter().position(|by| beside(*at, *by) == *other));
                side.map_or(0, |side| 1 << side)
            };
            let bits = to(i.checked_sub(1).and_then(|i| cells.get(i))) | to(cells.get(i + 1));
            self.pipes.insert(*at, bits);
        }
        let top = cells[cells.len() - 1];
        *self.pipes.get_mut(&top).unwrap() |= UP;
        self.tall.insert([top[0], top[2]], Buried(UP | DOWN));
        for y in top[1] + 1..HIGH {
            self.pipes.insert([top[0], y, top[2]], UP | DOWN);
        }
        self.bolts.push(top);
        self.beams.push([x, low, z]);
        true
    }
    fn glassing(&mut self) {
        let mut n = self.plan.seed.wrapping_mul(100);
        let mut next = || {
            n = n.wrapping_add(1);
            n
        };
        let [oasis, glass, hourglass, cistern, funnels, caravan] = self.plan.rooms;
        // The old well above the cistern: a shaft that the sun shines down.
        let [x, z] = [floor(cistern.x), floor(cistern.z)];
        for a in -2..=2_i32 {
            for c in -2..=2_i32 {
                let far = a.abs() + c.abs();
                if far < 2 {
                    for y in cistern.y + 1..HIGH {
                        self.set([x + a, y, z + c], Air);
                    }
                    self.tall.insert([x + a, z + c], Air);
                } else if a.abs().max(c.abs()) == 2 && rnd(a, c, 9 + self.plan.seed) > 0.18 {
                    self.tall.insert([x + a, z + c], Rim);
                }
            }
        }
        // One of them always stands over the water of the oasis: that is the light that plays on the walls.
        for [a, c] in [[2., -1.], [3., 1.], [-2., 0.], [0., 2.]] {
            if self.bolt(oasis.x + a, oasis.y + 6, oasis.z + c, next(), 7.) {
                break;
            }
        }
        let mut i = 0;
        for _ in 0..40 {
            let [a, c] = turn(f64::from(i) * 1.26 + self.d.to(0.5), self.d.between(0.5, 0.78));
            let hang = 4. + self.d.to(3.);
            i += i32::from(self.bolt(oasis.x + a * oasis.size[0], oasis.y + 12, oasis.z + c * oasis.size[2], next(), hang));
            if i == 5 {
                break;
            }
        }
        i = 0;
        for _ in 0..80 {
            let [a, c] = turn(self.d.to(TAU), self.d.roll().sqrt() * 0.8);
            let hang = 3. + self.d.to(10.);
            i += i32::from(self.bolt(glass.x + a * glass.size[0], glass.y + 6, glass.z + c * glass.size[2], next(), hang));
            if i == 13 {
                break;
            }
        }
        for i in 0..3 {
            let [a, c] = turn(f64::from(i) * 2.1 + self.d.to(0.6), 4.6);
            self.bolt(hourglass.x + a, hourglass.y + 34, hourglass.z + c, next(), f64::from(3 + i * 2));
        }
        for f in [12, 33] {
            let [x, y, z] = self.plan.canyon[f];
            self.bolt(x, round(y) + 2, z, next(), 1.);
        }
        // Beside every funnel, on the side of the middle, so that nobody walks into one in the dark.
        for ([x, z], r, _) in self.traps.clone() {
            let [a, c] = [funnels.x - x, funnels.z - z];
            let far = a.hypot(c);
            for more in [0.6, 1.8, 3.] {
                let k = (r + more) / far;
                if self.bolt(x + a * k, funnels.y + 5, z + c * k, next(), 3.) {
                    break;
                }
            }
        }
        self.bolt(caravan.x, caravan.y + 3, caravan.z, next(), 2.);
        // Along the ways a light about every 24 blocks, so that the next one is always in sight.
        for w in 0..self.plan.ways.len() {
            let way = &self.plan.ways[w];
            if way.blind {
                continue;
            }
            let count = (way.long() / 24.).round().max(1.);
            let spots = (0..count as i32).filter_map(|i| {
                let at = (f64::from(i) + 0.5) / count * way.long();
                way.steps.iter().copied().find(|s| s.at >= at)
            });
            for s in spots.collect::<Vec<_>>() {
                for [a, c] in [[0., 0.], [1., 0.], [0., 1.], [-1., 0.], [0., -1.]] {
                    if self.bolt(s.x + a, round(s.y) + 2, s.z + c, next(), 1.) {
                        break;
                    }
                }
            }
        }
    }

    /// What the rock looks like.
    fn rock([x, y, z]: At) -> Tile {
        let [x, z, fy] = [x, z, y].map(f64::from);
        let wave = noise([x / 15., 0., z / 15.], 60) * 7. + noise([x / 5., 0., z / 5.], 61) * 1.6;
        let redder = noise([x / 9., fy / 9., z / 9.], 62) * 0.5 + ease(f64::from(y - DEEP + 4) / 22.);
        let bands = if redder > 0.75 { WARM } else { PALE };
        Rock(bands[((fy * 0.72 + wave).floor() as i32 + 40).rem_euclid(18) as usize])
    }
    /// Paints the rock around the caves, and lays sand on every floor.
    fn ground(&mut self) {
        let mut wet = HashSet::new();
        let mut edge = Vec::new();
        for y in 1..HIGH - 1 {
            for z in 1..WIDE - 1 {
                for x in 1..WIDE - 1 {
                    let at = [x, y, z];
                    let Some(tile) = self.get(at) else { continue };
                    if tile == Water {
                        wet.insert([z, x]);
                    }
                    edge.extend(SIDES.map(|by| beside(at, by)).into_iter().filter(|to| self.get(*to).is_none()));
                }
            }
        }
        edge.sort_unstable_by_key(|[x, y, z]| [*y, *z, *x]);
        edge.dedup();
        let rock = |draft: &mut Self, at: At| {
            let tile = Self::rock(at);
            draft.set(at, tile);
        };
        let mut sands = Vec::new();
        for at @ [x, y, z] in &edge {
            let above = self.get([*x, y + 1, *z]);
            // A thin ledge stays rock, or its sand would fall.
            if above.is_some_and(Tile::open) && !self.open([*x, y - 1, *z]) {
                sands.push((*at, above == Some(Air)));
            }
        }
        for at in &edge {
            rock(self, *at);
        }
        for ([x, y, z], dry) in sands {
            let mut near = 9_f64;
            if y < DEEP - 16 {
                for a in -3..=3_i32 {
                    for b in -3..=3_i32 {
                        if wet.contains(&[z + b, x + a]) {
                            near = near.min(f64::from(a).hypot(f64::from(b)));
                        }
                    }
                }
            }
            let [fx, fz] = [x, z].map(f64::from);
            let reach = near + (noise([fx / 3., 0., fz / 3.], 70) - 0.5) * 2.;
            let top = if !dry || reach < 1.2 {
                Wet
            } else if reach < 3. {
                if noise([fx / 2.5, 3., fz / 2.5], 71) > 0.4 { Sprout } else { Wet }
            } else {
                Sand
            };
            self.set([x, y, z], top);
            // One more block of sand, where rock is left under it.
            if matches!(self.get([x, y - 1, z]), None | Some(Rock(_))) && !self.open([x, y - 2, z]) {
                self.set([x, y - 1, z], if top == Sand { Sand } else { Wet });
                edge.push([x, y - 1, z]);
            }
            if dry {
                self.floors.insert([z, x], y);
                if reach < 3. {
                    self.moist.insert([z, x], near);
                }
            }
        }
        for _ in 1..SHELL {
            let mut next: Vec<At> = Vec::new();
            for at in &edge {
                next.extend(SIDES.map(|by| beside(*at, by)).into_iter().filter(|to| self.get(*to).is_none() && Self::id(*to).is_some()));
            }
            next.sort_unstable();
            next.dedup();
            for at in &next {
                rock(self, *at);
            }
            edge = next;
        }
        // Loose sand lies in layers down to the middle of a funnel.
        for (middle, r, y) in self.traps.clone() {
            for [i, k] in Self::around(middle[0], middle[1], r + 1.) {
                let Some(high) = slope(middle, r, y, [i, k]) else { continue };
                let (full, part) = ((high / 8.).floor() as i32, (high as i32).rem_euclid(8) as u8);
                rock(self, [i, y - 8, k]);
                for j in y - 7..full {
                    self.set([i, j, k], if j >= full - 3 { Loose(8) } else { Sand });
                }
                if part > 0 {
                    self.set([i, full, k], Loose(part));
                }
                self.floors.remove(&[k, i]);
            }
        }
    }
    /// Whether something else may stand on this block of ground.
    fn free(&self, [x, y, z]: At) -> bool {
        (1..3).all(|up| self.air([x, y + up, z]) && !self.pipes.contains_key(&[x, y + up, z]))
    }
    fn put(&mut self, at: At, tile: Tile) {
        if self.air(at) && !self.pipes.contains_key(&at) {
            self.set(at, tile);
        }
    }
    /// Date palms around the water.
    fn palms(&mut self) {
        let oasis = *self.plan.room(Oasis);
        let mut trunks: Vec<(At, i32, usize)> = Vec::new();
        for _ in 0..90 {
            let i = trunks.len();
            if i == 7 {
                break;
            }
            let [a, c] = turn(i as f64 * 0.92 + self.d.to(0.4), self.d.between(13., 19.));
            let [x, z] = [floor(oasis.x + a), floor(oasis.z + c * 0.86)];
            let tall = 5 + floor(self.d.to(4.));
            let Some(&y) = self.floors.get(&[z, x]) else { continue };
            let close = |[p, _, q]: At, far: f64| f64::from(p - x).hypot(f64::from(q - z)) < far;
            if y > oasis.y + 6 || trunks.iter().any(|(at, ..)| close(*at, 6.)) || self.beams.iter().any(|at| close(*at, 4.)) {
                continue;
            }
            trunks.push(([x, y + 1, z], tall, i & 3));
        }
        for ([x, y, z], tall, way) in trunks {
            let turned = |x: i32, z: i32| [[x, z], [-z, x], [-x, -z], [z, -x]][way];
            let [a, b] = turned(1, 0);
            let bend = (tall * 55 + 99) / 100;
            for i in 0..tall {
                let k = i32::from(i >= bend);
                self.set([x + a * k, y + i, z + b * k], Log);
            }
            self.set([x, y + bend, z], Log);
            for (dates, dx, dy, dz) in PALM {
                let [p, q] = turned(dx, dz);
                self.put([x + a + p, y + tall - 6 + dy, z + b + q], if dates { Dates } else { Leaves });
            }
            self.floors.remove(&[z, x]);
        }
        // Dates hang from a leaf.
        for at in Self::around(oasis.x, oasis.z, 32.) {
            for y in oasis.y..HIGH - 1 {
                if self.get([at[0], y, at[1]]) == Some(Dates) && self.get([at[0], y + 1, at[1]]) != Some(Leaves) {
                    self.set([at[0], y, at[1]], Air);
                }
            }
        }
    }
    /// What is left of a caravan, the stones across the cistern, and curtains of sand.
    fn relics(&mut self) {
        let (caravan, cistern) = (*self.plan.room(Caravan), *self.plan.room(Cistern));
        let [cx, cz] = [floor(caravan.x), floor(caravan.z)];
        for (a, c, tile) in [(2, 1, Barrel), (3, 1, Barrel), (3, 2, Planks), (-2, -2, Barrel), (-3, 2, Planks)] {
            let [x, z] = [cx + a, cz + c];
            if let Some(y) = self.floors.remove(&[z, x]) {
                self.put([x, y + 1, z], tile);
            }
        }
        for [a, c] in [[0, 2], [1, -2], [-1, 1], [-2, 0], [4, -1]] {
            let [x, z] = [cx + a, cz + c];
            if let Some(y) = self.floors.remove(&[z, x]) {
                self.set([x, y, z], Suspicious);
            }
        }
        for w in 0..self.plan.ways.len() {
            let Some(door) = self.plan.ways[w].door(Cistern) else { continue };
            let far = (door.x - cistern.x).hypot(door.z - cistern.z);
            let mut s = 3.2;
            while s < far + 2. {
                let [x, z] = [cistern.x + (door.x - cistern.x) / far * s, cistern.z + (door.z - cistern.z) / far * s].map(floor);
                for [a, c] in [[0, 0], [1, 0], [0, 1]] {
                    if self.get([x + a, cistern.y, z + c]) == Some(Water) {
                        for y in cistern.y - 2..=cistern.y {
                            self.set([x + a, y, z + c], Rock(Band::Smooth));
                        }
                    }
                }
                s += 2.4;
            }
        }
        for w in [1, 4] {
            let steps = &self.plan.ways[w].steps;
            let s = steps[steps.len() / 5];
            let [x, z] = [floor(s.x) + 1, floor(s.z) + 1];
            let low = self.under([x, round(s.y) + 2, z]);
            let top = self.over([x, low + 2, z]) + 1;
            self.falls.push([x, low, z, top]);
        }
        for [x, low, z, top] in std::mem::take(&mut self.falls) {
            let low = self.under([x, low, z]);
            for y in low..top {
                self.put([x, y, z], Fall(y == low));
            }
            self.floors.remove(&[z, x]);
        }
    }
    fn plants(&mut self) {
        let (oasis, glass) = (*self.plan.room(Oasis), *self.plan.room(Glass));
        // Shards that stand in the sand of the glass forest.
        for _ in 0..26 {
            let [a, c] = turn(self.d.to(TAU), self.d.roll().sqrt() * 0.85);
            let [x, z] = [floor(glass.x + a * glass.size[0]), floor(glass.z + c * glass.size[2])];
            if let Some(y) = self.floors.remove(&[z, x]) {
                self.put([x, y + 1, z], Shard);
            }
        }
        for ([z, x], y) in std::mem::take(&mut self.floors) {
            if y > DEEP + 30 || !self.free([x, y, z]) || !self.get([x, y, z]).is_some_and(Tile::grows) {
                continue;
            }
            let [n, m] = [rnd(x, 31, z), rnd(x, 32, z)];
            let [fx, fz] = [x, z].map(f64::from);
            let patch = noise([fx / 4., 5., fz / 4.], 80);
            let home = ((fx - oasis.x) / 27.).hypot((fz - oasis.z) / 24.) < 1.;
            let at = [x, y + 1, z];
            if let Some(&moist) = self.moist.get(&[z, x])
                && matches!(self.get([x, y, z]), Some(Wet | Sprout))
            {
                if home && moist < 1.6 && patch > 0.4 && n > 0.3 {
                    let tall = if m > 0.4 { 2 } else { 1 };
                    if (1..=tall + 1).all(|up| self.air([x, y + up, z])) {
                        (1..=tall).for_each(|up| self.put([x, y + up, z], Stalk));
                        self.put([x, y + tall + 1, z], Papyrus);
                    }
                } else if n > 0.9 {
                    self.put(at, Firefly);
                } else if n < 0.03 {
                    self.put(at, Queen);
                }
                continue;
            }
            // Plants follow the light: they grow where it falls, and dry grass shows the way to it.
            let lit = home || self.beams.iter().any(|[a, _, c]| f64::from(a - x).hypot(f64::from(c - z)) < 7.);
            let plant = if !lit {
                (n > 0.985).then_some(DeadBush)
            } else if n > 0.975 {
                Some(Queen)
            } else if patch > 0.5 && n > 0.72 {
                Some(if m > 0.5 { ShortGrass } else { TallGrass })
            } else if patch < 0.36 && n > 0.86 {
                Some(Pear)
            } else {
                (n < 0.02).then_some(DeadBush)
            };
            if let Some(plant) = plant {
                self.put(at, plant);
            }
        }
    }

    /// Lays the glass into its blocks and packs the drawing.
    fn finish(mut self) -> Layout {
        for (at, bits) in std::mem::take(&mut self.pipes) {
            let tile = match self.get(at) {
                None => Buried(bits),
                Some(Rock(band)) => Vein(band, bits),
                Some(Sand | Wet | Sprout | Loose(_) | Suspicious) => SandVein(bits),
                Some(_) => Tube(bits),
            };
            self.set(at, tile);
        }
        let mut columns = Vec::with_capacity((WIDE * WIDE) as usize);
        let mut tiles = Vec::new();
        for z in 0..WIDE {
            for x in 0..WIDE {
                let mut own = (0..HIGH).filter(|y| self.get([x, *y, z]).is_some());
                let tall = self.tall.get(&[x, z]).copied();
                let Some(low) = own.next().or(tall.map(|_| INSIDE)) else {
                    columns.push(Column::default());
                    continue;
                };
                let high = if tall.is_some() { SKY } else { own.next_back().unwrap_or(low) };
                columns.push(Column { low, from: tiles.len() as u32, high: (high - low + 1) as u32 });
                tiles.extend((low..=high).map(|y| match tall {
                    // The edge of the well may be anywhere above the caves.
                    Some(Rim) if y > INSIDE => Some(Rim),
                    tall if y >= HIGH => tall,
                    _ => self.get([x, y, z]),
                }));
            }
        }
        Layout { columns, tiles, bolts: self.bolts }
    }
}

/// The height of loose sand in a funnel, in eighths of a block. `y` is the lowest open block around it.
fn slope([x, z]: [f64; 2], r: f64, y: i32, [i, k]: [i32; 2]) -> Option<f64> {
    let far = (f64::from(i) + 0.5 - x).hypot(f64::from(k) + 0.5 - z);
    (far <= r).then(|| ((f64::from(y) - 4.4 * (1.12 * (1. - far / r)).min(1.)) * 8.).round())
}

/// The crown of a date palm in Food & Festivities: whether it is dates, and where it is from the foot of a trunk of six.
const PALM: [(bool, i32, i32, i32); 35] = [
    (false, 0, 6, 0),
    (false, 0, 7, 0),
    (false, 0, 6, 1),
    (false, 0, 7, 1),
    (false, -1, 6, 1),
    (false, 0, 6, 2),
    (true, -1, 5, 1),
    (false, 1, 6, 0),
    (false, 1, 7, 0),
    (false, 1, 6, 1),
    (false, 2, 6, 0),
    (true, 1, 5, 1),
    (false, 3, 6, 0),
    (false, 3, 5, 0),
    (false, 4, 5, 0),
    (false, 2, 6, 1),
    (false, 2, 5, 1),
    (false, 0, 6, -1),
    (false, 0, 7, -1),
    (false, 1, 6, -1),
    (false, 0, 6, -2),
    (true, 1, 5, -1),
    (false, 0, 6, -3),
    (false, 0, 5, -3),
    (false, 0, 5, -4),
    (false, -1, 6, 0),
    (false, -1, 7, 0),
    (false, -1, 6, -1),
    (false, -2, 6, 0),
    (true, -1, 5, -1),
    (false, -3, 6, 0),
    (false, -3, 5, 0),
    (false, -4, 5, 0),
    (false, -2, 6, -1),
    (false, -2, 5, -1),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// Whether somebody fits here: feet on something, two blocks free.
    fn stands(layout: &Layout, at @ [x, y, z]: At) -> bool {
        let free = |at| layout.tile(at).is_some_and(|t| !t.solid());
        let floor = layout.tile([x, y - 1, z]).is_some_and(|t| t.solid() || t == Water);
        free(at) && free([x, y + 1, z]) && floor
    }
    /// Everywhere one can walk from the canyon: up one block, down four, which is a jump into sand.
    fn walk(layout: &Layout, from: At) -> HashSet<At> {
        let mut seen = HashSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some([x, y, z]) = queue.pop_front() {
            for [a, _, c] in &SIDES[2..] {
                let next = (y - 4..=y + 1).rev().map(|y| [x + a, y, z + c]).find(|at| stands(layout, *at));
                if let Some(next) = next
                    && seen.insert(next)
                {
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    #[test]
    fn every_room_can_be_reached_and_is_lit() {
        for seed in [1, 2, 17, 52] {
            let plan = Plan::new(seed);
            let layout = Layout::new(seed);
            let [x, y, z] = plan.canyon[CANYON / 2].map(floor);
            let from = (y - 3..y + 4).map(|y| [x, y, z]).find(|at| stands(&layout, *at)).unwrap();
            let seen = walk(&layout, from);
            for room in &plan.rooms {
                let near = |[a, b, c]: &At| room.far(f64::from(*a), f64::from(*c)) < 0.7 && (b - room.y).abs() < 9;
                assert!(seen.iter().any(near), "{seed}: nobody gets to {:?}", room.key);
                let tip = |[a, b, c]: At| matches!(layout.tile([a, b, c]), Some(Tube(UP)));
                let size = room.size[0] as i32;
                let mut lights = 0;
                for a in floor(room.x) - size..floor(room.x) + size {
                    for c in floor(room.z) - size..floor(room.z) + size {
                        lights += (room.y..INSIDE).filter(|b| tip([a, *b, c])).count();
                    }
                }
                let least = match room.key {
                    Oasis => 5,
                    Glass => 8,
                    Funnels => 3,
                    Hourglass | Caravan => 1,
                    Cistern => 0,
                };
                assert!(lights >= least, "{seed}: {lights} lights in {:?}", room.key);
            }
        }
    }

    #[test]
    fn glass_leads_from_every_light_to_the_sky() {
        let layout = Layout::new(9);
        let bits = |at| match layout.tile(at) {
            Some(Tube(bits) | Vein(_, bits) | SandVein(bits) | Buried(bits)) => Some(bits),
            _ => None,
        };
        let mut ends = 0;
        for ([x, z], [low, high]) in layout.outline() {
            for y in low..=high {
                let Some(own) = bits([x, y, z]) else { continue };
                for (side, by) in SIDES.iter().enumerate() {
                    if own >> side & 1 == 1 && y < SKY {
                        assert_eq!(bits(beside([x, y, z], *by)).map(|b| b >> (side ^ 1) & 1), Some(1), "{x} {y} {z}");
                    }
                }
                if own.count_ones() == 1 {
                    assert_eq!(layout.tile([x, y, z]), Some(Tube(UP)), "{x} {y} {z}");
                    ends += 1;
                }
            }
        }
        assert_eq!(ends, layout.bolts.len());
        assert!((30..60).contains(&ends), "{ends}");
        for [x, y, z] in layout.bolts.iter().copied() {
            assert!((STRAIGHT..STRAIGHT + 6).contains(&y));
            assert_eq!(bits([x, SKY, z]), Some(UP | DOWN));
        }
    }

    #[test]
    fn plants_stand_on_sand() {
        for seed in 0..6 {
            let layout = Layout::new(seed);
            for ([x, z], [low, high]) in layout.outline() {
                for y in low..=high.min(INSIDE) {
                    let below = layout.tile([x, y - 1, z]);
                    let ground: fn(Tile) -> bool = match layout.tile([x, y, z]) {
                        // It needs the water that the ground holds.
                        Some(Firefly) => |tile| matches!(tile, Wet | Sprout),
                        Some(Stalk | Papyrus) => |tile| matches!(tile, Wet | Sprout | Stalk),
                        Some(DeadBush | ShortGrass | TallGrass | Pear | Queen) => Tile::grows,
                        _ => continue,
                    };
                    assert!(below.is_some_and(ground), "{seed}: {x} {y} {z} on {below:?}");
                }
            }
        }
    }

    #[test]
    fn sand_and_water_rest_on_something() {
        let layout = Layout::new(3);
        for ([x, z], [low, high]) in layout.outline() {
            for y in low..=high {
                let below = layout.tile([x, y - 1, z]);
                let own = layout.tile([x, y, z]);
                match own {
                    Some(Sand | Wet | Sprout | Suspicious | SandVein(_) | Loose(_)) if y < INSIDE => {
                        assert!(below.is_some_and(Tile::solid), "{x} {y} {z} {own:?} on {below:?}");
                    }
                    Some(Water) => {
                        assert!(below.is_some_and(|t| t.solid() || t == Water), "{x} {y} {z} {own:?} on {below:?}");
                        for [a, _, c] in &SIDES[2..] {
                            assert!(layout.tile([x + a, y, z + c]).is_some(), "{x} {y} {z}");
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
