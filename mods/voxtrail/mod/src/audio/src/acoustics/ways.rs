//! The shortest way through the air from the ear to every block around: a sound behind a wall is heard from the
//! opening it comes through. A closed door is an opening too, only one that takes some of the sound away.

use std::collections::VecDeque;

use super::Material;
use super::grid::{CELLS, Grid, SIZE, STRIDE, Walk, index};
use crate::tuning::{DOOR_DETOUR, LONGEST_WAY, OVER_THE_EDGE, OVER_THE_GROUND, WAY_FADES};

const NOWHERE: u32 = u32::MAX;
/// Every corner makes the way longer by a block at least.
const MOST_CORNERS: usize = LONGEST_WAY as usize + 2;
const COLUMNS: usize = (SIZE[0] * SIZE[2]) as usize;

/// For every block the way to the ear: how long it is and around which block it bends first.
#[derive(Clone)]
pub struct Ways {
    /// Where the copy of the blocks lay when the ways were found.
    origin: [i32; 3],
    /// Blocks to the ear, with [`DOOR_DETOUR`] on top for every door.
    length: Vec<f32>,
    /// The last corner before the block: a straight line leads from there to here. A door is always one.
    corner: Vec<u32>,
    door: Vec<bool>,
    /// The blocks with a way at each side of the copy: low x, high x, low y and so on.
    edges: [Vec<u32>; 6],
    /// How high the ways may go in each column, counted from the lowest corner.
    ceiling: Vec<i32>,
    waits: Vec<bool>,
    queue: VecDeque<u32>,
}

impl Default for Ways {
    fn default() -> Self {
        Self {
            origin: [0; 3],
            length: vec![f32::MAX; CELLS],
            corner: vec![NOWHERE; CELLS],
            door: vec![false; CELLS],
            edges: Default::default(),
            ceiling: vec![0; COLUMNS],
            waits: vec![false; CELLS],
            queue: VecDeque::new(),
        }
    }
}

/// The way of a sound through the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// Blocks from the ear to the sound.
    pub length: f32,
    /// The first corner, seen from the ear; `None` in plain sight.
    pub first: Option<[f64; 3]>,
    /// All bends together, in quarter turns.
    pub turns: f32,
    /// Closed doors on the way.
    pub doors: f32,
    /// 0, and up to 1 where the search is about to end.
    pub fades: f32,
}

impl Ways {
    /// Looks for the ways anew.
    pub fn find(&mut self, grid: &Grid, ear: [i32; 3]) {
        self.length.fill(f32::MAX);
        self.corner.fill(NOWHERE);
        self.door.fill(false);
        self.origin = grid.origin();
        let Some(start) = index(self.origin, ear) else { return };
        let wet = grid.cell(start) == Material::Water;
        let open = Material::ALL.map(|material| material.lets_through(wet));
        self.look_up(grid, ear[1] - self.origin[1]);
        self.length[start] = 0.0;
        self.corner[start] = start as u32;
        self.queue.push_back(start as u32);
        while let Some(here) = self.queue.pop_front() {
            let here = here as usize;
            self.waits[here] = false;
            // Behind a door everything is heard from the door.
            let corner = if grid.cell(here) == Material::Thin { here } else { self.corner[here] as usize };
            let (at, bend) = (local(here), local(corner));
            for axis in 0..3 {
                for step in [-1, 1] {
                    let mut next = at;
                    next[axis] += step;
                    if !(0..SIZE[axis]).contains(&next[axis]) {
                        continue;
                    }
                    let index = (here as i32 + step * STRIDE[axis]) as usize;
                    let material = grid.cell(index);
                    let door = material == Material::Thin;
                    if !(door || open[material as usize]) || next[1] > self.ceiling[index % COLUMNS] {
                        continue;
                    }
                    let more = if door { DOOR_DETOUR } else { 0.0 };
                    let straight = self.length[corner] + distance(bend, next) + more;
                    let known = self.length[index] - 0.01;
                    if straight >= known {
                        continue;
                    }
                    let (length, corner) = if corner == here || sees(grid, &open, &self.corner, bend, next) {
                        (straight, corner)
                    } else {
                        (self.length[here] + 1.0 + more, here)
                    };
                    if length >= known || length > LONGEST_WAY {
                        continue;
                    }
                    if door {
                        self.door[index] = true;
                    }
                    (self.length[index], self.corner[index]) = (length, corner as u32);
                    if !std::mem::replace(&mut self.waits[index], true) {
                        self.queue.push_back(index as u32);
                    }
                }
            }
        }
        for (side, edge) in self.edges.iter_mut().enumerate() {
            edge.clear();
            edge.extend(face(side).filter(|&at| self.corner[at as usize] != NOWHERE));
        }
    }

