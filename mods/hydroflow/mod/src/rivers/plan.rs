use super::plates::{BAND, PLATE, plate_and_edge};
use super::{Land, Spot, dice, share};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Distance between the places where the land is read.
pub const STEP: i32 = 16;
/// A plate reaches at most this far from the cell it belongs to.
const SPREAD: i32 = 640;
/// Nodes along the side of a square that is read at once.
const TILE: usize = 32;
const SIDE: usize = ((PLATE + 2 * SPREAD) / STEP) as usize;
const NONE: u32 = u32::MAX;
/// Nodes of land a stream needs before it shows. One node is 16 by 16 blocks.
const SPRING: f32 = 26.;
/// The deepest cut through a rim. A stream that needs more is given up, with all that feed it.
const DEEPEST_CUT: i32 = 11;
/// Shorter streams are left out, in nodes.
const SHORTEST: u32 = 4;
/// How far the water lies below the land beside it.
const INSET: i32 = 2;
/// A drop at least this high is a waterfall, lower ones are rapids.
const FALL: i32 = 3;
const PIECE: f32 = 4.;

/// A short straight piece of a stream with level water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub from: [f32; 2],
    pub to: [f32; 2],
    /// Half the width of the water at both ends.
    pub half: [f32; 2],
    /// Top block of the water.
    pub level: i32,
    /// 1 on an ordinary lowland stream.
    pub speed: f32,
    /// Runs over land, so its bed and its banks have to hold the water. Out in the sea there is no need.
    pub bank: bool,
    /// Where the water drops to the next level. None of this piece lies beyond.
    pub brink: Option<Brink>,
    /// The water of a low step still runs down along this piece, one block higher than its own.
    pub chute: bool,
}

/// The edge of a step: its middle, the way the water goes there and half its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brink {
    pub at: [f32; 2],
    pub way: [f32; 2],
    pub half: f32,
}

impl Brink {
    /// Blocks past the edge, which is a shallow bow with its middle upstream.
    pub fn past(&self, x: f32, z: f32) -> f32 {
        let off = [x - self.at[0], z - self.at[1]];
        let aside = (off[0] * self.way[1] - off[1] * self.way[0]) / self.half;
        off[0] * self.way[0] + off[1] * self.way[1] + 0.3 * self.half * (1. - aside * aside).max(0.)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub at: [f32; 2],
    pub way: [f32; 2],
    pub top: i32,
    pub foot: i32,
    pub half: f32,
}

#[derive(Default)]
pub struct Plan {
    pub pieces: Vec<Piece>,
    pub falls: Vec<Fall>,
    /// Pieces that can shape the columns of a chunk.
    pub chunks: HashMap<[i32; 2], Vec<u32>>,
}

#[derive(Clone, Copy)]
struct Node {
    ground: f32,
    /// Next node downstream. Water that ends a stream leads to itself.
    next: u32,
    outlet: i32,
    area: f32,
    level: i32,
    /// Nodes of stream above this one, along the longest arm.
    length: u32,
    inside: bool,
    lost: bool,
}

fn half_width(area: f32, slope: f32) -> f32 {
    // Width grows with the root of what a river carries (Leopold and Maddock, 1953). Steep water is narrow.
    (0.9 + 0.31 * area.sqrt()) / (1. + 1.6 * slope.min(0.6))
}

impl Plan {
    pub fn new(seed: i64, plate: [i32; 2], land: &dyn Land) -> Self {
        let corner = plate.map(|p| p * PLATE - SPREAD);
        let place = |i: usize| [corner[0] + (i % SIDE) as i32 * STEP, corner[1] + (i / SIDE) as i32 * STEP];
        // The land is read in square tiles, and only where the plate lies.
        let own: Vec<bool> = (0..SIDE * SIDE).map(|i| plate_and_edge(seed, place(i)[0], place(i)[1]).0 == plate).collect();
        let mut spots = vec![Spot { ground: 0., water: None, rain: 1. }; SIDE * SIDE];
        for tile in 0..(SIDE / TILE).pow(2) {
            let first = [tile % (SIDE / TILE) * TILE, tile / (SIDE / TILE) * TILE];
            let node = |i: usize| (first[1] + i / TILE) * SIDE + first[0] + i % TILE;
            if (0..TILE * TILE).any(|i| own[node(i)]) {
                for (i, spot) in land.grid(place(node(0)), STEP, TILE).into_iter().enumerate() {
                    spots[node(i)] = spot;
                }
            }
        }
        let mut nodes: Vec<Node> = (0..SIDE * SIDE)
            .map(|i| {
                let [x, z] = place(i);
                let (own, edge) = plate_and_edge(seed, x, z);
                // Smoothing moves a stream by less than one step.
                let inside = own == plate && edge > BAND + STEP as f32;
                Node {
                    ground: spots[i].ground,
                    next: NONE,
                    outlet: spots[i].water.filter(|_| inside).unwrap_or(i32::MIN),
                    area: 0.,
                    level: i32::MAX,
                    length: 0,
                    inside,
                    lost: false,
                }
            })
            .collect();
        let order = drain(seed, &mut nodes, place, |i| spots[i].water.is_some());
        gather(&mut nodes, &order, |i| spots[i].rain);
        let mut plan = Self::default();
        plan.draw(seed, &nodes, &order, place, land);
        plan.sort_into_chunks();
        plan
    }

