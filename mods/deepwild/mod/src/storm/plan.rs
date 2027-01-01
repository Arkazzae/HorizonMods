//! The drawing of the Storm Caves. Passages run between the knots of a loose grid, with blind branches and slots that
//! climb to the desert. Bolts of fulgurite come down to some of them, and veins of glass go on from there along the walls
//! and the roof. All of it follows from the seed of the world and a place, so every chunk can be carved by itself.
use super::light::SIDES;
use crate::{Pos, place::Dice};
use std::{
    cell::RefCell,
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, HashMap},
    hash::{BuildHasherDefault, Hasher},
    sync::{Arc, Mutex},
};

/// How far apart the knots are, and how far from the cell of its knot anything of a plan may reach, in cells.
const CELL: i32 = 44;
const REACH: i32 = 2;
/// The cells that share a network, and how much of the land has one.
const REGION: f32 = 4.5;
const RARE: f32 = 0.5;
/// The lowest knot, and how much higher the others lie.
const DEEP: f32 = 11.;
const RISE: f32 = 35.;
/// Blocks that a slot climbs for every block forward, and where it ends at the latest.
const CLIMB: f32 = 0.56;
/// Passages between knots are never steeper than this, and slots never start lower.
const STEEP: f32 = 0.42;
const UPPER: f32 = 28.;
const HIGHEST: f32 = 100.;
/// Rock this far from a passage still belongs to its walls.
pub const SHELL: f32 = 5.;
/// Free above the floor whatever the walls do, so that everybody gets through.
const WALKABLE: f32 = 2.6;

type Spot = [f32; 3];
type Cell = [i32; 2];

fn mix(seed: u64, parts: [i32; 3]) -> u64 {
    let mut v = seed;
    for part in parts {
        v = (v ^ u64::from(part as u32)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        v ^= v >> 29;
        v = v.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        v ^= v >> 32;
    }
    v
}
/// A number from 0 to 1 for a block.
pub fn chance(seed: u64, at: Pos) -> f32 {
    (mix(seed, at) >> 40) as f32 / (1u64 << 24) as f32
}
/// Smooth noise from 0 to 1 with one bump for every step of 1.
pub fn noise(seed: u64, at: Spot) -> f32 {
    let low = at.map(f32::floor);
    let part: Spot = std::array::from_fn(|i| {
        let f = at[i] - low[i];
        f * f * (3. - 2. * f)
    });
    let corner = |n: usize| {
        let on: Pos = std::array::from_fn(|i| (n >> i & 1) as i32);
        let weight: f32 = (0..3).map(|i| if on[i] == 1 { part[i] } else { 1. - part[i] }).product();
        weight * chance(seed, std::array::from_fn(|i| low[i] as i32 + on[i]))
    };
    (0..8).map(corner).sum()
}
/// The same along a line.
fn wave(seed: u64, at: f32) -> f32 {
    let low = at.floor();
    let end = |i: i32| chance(seed, [low as i32 + i, 0, 0]);
    let part = smooth(at - low);
    end(0) * (1. - part) + end(1) * part
}
fn smooth(v: f32) -> f32 {
    let v = v.clamp(0., 1.);
    v * v * (3. - 2. * v)
}
pub fn beside(at: Pos, by: Pos) -> Pos {
    std::array::from_fn(|i| at[i] + by[i])
}

/// A fast hash for places. The maps here hold thousands of them, and nobody can choose which.
#[derive(Default)]
pub struct Mixer(u64);
impl Hasher for Mixer {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 31
    }
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.write_u64(u64::from(*byte));
        }
    }
    fn write_i32(&mut self, v: i32) {
        self.write_u64(u64::from(v as u32));
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(23) ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}
pub type Quick = BuildHasherDefault<Mixer>;

