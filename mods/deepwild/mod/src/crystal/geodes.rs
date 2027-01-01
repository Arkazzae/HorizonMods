//! Draws one cave of burst geodes from a seed: a large one and smaller ones around it, joined by cracks. Crystals grow out
//! of the rock on all sides, and beams lead up to a geode below the roof. Nothing here knows about the game.
use super::room::{AXES, At, Axis, HUES, Hue, Luck, SIX, mix, smooth};
use crate::place::Dice;
use std::collections::{HashSet, VecDeque};
use std::f64::consts::TAU;

pub const SIZE: At = [156, 76, 156];
/// The middle of the large geode, more or less.
pub const MIDDLE: At = [78, 30, 78];
/// How many blocks of rock around the cave belong to the drawing.
const SHELL: u8 = 4;
type V = [f64; 3];

/// A crystal is milky at its root, clear further on, and takes its colour at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Milk,
    Pale,
    Deep,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Growth {
    /// A dense, low crust of crystals.
    Druse,
    Bud,
    Cluster,
    /// The parts of a tall, thin crystal, from its root to its point, as the game has them for dripstone and icicles.
    Base,
    Middle,
    Frustum,
    Tip,
}
impl Growth {
    pub fn tall(self) -> bool {
        matches!(self, Growth::Base | Growth::Middle | Growth::Frustum | Growth::Tip)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Air,
    /// Plain rock. The world's own rock and ores may stay in its place.
    Stone,
    Tuff,
    Basalt,
    Calcite,
    /// The last value tells whether it gives light.
    Crystal(Part, Axis, bool),
    /// It points to a side of `SIX`.
    Small(Growth, u8, bool),
    /// Black crystal. Colours fade for a player who comes near.
    Dark(Axis),
    Shade(Growth, u8),
    /// What somebody left in the upper geode.
    Barrel,
    Gold,
    /// What is left of those who came too close to the black one.
    Bone(Axis),
    Diamond,
}
use Tile::*;
const GROWTHS: [Growth; 7] =
    [Growth::Druse, Growth::Bud, Growth::Cluster, Growth::Base, Growth::Middle, Growth::Frustum, Growth::Tip];
impl Tile {
    /// Rock of the world may stay in its place.
    pub fn plain(self) -> bool {
        matches!(self, Stone | Tuff)
    }
    pub fn rock(self) -> bool {
        self.plain() || matches!(self, Basalt | Calcite)
    }
    pub fn every() -> Vec<Self> {
        let mut all = vec![Air, Stone, Tuff, Basalt, Calcite, Barrel, Gold, Diamond];
        for axis in AXES {
            all.extend([Dark(axis), Bone(axis)]);
            let lights = [false, true];
            all.extend([Part::Milk, Part::Pale, Part::Deep].into_iter().flat_map(|part| lights.map(|lit| Crystal(part, axis, lit))));
        }
        for what in GROWTHS {
            all.extend((0..6).flat_map(|way| [Small(what, way, false), Small(what, way, true), Shade(what, way)]));
        }
        all
    }
}

fn add(a: V, b: V, t: f64) -> V {
    std::array::from_fn(|i| a[i] + b[i] * t)
}
fn sub(a: V, b: V) -> V {
    add(a, b, -1.)
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn long(a: V) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V) -> V {
    let l = long(a).max(1e-9);
    a.map(|v| v / l)
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}
/// The side of `SIX` that a direction points to most.
fn side(d: V) -> u8 {
    (0..6).max_by(|a, b| dot(d, SIX[*a].map(f64::from)).total_cmp(&dot(d, SIX[*b].map(f64::from)))).unwrap_or(0) as u8
}
fn along(way: u8) -> Axis {
    [Axis::Y, Axis::X, Axis::Z][usize::from(way / 2)]
}

struct Bubble {
    at: V,
    r: V,
    /// The ground is at this height.
    floor: f64,
}
/// A way that stays free, as the points where the feet are.
struct Trail {
    points: Vec<V>,
    wide: f64,
}
/// A straight crystal. `s` runs from 0 at the root.
#[derive(Clone, Copy)]
struct Shaft {
    root: V,
    way: V,
    long: f64,
    r: f64,
    /// Both ends are in the rock.
    bridge: bool,
    lit: bool,
}

pub struct Geodes {
    pub hue: Hue,
    cells: Vec<Tile>,
    /// Which of them belong to the cave. The others are the world outside.
    known: Vec<bool>,
    luck: Luck,
    dice: Dice,
    /// The first ones are the lobes of the large geode.
    bubbles: Vec<Bubble>,
    lobes: usize,
    trails: Vec<Trail>,
    /// Beams to walk on, and their blocks.
    bridges: Vec<Shaft>,
    planks: HashSet<usize>,
    /// Blocks at the ends of crystals that should give light.
    embers: Vec<At>,
    /// Where to look from: the way in, the middle of the large geode and the door of the upper one.
    pub sights: Vec<(&'static str, V)>,
    /// The way from the entrance over the beams to the upper geode.
    pub tour: Vec<V>,
}

impl Geodes {
    pub fn new(seed: u64) -> Self {
        let mut cave = Self {
            hue: HUES[(seed % 3) as usize],
            cells: vec![Stone; SIZE.iter().product::<i32>() as usize],
            known: Vec::new(),
            luck: Luck((seed ^ seed >> 32) as i32),
            dice: Dice(seed),
            bubbles: Vec::new(),
            lobes: 0,
            trails: Vec::new(),
            bridges: Vec::new(),
            planks: HashSet::new(),
            embers: Vec::new(),
            sights: Vec::new(),
            tour: Vec::new(),
        };
        cave.grow();
        cave.known = cave.shell();
        cave
    }
    fn index([x, y, z]: At) -> Option<usize> {
        let [w, h, l] = SIZE;
        let inside = (0..w).contains(&x) && (0..h).contains(&y) && (0..l).contains(&z);
        inside.then(|| ((y * l + z) * w + x) as usize)
    }
    pub fn get(&self, at: At) -> Tile {
        Self::index(at).map_or(Stone, |i| self.cells[i])
    }
    fn set(&mut self, at: At, tile: Tile) {
        if let Some(i) = Self::index(at) {
            self.cells[i] = tile;
        }
    }
    fn open(&self, at: At) -> bool {
        self.get(at) == Air
    }
    fn every() -> impl Iterator<Item = At> {
        let [w, h, l] = SIZE;
        (1..h - 1).flat_map(move |y| (1..l - 1).flat_map(move |z| (1..w - 1).map(move |x| [x, y, z])))
    }
    fn span(&mut self, low: f64, high: f64) -> f64 {
        mix(low, high, self.dice.unit())
    }

