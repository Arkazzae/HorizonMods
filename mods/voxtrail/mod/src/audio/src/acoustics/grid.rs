//! The copy of the blocks around the ear, and which part of it to read next.

use super::Material;

/// Blocks that are read together: a cube this long.
pub const BRICK: i32 = 8;
const BRICK_CELLS: usize = (BRICK * BRICK * BRICK) as usize;
/// Size of the copy in bricks and in blocks.
const BRICKS: [i32; 3] = [8, 6, 8];
pub(super) const SIZE: [i32; 3] = [BRICKS[0] * BRICK, BRICKS[1] * BRICK, BRICKS[2] * BRICK];
const COUNT: usize = (BRICKS[0] * BRICKS[1] * BRICKS[2]) as usize;
pub(super) const CELLS: usize = (SIZE[0] * SIZE[1] * SIZE[2]) as usize;
/// A step in x, y and z inside [`Grid::cells`].
pub(super) const STRIDE: [i32; 3] = [1, SIZE[0] * SIZE[2], SIZE[0]];

/// The blocks of a brick: x runs fastest, then z, then y.
pub type Cells = [Material; BRICK_CELLS];

/// The blocks around the ear, one byte each, and how high the ground lies.
#[derive(Clone)]
pub struct Grid {
    /// The block in the lowest corner.
    origin: [i32; 3],
    cells: Vec<Material>,
    /// For every column the height from which on there is only sky.
    sky: Vec<i32>,
}

impl Default for Grid {
    fn default() -> Self {
        let columns = (SIZE[0] * SIZE[2]) as usize;
        Self { origin: [0; 3], cells: vec![Material::Unknown; CELLS], sky: vec![i32::MAX; columns] }
    }
}

impl Grid {
    pub fn origin(&self) -> [i32; 3] {
        self.origin
    }

    /// Moves the copy. What it keeps stays, the rest is unknown.
    pub fn move_to(&mut self, origin: [i32; 3]) {
        if origin == self.origin {
            return;
        }
        let old = std::mem::take(self);
        self.origin = origin;
        // Along each axis: where the kept part starts now, where it started before, how long it is.
        let [x, y, z]: [(usize, usize, usize); 3] = std::array::from_fn(|i| {
            let by = (i64::from(origin[i]) - i64::from(old.origin[i])).clamp(-SIZE[i] as i64, SIZE[i] as i64);
            ((-by).max(0) as usize, by.max(0) as usize, SIZE[i] as usize - by.unsigned_abs() as usize)
        });
        let [_, layer, row] = STRIDE.map(|v| v as usize);
        for i in 0..z.2 {
            let (to, from) = ((z.0 + i) * row + x.0, (z.1 + i) * row + x.1);
            self.sky[to..][..x.2].copy_from_slice(&old.sky[from..][..x.2]);
            for j in 0..y.2 {
                let (to, from) = (to + (y.0 + j) * layer, from + (y.1 + j) * layer);
                self.cells[to..][..x.2].copy_from_slice(&old.cells[from..][..x.2]);
            }
        }
    }

    pub(super) fn index(&self, at: [i32; 3]) -> Option<usize> {
        index(self.origin, at)
    }

    pub fn at(&self, at: [i32; 3]) -> Material {
        self.index(at).map_or(Material::Unknown, |i| self.cells[i])
    }

    pub(super) fn cell(&self, index: usize) -> Material {
        self.cells[index]
    }

    /// Puts in one block. Answers whether it is new.
    pub fn set(&mut self, at: [i32; 3], material: Material) -> bool {
        self.index(at).is_some_and(|i| std::mem::replace(&mut self.cells[i], material) != material)
    }