/// Where passages meet. `at` is the middle of its floor.
#[derive(Clone, Copy)]
struct Knot {
    at: Spot,
    bolt: bool,
    slot: bool,
}
fn dice(seed: u64, [x, z]: Cell, what: i32) -> Dice {
    Dice(mix(seed, [x, z, what]))
}
fn knot(seed: u64, [x, z]: Cell) -> Option<Knot> {
    let at = |scale: f32, salt: u64| noise(seed ^ salt, [x as f32 / scale, 0.5, z as f32 / scale]);
    if at(REGION, 0x51) < RARE {
        return None;
    }
    let mut dice = dice(seed, [x, z], 1);
    let mut roll = || dice.unit() as f32;
    let middle = |cell: i32, by: f32| (cell * CELL + CELL / 2) as f32 + (by - 0.5) * 26.;
    let y = DEEP + RISE * at(3.2, 0x52) + (roll() - 0.5) * 7.;
    Some(Knot { at: [middle(x, roll()), y.round(), middle(z, roll())], bolt: roll() < 0.42, slot: roll() < 0.24 })
}
/// Whether a passage leaves a knot to the east (0) or to the south (1).
fn linked(seed: u64, [x, z]: Cell, way: usize) -> Option<(Knot, Knot)> {
    let open = dice(seed, [x, z], 2 + way as i32).unit() < 0.68;
    let next = [[x + 1, z], [x, z + 1]][way];
    let (from, to) = open.then(|| Some((knot(seed, [x, z])?, knot(seed, next)?)))??;
    ((from.at[1] - to.at[1]).abs() < STEEP * far(from.at, to.at)).then_some((from, to))
}

/// A place in the middle of a passage, on its floor.
#[derive(Clone, Copy)]
struct Step {
    at: Spot,
    /// Half the width at the floor, and the height.
    wide: f32,
    high: f32,
}
/// What a column of blocks has to do with a passage.
#[derive(Clone, Copy)]
pub struct Near {
    pub floor: f32,
    wide: f32,
    high: f32,
    /// How far it is from the middle of the passage.
    off: f32,
    /// How much higher or lower the layers of the walls lie here.
    sway: f32,
}
/// The roughness of the walls changes them by no more than this.
const ROUGH: f32 = 0.85;
pub struct Passage {
    salt: u64,
    steps: Vec<Step>,
    /// Opens to the sky where the land is low enough.
    pub slot: bool,
    low: [i32; 2],
    size: [i32; 2],
    near: Vec<Option<Near>>,
}
impl Passage {
    fn new(salt: u64, steps: Vec<Step>, slot: bool) -> Self {
        let edge = |i: usize, up: bool| {
            let reach = steps.iter().map(|s| if up { s.at[i] + s.wide } else { -s.at[i] + s.wide });
            reach.fold(f32::MIN, f32::max).ceil() as i32 + SHELL as i32 + 1
        };
        let low = [-edge(0, false), -edge(2, false)];
        let size = [edge(0, true) - low[0] + 1, edge(2, true) - low[1] + 1];
        let mut near = vec![None; (size[0] * size[1]) as usize];
        for step in &steps {
            let reach = (step.wide + SHELL).ceil() as i32;
            let [x, z] = [step.at[0].floor() as i32, step.at[2].floor() as i32];
            for (x, z) in (x - reach..=x + reach).flat_map(|x| (z - reach..=z + reach).map(move |z| (x, z))) {
                let off = (x as f32 + 0.5 - step.at[0]).hypot(z as f32 + 0.5 - step.at[2]);
                let (i, k) = (x - low[0], z - low[1]);
                if off > step.wide + SHELL || i < 0 || k < 0 || i >= size[0] || k >= size[1] {
                    continue;
                }
                let place: &mut Option<Near> = &mut near[(i * size[1] + k) as usize];
                if place.is_none_or(|old| off < old.off) {
                    *place = Some(Near { floor: step.at[1], wide: step.wide, high: step.high, off, sway: 0. });
                }
            }
        }
        Self { salt, steps, slot, low, size, near }
    }
    pub fn near(&self, x: i32, z: i32) -> Option<Near> {
        let (i, k) = (x - self.low[0], z - self.low[1]);
        if i < 0 || k < 0 || i >= self.size[0] || k >= self.size[1] {
            return None;
        }
        let near = self.near[(i * self.size[1] + k) as usize]?;
        let rough = |scale: f32, salt: u64| noise(self.salt ^ salt, [x as f32 / scale, 0., z as f32 / scale]) - 0.5;
        // The floor is almost flat, with low waves.
        Some(Near { floor: near.floor + rough(6., 1) * 1.2 - 0.4, sway: rough(9., 3) * 2., ..near })
    }
    /// Whether any of it lies between these corners.
    pub fn touches(&self, low: [i32; 2], high: [i32; 2]) -> bool {
        (0..2).all(|i| self.low[i] <= high[i] && self.low[i] + self.size[i] > low[i])
    }
    /// How far a block is inside the passage. Below zero it is in the rock, and that far from the wall. `thin` is how much
    /// narrower the passage is there, and `top` how high it goes if it isn't closed above.
    pub fn depth(&self, at: Pos, near: Near, thin: f32, top: Option<f32>) -> f32 {
        let up = at[1] as f32 + 0.5 - near.floor;
        let high = top.unwrap_or(near.high * thin.max(0.6));
        if up < 0. {
            return up;
        }
        if up >= high {
            return high - up - 0.01;
        }
        let wide = match top {
            // A slot is as wide above as below.
            Some(high) => near.wide * thin * (0.8 + 0.25 * up / high),
            None => near.wide * thin * (1. - (up / high).powf(2.4)).powf(0.7),
        };
        // Layers of hard and soft stone stand out from the walls and lie back.
        let ledge = wave(self.salt ^ 2, at[1] as f32 * 0.62 + near.sway) - 0.5;
        let wide = wide + ledge * 1.5;
        // Most blocks are so far from the wall that its roughness makes no difference.
        let rough = if (wide - near.off).abs() < ROUGH { noise(self.salt ^ 4, at.map(|v| v as f32 / 3.1)) - 0.5 } else { 0. };
        let wide = wide + rough * 2. * ROUGH;
        let free = thin > 0.55 && up < WALKABLE.min(high) && near.wide > 0.8;
        (if free { wide.max(0.95) } else { wide }) - near.off
    }
}