    /// How high the search goes in each column.
    fn look_up(&mut self, grid: &Grid, ear: i32) {
        // One above the highest thing that a sound can't get through. A tree is mostly leaves.
        let mut top = [0; COLUMNS];
        for (column, top) in top.iter_mut().enumerate() {
            let sky = grid.sky_over(column).saturating_sub(self.origin[1]);
            *top = sky.clamp(0, SIZE[1]);
            while sky <= SIZE[1] && *top > 0 && grid.cell(column + (*top - 1) as usize * COLUMNS).lets_through(false) {
                *top -= 1;
            }
        }
        if top.iter().all(|top| *top == SIZE[1]) {
            self.ceiling.fill(SIZE[1]);
            return;
        }
        // The highest one nearby, first along x, then along z.
        let [reach, over] = OVER_THE_EDGE;
        let near = |from: &[i32; COLUMNS], step: usize| -> [i32; COLUMNS] {
            std::array::from_fn(|i| {
                let place = (i / step % SIZE[0] as usize) as i32;
                let (low, high) = ((place - reach).max(0), (place + reach).min(SIZE[0] - 1));
                (low..=high).map(|p| from[(i as i32 + (p - place) * step as i32) as usize]).max().unwrap_or(0)
            })
        };
        let rim = near(&near(&top, 1), SIZE[0] as usize);
        for (ceiling, (top, rim)) in self.ceiling.iter_mut().zip(top.iter().zip(rim)) {
            *ceiling = (top.max(&ear) + OVER_THE_GROUND).max(rim + over);
        }
    }

    /// The way from a sound to the ear, `None` when none is known. `grid` and `ear` are those of now: whoever runs has
    /// left the block that the ways lead to.
    pub fn around(&self, grid: &Grid, ear: [f64; 3], from: [f64; 3]) -> Option<Way> {
        let low = self.origin.map(f64::from);
        let [ear, from]: [Spot; 2] = [ear, from].map(|at| std::array::from_fn(|i| (at[i] - low[i]) as f32));
        let (at, sound, more, start) = self.enter(from)?;
        // The corners from the sound to the ear, and at the end the block that the ways lead to.
        let (mut posts, mut count, mut post) = ([0; MOST_CORNERS], 0, start);
        while self.corner[post] as usize != post && count < MOST_CORNERS - 1 {
            posts[count] = post;
            (count, post) = (count + 1, self.corner[post] as usize);
        }
        posts[count] = post;

        // The last bend is the first corner from the sound that the ear has in sight.
        let last = if index([0; 3], ear.map(|v| v.floor() as i32)) == Some(post) {
            count.checked_sub(1)
        } else {
            let sight = Sight::new(grid, ear, std::array::from_fn(|i| self.origin[i] - grid.origin()[i]));
            if sight.reaches(sound) {
                None
            } else {
                (0..=count).find(|&i| sight.reaches(middle(posts[i]))).or(count.checked_sub(1))
            }
        };
        let bends = last.map_or(0, |last| last + 1);
        let (mut here, mut length, mut turned, mut doors) = (sound, more, 0.0, 0.0);
        for (i, &post) in posts[..bends].iter().enumerate() {
            let bend = middle(post);
            length += apart(here, bend);
            turned += angle(bend, here, if i + 1 < bends { middle(posts[i + 1]) } else { ear });
            doors += f32::from(self.door[post]);
            here = bend;
        }
        // To the place itself, as whole blocks would be steps. Beyond the edge the search has no say.
        let searched = if at == start { self.length[at] } else { self.length[start] + apart(middle(start), sound) };
        Some(Way {
            length: length + apart(here, ear),
            first: last.map(|_| std::array::from_fn(|i| f64::from(here[i]) + low[i])),
            turns: turned / std::f32::consts::FRAC_PI_2,
            doors,
            fades: (1.0 - (LONGEST_WAY - searched) / WAY_FADES).clamp(0.0, 1.0),
        })
    }

    /// Where a sound gets into the ways: that block, the place it seems to start from, blocks on top and its first corner.
    fn enter(&self, from: Spot) -> Option<(usize, Spot, f32, usize)> {
        let known = |at: usize| self.corner[at] != NOWHERE;
        let Some(at) = index([0; 3], from.map(|v| v.floor() as i32)) else {
            // Outside the copy: over the block at its edge from which it is nearest, as if there were only air behind.
            let sides = (0..3).flat_map(|i| [(2 * i, from[i] < 0.0), (2 * i + 1, from[i] >= SIZE[i] as f32)]);
            let edge = sides.filter(|(_, beyond)| *beyond).flat_map(|(side, _)| &self.edges[side]);
            let far = edge.map(|&at| (at as usize, self.length[at as usize] + apart(middle(at as usize), from)));
            let (at, _) = far.min_by(|a, b| a.1.total_cmp(&b.1))?;
            return Some((at, from, 0.0, at));
        };
        if known(at) {
            return Some((at, from, 0.0, self.corner[at] as usize));
        }
        // Sounds of a block come from its middle, inside the block: then the nearest air beside it counts.
        let place = local(at);
        let beside = (0..6).filter_map(|side| {
            let (axis, step) = (side / 2, side as i32 % 2 * 2 - 1);
            let inside = (0..SIZE[axis]).contains(&(place[axis] + step));
            inside.then(|| (at as i32 + step * STRIDE[axis]) as usize)
        });
        let at = beside.min_by(|&a, &b| self.length[a].total_cmp(&self.length[b])).filter(|&at| known(at))?;
        Some((at, middle(at), 1.0, if self.door[at] { at } else { self.corner[at] as usize }))
    }
}