    /// Puts in a brick; `at` counts bricks, not blocks. Answers whether anything is new.
    pub fn put(&mut self, at: [i32; 3], cells: &Cells) -> bool {
        let mut new = false;
        let low = at.map(|v| v.saturating_mul(BRICK));
        for (row, line) in cells.chunks_exact(BRICK as usize).enumerate() {
            let row = row as i32;
            if let Some(i) = self.index([low[0], low[1] + row / BRICK, low[2] + row % BRICK]) {
                let old = &mut self.cells[i..][..line.len()];
                new |= *old != *line;
                old.copy_from_slice(line);
            }
        }
        new
    }

    /// Heights of a chunk: x runs fastest, as in the game's own height maps.
    pub fn put_sky(&mut self, chunk: [i32; 2], heights: &[i16]) {
        for (i, &height) in heights.iter().enumerate().take(256) {
            let (x, z) = (i as i32 % 16, i as i32 / 16);
            let at = [chunk[0].saturating_mul(16).saturating_add(x), chunk[1].saturating_mul(16).saturating_add(z)];
            if let Some(i) = self.index([at[0], self.origin[1], at[1]]) {
                self.sky[i] = i32::from(height);
            }
        }
    }

    /// The height from which on there is only sky over the column of an index.
    pub(super) fn sky_over(&self, index: usize) -> i32 {
        self.sky[index % STRIDE[1] as usize]
    }

    /// Only sky above this place, as far as is known. Beside the copy the nearest column in it answers.
    pub(super) fn under_sky(&self, at: [i32; 3]) -> bool {
        let [x, z] = [0, 2].map(|i| at[i].saturating_sub(self.origin[i]).clamp(0, SIZE[i] - 1));
        at[1] >= self.sky[(x + z * SIZE[0]) as usize]
    }
}

/// The number of a block in a copy with this lowest corner.
pub(super) fn index(origin: [i32; 3], at: [i32; 3]) -> Option<usize> {
    let at: [i32; 3] = std::array::from_fn(|i| at[i].wrapping_sub(origin[i]));
    (0..3).all(|i| (0..SIZE[i]).contains(&at[i])).then(|| (at[0] + at[1] * STRIDE[1] + at[2] * STRIDE[2]) as usize)
}

/// Which bricks around the ear are read already. Whoever reads the blocks keeps one next to the copy.
pub struct Window {
    /// The brick in the lowest corner; `None` before the first [`Self::follow`].
    corner: Option<[i32; 3]>,
    read: [bool; COUNT],
    /// All bricks counted from the corner, the nearest to the middle first.
    order: Vec<[i32; 3]>,
    /// Counts the calls of [`Self::again`].
    again: usize,
}

impl Default for Window {
    fn default() -> Self {
        let mut order: Vec<[i32; 3]> = (0..COUNT as i32)
            .map(|i| [i % BRICKS[0], i / (BRICKS[0] * BRICKS[2]), i / BRICKS[0] % BRICKS[2]])
            .collect();
        order.sort_by_key(|at| (0..3).map(|i| (2 * at[i] + 1 - BRICKS[i]).pow(2)).sum::<i32>());
        Self { corner: None, read: [false; COUNT], order, again: 0 }
    }
}

impl Window {
    /// Keeps the ear near the middle. Answers the lowest block when the window moved.
    pub fn follow(&mut self, ear: [f64; 3]) -> Option<[i32; 3]> {
        // Three quarters of a brick of play, so that pacing about on an edge reads nothing anew.
        const PLAY: f64 = 0.75;
        let middle = ear.map(|v| v / f64::from(BRICK));
        let held = |corner: &[i32; 3]| {
            (0..3).all(|i| (middle[i] - f64::from(corner[i]) - f64::from(BRICKS[i] / 2)).abs() <= PLAY)
        };
        if self.corner.as_ref().is_some_and(held) {
            return None;
        }
        let corner: [i32; 3] = std::array::from_fn(|i| (middle[i].round() as i32).saturating_sub(BRICKS[i] / 2));
        let old = std::mem::replace(&mut self.read, [false; COUNT]);
        if let Some(was) = self.corner {
            for at in &self.order {
                let before = std::array::from_fn(|i| at[i].saturating_add(corner[i]).saturating_sub(was[i]));
                self.read[slot(*at).unwrap_or(0)] = slot(before).is_some_and(|i| old[i]);
            }
        }
        self.corner = Some(corner);
        Some(corner.map(|v| v.saturating_mul(BRICK)))
    }