    fn grow(&mut self) {
        // The large geode: three bubbles that grew into each other.
        let middle = [self.span(74., 82.), 37., self.span(74., 82.)];
        let r = [self.span(31., 35.), self.span(23., 26.), self.span(31., 35.)];
        let ground = middle[1] - r[1] * 0.64;
        self.bubbles.push(Bubble { at: middle, r, floor: ground });
        let first = self.span(0., TAU);
        for i in 0..2 {
            let a = first + f64::from(i) * self.span(1.9, 2.9);
            let far = self.span(18., 22.);
            let r = [self.span(17., 22.), self.span(14., 18.), self.span(17., 22.)];
            let at = [middle[0] + a.cos() * far, middle[1] + self.span(-4., 3.), middle[2] + a.sin() * far];
            let floor = ground + self.span(-1., 3.);
            self.bubbles.push(Bubble { at, r, floor });
        }
        self.lobes = self.bubbles.len();
        self.hollow(0);

        // The route: a beam from the ground to a ledge, and a second one from there to the upper geode.
        let start = first + 1. + self.span(-0.4, 0.4);
        let heights = [ground + self.span(11., 13.), ground + self.span(22., 24.)];
        let mut stops = Vec::new();
        let turn = if self.dice.roll(0, 1) == 0 { 1. } else { -1. };
        let mut a = start;
        for (i, y) in heights.into_iter().enumerate() {
            a += turn * if i == 0 { self.span(2.5, 2.9) } else { self.span(2.1, 2.6) };
            let far = self.wall(middle, a, y + 2.);
            stops.push((a, [middle[0] + a.cos() * (far - 3.), y, middle[2] + a.sin() * (far - 3.)]));
        }
        let below = self.wall(middle, start, ground + 3.) * 0.62;
        let foot = [middle[0] + start.cos() * below, ground, middle[2] + start.sin() * below];

        // Smaller ones around it. The first two lead in, the third is the upper one.
        let mut taken = vec![stops[1].0];
        let mut around = vec![(stops[1].0, self.span(9., 11.5), heights[1])];
        for i in 0..6 {
            let Some(a) = (0..40).find_map(|_| {
                let a = self.span(0., TAU);
                let free = |b: &f64| ((a - b + 3. * TAU + TAU / 2.) % TAU - TAU / 2.).abs() > 0.78;
                taken.iter().all(free).then_some(a)
            }) else {
                break;
            };
            taken.push(a);
            let r = self.span(7., 13.);
            around.push((a, r, ground + if i < 2 { self.span(-3., 2.) } else { self.span(-6., 9.) }));
        }
        let mut doors = Vec::new();
        for (a, size, floor) in around {
            // Measured above the ground of the large geode, also for those that lie lower.
            let far = self.wall(middle, a, (floor + 2.).max(ground + 3.));
            let room = (0..2).map(|i| {
                let d = [a.cos(), a.sin()][i];
                let k = [0, 2][i];
                let left = if d > 0. { f64::from(SIZE[k]) - 7. - middle[k] } else { middle[k] - 7. };
                left / d.abs().max(1e-6)
            });
            let room = room.fold(f64::MAX, f64::min) - far;
            let gap = self.span(0., 4.);
            let size = size.min((room - gap) / 2.);
            if size < 5.5 {
                continue;
            }
            let out = far + gap + size;
            let r = [size * self.span(0.9, 1.1), size * self.span(0.78, 0.95), size * self.span(0.9, 1.1)];
            let at = [middle[0] + a.cos() * out, floor + r[1] * 0.66, middle[2] + a.sin() * out];
            doors.push((a, far, self.bubbles.len()));
            self.bubbles.push(Bubble { at, r, floor });
            self.hollow(self.bubbles.len() - 1);
        }
        let layers = self.layers();
        self.paint(&layers);

        for (i, (_, stop)) in stops.iter().enumerate() {
            self.ledge(*stop, if i == 0 { 5. } else { 4.2 });
        }
        for (i, &(a, far, n)) in doors.iter().enumerate() {
            let (floor, [x, _, z]) = (self.bubbles[n].floor, self.bubbles[n].at);
            let near = if i == 0 { far - 4. } else { far * 0.72 };
            let from_y = if i == 0 { floor } else { self.ground([middle[0] + a.cos() * near, ground + 6., middle[2] + a.sin() * near]) };
            let from = [middle[0] + a.cos() * near, from_y + 1., middle[2] + a.sin() * near];
            let wide = self.span(1.5, 2.3);
            self.crack(from, [x, floor + 1., z], wide, true);
            if i == 1 || i == 2 {
                // Out to the caves around. The crack ends where the drawing ends.
                let d = [a.cos(), a.sin()];
                let out = (0..40).map(f64::from).find(|s| {
                    let p = [x + d[0] * s, z + d[1] * s];
                    p.iter().zip([SIZE[0], SIZE[2]]).any(|(v, n)| *v < 2. || *v > f64::from(n) - 3.)
                });
                let out = out.unwrap_or(20.);
                let end = [x + d[0] * out, floor + 1. + self.span(-2., 2.), z + d[1] * out];
                self.crack([x, floor + 1., z], end, 1.9, false);
                if i == 1 {
                    self.sights.push(("door", add(end, [-d[0], 0., -d[1]], 4.)));
                    self.tour.extend([add(end, [-d[0], 0., -d[1]], 3.), [x, floor + 1., z], from]);
                }
            }
        }
        self.sights.push(("middle", [middle[0], ground + 1., middle[2]]));

        // The beams of the route. Their upper side is flat and as high as what they lead to.
        // Where it starts, the ground can be lower than in the middle.
        let foot = [foot[0], self.ground([foot[0], ground + 6., foot[2]]), foot[2]];
        let route = [foot, stops[0].1, stops[1].1];
        for i in 0..2 {
            let (mut a, mut b) = (route[i], route[i + 1]);
            let r = self.span(1.75, 2.1);
            a[1] -= if i == 0 { r + 0.6 } else { r * 0.8 };
            b[1] -= r * 0.85;
            let way = unit(sub(b, a));
            let shaft = Shaft { root: add(a, way, -4.), way, long: long(sub(b, a)) + 9., r, bridge: true, lit: false };
            self.bridges.push(shaft);
            self.shaft(shaft);
            self.path(shaft, route[i][1], route[i + 1][1], if i == 0 { 5. } else { 0. });
        }
        // Lit crystals at both ends of a beam show where it leads.
        for b in self.bridges.clone() {
            for (s, way) in [(5., b.way), (b.long - 5., b.way.map(|v| -v))] {
                let root = add(b.root, b.way, s);
                let length = self.span(6., 9.);
                self.company(root, unit([way[0], 0.25, way[2]]), length, b.r + 0.9, true);
            }
        }
        self.tour.extend([foot, stops[0].1, stops[1].1, [self.bubbles[self.lobes].at[0], heights[1] + 1., self.bubbles[self.lobes].at[2]]]);
        self.sights.push(("ledge", stops[0].1));
        self.sights.push(("upper", stops[1].1));

        self.giants(middle);
        for n in 0..self.bubbles.len() {
            self.bursts(n, false);
        }
        // The black ones stand close together and grow everywhere.
        if let Some(n) = self.black() {
            let mut left = 46;
            for _ in 0..12 {
                if left > 0 {
                    left -= self.bursts(n, true);
                }
            }
        }
        self.clear_trails();
        self.crust(&layers);
        self.clear_trails();
        self.kindle();
        self.settle();
        self.darken(&layers);
        self.hide();
    }

