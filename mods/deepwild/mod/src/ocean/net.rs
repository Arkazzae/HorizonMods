//! The flooded caves around a sea: tunnels that fork and meet again, made like the caves of the game from noise, and the
//! currents that run through them to the sea. The noise is drawn on a coarse net of points, as the game does, and only
//! what hangs together with the sea is carved.
use super::{
    chart::{REACH as WATERS, Sea, WATER},
    noise::{Spot, chance, ease, mix, swirl},
    stream::{CAVE, FASTEST, HALF},
};
use crate::Pos;
use std::collections::HashMap;

/// The heights between which the caves run.
pub const LOW: i32 = -40;
pub const HIGH: i32 = 76;
pub use super::chart::CAVES as REACH;
/// Blocks between two points of noise, and between two places where the net is checked for dead water.
const STEP: i32 = 4;
const CELL: i32 = 2;
/// How near to zero two noises have to be for a wide and for a thin tunnel, and how strong a third is in a hall.
const BIG: f32 = 0.112;
const THIN: f32 = 0.042;
const HALL: f32 = 0.58;
/// The size of the bumps of each noise, sideways and up.
const LAYERS: [[f32; 2]; 6] = [[37., 30.], [41., 27.], [41., 27.], [25., 16.], [25., 16.], [42., 22.]];
/// The squares of the map with one spring, and with one well.
const SPRINGS: i32 = 84;
const WELLS: i32 = 104;
/// Half the width of a current.
pub const WIDE: f32 = 4.2;
/// Blocks between two places to breathe along a strong current.
const BREATH: f32 = 34.;

const SIDE: i32 = WATERS + REACH + 3;
const WIDTH: usize = (2 * SIDE / CELL) as usize;
const HEIGHT: usize = ((HIGH - LOW) / CELL) as usize;

/// A current: a line to the sea with a point for every few blocks.
pub struct Stream {
    pub points: Vec<Spot>,
    /// How strong it is at each point. Every spring that joins it makes it stronger.
    pub speed: Vec<f32>,
}
/// Where air is caught under the roof of a tunnel: the lowest block of it, over the middle of the current.
#[derive(Clone, Copy, Debug)]
pub struct Pocket {
    pub at: Pos,
    pub wide: f32,
}
pub struct Net {
    seed: u32,
    corner: [i32; 2],
    /// Which cells are open and hang together with the sea.
    wet: Bits,
    pub streams: Vec<Stream>,
    pub pockets: Vec<Pocket>,
    /// Tops of tunnels where a well may lead down from the ground.
    pub wells: Vec<Pos>,
    /// The streams that come near a chunk, with their points there.
    runs: HashMap<[i32; 2], Vec<[u32; 2]>>,
}

/// One bit for every cell, and how many are set before each word, so that set cells can be counted off.
struct Bits {
    words: Vec<u64>,
    before: Vec<u32>,
}
impl Bits {
    fn new() -> Self {
        Self { words: vec![0; (WIDTH * WIDTH * HEIGHT).div_ceil(64)], before: Vec::new() }
    }
    fn has(&self, at: usize) -> bool {
        self.words[at >> 6] >> (at & 63) & 1 == 1
    }
    fn set(&mut self, at: usize) {
        self.words[at >> 6] |= 1 << (at & 63);
    }
    fn count(&mut self) -> usize {
        let mut sum = 0;
        self.before.clear();
        for word in &self.words {
            self.before.push(sum);
            sum += word.count_ones();
        }
        sum as usize
    }
    /// The number of a set cell.
    fn rank(&self, at: usize) -> usize {
        (self.before[at >> 6] + (self.words[at >> 6] & ((1 << (at & 63)) - 1)).count_ones()) as usize
    }
    fn all(&self) -> impl Iterator<Item = usize> + '_ {
        self.words.iter().enumerate().flat_map(|(i, word)| {
            let mut word = *word;
            std::iter::from_fn(move || {
                let bit = (word != 0).then(|| word.trailing_zeros())?;
                word &= word - 1;
                Some(i * 64 + bit as usize)
            })
        })
    }
}
/// The next cells in the order up, x, z. Cells at the edge are never open, so none of this leaves the net.
const WAYS: [isize; 6] = [1, -1, HEIGHT as isize, -(HEIGHT as isize), (HEIGHT * WIDTH) as isize, -((HEIGHT * WIDTH) as isize)];
fn step(at: usize, way: usize) -> usize {
    at.wrapping_add_signed(WAYS[way])
}