    /// The bricks that are still to be read, the nearest first.
    pub fn unread(&self) -> impl Iterator<Item = [i32; 3]> + '_ {
        let corner = self.corner;
        self.order
            .iter()
            .filter(|at| slot(**at).is_some_and(|i| !self.read[i]))
            .filter_map(move |at| corner.map(|corner| std::array::from_fn(|i| corner[i] + at[i])))
    }

    pub fn done(&mut self, brick: [i32; 3]) {
        let Some(corner) = self.corner else { return };
        if let Some(i) = slot(std::array::from_fn(|i| brick[i].saturating_sub(corner[i]))) {
            self.read[i] = true;
        }
    }

    /// One brick after the other, over and over, for changes that nobody reported. The near ones come up more often.
    pub fn again(&mut self) -> Option<[i32; 3]> {
        const NEAR: usize = 32;
        self.again = (self.again + 1) % (4 * COUNT);
        let at = self.order[if self.again % 4 == 0 { self.again / 4 } else { self.again % NEAR }];
        self.corner.map(|corner| std::array::from_fn(|i| corner[i] + at[i]))
    }
}

/// The number of a brick, counted from the corner.
fn slot(at: [i32; 3]) -> Option<usize> {
    (0..3).all(|i| (0..BRICKS[i]).contains(&at[i])).then(|| ((at[1] * BRICKS[2] + at[2]) * BRICKS[0] + at[0]) as usize)
}

/// Goes from block to block along a straight line, starting in the block it stands in.
pub(super) struct Walk {
    at: [i32; 3],
    step: [i32; 3],
    /// How far along the line the next border of each axis lies, and how far apart they are.
    next: [f32; 3],
    each: [f32; 3],
    index: i32,
    /// How far along the line the current block begins, and through which side it was entered.
    pub(super) t: f32,
    pub(super) axis: usize,
}

impl Walk {
    /// `from` counts from the lowest corner of the grid and must lie inside; `way` has length one.
    pub(super) fn new(from: [f32; 3], way: [f32; 3]) -> Self {
        let at: [i32; 3] = std::array::from_fn(|i| (from[i].floor() as i32).clamp(0, SIZE[i] - 1));
        let each = way.map(|v| if v.abs() < 1e-9 { 1e9 } else { 1.0 / v.abs() });
        let next = std::array::from_fn(|i| {
            let inside = from[i] - at[i] as f32;
            each[i] * if way[i] > 0.0 { 1.0 - inside } else { inside }
        });
        let index = (0..3).map(|i| at[i] * STRIDE[i]).sum();
        Self { at, step: way.map(|v| if v > 0.0 { 1 } else { -1 }), next, each, index, t: 0.0, axis: 0 }
    }

    /// How far along the line the current block ends.
    pub(super) fn end(&self) -> f32 {
        self.next[0].min(self.next[1]).min(self.next[2])
    }

    /// The index of the next block, `None` when the line leaves the grid.
    pub(super) fn advance(&mut self) -> Option<usize> {
        let [x, y, z] = self.next;
        let axis = if x < y {
            if x < z { 0 } else { 2 }
        } else if y < z {
            1
        } else {
            2
        };
        self.axis = axis;
        self.t = self.next[axis];
        self.next[axis] += self.each[axis];
        self.at[axis] += self.step[axis];
        self.index += self.step[axis] * STRIDE[axis];
        (0..SIZE[axis]).contains(&self.at[axis]).then_some(self.index as usize)
    }

    /// The block it stands in or just stepped into, counted from the corner of the grid.
    pub(super) fn at(&self) -> [i32; 3] {
        self.at
    }

    pub(super) fn step(&self) -> [i32; 3] {
        self.step
    }
}