/// A tube from the desert down through the roof of a passage.
#[derive(Clone, Copy)]
pub struct Bolt {
    pub at: [i32; 2],
    /// The first free block of the floor, the lowest block of the roof, and how many blocks of glass hang under it.
    pub floor: i32,
    pub roof: i32,
    pub hang: i32,
}
/// A block of a vein: the sides it joins, and how far it is from the roof where its bolt comes in.
#[derive(Clone, Copy, Default)]
pub struct Glass {
    pub joins: u8,
    pub far: i32,
}
/// What starts at one knot.
pub struct Plan {
    pub passages: Vec<Arc<Passage>>,
    /// Where bolts come down: the passage and its step.
    marks: Vec<(usize, usize)>,
}
/// The bolts of a plan with their veins. Only known once all the passages around it are.
#[derive(Default)]
pub struct Lights {
    pub bolts: Vec<Bolt>,
    pub veins: Vec<(Pos, Glass)>,
}

/// A winding way with a step for every two thirds of a block.
fn way(salt: u64, from: Spot, to: Spot, bend: f32) -> Vec<Spot> {
    let [dx, dz] = [to[0] - from[0], to[2] - from[2]];
    let long = dx.hypot(dz).max(1.);
    let count = (long * 1.5) as usize;
    let at = |i: usize| {
        let t = i as f32 / count as f32;
        let free = smooth(t * 5.) * smooth((1. - t) * 5.);
        let aside = (wave(salt, t * long / 12.) - 0.5) * 2. * bend * free;
        let up = (wave(salt ^ 7, t * long / 13.) - 0.5) * 2.4 * free;
        [from[0] + dx * t - dz / long * aside, from[1] + (to[1] - from[1]) * t + up, from[2] + dz * t + dx / long * aside]
    };
    (0..=count).map(at).collect()
}
fn far([a, _, b]: Spot, [c, _, d]: Spot) -> f32 {
    (a - c).hypot(b - d)
}

