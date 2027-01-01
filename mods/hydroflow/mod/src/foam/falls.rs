//! Falling water around the player. A fall of a river, one that a player built and one in a cave are all found the same
//! way: a few columns are looked at in every tick, so that all of them have had their turn after some seconds.
use std::collections::BTreeMap;

/// Columns this far from the player are looked at, and this many blocks above and below.
pub const FAR: i32 = 28;
const TALL: i32 = 24;
/// Columns in a tick.
const LOOKS: usize = 72;
/// A lower step is rapids, and the current shows those.
const LEAST: i32 = 2;
/// The highest fall that is measured.
const MOST: i32 = 48;
/// Feet with less than this between them belong to one fall.
const NEAR: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Falling,
    Water,
    Solid,
    Air,
}

pub const SIDES: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// The lowest block of falling water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    /// Blocks the water has fallen.
    pub drop: i32,
    /// On which of the four `SIDES` foam can spread.
    pub open: [bool; 4],
    /// It lands in water and not on a rock.
    pub pool: bool,
}

/// The fall that a block of falling water belongs to.
pub fn foot(see: &dyn Fn([i32; 3]) -> Cell, [x, y, z]: [i32; 3]) -> Option<(i32, Foot)> {
    let falls = |y| see([x, y, z]) == Cell::Falling;
    let low = (0..MOST).map(|down| y - down).take_while(|&y| falls(y)).last()?;
    let drop = (low..low + MOST).take_while(|&y| falls(y)).count() as i32;
    let under = see([x, low - 1, z]);
    if drop < LEAST || under == Cell::Air {
        return None;
    }
    let open = SIDES.map(|[a, b]| !matches!(see([x + a, low, z + b]), Cell::Falling | Cell::Solid));
    Some((low, Foot { drop, open, pool: under == Cell::Water }))
}

/// One fall as the ear hears it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    /// The middle of its feet.
    pub at: [f64; 3],
    pub wide: usize,
    pub drop: i32,
}

impl Group {
    /// How much water comes down here, 0 for a trickle and 1 for a great fall.
    pub fn force(&self) -> f64 {
        let (wide, drop) = (self.wide as f64, f64::from(self.drop));
        super::ease(0.6, 5.2, (wide * drop).ln())
    }
}

#[derive(Default)]
pub struct Falls {
    /// By column, and there from the lowest up.
    feet: BTreeMap<[i32; 2], Vec<(i32, Foot)>>,
    next: usize,
}

impl Falls {
    pub const fn new() -> Self {
        Self { feet: BTreeMap::new(), next: 0 }
    }

    /// Looks at some more columns around the player. Most of what it meets is no water, so that question comes first.
    pub fn sweep(&mut self, falls: &dyn Fn([i32; 3]) -> bool, see: &dyn Fn([i32; 3]) -> Cell, [x, y, z]: [i32; 3]) {
        let side = FAR as usize * 2 + 1;
        self.feet.retain(|at, _| (at[0] - x).abs() <= FAR && (at[1] - z).abs() <= FAR);
        for _ in 0..LOOKS {
            // The stride shares no factor with the number of columns, so each has its turn and neighbours are apart.
            self.next = (self.next + 1237) % (side * side);
            let at = [x - FAR + (self.next % side) as i32, z - FAR + (self.next / side) as i32];
            self.look(falls, see, at, y);
        }
    }

    fn look(&mut self, falls: &dyn Fn([i32; 3]) -> bool, see: &dyn Fn([i32; 3]) -> Cell, at: [i32; 2], middle: i32) {
        let mut found: Vec<(i32, Foot)> = Vec::new();
        let mut y = middle + TALL;
        while y >= middle - TALL {
            if falls([at[0], y, at[1]]) {
                if let Some((low, foot)) = foot(see, [at[0], y, at[1]]) {
                    found.push((low, foot));
                    y = low;
                } else {
                    y -= 1;
                }
            }
            // The lowest fall that counts is two blocks high.
            y -= LEAST;
        }
        if found.is_empty() {
            self.feet.remove(&at);
        } else {
            self.feet.insert(at, found);
        }
    }

    /// Looks again at every foot, so that the foam ends with its water.
    pub fn check(&mut self, see: &dyn Fn([i32; 3]) -> Cell) {
        self.feet.retain(|at, feet| {
            *feet = feet.iter().filter_map(|&(y, _)| foot(see, [at[0], y, at[1]])).collect();
            !feet.is_empty()
        });
    }

    pub fn feet(&self) -> impl Iterator<Item = ([i32; 3], &Foot)> {
        self.feet.iter().flat_map(|(at, feet)| feet.iter().map(|(y, foot)| ([at[0], *y, at[1]], foot)))
    }

    pub fn groups(&self) -> Vec<Group> {
        let mut left: Vec<([i32; 3], i32)> = self.feet().map(|(at, foot)| (at, foot.drop)).collect();
        let mut groups = Vec::new();
        while let Some(first) = left.pop() {
            let mut whole = vec![first];
            let mut i = 0;
            while i < whole.len() {
                let near = whole[i].0;
                left.retain(|&one| {
                    let apart = (0..3).map(|k| (one.0[k] - near[k]).abs()).max().unwrap_or(0);
                    if apart < NEAR {
                        whole.push(one);
                    }
                    apart >= NEAR
                });
                i += 1;
            }
            let wide = whole.len();
            let middle = |k: usize| whole.iter().map(|(at, _)| f64::from(at[k]) + 0.5).sum::<f64>() / wide as f64;
            let drop = whole.iter().map(|(_, drop)| *drop).max().unwrap_or(0);
            groups.push(Group { at: [middle(0), middle(1), middle(2)], wide, drop });
        }
        groups
    }

    pub fn clear(&mut self) {
        self.feet.clear();
    }
}