    /// How far it is from a point to the rock, at one height.
    fn wall(&self, from: V, a: f64, y: f64) -> f64 {
        (0..120).map(|i| f64::from(i) * 0.5).find(|s| {
            let at = [from[0] + a.cos() * s, y, from[2] + a.sin() * s];
            *s > 4. && self.get(at.map(round)).rock()
        }).unwrap_or(60.)
    }
    fn ground(&self, at: V) -> f64 {
        let [x, mut y, z] = at.map(round);
        while y > 2 && self.open([x, y - 1, z]) {
            y -= 1;
        }
        f64::from(y - 1)
    }

    fn hollow(&mut self, from: usize) {
        for at in Self::every() {
            let p = at.map(f64::from);
            for b in &self.bubbles[from..] {
                let q = long(std::array::from_fn(|i| (p[i] - b.at[i]) / b.r[i]));
                if q > 1.25 {
                    continue;
                }
                let rough = (self.luck.noise(p.map(|v| v / 6.), 1) - 0.5) * 0.3 + (self.luck.noise(p.map(|v| v / 2.5), 2) - 0.5) * 0.1;
                let bump = (self.luck.noise([p[0] / 7., 0., p[2] / 7.], 3) - 0.45) * 4. + (self.luck.noise([p[0] / 3., 1., p[2] / 3.], 4) - 0.5) * 1.2;
                if q + rough < 1. && p[1] > b.floor + bump {
                    self.set(at, Air);
                    break;
                }
            }
        }
    }
    /// How many blocks deep in the rock a block lies, counted from the geodes. Cracks that open later cut through it.
    fn layers(&self) -> Vec<u8> {
        let mut deep: Vec<u8> = self.cells.iter().map(|t| if *t == Air { 0 } else { u8::MAX }).collect();
        let mut queue: VecDeque<At> = Self::every().filter(|at| self.open(*at)).collect();
        while let Some(at) = queue.pop_front() {
            let d = Self::index(at).map_or(0, |i| deep[i]);
            if d >= 9 {
                continue;
            }
            for s in SIX {
                let to: At = std::array::from_fn(|i| at[i] + s[i]);
                if let Some(i) = Self::index(to)
                    && deep[i] == u8::MAX
                {
                    deep[i] = d + 1;
                    queue.push_back(to);
                }
            }
        }
        deep
    }
    /// Basalt outside, then calcite, then crystal, as in the geodes of the game. The layers are uneven and the ground is rubble.
    fn paint(&mut self, layers: &[u8]) {
        let luck = self.luck;
        for at in Self::every() {
            let Some(i) = Self::index(at) else { continue };
            if self.cells[i] == Air {
                continue;
            }
            let [x, y, z] = at.map(f64::from);
            let n = luck.noise([x / 8., y / 8., z / 8.], 5);
            let m = luck.noise([x / 4., y / 4., z / 4.], 6);
            let depth = f64::from(layers[i].min(20)) + (n - 0.5) * 2.4;
            let ground = (1..=2).any(|k| self.open([at[0], at[1] + k, at[2]]));
            let rubble = luck.noise([x / 5., 7., z / 5.], 7);
            let tile = if layers[i] <= 2 && ground && rubble > 0.36 {
                if rubble > 0.62 { Calcite } else if m > 0.52 { Tuff } else { Basalt }
            } else if depth < 2.6 && self.patch(at) > 0.52 {
                Crystal(Part::Milk, Axis::Y, false)
            } else if depth < 3.2 && self.patch(at) > 0.48 {
                Calcite
            } else if depth < 5.8 {
                Basalt
            } else if m > 0.62 {
                Tuff
            } else {
                Stone
            };
            self.cells[i] = tile;
        }
    }

    /// Where crystal comes through the dark rock of the walls, 0 to 1. Large crystals stand in the same places.
    fn patch(&self, at: At) -> f64 {
        let p = at.map(f64::from);
        self.luck.noise(p.map(|v| v / 9.), 12) * 0.75 + self.luck.noise(p.map(|v| v / 3.5), 15) * 0.25
    }

    /// A shelf on the wall, as high as `at`, with room above it.
    fn ledge(&mut self, at: V, size: f64) {
        let e = size.ceil() as i32 + 1;
        let base = at.map(round);
        for (a, b) in (-e..=e).flat_map(|a| (-e..=e).map(move |b| (a, b))) {
            let [x, z] = [base[0] + a, base[2] + b];
            let far = f64::from(a).hypot(f64::from(b)) + (self.luck.noise([f64::from(x) / 3., 2., f64::from(z) / 3.], 8) - 0.5) * 1.6;
            for d in 0..6 {
                let to = [x, base[1] - d, z];
                if far < size - f64::from(d) * 0.9 && self.open(to) {
                    let tile = if d == 0 || self.luck.at(x, d, z) > 0.4 { Calcite } else { Crystal(Part::Milk, Axis::Y, false) };
                    self.set(to, tile);
                }
            }
            if far < size - 1. {
                for d in 1..=4 {
                    self.set([x, base[1] + d, z], Air);
                }
            }
        }
        self.trails.push(Trail { points: vec![add(at, [0., 1., 0.], 1.)], wide: size - 1.6 });
    }