    /// Turns the chains of nodes into curves, from each spring or junction down to the next one or to the sea.
    fn draw(&mut self, seed: i64, nodes: &[Node], order: &[u32], place: impl Fn(usize) -> [i32; 2], land: &dyn Land) {
        let shown = |i: usize| nodes[i].next != NONE && !nodes[i].lost && nodes[i].area >= SPRING && nodes[i].outlet == i32::MIN;
        // Of all arms that meet in a node, the largest keeps its course.
        let mut main = vec![NONE; nodes.len()];
        for &i in order {
            let i = i as usize;
            let next = nodes[i].next as usize;
            if !shown(i) || next == i {
                continue;
            }
            let rank = |i: usize| (nodes[i].area.to_bits(), dice(seed, place(i)[0], place(i)[1], 7));
            if main[next] == NONE || rank(i) > rank(main[next] as usize) {
                main[next] = i as u32;
            }
        }
        let mut spots: HashMap<usize, [f32; 2]> = HashMap::new();
        let spot = |spots: &mut HashMap<usize, [f32; 2]>, i: usize| *spots.entry(i).or_insert_with(|| valley(seed, place(i), land));
        // From the sea up, so a side stream knows where the larger one finally runs.
        for &end in order {
            let end = end as usize;
            // A chain is drawn from its head, which has no stream above it or is a smaller arm of a junction.
            if !shown(end) {
                continue;
            }
            let next = nodes[end].next as usize;
            if main[next] == end as u32 && shown(next) {
                continue;
            }
            let mut chain = vec![next, end];
            while main[*chain.last().unwrap()] != NONE {
                chain.push(main[*chain.last().unwrap()] as usize);
            }
            if nodes[end].length < SHORTEST {
                continue;
            }
            chain.reverse();
            let mut points: Vec<[f32; 2]> = chain.iter().map(|&i| spot(&mut spots, i)).collect();
            // The curve enters a junction along the larger stream.
            let after = nodes[next].next as usize;
            smooth(&mut points);
            spots.extend(chain.iter().copied().zip(points.iter().copied()));
            let last = points[points.len() - 1];
            let before = points[points.len() - 2];
            points.push(if after != next && shown(next) {
                spot(&mut spots, after)
            } else {
                [2. * last[0] - before[0], 2. * last[1] - before[1]]
            });
            self.trace(&chain, &points, nodes, land);
        }
    }