/// How much of the caves is left at a height, and at a distance from the shore.
fn fade_up(y: f32) -> f32 {
    ease((HIGH as f32 - 2. - y) / 9.)
}
fn fade(y: f32, inside: f32, lid: f32) -> f32 {
    // Close to the sea they go deeper.
    let low = mix(-10., LOW as f32 + 2., ease(1. + inside / 90.)).max(lid);
    fade_up(y) * ease((y - low) / 9.) * ease((REACH as f32 + inside) / 36.)
}
/// Whether the noises leave a place hollow.
fn hollow(noises: [f32; 6], fade: f32) -> bool {
    if fade <= 0. {
        return false;
    }
    let [width, a, b, c, d, hall] = noises;
    let near = |p: f32, q: f32, wide: f32| p.abs() < wide && p * p + q * q < wide * wide;
    near(a, b, BIG * (1. + 0.5 * width) * fade) || near(c, d, THIN * fade) || hall > HALL / fade.max(0.3)
}
fn noises(seed: u32, [x, y, z]: Spot) -> [f32; 6] {
    std::array::from_fn(|n| {
        let [side, up] = LAYERS[n];
        swirl(seed ^ (n as u32 + 101), [x / side, y / up, z / side])
    })
}
fn between(a: [f32; 6], b: [f32; 6], share: f32) -> [f32; 6] {
    std::array::from_fn(|n| mix(a[n], b[n], share))
}

/// The noises around a few chunks or a single place.
pub struct Patch {
    low: Pos,
    size: [usize; 3],
    points: Vec<[f32; 6]>,
}
impl Patch {
    pub fn new(seed: u32, low: Pos, high: Pos) -> Self {
        let low = low.map(|v| v.div_euclid(STEP));
        let size = std::array::from_fn(|i| (high[i].div_euclid(STEP) - low[i] + 2) as usize);
        let mut points = Vec::with_capacity(size.iter().product());
        for x in 0..size[0] as i32 {
            for z in 0..size[2] as i32 {
                for y in 0..size[1] as i32 {
                    points.push(noises(seed, [low[0] + x, low[1] + y, low[2] + z].map(|v| (v * STEP) as f32)));
                }
            }
        }
        Self { low, size, points }
    }
    pub fn at(&self, at: Pos) -> [f32; 6] {
        let cell: [usize; 3] = std::array::from_fn(|i| (at[i].div_euclid(STEP) - self.low[i]) as usize);
        let [u, v, w] = at.map(|n| n.rem_euclid(STEP) as f32 / STEP as f32);
        let point = |x: usize, y: usize, z: usize| self.points[((cell[0] + x) * self.size[2] + cell[2] + z) * self.size[1] + cell[1] + y];
        let line = |x, z| between(point(x, 0, z), point(x, 1, z), v);
        between(between(line(0, 0), line(1, 0), u), between(line(0, 1), line(1, 1), u), w)
    }
}