impl Plan {
    fn new(seed: u64, cell: Cell) -> Self {
        let mut plan = Self { passages: Vec::new(), marks: Vec::new() };
        let Some(own) = knot(seed, cell) else { return plan };
        let [x, z] = cell;
        let mut dice = dice(seed, cell, 9);
        for way_out in 0..2 {
            let Some((from, to)) = linked(seed, cell, way_out) else { continue };
            let salt = mix(seed, [x, z, 20 + way_out as i32]);
            let line = way(salt, from.at, to.at, 9.);
            // A bolt halfway makes room for its light.
            let middle = (dice.unit() < 0.22).then(|| line.len() * dice.roll(35, 65) as usize / 100);
            let steps = line.iter().enumerate().map(|(i, at)| {
                let along = i as f32 / 1.5;
                let bump = |to: Spot, wide: f32| (-(far(*at, to) / wide).powi(2)).exp();
                let (ends, light) = (bump(from.at, 5.).max(bump(to.at, 5.)), middle.map_or(0., |m| bump(line[m], 4.)));
                Step {
                    at: *at,
                    wide: 1.5 + 1.5 * wave(salt ^ 11, along / 10.) + 1.1 * ends + 0.7 * light,
                    high: 4.2 + 2.8 * wave(salt ^ 12, along / 12.) + 2.4 * ends + 2.6 * light,
                }
            });
            let steps: Vec<_> = steps.collect();
            // Blind branches, narrower all the way to their end.
            for (share, side) in [(25, 1.), (60, -1.)] {
                if dice.unit() > 0.55 {
                    continue;
                }
                let i = line.len() * dice.roll(share, share + 18) as usize / 100;
                let (a, b) = (line[i - 1], line[i + 1]);
                let ahead = (b[2] - a[2]).atan2(b[0] - a[0]) + side * (1.57 + (dice.unit() as f32 - 0.5) * 1.2);
                let long = 10. + 15. * dice.unit() as f32;
                let end = [line[i][0] + ahead.cos() * long, line[i][1] + (dice.unit() as f32 * 0.9 - 0.55) * long * 0.7, line[i][2] + ahead.sin() * long];
                let salt = mix(salt, [i as i32, 3, 0]);
                let branch = way(salt, line[i], end, 4.);
                let last = branch.len() as f32;
                let steps = branch.iter().enumerate().map(|(k, at)| {
                    let left = 1. - k as f32 / last;
                    Step { at: *at, wide: 0.85 + (0.5 + 1.1 * wave(salt ^ 11, k as f32 / 12.)) * smooth(left * 1.6), high: 2.3 + 2.8 * smooth(left * 1.4) }
                });
                plan.passages.push(Arc::new(Passage::new(salt, steps.collect(), false)));
            }
            plan.marks.extend(middle.map(|step| (plan.passages.len(), step)));
            plan.passages.push(Arc::new(Passage::new(salt, steps, false)));
        }
        let alone = plan.passages.is_empty() && linked(seed, [x - 1, z], 0).is_none() && linked(seed, [x, z - 1], 1).is_none();
        if alone {
            return plan;
        }
        if own.slot && own.at[1] >= UPPER {
            // Between the ways of the grid, so that it doesn't run along another passage.
            let ahead = (dice.roll(0, 3) as f32 + 0.5) * 1.571 + (dice.unit() as f32 - 0.5) * 0.5;
            let long = ((HIGHEST - own.at[1]) / CLIMB).min((REACH * CELL - CELL) as f32 + 12.);
            let end = [own.at[0] + ahead.cos() * long, own.at[1], own.at[2] + ahead.sin() * long];
            let salt = mix(seed, [x, z, 30]);
            let steps = way(salt, own.at, end, 7.).into_iter().enumerate().map(|(i, [x, y, z])| {
                let along = i as f32 / 1.5;
                Step { at: [x, y + (along - 4.).max(0.) * CLIMB, z], wide: 1.3 + 1.2 * wave(salt ^ 11, along / 9.), high: 5.5 + 2. * wave(salt ^ 12, along / 12.) }
            });
            plan.passages.push(Arc::new(Passage::new(salt, steps.collect(), true)));
        }
        if own.bolt {
            // The knot is the first step of a passage of this plan, or of one that ends here.
            plan.marks.push((usize::MAX, 0));
        }
        plan
    }
}