    fn trace(&mut self, chain: &[usize], points: &[[f32; 2]], nodes: &[Node], land: &dyn Land) {
        let mut at = points[0];
        let mut level = nodes[chain[0]].level;
        let mut half = 0.5;
        let mut end = chain[chain.len() - 1];
        while nodes[end].outlet == i32::MIN {
            end = nodes[end].next as usize;
        }
        let sea = nodes[end].outlet;
        let first = self.pieces.len();
        let mut before = None;
        for i in 0..chain.len() - 1 {
            let (here, next) = (&nodes[chain[i]], &nodes[chain[i + 1]]);
            let goal = if next.outlet == i32::MIN { next.level } else { next.outlet };
            let [p0, p1, p2, p3] = [points[i.saturating_sub(1)], points[i], points[i + 1], points[i + 2]];
            let span = (p2[0] - p1[0]).hypot(p2[1] - p1[1]).max(1.);
            let slope = (here.level - goal) as f32 / span;
            let wanted = half_width(here.area, slope);
            let count = (span / PIECE).ceil();
            for k in 1..=count as i32 {
                let t = k as f32 / count;
                let to = curve([p0, p1, p2, p3], t);
                // The surface follows the land down, so a cliff gathers its whole drop in one fall.
                let ground = land.ground(to[0].round() as i32, to[1].round() as i32).floor() as i32;
                let below = (ground - INSET).min(level).max(goal);
                let wide = half + (wanted - half) * 0.3;
                let length = (to[0] - at[0]).hypot(to[1] - at[1]).max(0.01);
                let way = [(to[0] - at[0]) / length, (to[1] - at[1]) / length];
                if level > below {
                    // The edge halves the angle of the bend it lies in.
                    let [x, z] = before.map_or(way, |before: [f32; 2]| [before[0] + way[0], before[1] + way[1]]);
                    let brink = Brink { at, way: [x, z].map(|w| w / x.hypot(z).max(0.01)), half };
                    // The round ends of the last pieces would reach past it, and stand around the lower water like a shelf.
                    // So would the pool of a fall close above, which may even lie beyond it.
                    for piece in self.pieces[first..].iter_mut().rev().take(12).filter(|piece| piece.brink.is_none()) {
                        let gap = (piece.to[0] - at[0]).hypot(piece.to[1] - at[1]);
                        if gap < piece.half[1].max(half) + if piece.speed > 0. { 3. } else { 2. * half + 4. } {
                            piece.brink = Some(brink);
                        }
                    }
                }
                let chute = level - below == 1;
                before = Some(way);
                if level - below >= FALL {
                    self.falls.push(Fall { at, way, top: level, foot: below, half });
                    // Falling water digs a pool.
                    let pool = (half + 1. + (level - below) as f32 * 0.16).min(6.5);
                    let middle = [0, 1].map(|a| at[a] + way[a] * (half + pool - 0.5));
                    let bank = below > sea || land.water(middle[0].round() as i32, middle[1].round() as i32).is_none();
                    self.pieces.push(Piece { from: middle, to: middle, half: [pool; 2], level: below, speed: 0., bank, brink: None, chute: false });
                }
                level = below;
                let speed = (0.55 + 5. * slope.max(0.)).min(2.5);
                let bank = level > sea || land.water(to[0].round() as i32, to[1].round() as i32).is_none();
                self.pieces.push(Piece { from: at, to, half: [half, wide], level, speed, bank, brink: None, chute });
                (at, half) = (to, wide);
            }
        }
    }

    fn sort_into_chunks(&mut self) {
        for (i, piece) in self.pieces.iter().enumerate() {
            let range = |axis: usize| {
                let low = piece.from[axis].min(piece.to[axis]) - BAND;
                let high = piece.from[axis].max(piece.to[axis]) + BAND;
                (low.floor() as i32) >> 4..=(high.ceil() as i32) >> 4
            };
            for z in range(1) {
                for x in range(0) {
                    self.chunks.entry([x, z]).or_default().push(i as u32);
                }
            }
        }
    }
}

/// Floods the plate from its seas and rivers, always over the lowest rim. Each node remembers where the flood came from:
/// that is the way its rain runs off. Returns the nodes from the water up.
fn drain(seed: i64, nodes: &mut [Node], place: impl Fn(usize) -> [i32; 2], wet: impl Fn(usize) -> bool) -> Vec<u32> {
    let around = |i: usize| {
        let (x, z) = ((i % SIDE) as i32, (i / SIDE) as i32);
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]
            .into_iter()
            .map(move |(dx, dz)| (x + dx, z + dz, dx != 0 && dz != 0))
            .filter(|&(x, z, _)| (0..SIDE as i32).contains(&x) && (0..SIDE as i32).contains(&z))
            .map(|(x, z, slant)| ((z * SIDE as i32 + x) as usize, slant))
    };
    // Sixteenths of a block. Equal heights are ordered by place and world, never by who came first.
    let key = |i: usize, height: i32| Reverse((height, dice(seed, place(i)[0], place(i)[1], 3), i as u32));
    let mut queue = BinaryHeap::new();
    for i in 0..nodes.len() {
        // A puddle is no mouth: more of what lies around has to be water too. Ask the land, for the sea may lie beyond
        // the edge of the plate.
        if nodes[i].outlet != i32::MIN {
            if around(i).filter(|&(j, _)| wet(j)).count() >= 3 {
                nodes[i].next = i as u32;
                queue.push(key(i, nodes[i].outlet * 16));
            } else {
                nodes[i].outlet = i32::MIN;
            }
        }
    }
    let mut order = Vec::new();
    while let Some(Reverse((height, _, i))) = queue.pop() {
        order.push(i);
        for (j, slant) in around(i as usize) {
            if !nodes[j].inside || nodes[j].next != NONE {
                continue;
            }
            if slant {
                // Two streams must not cross between four nodes.
                let (x, z) = (j % SIDE, j / SIDE);
                let (a, b) = (i as usize / SIDE * SIDE + x, z * SIDE + i as usize % SIDE);
                if nodes[a].next == b as u32 || nodes[b].next == a as u32 {
                    continue;
                }
            }
            nodes[j].next = i;
            queue.push(key(j, height.max((nodes[j].ground * 16.) as i32)));
        }
    }
    order
}