impl Net {
    pub fn new(sea: &Sea) -> Self {
        let corner = sea.middle.map(|v| (v - SIDE).div_euclid(STEP) * STEP);
        let mut net = Self {
            seed: sea.seed,
            corner,
            wet: Bits::new(),
            streams: Vec::new(),
            pockets: Vec::new(),
            wells: Vec::new(),
            runs: HashMap::new(),
        };
        let (open, roots) = net.dig(sea);
        net.flood(&open, &roots);
        drop(open);
        net.run(sea, &roots);
        net
    }
    /// The cell of a block.
    fn cell(&self, [x, y, z]: Pos) -> Option<usize> {
        let [i, j, k] = [(x - self.corner[0]) >> 1, (y - LOW) >> 1, (z - self.corner[1]) >> 1];
        let fits = (0..WIDTH as i32).contains(&i) && (0..HEIGHT as i32).contains(&j) && (0..WIDTH as i32).contains(&k);
        fits.then(|| ((k as usize * WIDTH) + i as usize) * HEIGHT + j as usize)
    }
    fn block(&self, cell: usize) -> Pos {
        let (j, i, k) = (cell % HEIGHT, cell / HEIGHT % WIDTH, cell / HEIGHT / WIDTH);
        [self.corner[0] + 2 * i as i32 + 1, LOW + 2 * j as i32 + 1, self.corner[1] + 2 * k as i32 + 1]
    }
    /// Finds everything that is hollow, and where that opens into the sea.
    fn dig(&self, sea: &Sea) -> (Bits, Vec<usize>) {
        let points = WIDTH as i32 * CELL / STEP + 1;
        let [high, far] = [(HIGH - LOW) / STEP + 1, points].map(|v| v as usize);
        let place = |i: i32, k: i32| [self.corner[0] + i * STEP, self.corner[1] + k * STEP];
        let inside: Vec<f32> = (0..points).flat_map(|k| (0..points).map(move |i| [i, k])).map(|[i, k]| place(i, k)).map(|[x, z]| sea.inside(x, z)).collect();
        let lids: Vec<f32> = (0..points).flat_map(|k| (0..points).map(move |i| [i, k])).map(|[i, k]| place(i, k)).map(|[x, z]| sea.lid(x, z)).collect();
        let used = |v: f32| (-(REACH as f32)..16.).contains(&v);
        // Only squares near the caves are drawn: one row of points is kept, the next one is added.
        let draw = |k: i32| -> Vec<[f32; 6]> {
            let mut row = vec![[9.; 6]; far * high];
            for i in 0..points {
                let near = |a: i32, b: i32| ((0..points).contains(&a) && (0..points).contains(&b)).then(|| inside[(b * points + a) as usize]);
                let around = (-1..=1).flat_map(|a| (-1..=1).map(move |b| [i + a, k + b]));
                if !around.filter_map(|[a, b]| near(a, b)).any(used) {
                    continue;
                }
                let [x, z] = place(i, k);
                for j in 0..high {
                    row[i as usize * high + j] = noises(self.seed, [x as f32, (LOW + j as i32 * STEP) as f32, z as f32]);
                }
            }
            row
        };
        let (mut open, mut roots) = (Bits::new(), Vec::new());
        let mut row = draw(0);
        for k in 0..points - 1 {
            let next = draw(k + 1);
            for i in 0..points - 1 {
                let [a, b] = [inside[(k * points + i) as usize], inside[((k + 1) * points + i + 1) as usize]];
                let middle = (a + b) / 2.;
                if !used(middle) {
                    continue;
                }
                let lid = lids[(k * points + i) as usize].max(lids[((k + 1) * points + i + 1) as usize]);
                for j in 0..high - 1 {
                    let (left, right) = (i as usize * high + j, (i as usize + 1) * high + j);
                    let y = (LOW + j as i32 * STEP) as f32;
                    // Most squares lie so far from every tunnel that none of their cells needs a look.
                    let all = [row[left], row[left + 1], row[right], row[right + 1], next[left], next[left + 1], next[right], next[right + 1]];
                    let same = |n: usize, wide: f32| all.iter().all(|v| v[n] > wide) || all.iter().all(|v| v[n] < -wide);
                    let closed = (same(1, 2. * BIG) || same(2, 2. * BIG)) && (same(3, THIN) || same(4, THIN)) && all.iter().all(|v| v[5] < HALL);
                    if closed {
                        continue;
                    }
                    for n in 0..8 {
                        let [p, q, r] = [n & 1, n >> 1 & 1, n >> 2].map(|v| v as f32 * 0.5 + 0.25);
                        let line = |m: usize| between(all[m], all[m + 1], q);
                        let at = between(between(line(0), line(2), p), between(line(4), line(6), p), r);
                        if !hollow(at, fade(y + q * 4., middle, lid)) {
                            continue;
                        }
                        let cell = ((2 * k as usize + (n >> 2)) * WIDTH + 2 * i as usize + (n & 1)) * HEIGHT + 2 * j + (n >> 1 & 1);
                        open.set(cell);
                        if middle > 8. && y < WATER as f32 - 4. {
                            roots.push(cell);
                        }
                    }
                }
            }
            row = next;
        }
        // Only what really opens into the water of the sea is a mouth of the caves.
        roots.retain(|cell| {
            let at @ [x, _, z] = self.block(*cell);
            sea.column(x, z, 200).open(sea.seed, at, [9.; 2])
        });
        (open, roots)
    }
    fn flood(&mut self, open: &Bits, roots: &[usize]) {
        let mut queue = roots.to_vec();
        for cell in roots {
            self.wet.set(*cell);
        }
        while let Some(cell) = queue.pop() {
            for way in 0..6 {
                let next = step(cell, way);
                if next < WIDTH * WIDTH * HEIGHT && open.has(next) && !self.wet.has(next) {
                    self.wet.set(next);
                    queue.push(next);
                }
            }
        }
    }
    /// Finds the cheapest way to the sea from everywhere, then lets water run down from springs that lie far apart.
    fn run(&mut self, sea: &Sea, roots: &[usize]) {
        const FAR: u32 = u32::MAX;
        let count = self.wet.count();
        if count == 0 {
            return;
        }
        let wet = &self.wet;
        let is_wet = |cell: usize| cell < WIDTH * WIDTH * HEIGHT && wet.has(cell);
        // How far the rock is, in cells. Air above the water counts as rock, for a current needs water.
        let dry = |cell: usize| !is_wet(cell) || LOW + 2 * (cell % HEIGHT) as i32 + 1 > WATER;
        let mut room = vec![3u8; count];
        for cell in wet.all() {
            if (0..6).any(|way| dry(step(cell, way))) {
                room[wet.rank(cell)] = 1;
            }
        }
        for cell in wet.all() {
            let n = wet.rank(cell);
            if room[n] == 3 && (0..6).any(|way| is_wet(step(cell, way)) && room[wet.rank(step(cell, way))] == 1) {
                room[n] = 2;
            }
        }
        // The cheapest way keeps to the middle of the tunnels.
        const COST: [u32; 4] = [0, 24, 5, 0];
        const RING: usize = 64;
        let (mut far, mut to) = (vec![FAR; count], vec![6u8; count]);
        let mut ring: Vec<Vec<u32>> = vec![Vec::new(); RING];
        for cell in roots.iter().filter(|cell| !dry(**cell)) {
            let n = wet.rank(*cell);
            if far[n] != 0 {
                far[n] = 0;
                ring[0].push(*cell as u32);
            }
        }
        let (mut now, mut idle) = (0u32, 0);
        while idle < RING {
            let mut cells = std::mem::take(&mut ring[now as usize % RING]);
            idle = if cells.is_empty() { idle + 1 } else { 0 };
            for cell in cells.drain(..) {
                let cell = cell as usize;
                if far[wet.rank(cell)] != now {
                    continue;
                }
                for way in 0..6 {
                    let next = step(cell, way);
                    if dry(next) {
                        continue;
                    }
                    let n = wet.rank(next);
                    let cost = now + 10 + COST[usize::from(room[n])];
                    if cost < far[n] {
                        far[n] = cost;
                        to[n] = way as u8 ^ 1;
                        ring[cost as usize % RING].push(next as u32);
                    }
                }
            }
            now += 1;
        }
        // In every square the place that is furthest from the sea has the spring, and the highest one the well.
        let mut springs: HashMap<[i32; 2], (u32, usize)> = HashMap::new();
        let mut wells: HashMap<[i32; 2], (i32, usize)> = HashMap::new();
        for cell in wet.all() {
            let n = wet.rank(cell);
            let [x, y, z] = self.block(cell);
            if far[n] == FAR || room[n] < 2 {
                continue;
            }
            let spring = springs.entry([x, z].map(|v| v.div_euclid(SPRINGS))).or_insert((0, cell));
            if far[n] > spring.0 {
                *spring = (far[n], cell);
            }
            if y > 40 {
                let high = y * 2 + (chance(self.seed ^ 71, [x, y, z]) * 6.) as i32;
                let well = wells.entry([x, z].map(|v| v.div_euclid(WELLS))).or_insert((high, cell));
                if high > well.0 {
                    *well = (high, cell);
                }
            }
        }
        let some = |salt: u32, share: f32| move |[x, z]: &[i32; 2]| chance(salt, [*x, 0, *z]) < share;
        let keep_spring = some(self.seed ^ 72, 0.72);
        let keep_well = some(self.seed ^ 73, 0.6);
        let mut wells: Vec<_> = wells.into_iter().filter(|(at, _)| keep_well(at)).map(|(_, (_, cell))| cell).filter(|cell| {
            let [x, _, z] = self.block(*cell);
            sea.inside(x, z) < -24.
        }).collect();
        wells.sort_unstable();
        let mut ends: Vec<_> = springs.into_iter().filter(|(at, (far, _))| keep_spring(at) && *far > 200).map(|(_, (_, cell))| cell).collect();
        ends.extend(&wells);
        ends.sort_unstable_by_key(|cell| (std::cmp::Reverse(far[wet.rank(*cell)]), *cell));
        let to = &to;
        let way = |from: usize| {
            let mut cell = from;
            std::iter::from_fn(move || {
                let way = to[wet.rank(cell)];
                cell = if way < 6 { step(cell, usize::from(way)) } else { return None };
                Some(cell)
            })
        };
        let mut load: HashMap<usize, u16> = HashMap::new();
        for end in &ends {
            for cell in way(*end) {
                *load.entry(cell).or_default() += 1;
            }
        }
        let mut drawn: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let mut streams = Vec::new();
        for end in &ends {
            let mut more = 5;
            let mut line = vec![*end];
            line.extend(way(*end).take_while(|cell| {
                more -= i32::from(drawn.contains(cell));
                more > 0
            }));
            drawn.extend(&line);
            if line.len() < 6 {
                continue;
            }
            let places: Vec<Spot> = line.iter().map(|cell| self.block(*cell).map(|v| v as f32)).collect();
            // Cells lie at right angles to each other. The line between them is smooth where that stays in the water.
            let mild = |i: usize| {
                let part = &places[i.saturating_sub(4)..(i + 5).min(places.len())];
                let middle: Spot = std::array::from_fn(|a| part.iter().map(|p| p[a]).sum::<f32>() / part.len() as f32);
                let wet = self.cell(middle.map(|v| v.floor() as i32)).is_some_and(is_wet);
                if wet { middle } else { places[i] }
            };
            let used: Vec<usize> = (0..line.len()).filter(|i| i % 2 == 0 || *i == line.len() - 1).collect();
            let mut points: Vec<Spot> = used.iter().map(|i| mild(*i)).collect();
            let mut speed: Vec<f32> = used.iter().map(|i| (1.5 + 0.25 * f32::from(load.get(&line[*i]).copied().unwrap_or(1)).log2()).min(FASTEST)).collect();
            if more > 0 {
                // It goes on a little into the sea.
                let end = points[points.len() - 1];
                let [dx, dz] = [sea.middle[0] as f32 - end[0], sea.middle[1] as f32 - end[2]];
                let long = dx.hypot(dz).max(1.);
                for by in [6., 12., 18.] {
                    points.push([end[0] + dx / long * by, end[1], end[2] + dz / long * by]);
                    speed.push(speed[speed.len() - 1] * 0.86);
                }
            }
            streams.push(Stream { points, speed });
        }
        self.wells = wells.into_iter().map(|cell| self.block(cell)).collect();
        for (i, stream) in streams.iter().enumerate() {
            for (n, [x, _, z]) in stream.points.iter().enumerate() {
                let reach = CAVE[0] + CAVE[1] + HALF;
                let [a, b] = [x - reach, x + reach].map(|v| v.floor() as i32 >> 4);
                let [c, d] = [z - reach, z + reach].map(|v| v.floor() as i32 >> 4);
                for chunk in (a..=b).flat_map(|x| (c..=d).map(move |z| [x, z])) {
                    self.runs.entry(chunk).or_default().push([i as u32, n as u32]);
                }
            }
        }
        self.streams = streams;
        self.breathe(sea);
    }
    /// Lets air gather under the roof along every current, never further apart than a breath lasts.
    fn breathe(&mut self, sea: &Sea) {
        let mut pockets: Vec<Pocket> = Vec::new();
        for stream in &self.streams {
            let mut way = 16.;
            for (i, pair) in stream.points.windows(2).enumerate() {
                let [a, b] = [pair[0], pair[1]];
                way += (0..3).map(|n| (a[n] - b[n]).powi(2)).sum::<f32>().sqrt();
                let [x, _, z] = a.map(|v| v.floor() as i32);
                let near = |p: &Pocket| (0..3).map(|n| (p.at[n] as f32 - a[n]).powi(2)).sum::<f32>().sqrt() < BREATH * 0.7;
                let well = |p: &Pos| (p[0] - x).abs() < 22 && (p[2] - z).abs() < 22;
                if way < BREATH || sea.inside(x, z) > -16. || pockets.iter().any(near) || self.wells.iter().any(well) {
                    continue;
                }
                let around = i.saturating_sub(2)..(i + 3).min(stream.points.len());
                let best = stream.points[around].iter().filter_map(|p| self.pocket(sea, p.map(|v| v.floor() as i32))).min_by_key(|(score, _)| *score);
                if let Some((_, pocket)) = best {
                    pockets.push(pocket);
                    way = 0.;
                }
            }
        }
        self.pockets = pockets;
    }
    /// Room for air over a place in a current. Water that stands higher beside it would run in, so it starts above that.
    fn pocket(&self, sea: &Sea, [x, y, z]: Pos) -> Option<(i32, Pocket)> {
        let low = [x - 6, y, z - 6];
        let patch = Patch::new(self.seed, [low[0], y, low[2]], [x + 6, y + 36, z + 6]);
        let land: Vec<[f32; 2]> = (-6..=6).flat_map(|a| (-6..=6).map(move |b| [x + a, z + b])).map(|[x, z]| [sea.inside(x, z), sea.lid(x, z)]).collect();
        let open = |at: Pos| self.open(&patch, at, land[((at[0] - low[0]) * 13 + at[2] - low[2]) as usize]);
        let mut top = y;
        while top < y + 25 && open([x, top + 1, z]) {
            top += 1;
        }
        if top > WATER - 2 || top > y + 24 || !open([x, y, z]) {
            return None;
        }
        let wide = 4.;
        let round = (-5..=5).flat_map(|a| (-5..=5).map(move |b| [a, b])).filter(|[a, b]| ((a * a + b * b) as f32) < (wide + 1.5f32).powi(2));
        let round: Vec<[i32; 2]> = round.collect();
        // The whole pocket lies above the water of the tunnel around it.
        let floor = (top..=top + 5).find(|floor| round.iter().all(|[a, b]| (1..=5).all(|up| !open([x + a, floor + up, z + b]))))?;
        let wet = round.iter().filter(|[a, b]| open([x + a, floor, z + b])).count();
        // A pocket that is reached through a chimney is too hard to find.
        (floor - top < 3 && floor + 6 < WATER).then(|| ((floor - y) * 4 - wet as i32, Pocket { at: [x, floor + 1, z], wide }))
    }
    /// Whether a block is open. Dead water, that doesn't hang together with the sea, is not.
    /// `land` is how far the shore is there, and how high the lid, see `Sea`.
    pub fn open(&self, patch: &Patch, at: Pos, [inside, lid]: [f32; 2]) -> bool {
        at[1] >= LOW && at[1] < HIGH && hollow(patch.at(at), fade(at[1] as f32, inside, lid)) && self.hangs(at)
    }
    fn hangs(&self, at: Pos) -> bool {
        let Some(cell) = self.cell(at) else { return false };
        // A block can be open although the middle of its cell isn't.
        self.wet.has(cell) || (0..6).any(|way| step(cell, way) < WIDTH * WIDTH * HEIGHT && self.wet.has(step(cell, way)))
    }
    pub fn patch(&self, low: [i32; 2], high: [i32; 2]) -> Patch {
        Patch::new(self.seed, [low[0], LOW, low[1]], [high[0], HIGH, high[1]])
    }
    /// Whether anything is open within a block of a cube of four blocks.
    pub fn touches(&self, [x, y, z]: Pos) -> bool {
        let near = || [-1, 1, 3, 4];
        near().into_iter().any(|a| near().into_iter().any(|b| near().into_iter().any(|c| self.cell([x + a, y + b, z + c]).is_some_and(|cell| self.wet.has(cell)))))
    }
    /// The middle of every current in a chunk, and the way it runs there.
    pub fn runs(&self, chunk: [i32; 2]) -> impl Iterator<Item = (Spot, Spot)> + '_ {
        let all = self.runs.get(&chunk).into_iter().flatten().map(|[i, n]| (&self.streams[*i as usize].points, *n as usize));
        all.filter_map(move |(points, n)| {
            let (at, to) = (points[n], *points.get(n + 1)?);
            let way: Spot = std::array::from_fn(|a| to[a] - at[a]);
            let long = way.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.01);
            ([at[0], at[2]].map(|v| v.floor() as i32 >> 4) == chunk).then(|| (at, way.map(|v| v / long)))
        })
    }
    /// Every point of a current that is felt in a chunk, and how the water runs there, see `stream`.
    pub fn near(&self, chunk: [i32; 2]) -> impl Iterator<Item = (Spot, Spot)> + '_ {
        self.runs.get(&chunk).into_iter().flatten().map(|[i, n]| {
            let (stream, n) = (&self.streams[*i as usize], *n as usize);
            let points = &stream.points;
            let [from, to] = [points[n.saturating_sub(1)], points[(n + 2).min(points.len() - 1)]];
            let way: Spot = std::array::from_fn(|a| to[a] - from[a]);
            let long = way.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.01);
            (points[n], way.map(|v| v / long * stream.speed[n]))
        })
    }
}