/// All the passages around a cell.
struct Rock {
    passages: Vec<Arc<Passage>>,
    columns: RefCell<HashMap<[i32; 2], Vec<(usize, Near)>, Quick>>,
    known: RefCell<HashMap<Pos, bool, Quick>>,
}
impl Rock {
    fn around(seed: u64, [x, z]: Cell, reach: i32) -> Self {
        let cells = (x - reach..=x + reach).flat_map(|x| (z - reach..=z + reach).map(move |z| [x, z]));
        let passages = cells.flat_map(|cell| plan(seed, cell).passages.clone()).collect();
        Self { passages, columns: RefCell::default(), known: RefCell::default() }
    }
    fn is_open(&self, at: Pos) -> bool {
        if let Some(open) = self.known.borrow().get(&at) {
            return *open;
        }
        let mut columns = self.columns.borrow_mut();
        let near = columns.entry([at[0], at[2]]).or_insert_with(|| {
            let all = self.passages.iter().enumerate();
            all.filter_map(|(i, p)| Some((i, p.near(at[0], at[2])?))).collect()
        });
        let open = near.iter().any(|(i, near)| self.passages[*i].depth(at, *near, 1., None) > 0.);
        self.known.borrow_mut().insert(at, open);
        open
    }
    /// The wall of a passage in a direction across it: 0 is one side, a quarter turn is up, and half a turn the other side.
    fn wall(&self, steps: &[Step], i: usize, turn: f32) -> Option<Pos> {
        let (a, b) = (steps[i.saturating_sub(2)].at, steps[(i + 2).min(steps.len() - 1)].at);
        let long = far(a, b).max(0.01);
        let across = [-(b[2] - a[2]) / long, (b[0] - a[0]) / long];
        let Step { at: [x, y, z], high, .. } = steps[i];
        (0..28).map(|k| k as f32 * 0.35).find_map(|out| {
            let side = turn.cos() * out;
            let at = [x + across[0] * side, y + high * 0.42 + turn.sin() * out, z + across[1] * side].map(|v| v.floor() as i32);
            (!self.is_open(at)).then_some(at)
        })
    }
    /// What it costs a vein to go through a block. It likes to show.
    fn cost(&self, salt: u64, at: Pos) -> f32 {
        let seen = SIDES.iter().filter(|(_, by)| self.is_open(beside(at, *by))).count();
        let floor = self.is_open(beside(at, [0, 1, 0]));
        let whim = 1.4 * chance(salt, at);
        whim + if floor { 7. } else if seen > 0 { 1. } else { 4. }
    }
}