/// Adds up the rain from the hills down and sets how high the water stands. It never rises on its way.
fn gather(nodes: &mut [Node], order: &[u32], rain: impl Fn(usize) -> f32) {
    let mut mouth = vec![0; nodes.len()];
    for &i in order {
        let i = i as usize;
        let next = nodes[i].next as usize;
        mouth[i] = if next == i { nodes[i].outlet } else { mouth[next] };
    }
    for &i in order.iter().rev() {
        let i = i as usize;
        let next = nodes[i].next as usize;
        if next == i {
            continue;
        }
        let bank = |n: &Node| n.ground.floor() as i32 - INSET;
        nodes[i].area += rain(i);
        let flows = nodes[i].area >= SPRING;
        if flows {
            nodes[i].level = nodes[i].level.min(bank(&nodes[i])).max(mouth[i]);
            nodes[i].length += 1;
        }
        let here = nodes[i];
        let down = &mut nodes[next];
        if flows && down.outlet == i32::MIN {
            if bank(down) - here.level > DEEPEST_CUT {
                nodes[i].lost = true;
                continue;
            }
            down.level = down.level.min(here.level);
        }
        down.area += here.area;
        down.length = down.length.max(here.length);
    }
    // What lies above a lost stream is lost as well.
    for &i in order {
        let i = i as usize;
        nodes[i].lost |= nodes[nodes[i].next as usize].lost;
    }
}

/// The lowest spot near a node, so a stream keeps to the bottom of its valley. A little chance keeps the grid of nodes
/// out of sight on flat land.
fn valley(seed: i64, [x, z]: [i32; 2], land: &dyn Land) -> [f32; 2] {
    let chance = |salt| ((share(dice(seed, x, z, salt)) - 0.5) * 9.) as i32;
    let (x, z) = (x + chance(4), z + chance(5));
    let low = [(0, 0), (5, 0), (-5, 0), (0, 5), (0, -5)]
        .map(|(dx, dz)| (land.ground(x + dx, z + dz) + if dx == dz { 0. } else { 0.4 }, x + dx, z + dz))
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    [low.1 as f32, low.2 as f32]
}

/// Takes the corners of the grid out of a course. Both ends stay where other streams meet them.
fn smooth(points: &mut [[f32; 2]]) {
    for _ in 0..2 {
        let mut before = points[0];
        for i in 1..points.len() - 1 {
            let here = points[i];
            points[i] = std::array::from_fn(|a| 0.25 * before[a] + 0.5 * here[a] + 0.25 * points[i + 1][a]);
            before = here;
        }
    }
}

/// Catmull and Rom's spline, which passes through its points.
fn curve(p: [[f32; 2]; 4], t: f32) -> [f32; 2] {
    std::array::from_fn(|a| {
        let [p0, p1, p2, p3] = [p[0][a], p[1][a], p[2][a], p[3][a]];
        0.5 * (2. * p1 + (p2 - p0) * t + (2. * p0 - 5. * p1 + 4. * p2 - p3) * t * t + (3. * p1 - p0 - 3. * p2 + p3) * t * t * t)
    })
}