    /// A tall, leaning split between two points of the ground. Inside a geode it goes on as a heap of rubble.
    fn crack(&mut self, a: V, b: V, wide: f64, heap: bool) {
        let far = (b[0] - a[0]).hypot(b[2] - a[2]).max(1.);
        let out = [-(b[2] - a[2]) / far, (b[0] - a[0]) / far];
        let n = (far * 2.).ceil() as i32;
        let (bend, lean) = (self.span(-2.2, 2.2), self.span(-0.16, 0.16));
        let mut points = Vec::new();
        for i in 0..=n {
            let t = f64::from(i) / f64::from(n);
            let off = bend * (t * TAU / 2.).sin();
            let c = add([a[0] + out[0] * off, a[1], a[2] + out[1] * off], sub(b, a), t);
            points.push(c);
        }
        for c in &points {
            let high = 6. + self.luck.noise([c[0] / 4., 3., c[2] / 4.], 9) * 6.;
            let y = round(c[1]);
            for h in -5..=high as i32 {
                let v = f64::from(h);
                let w = if h < 0 {
                    wide + 0.6 - v * 0.55
                } else {
                    wide * if h < 3 { 1. } else { (1. - (v - 2.) / (high - 1.)).max(0.22) }
                };
                let shift = lean * v.max(0.);
                let e = (w + 1.) as i32 + 1;
                for (p, q) in (-e..=e).flat_map(|p| (-e..=e).map(move |q| (p, q))) {
                    let at = [round(c[0] + out[0] * shift) + p, y + h, round(c[2] + out[1] * shift) + q];
                    let rough = (self.luck.noise(at.map(|v| f64::from(v) / 2.5), 10) - 0.5) * 1.1;
                    if f64::from(p).hypot(f64::from(q)) + rough > w {
                        continue;
                    }
                    if h >= 0 {
                        self.set(at, Air);
                    } else if heap && self.open(at) {
                        let what = [Tuff, Calcite, Basalt][(self.luck.noise(at.map(|v| f64::from(v) / 3.), 11) * 2.99) as usize];
                        self.set(at, what);
                    }
                }
            }
        }
        self.trails.push(Trail { points, wide: 1.3 });
    }