struct Vines<'a> {
    rock: &'a Rock,
    salt: u64,
    dice: Dice,
    glass: BTreeMap<Pos, Glass>,
}
impl Vines<'_> {
    fn join(&mut self, a: Pos, b: Pos) {
        let side = SIDES.iter().position(|(_, by)| beside(a, *by) == b).expect("glass joins its neighbour");
        self.glass.entry(a).or_default().joins |= 1 << side;
        self.glass.entry(b).or_default().joins |= 1 << (side ^ 1);
    }
    /// Leads the glass from one of its blocks to another place, always through rock and mostly where one can see it.
    fn reach(&mut self, from: Pos, to: Pos) -> Option<Pos> {
        let inside = |at: Pos| (0..3).all(|i| at[i] >= from[i].min(to[i]) - 3 && at[i] <= from[i].max(to[i]) + 3);
        let mut best: HashMap<Pos, (f32, Pos), Quick> = HashMap::default();
        best.insert(from, (0., from));
        let mut queue = BinaryHeap::from([(Reverse(0), from)]);
        while let Some((Reverse(rank), at)) = queue.pop() {
            if at == to {
                let mut line = vec![to];
                while line[line.len() - 1] != from {
                    line.push(best[&line[line.len() - 1]].1);
                }
                line.reverse();
                for pair in line.windows(2) {
                    let far = self.glass.get(&pair[0]).map_or(0, |g| g.far) + 1;
                    self.join(pair[0], pair[1]);
                    self.glass.entry(pair[1]).or_default().far = far;
                }
                return Some(to);
            }
            let here = best[&at].0;
            if rank > (here * 100.) as i32 || best.len() > 700 {
                continue;
            }
            for (_, by) in SIDES {
                let next = beside(at, by);
                if !inside(next) || self.glass.contains_key(&next) || self.rock.is_open(next) {
                    continue;
                }
                // Two lines side by side look like a net.
                let crowd = SIDES.iter().filter(|(_, by)| beside(next, *by) != at && self.glass.contains_key(&beside(next, *by))).count();
                let cost = here + self.rock.cost(self.salt, next) + 3. * crowd as f32;
                if best.get(&next).is_none_or(|(old, _)| cost < *old) {
                    best.insert(next, (cost, at));
                    queue.push((Reverse((cost * 100.) as i32), next));
                }
            }
        }
        None
    }
    /// A vein along a passage from one of its steps. `ahead` is 1 or -1.
    fn grow(&mut self, steps: &[Step], start: usize, ahead: i32, from: Pos) {
        let quarter = std::f32::consts::FRAC_PI_2;
        let mut roll = |low: f32, high: f32| low + (high - low) * self.dice.unit() as f32;
        let long = roll(15., 42.);
        // First over the roof, then down one of the walls, and sometimes back up and over.
        let mut side = if roll(0., 1.) < 0.5 { 0. } else { 2. * quarter };
        let mut turn = quarter;
        let (mut tail, mut i, mut gone) = (from, start as i32, 0.);
        while gone < long {
            let stride = self.dice.roll(3, 5);
            gone += stride as f32;
            i += ahead * (stride * 3 / 2);
            if i < 3 || i + 3 >= steps.len() as i32 {
                break;
            }
            if self.dice.unit() < 0.14 {
                side = 2. * quarter - side;
            }
            let lean = 0.25 + 0.3 * self.dice.unit() as f32;
            turn += (side + (quarter - side).signum() * lean - turn).clamp(-0.5, 0.5);
            let Some(next) = self.rock.wall(steps, i as usize, turn) else { break };
            if next == tail || self.glass.contains_key(&next) {
                continue;
            }
            let Some(end) = self.reach(tail, next) else { break };
            // A twig runs down the wall and ends there, or over the roof to the other side.
            if gone > 5. && self.dice.unit() < 0.34 {
                let down = self.dice.unit() < 0.65;
                let goal = if down { side + (side - quarter).signum() * 0.12 } else { turn + (quarter - turn).signum() * 1.3 };
                let (mut at, mut lean) = (end, turn);
                let mut k = i;
                for _ in 0..self.dice.roll(1, 3) {
                    lean += (goal - lean).clamp(-0.55, 0.55);
                    k += self.dice.roll(-2, 4) * ahead;
                    if k < 2 || k + 2 >= steps.len() as i32 {
                        break;
                    }
                    let Some(next) = self.rock.wall(steps, k as usize, lean) else { break };
                    let Some(end) = (next != at).then(|| self.reach(at, next)).flatten() else { break };
                    at = end;
                }
            }
            tail = end;
        }
    }
}

impl Lights {
    fn new(seed: u64, cell: Cell) -> Self {
        let mut lights = Self::default();
        let plan = plan(seed, cell);
        if plan.marks.is_empty() {
            return lights;
        }
        let rock = Rock::around(seed, cell, REACH);
        let [x, z] = cell;
        let mut vines = Vines { rock: &rock, salt: mix(seed, [x, z, 50]), dice: dice(seed, cell, 50), glass: BTreeMap::new() };
        for (n, (passage, step)) in plan.marks.iter().enumerate() {
            // The passages that the light falls into, with the step where it does and the ways on from there.
            let mut runs: Vec<(Arc<Passage>, usize, i32)> = Vec::new();
            if *passage == usize::MAX {
                let Some(own) = knot(seed, cell) else { continue };
                let near = [[x, z], [x - 1, z], [x, z - 1]].into_iter().flat_map(|cell| self::plan(seed, cell).passages.clone());
                for p in near.filter(|p| !p.slot) {
                    let last = p.steps.len() - 1;
                    if far(p.steps[0].at, own.at) < 0.5 {
                        runs.push((p, 0, 1));
                    } else if far(p.steps[last].at, own.at) < 0.5 {
                        runs.push((p, last, -1));
                    }
                }
            } else {
                let p = &plan.passages[*passage];
                runs.extend([1, -1].map(|ahead| (p.clone(), *step, ahead)));
            }
            let Some((first, at, _)) = runs.first() else { continue };
            let middle = first.steps[*at].at;
            let [bx, bz] = [middle[0], middle[2]].map(|v| v.floor() as i32);
            let Some(floor) = (-2..=4).map(|up| middle[1] as i32 + up).find(|y| rock.is_open([bx, *y, bz])) else { continue };
            let Some(roof) = (floor + 2..floor + 24).find(|y| !rock.is_open([bx, *y, bz])) else { continue };
            let hang = dice(seed, cell, 40 + n as i32).roll(1, 3).min(roof - floor - 4).max(1);
            lights.bolts.push(Bolt { at: [bx, bz], floor, roof, hang });
            vines.glass.entry([bx, roof, bz]).or_default();
            for (p, start, ahead) in &runs {
                vines.grow(&p.steps, *start, *ahead, [bx, roof, bz]);
            }
        }
        lights.veins.extend(vines.glass);
        lights
    }
}