/// A place counted from the lowest corner of the copy.
type Spot = [f32; 3];

/// What the ear sees right now, through the air.
struct Sight<'a> {
    grid: &'a Grid,
    open: [bool; Material::COUNT],
    ear: Spot,
    /// From places as the ways count them to those of the grid, which may have moved since.
    moved: [i32; 3],
}

impl<'a> Sight<'a> {
    fn new(grid: &'a Grid, ear: Spot, moved: [i32; 3]) -> Self {
        let ear: Spot = std::array::from_fn(|i| ear[i] + moved[i] as f32);
        let wet = index([0; 3], ear.map(|v| v.floor() as i32)).is_some_and(|i| grid.cell(i) == Material::Water);
        Self { grid, open: Material::ALL.map(|material| material.lets_through(wet)), ear, moved }
    }

    /// Whether nothing is in between. Whoever brushes along a wall sees as if from the middle of their block.
    fn reaches(&self, spot: Spot) -> bool {
        let spot: Spot = std::array::from_fn(|i| spot[i] + self.moved[i] as f32);
        let cell = self.ear.map(f32::floor);
        index([0; 3], spot.map(|v| v.floor() as i32)).is_some()
            && [self.ear, cell.map(|v| v + 0.5)].into_iter().any(|ear| {
                let far = apart(spot, ear);
                let mut walk = Walk::new(spot, std::array::from_fn(|i| (ear[i] - spot[i]) / far.max(1e-6)));
                while walk.end() < far {
                    match walk.advance() {
                        Some(index) if self.open[self.grid.cell(index) as usize] => {}
                        // The block of the ear itself is in nobody's way.
                        _ => return walk.at() == cell.map(|v| v as i32),
                    }
                }
                true
            })
    }
}

/// All blocks at one side of the copy, numbered as in [`Ways::edges`].
fn face(side: usize) -> impl Iterator<Item = u32> {
    let axis = side / 2;
    let [a, b] = [(axis + 1) % 3, (axis + 2) % 3];
    let first = if side.is_multiple_of(2) { 0 } else { (SIZE[axis] - 1) * STRIDE[axis] };
    (0..SIZE[a]).flat_map(move |i| (0..SIZE[b]).map(move |j| (first + i * STRIDE[a] + j * STRIDE[b]) as u32))
}

fn local(index: usize) -> [i32; 3] {
    let i = index as i32;
    [i % SIZE[0], i / STRIDE[1], i / STRIDE[2] % SIZE[2]]
}

fn middle(index: usize) -> Spot {
    local(index).map(|v| v as f32 + 0.5)
}

fn distance(a: [i32; 3], b: [i32; 3]) -> f32 {
    ((0..3).map(|i| (a[i] - b[i]).pow(2)).sum::<i32>() as f32).sqrt()
}

fn apart(a: Spot, b: Spot) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// How far the way from `from` over `bend` to `to` turns, in radians.
fn angle(bend: Spot, from: Spot, to: Spot) -> f32 {
    let dot: f32 = (0..3).map(|i| (bend[i] - from[i]) * (to[i] - bend[i])).sum();
    let lengths = apart(bend, from) * apart(bend, to);
    if lengths < 1e-6 { 0.0 } else { (dot / lengths).clamp(-1.0, 1.0).acos() }
}

/// A straight line of open blocks leads from the middle of one to the middle of the other.
fn sees(grid: &Grid, open: &[bool; Material::COUNT], corners: &[u32], from: [i32; 3], to: [i32; 3]) -> bool {
    /// After so many blocks a block that is seen from the same corner answers for the rest of the line.
    const ENOUGH: u32 = 4;
    let far = distance(from, to);
    let corner = (0..3).map(|i| from[i] * STRIDE[i]).sum::<i32>() as usize;
    let mut walk = Walk::new(to.map(|v| v as f32 + 0.5), std::array::from_fn(|i| (from[i] - to[i]) as f32 / far));
    let mut steps = 0;
    while walk.end() < far {
        steps += 1;
        match walk.advance() {
            Some(index) if index == corner => return true,
            Some(index) if !open[grid.cell(index) as usize] => return false,
            Some(index) if steps >= ENOUGH && corners[index] == corner as u32 => return true,
            Some(_) => {}
            None => return false,
        }
    }
    true
}