    /// Fills a straight crystal with eight sides. It goes only through air.
    fn shaft(&mut self, shaft: Shaft) {
        let Shaft { root, way, long: length, r, bridge, lit } = shaft;
        // The upper side is flat, so that one can walk on it.
        let u = if way[1].abs() > 0.94 { [1., 0., 0.] } else { unit(cross(way, [0., 1., 0.])) };
        let v = cross(u, way);
        // It gets thinner over half of its length, as large icicles do.
        let point = if bridge { 0. } else { (r * 2.4 + 1.).max(length * 0.5) };
        let axis = along(side(way));
        let end = add(root, way, length);
        let low: At = std::array::from_fn(|i| (root[i].min(end[i]) - r - 1.) as i32);
        let high: At = std::array::from_fn(|i| (root[i].max(end[i]) + r + 2.) as i32);
        let mut last = (0., None);
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                for x in low[0]..=high[0] {
                    let at = [x, y, z];
                    let p = sub(at.map(f64::from), root);
                    let s = dot(p, way);
                    if !(0. ..=length).contains(&s) {
                        continue;
                    }
                    let (a, b) = (dot(p, u).abs(), dot(p, v).abs());
                    let thick = r * if s > length - point { ((length - s) / point).powf(0.75) } else { 1. } + 0.12;
                    if a.max(b).max((a + b) * 0.74) > thick.max(0.55) {
                        continue;
                    }
                    if !self.open(at) {
                        continue;
                    }
                    let t = if bridge { 1. - (2. * s / length - 1.).abs() } else { s / length };
                    let t = t + (self.luck.at(x, y, z) - 0.5) * 0.1;
                    let part = if bridge {
                        if t > 0.3 { Part::Pale } else { Part::Milk }
                    } else if t > 0.74 {
                        Part::Deep
                    } else if t > 0.4 {
                        Part::Pale
                    } else {
                        Part::Milk
                    };
                    let core = (bridge || lit && r > 1.9) && a.max(b) < 0.55 && part != Part::Milk && (s + 2.) % 7. < 1.;
                    self.set(at, Crystal(part, axis, core));
                    if bridge && let Some(i) = Self::index(at) {
                        self.planks.insert(i);
                    }
                    if lit && part == Part::Deep {
                        self.embers.push(at);
                    }
                    if s > last.0 {
                        last = (s, Some(at));
                    }
                }
            }
        }
        if let (false, Some(at)) = (bridge, last.1) {
            let way = side(way);
            for n in 1..=2 {
                let to: At = std::array::from_fn(|i| at[i] + SIX[usize::from(way)][i] * n);
                if !self.open(to) {
                    break;
                }
                self.set(to, Small(Growth::Tip, way, false));
            }
        }
    }
    /// Makes the upper side of a beam walkable between two heights, also where the beam goes through rock.
    fn path(&mut self, beam: Shaft, from: f64, to: f64, rest: f64) {
        let side = unit(cross(beam.way, [0., 1., 0.]));
        for i in 0..((beam.long - rest) * 4.) as i32 {
            let p = add(beam.root, beam.way, f64::from(i) * 0.25);
            let y = round(p[1] + beam.r * 0.95).min(round(to));
            if y < round(from) {
                continue;
            }
            for k in [-1., -0.5, 0., 0.5, 1.] {
                let [x, _, z] = add(p, side, k).map(round);
                let Some(i) = Self::index([x, y, z]) else { continue };
                if !self.planks.contains(&i) {
                    self.set([x, y, z], Crystal(Part::Pale, along(self::side(beam.way)), false));
                    self.planks.insert(i);
                }
                for c in 1..=3 {
                    let Some(i) = Self::index([x, y + c, z]) else { continue };
                    self.planks.remove(&i);
                    self.cells[i] = Air;
                }
            }
        }
    }
    /// Whether a crystal would stand in the way of somebody who walks a route or a trail.
    fn blocks(&self, shaft: &Shaft) -> bool {
        (0..=(shaft.long * 1.) as i32).any(|i| {
            let p = add(shaft.root, shaft.way, f64::from(i));
            let bridge = self.bridges.iter().any(|b| {
                let s = dot(sub(p, b.root), b.way).clamp(0., b.long);
                let over = add(add(b.root, b.way, s), [0., 1., 0.], b.r + 1.8);
                long(sub(p, over)) < shaft.r + 2.6
            });
            bridge || self.trails.iter().any(|t| t.points.iter().step_by(3).any(|q| long(sub(p, add(*q, [0., 1., 0.], 1.2))) < shaft.r + t.wide + 0.8))
        })
    }
    /// A few very large crystals that reach into the middle or across it.
    fn giants(&mut self, middle: V) {
        let count = self.dice.roll(9, 12);
        let mut done = 0;
        for _ in 0..260 {
            if done == count {
                break;
            }
            // Most of them stand or hang, and a few reach across.
            let steep = done % 4 != 3;
            let (root, way, length) = if steep {
                let from = [middle[0] + self.span(-26., 26.), middle[1], middle[2] + self.span(-26., 26.)];
                let d = [0., if self.dice.roll(0, 2) == 0 { -1. } else { 1. }, 0.];
                let Some(root) = self.cast(from, d) else { continue };
                (root, unit([self.span(-0.24, 0.24), -d[1], self.span(-0.24, 0.24)]), self.span(14., 27.))
            } else {
                let (a, tilt) = (self.span(0., TAU), self.span(-0.4, 0.8));
                let d = [a.cos() * tilt.cos(), tilt.sin(), a.sin() * tilt.cos()];
                let Some(root) = self.cast(middle, d) else { continue };
                let aim = [middle[0] + self.span(-16., 16.), middle[1] + self.span(-9., 11.), middle[2] + self.span(-16., 16.)];
                (root, unit(sub(aim, root)), self.span(22., 42.))
            };
            let r = self.span(2., 3.4);
            let shaft = Shaft { root: add(root, way, -2.), way, long: length, r, bridge: false, lit: done % 2 == 0 };
            if self.blocks(&shaft) {
                continue;
            }
            self.shaft(shaft);
            self.company(root, way, length * 0.5, r * 0.62, done % 2 == 0);
            done += 1;
        }
    }
    /// The first rock in a direction.
    fn cast(&self, from: V, d: V) -> Option<V> {
        let hit = (2..90).map(|i| add(from, d, f64::from(i) * 0.5)).find(|p| !self.open(p.map(round)))?;
        let tile = self.get(hit.map(round));
        (tile.rock() || tile == Crystal(Part::Milk, Axis::Y, false)).then_some(hit)
    }
    /// Shorter crystals that share the root of a large one and lean away from it.
    fn company(&mut self, root: V, way: V, length: f64, r: f64, lit: bool) {
        let u = if way[1].abs() > 0.9 { [1., 0., 0.] } else { unit(cross(way, [0., 1., 0.])) };
        let v = cross(u, way);
        let n = self.dice.roll(3, 5);
        let turn = self.span(0., TAU);
        for i in 0..n {
            let a = turn + (f64::from(i) + self.span(-0.25, 0.25)) * TAU / f64::from(n);
            let out = add(u.map(|c| c * a.cos()), v, a.sin());
            let lean = self.span(0.35, 0.95);
            let way = unit(add(way, out, lean));
            let size = self.span(0.45, 1.);
            let shaft = Shaft { root: add(add(root, out, r * 0.9), way, -2.), way, long: length * size + 2., r: r * self.span(0.6, 1.), bridge: false, lit };
            if self.blocks(&shaft) {
                continue;
            }
            // Blocks are only for the thick ones.
            if shaft.r < 1.25 {
                self.bundle(add(root, out, r * 0.9), u8::from(way[1] < 0.), length * size * 0.6, lit);
            } else {
                self.shaft(shaft);
            }
        }
    }
    /// Thin crystals that stand side by side and point away from the wall, as icicles do.
    fn bundle(&mut self, root: V, way: u8, length: f64, lit: bool) {
        let step = SIX[usize::from(way)];
        let [p, q] = [(way / 2 + 1) % 3, (way / 2 + 2) % 3].map(|k| SIX[usize::from(k) * 2]);
        let base = root.map(round);
        for (a, b) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            let far = f64::from(a * a + b * b).sqrt();
            let luck = self.luck.at(base[0] * 5 + a, base[1], base[2] * 5 + b);
            if far > 2.3 || (a, b) != (0, 0) && luck < 0.22 + far * 0.18 {
                continue;
            }
            let size = (length * (1. - far * 0.3) * (0.7 + luck * 0.45)) as i32;
            let mut from: At = std::array::from_fn(|i| base[i] + p[i] * a + q[i] * b - step[i] * 3);
            // It starts at the rock, however deep that is here.
            let mut left = 8;
            while left > 0 && !self.open(from) {
                from = std::array::from_fn(|i| from[i] + step[i]);
                left -= 1;
            }
            let back: At = std::array::from_fn(|i| from[i] - step[i]);
            if left == 0 || size < 1 || self.open(back) || matches!(self.get(back), Small(..)) {
                continue;
            }
            // Their parts are chosen in the end.
            for s in 0..size.min(7) {
                let at: At = std::array::from_fn(|i| from[i] + step[i] * s);
                if !self.open(at) {
                    break;
                }
                self.set(at, Small(Growth::Tip, way, false));
                if lit && (a, b) == (0, 0) {
                    self.embers.push(at);
                }
            }
        }
    }
    /// Crystals all over a geode, or only where its walls are crystal too. Returns how many there are.
    fn bursts(&mut self, n: usize, everywhere: bool) -> i32 {
        let mut done = 0;
        let (at, r) = (self.bubbles[n].at, self.bubbles[n].r);
        let large = n < self.lobes;
        let mean = (r[0] + r[1] + r[2]) / 3.;
        let count = if n == 0 { 54 } else if large { 26 } else { (mean * 1.7) as i32 };
        for i in 0..count {
            // From the ground or from the roof. Walls stay free.
            let y = self.span(0.35, 1.) * if self.dice.roll(0, 1) == 0 { 1. } else { -1. };
            let a = self.span(0., TAU);
            let flat = (1. - y * y).sqrt();
            let d = [a.cos() * flat, y, a.sin() * flat];
            let Some(root) = self.cast(at, d) else { continue };
            // They gather in some places and leave others bare.
            if !everywhere && self.patch(root.map(round)) < 0.47 {
                continue;
            }
            let lit = i % 3 == 0;
            let normal = [0., -y.signum(), 0.];
            if self.dice.unit() < if everywhere { 0.5 } else if large { 0.36 } else { 0.28 } {
                let wild: V = std::array::from_fn(|_| self.dice.unit() - 0.5);
                let way = unit(add(normal, wild, 0.75));
                let length = mean * self.span(0.34, 0.72);
                let r = (length * self.span(0.1, 0.14)).clamp(1.25, 2.4);
                let shaft = Shaft { root: add(root, way, -2.), way, long: length + 2., r, bridge: false, lit };
                if !self.blocks(&shaft) {
                    self.shaft(shaft);
                    self.company(root, way, length * 0.62, r * 0.75, lit);
                    done += 2;
                }
            } else {
                let length = (mean * self.span(0.16, 0.42)).max(2.5);
                let way = side(normal);
                let probe = Shaft { root, way: SIX[usize::from(way)].map(f64::from), long: length + 1., r: 2., bridge: false, lit };
                if !self.blocks(&probe) {
                    self.bundle(root, way, length, lit);
                    done += 1;
                }
            }
        }
        done
    }

    /// Small crystals cover the inner wall of the geodes.
    fn crust(&mut self, layers: &[u8]) {
        let mut grown = Vec::new();
        for at in Self::every() {
            if !self.open(at) {
                continue;
            }
            let [x, y, z] = at;
            let n = self.luck.noise(at.map(|v| f64::from(v) / 6.), 13);
            // Only on the ground and below the roof, as ice crystals grow.
            for way in 0..2_u8 {
                let back: At = std::array::from_fn(|i| at[i] - SIX[usize::from(way)][i]);
                let tile = self.get(back);
                let wall = Self::index(back).is_some_and(|i| layers[i] == 1 && !self.planks.contains(&i));
                let bed = match tile {
                    Crystal(Part::Milk, ..) if wall => 1.,
                    Crystal(Part::Milk, ..) => 0.08,
                    Calcite if wall => 0.1,
                    _ => continue,
                };
                let bed = if way == 0 { bed * 0.55 } else { bed };
                let luck = self.luck.at(x * 3 + i32::from(way), y, z);
                if luck > bed * smooth((n - 0.47) / 0.2) * 0.9 {
                    continue;
                }
                let kind = self.luck.at(x, y * 3 + i32::from(way), z);
                let what = if kind < 0.58 { Growth::Druse } else if kind < 0.84 { Growth::Cluster } else { Growth::Bud };
                grown.push((at, Small(what, way, false)));
                if self.luck.noise(at.map(|v| f64::from(v) / 9.), 14) > 0.57 {
                    self.embers.push(at);
                }
                break;
            }
        }
        for (at, tile) in grown {
            self.set(at, tile);
        }
    }

    /// Takes away the crystals that stand where people walk.
    fn clear_trails(&mut self) {
        let mut free = HashSet::new();
        for t in &self.trails {
            let e = t.wide.ceil() as i32;
            for p in &t.points {
                let [x, y, z] = p.map(round);
                for (a, b) in (-e..=e).flat_map(|a| (-e..=e).map(move |b| (a, b))) {
                    if f64::from(a).hypot(f64::from(b)) <= t.wide + 0.2 {
                        free.extend((0..4).filter_map(|c| Self::index([x + a, y + c, z + b])));
                    }
                }
            }
        }
        for b in &self.bridges {
            for i in 0..(b.long * 2.) as i32 {
                let p = add(add(b.root, b.way, f64::from(i) * 0.5), [0., 1., 0.], b.r).map(round);
                for (x, z) in (-2..=2).flat_map(|x| (-2..=2).map(move |z| (x, z))) {
                    free.extend((-1..4).filter_map(|c| Self::index([p[0] + x, p[1] + c, p[2] + z])));
                }
            }
        }
        for i in free {
            if matches!(self.cells[i], Crystal(..) | Small(..)) && !self.planks.contains(&i) {
                self.cells[i] = Air;
            }
        }
    }
    /// Lights one crystal in every six blocks each way, and only where some should glow.
    fn kindle(&mut self) {
        let mut near = HashSet::new();
        for at in std::mem::take(&mut self.embers) {
            let bare = SIX.iter().any(|s| matches!(self.get(std::array::from_fn(|i| at[i] + s[i])), Air | Small(..)));
            let lit = match self.get(at) {
                Crystal(Part::Deep, axis, _) if bare => Crystal(Part::Deep, axis, true),
                Small(what, way, _) => Small(what, way, true),
                _ => continue,
            };
            if near.insert(at.map(|n| n.div_euclid(6))) {
                self.set(at, lit);
            }
        }
    }
    /// Small crystals need something to grow on, and tall ones get their parts.
    fn settle(&mut self) {
        let mut roots = Vec::new();
        for at in Self::every() {
            let Small(what, way, _) = self.get(at) else { continue };
            let s = SIX[usize::from(way)];
            let back = self.get(std::array::from_fn(|i| at[i] - s[i]));
            match back {
                // A part of a column: its root decides.
                Small(below, w, _) if what.tall() && below.tall() && w == way => {}
                Air | Small(..) => roots.push((at, way, false)),
                _ if what.tall() => roots.push((at, way, true)),
                _ => {}
            }
        }
        for (root, way, holds) in roots {
            let s = SIX[usize::from(way)];
            let mut column = vec![root];
            let mut lit = false;
            while let Some(&at) = column.last() {
                let Small(what, w, light) = self.get(at) else { break };
                if w != way || column.len() > 1 && !what.tall() {
                    break;
                }
                lit |= light;
                if !what.tall() {
                    column.push(at);
                    break;
                }
                column.push(std::array::from_fn(|i| at[i] + s[i]));
            }
            column.pop();
            let long = column.len();
            for (i, at) in column.into_iter().enumerate() {
                let part = match long - i {
                    1 => Growth::Tip,
                    2 => Growth::Frustum,
                    _ if i == 0 => Growth::Base,
                    _ => Growth::Middle,
                };
                self.set(at, if holds { Small(part, way, lit && i + 1 == long) } else { Air });
            }
        }
    }

    /// The largest geode away from the route.
    fn black(&self) -> Option<usize> {
        let size = |n: &usize| self.bubbles[*n].r.iter().product::<f64>();
        (self.lobes + 3..self.bubbles.len()).max_by(|a, b| size(a).total_cmp(&size(b)))
    }
    /// One of the small geodes away from the route has black crystals on pale walls. A few coloured ones are left.
    fn darken(&mut self, layers: &[u8]) {
        let Some(n) = self.black() else { return };
        let far = |b: &Bubble, at: At| long(std::array::from_fn(|i| (f64::from(at[i]) - b.at[i]) / b.r[i]));
        for at in Self::every() {
            let d = far(&self.bubbles[n], at) + (self.luck.at(at[0], at[1], at[2]) - 0.5) * 0.3;
            if d > 1.4 || self.bubbles[..self.lobes].iter().any(|b| far(b, at) < 1.06) {
                continue;
            }
            // All parts of a tall crystal have the same colour.
            let mut place = at;
            if let Small(_, way, _) = self.get(at) {
                place[[1, 0, 2][usize::from(way / 2)]] = 0;
            }
            let kept = self.luck.noise(place.map(|v| f64::from(v) / 4.), 16) > 0.7;
            let tile = match self.get(at) {
                Crystal(..) | Basalt if d < 1.3 && Self::index(at).is_some_and(|i| layers[i] > 0) => Calcite,
                Crystal(part, axis, _) if part == Part::Milk || !kept => Dark(axis),
                Small(what @ (Growth::Cluster | Growth::Druse), way, _) if self.luck.at(at[0], at[1] + 7, at[2]) > 0.9 => Small(what, way, true),
                Small(what, way, lit) if !kept && !lit => Shade(what, way),
                _ => continue,
            };
            self.set(at, tile);
        }
        self.sights.push(("dark", add(self.bubbles[n].at, [0., self.bubbles[n].floor + 1. - self.bubbles[n].at[1], 0.], 1.)));
    }
    /// A stash in the upper geode, and remains in the black one.
    fn hide(&mut self) {
        let ground = |cave: &Self, n: usize| -> Vec<At> {
            let b = &cave.bubbles[n];
            let low = |at: At| matches!(cave.get(at), Air | Small(Growth::Druse | Growth::Bud | Growth::Cluster, ..) | Shade(Growth::Druse | Growth::Bud | Growth::Cluster, _));
            let firm = |[x, y, z]: At| matches!(cave.get([x, y - 1, z]), Stone | Tuff | Basalt | Calcite | Crystal(..) | Dark(_));
            let aside = |at: At| {
                let p = at.map(f64::from);
                cave.trails.iter().all(|t| t.points.iter().step_by(2).all(|q| (p[0] - q[0]).hypot(p[2] - q[2]) > t.wide + 1. || (p[1] - q[1]).abs() > 5.))
            };
            let mut all: Vec<At> = Self::every()
                .filter(|at| {
                    let far = (f64::from(at[0]) - b.at[0]).hypot(f64::from(at[2]) - b.at[2]) / b.r[0];
                    (0.25..0.95).contains(&far) && (f64::from(at[1]) - b.floor).abs() < 4. && low(*at) && firm(*at) && cave.open([at[0], at[1] + 1, at[2]]) && aside(*at)
                })
                .collect();
            all.sort_by(|a, b| cave.luck.at(a[0], a[1], a[2]).total_cmp(&cave.luck.at(b[0], b[1], b[2])));
            all
        };
        // Two barrels and a lump of gold stand side by side, as far from the door as they can.
        let spots = ground(self, self.lobes);
        let door = self.tour.get(5).copied().unwrap_or(self.bubbles[self.lobes].at);
        let far = |at: &At| long(sub(at.map(f64::from), door));
        let beside = |at: At, n: usize| -> Option<Vec<At>> {
            let next = spots.iter().filter(|b| (b[0] - at[0]).abs() + (b[2] - at[2]).abs() == 1 && (b[1] - at[1]).abs() <= 1);
            let all: Vec<At> = [at].into_iter().chain(next.copied()).take(n).collect();
            (all.len() == n).then_some(all)
        };
        let stash = spots.iter().filter_map(|at| beside(*at, 3)).max_by(|a, b| far(&a[0]).total_cmp(&far(&b[0])));
        for (at, tile) in stash.into_iter().flatten().zip([Barrel, Barrel, Gold]) {
            self.set(at, tile);
        }
        let Some(n) = self.black() else { return };
        for at in ground(self, n).into_iter().take(5) {
            let axis = if self.luck.at(at[2], at[1], at[0]) < 0.5 { Axis::X } else { Axis::Z };
            self.set(at, Bone(axis));
        }
        let b = [self.bubbles[n].at, self.bubbles[n].r];
        let mut walls: Vec<At> = Self::every()
            .filter(|at| {
                let q = long(std::array::from_fn(|i| (f64::from(at[i]) - b[0][i]) / b[1][i]));
                let open = SIX.iter().any(|s| self.open(std::array::from_fn(|i| at[i] + s[i])));
                q < 1.3 && self.get(*at).rock() && open
            })
            .collect();
        walls.sort_by(|a, b| self.luck.at(a[2], a[1], a[0]).total_cmp(&self.luck.at(b[2], b[1], b[0])));
        for at in walls.into_iter().take(4) {
            self.set(at, Diamond);
        }
    }

    /// What stands at a place. `None` is the world outside.
    pub fn tile(&self, at: At) -> Option<Tile> {
        Self::index(at).filter(|i| self.known[*i]).map(|i| self.cells[i])
    }
    /// Every column of the cave with its lowest and its highest block.
    pub fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        let [w, h, l] = SIZE;
        let column = |x: i32, z: i32| {
            let known = |y: &i32| self.tile([x, *y, z]).is_some();
            Some(([x, z], [(0..h).find(known)?, (0..h).rfind(known)?]))
        };
        (0..l).flat_map(|z| (0..w).filter_map(move |x| column(x, z))).collect()
    }
    /// Whether a cave of the world may break through a block. It does so through plain rock, and in some places through the
    /// shell of a geode, unless crystals stand there.
    pub fn loose(&self, at: At) -> bool {
        let tile = self.get(at);
        let wall = |tile: Tile| tile == Air || tile.rock() || matches!(tile, Crystal(Part::Milk, Axis::Y, false));
        if !wall(tile) {
            return false;
        }
        let burst = tile.plain() || self.luck.noise(at.map(|v| f64::from(v) / 7.), 17) > 0.56;
        let mut around = (0..125).map(|n| [n % 5 - 2, n / 5 % 5 - 2, n / 25 - 2]);
        burst && around.all(|d| wall(self.get(std::array::from_fn(|i| at[i] + d[i]))))
    }
    /// Which blocks belong to the drawing: what is open or crystal, and the rock right around it.
    fn shell(&self) -> Vec<bool> {
        let mut deep: Vec<u8> = self.cells.iter().map(|t| if t.rock() { u8::MAX } else { 0 }).collect();
        // The crystal of the inner walls is no opening by itself.
        let mut queue: VecDeque<At> = Self::every().filter(|at| !self.get(*at).rock()).collect();
        while let Some(at) = queue.pop_front() {
            let d = Self::index(at).map_or(SHELL, |i| deep[i]);
            if d == SHELL {
                continue;
            }
            for s in SIX {
                let to: At = std::array::from_fn(|i| at[i] + s[i]);
                if let Some(i) = Self::index(to)
                    && deep[i] == u8::MAX
                {
                    deep[i] = d + 1;
                    queue.push_back(to);
                }
            }
        }
        deep.into_iter().map(|d| d <= SHELL).collect()
    }

    /// Everywhere one can walk from a point: up by one block, down by three. For the tests and the preview.
    #[allow(dead_code)]
    pub fn walk(&self, from: V) -> HashSet<At> {
        let free = |at: At| matches!(self.get(at), Air | Small(Growth::Druse | Growth::Bud | Growth::Cluster, ..) | Shade(Growth::Druse | Growth::Bud | Growth::Cluster, _));
        let stands = |[x, y, z]: At| free([x, y, z]) && free([x, y + 1, z]) && !free([x, y - 1, z]);
        let [x, y, z] = from.map(round);
        let Some(start) = (-4..=4).map(|d| [x, y + d, z]).find(|at| stands(*at)) else { return HashSet::new() };
        let mut seen = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);
        while let Some([x, y, z]) = queue.pop_front() {
            for s in &SIX[2..] {
                for d in [1, 0, -1, -2, -3] {
                    let to = [x + s[0], y + d, z + s[2]];
                    let room = if d > 0 { free([x, y + 2, z]) } else { (d..=1).all(|k| free([to[0], y + k, to[2]])) };
                    if stands(to) && room && seen.insert(to) {
                        queue.push_back(to);
                    }
                }
            }
        }
        seen
    }
    /// Whether a place can be reached, within a few blocks.
    #[allow(dead_code)]
    pub fn reached(seen: &HashSet<At>, at: V) -> bool {
        seen.iter().any(|s| long(sub(s.map(f64::from), at)) < 4.)
    }
    #[allow(dead_code)]
    pub fn rooms(&self) -> Vec<V> {
        self.bubbles[self.lobes..].iter().map(|b| [b.at[0], b.floor + 1., b.at[2]]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks many caves, a few at the same time.
    fn each(seeds: u64, check: impl Fn(u64) + Sync) {
        let seeds = if cfg!(debug_assertions) { 4 } else { seeds };
        std::thread::scope(|all| {
            for n in 0..4 {
                let check = &check;
                all.spawn(move || (n..seeds).step_by(4).for_each(check));
            }
        });
    }

    #[test]
    fn the_beams_lead_to_the_upper_geode() {
        each(40, |seed| {
            let cave = Geodes::new(seed);
            let seen = cave.walk(cave.tour[0]);
            for (i, at) in cave.tour.iter().enumerate() {
                assert!(Geodes::reached(&seen, *at), "seed {seed}, stop {i} at {at:?}");
            }
        });
    }

    #[test]
    fn one_geode_is_full_of_black_crystals() {
        each(20, |seed| {
            let cave = Geodes::new(seed);
            let count = cave.cells.iter().filter(|t| matches!(t, Dark(_))).count();
            assert!(count > 100, "seed {seed}: {count}");
            let (_, at) = cave.sights.iter().find(|s| s.0 == "dark").unwrap();
            assert!(Geodes::reached(&cave.walk(cave.tour[0]), *at), "seed {seed}");
        });
    }

    #[test]
    fn shaders_can_take_all_the_lamps() {
        each(20, |seed| {
            let cave = Geodes::new(seed);
            let lamps = cave.cells.iter().filter(|t| matches!(t, Crystal(.., true) | Small(.., true))).count();
            // Horizon lists 1024 around the camera, up to 64 blocks away. With fewer than 100 a cave would be too dark.
            assert!((100..1024).contains(&lamps), "seed {seed}: {lamps}");
        });
    }

    #[test]
    fn somebody_left_a_stash_and_the_black_one_left_bones() {
        each(20, |seed| {
            let cave = Geodes::new(seed);
            let count = |tile: fn(&Tile) -> bool| cave.cells.iter().filter(|t| tile(t)).count();
            assert_eq!([count(|t| *t == Barrel), count(|t| *t == Gold)], [2, 1], "seed {seed}");
            assert!(count(|t| matches!(t, Bone(_))) >= 3 && count(|t| *t == Diamond) == 4, "seed {seed}");
        });
    }

    #[test]
    fn rock_closes_the_cave_below_and_above() {
        each(20, |seed| {
            let cave = Geodes::new(seed);
            let open = Geodes::every().filter(|at| cave.open(*at)).map(|at| at[1]);
            let (low, high) = open.fold((99, 0), |(a, b), y| (a.min(y), b.max(y)));
            assert!(low > 1 && high < SIZE[1] - 3, "seed {seed}: {low} {high}");
        });
    }

    #[test]
    fn small_crystals_hold_on_to_something() {
        let cave = Geodes::new(7);
        for at in Geodes::every() {
            if let Small(_, way, _) = cave.get(at) {
                let back = cave.get(std::array::from_fn(|i| at[i] - SIX[usize::from(way)][i]));
                let column = matches!((back, cave.get(at)), (Small(a, w, _), Small(b, ..)) if a.tall() && b.tall() && w == way);
                assert!(column || !matches!(back, Air | Small(..)), "{at:?}");
            }
        }
    }
}