/// Keeps the last few drawings. Chunks are made by several threads at once, each of which needs the same ones.
struct Kept<T>(Mutex<Vec<((u64, Cell), Arc<T>)>>);
impl<T> Kept<T> {
    fn get(&self, key: (u64, Cell), draw: fn(u64, Cell) -> T, most: usize) -> Arc<T> {
        let find = |kept: &mut Vec<((u64, Cell), Arc<T>)>| {
            let at = kept.iter().rposition(|(k, _)| *k == key)?;
            // The last ones asked for stay longest.
            let found = kept.remove(at);
            kept.push(found.clone());
            Some(found.1)
        };
        if let Some(found) = find(&mut self.0.lock().unwrap()) {
            return found;
        }
        let drawn = Arc::new(draw(key.0, key.1));
        let mut kept = self.0.lock().unwrap();
        if let Some(found) = find(&mut kept) {
            return found;
        }
        if kept.len() >= most {
            kept.remove(0);
        }
        kept.push((key, drawn.clone()));
        drawn
    }
}
static PLANS: Kept<Plan> = Kept(Mutex::new(Vec::new()));
static LIGHTS: Kept<Lights> = Kept(Mutex::new(Vec::new()));
fn plan(seed: u64, cell: Cell) -> Arc<Plan> {
    PLANS.get((seed, cell), Plan::new, 256)
}
pub fn clear() {
    PLANS.0.lock().unwrap().clear();
    LIGHTS.0.lock().unwrap().clear();
}

fn cells([x, z]: [i32; 2]) -> impl Iterator<Item = Cell> {
    let [x, z] = [x * 16 + 8, z * 16 + 8].map(|v| v.div_euclid(CELL));
    (x - REACH..=x + REACH).flat_map(move |x| (z - REACH..=z + REACH).map(move |z| [x, z]))
}
/// The passages that a chunk may have a part of.
pub fn passages(seed: i64, chunk: [i32; 2]) -> Vec<Arc<Passage>> {
    let [low, high] = [chunk.map(|v| v * 16), chunk.map(|v| v * 16 + 15)];
    let all = cells(chunk).flat_map(|cell| plan(seed as u64, cell).passages.clone());
    all.filter(|p| p.touches(low, high)).collect()
}
/// The bolts around a chunk with their veins.
pub fn lights(seed: i64, chunk: [i32; 2]) -> Vec<Arc<Lights>> {
    cells(chunk).map(|cell| LIGHTS.get((seed as u64, cell), Lights::new, 96)).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    const SEED: i64 = 20270101;
    fn all(reach: i32) -> Vec<Cell> {
        (-reach..reach).flat_map(|x| (-reach..reach).map(move |z| [x, z])).collect()
    }

    #[test]
    fn about_half_of_the_land_has_caves() {
        let cells = all(40);
        let found = cells.iter().filter(|cell| !plan(SEED as u64, **cell).passages.is_empty()).count();
        let share = found as f32 / cells.len() as f32;
        assert!((0.25..0.6).contains(&share), "{share}");
    }

    #[test]
    fn nothing_reaches_further_than_a_chunk_looks() {
        for cell in all(12) {
            for p in &plan(SEED as u64, cell).passages {
                for (i, c) in cell.into_iter().enumerate() {
                    let room = (c - REACH) * CELL + 24..(c + REACH + 1) * CELL - 24;
                    assert!(room.contains(&p.low[i]) && room.contains(&(p.low[i] + p.size[i])), "{cell:?} {:?} {:?}", p.low, p.size);
                }
            }
        }
    }

    /// Everybody can walk from one end of every passage to the other, one block up at a time. A slot may cross a passage
    /// under it, so there one comes down from the desert and may have to jump.
    #[test]
    fn passages_can_be_walked() {
        let (mut walked, mut stuck) = (0, Vec::new());
        for cell in all(5) {
            let rock = Rock::around(SEED as u64, cell, 1);
            for p in plan(SEED as u64, cell).passages.iter().filter(|p| p.steps.len() > 45) {
                let foot = |step: &Step| {
                    let [x, y, z] = step.at.map(|v| v.floor() as i32);
                    (-3..4).map(|up| [x, y + up, z]).find(|at| rock.is_open(*at) && rock.is_open(beside(*at, [0, 1, 0])))
                };
                let (mut from, mut to) = (foot(&p.steps[2]).unwrap(), foot(&p.steps[p.steps.len() - 5]).unwrap());
                if p.slot {
                    std::mem::swap(&mut from, &mut to);
                }
                let drop = if p.slot { -14 } else { -2 };
                let mut seen = HashSet::from([from]);
                let mut queue = VecDeque::from([from]);
                while let Some(at) = queue.pop_front() {
                    for (_, by) in &SIDES[2..] {
                        for up in drop..=1 {
                            let next = beside(at, [by[0], up, by[2]]);
                            let stands = !rock.is_open(beside(next, [0, -1, 0])) && rock.is_open(next) && rock.is_open(beside(next, [0, 1, 0]));
                            if stands && rock.is_open(beside(at, [0, up.max(0) + 1, 0])) && seen.insert(next) {
                                queue.push_back(next);
                            }
                        }
                    }
                }
                let near = seen.iter().any(|at| (0..3).all(|i| (at[i] - to[i]).abs() <= 2));
                let last = seen.iter().copied().min_by_key(|at| (0..3).map(|i| (at[i] - to[i]).pow(2)).sum::<i32>());
                if !near {
                    stuck.push((p.slot, from, last, to));
                }
                walked += 1;
            }
        }
        assert!(walked > 30, "{walked}");
        assert!(stuck.is_empty(), "{} of {walked}: {stuck:?}", stuck.len());
    }

    #[test]
    fn veins_run_through_rock_and_show() {
        let (mut seen, mut long, mut bolts) = (0, 0, 0);
        for cell in all(5) {
            let lights = Lights::new(SEED as u64, cell);
            let rock = Rock::around(SEED as u64, cell, REACH);
            for bolt in &lights.bolts {
                let [x, z] = bolt.at;
                assert!(rock.is_open([x, bolt.roof - bolt.hang - 1, z]) && !rock.is_open([x, bolt.roof, z]), "light falls from every bolt");
                bolts += 1;
            }
            let glass: HashMap<Pos, Glass> = lights.veins.iter().copied().collect();
            for (at, g) in &glass {
                assert!(!rock.is_open(*at), "{at:?} hangs in the air");
                long += 1;
                seen += usize::from(SIDES.iter().any(|(_, by)| rock.is_open(beside(*at, *by))));
                for (side, (_, by)) in SIDES.iter().enumerate() {
                    if g.joins >> side & 1 == 1 {
                        let next = glass.get(&beside(*at, *by)).expect("a joint leads to glass");
                        assert_eq!(next.joins >> (side ^ 1) & 1, 1);
                        assert_eq!((next.far - g.far).abs(), 1, "the beat has no jump");
                    }
                }
            }
        }
        assert!(bolts > 15 && long / bolts > 25, "{long} blocks of glass at {bolts} bolts");
        assert!(seen * 10 > long * 7, "only {seen} of {long} show");
    }

    #[test]
    fn a_drawing_never_changes() {
        let draw = || Lights::new(5, [3, -4]).veins.iter().map(|(at, g)| (*at, g.joins, g.far)).collect::<Vec<_>>();
        assert_eq!(draw(), draw());
    }
}
