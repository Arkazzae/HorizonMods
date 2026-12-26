//! Riding on blocks: reads the columns around a ride and makes a smooth slope of them.

use crate::physics::terrain::{Obstacle, Surface, Terrain};
use crate::physics::tuning::blocks::{
    BODY, DROP, HEADROOM, LEDGE, SMOOTHING, STEP_UP, WALL_RADIUS, WALL_TOP,
};

/// One block as a ride meets it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Block {
    /// Top of its collision box above the block's own bottom, from 0 to 1.5. Zero when one passes through it.
    pub top: f64,
    pub surface: Surface,
}

/// The world as the glue reads it.
pub trait Blocks {
    fn block(&self, x: i32, y: i32, z: i32) -> Block;

    /// Whether the game holds this column now. What it doesn't is ridden as if the ground just went on.
    fn loaded(&self, _x: i32, _z: i32) -> bool {
        true
    }
}

impl<F: Fn(i32, i32, i32) -> Block> Blocks for F {
    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        self(x, y, z)
    }
}

/// Columns that may lie within [`SMOOTHING`], from the middle one and across.
const SMOOTHED_REACH: i32 = SMOOTHING.ceil() as i32;
const SMOOTHED: usize = 2 * SMOOTHED_REACH as usize + 1;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Column {
    /// Y of the ground, or the top of the wall.
    top: f64,
    surface: Surface,
    wall: bool,
    known: bool,
}

/// The ground around a ride, read once per tick.
#[derive(Clone, Debug)]
pub struct Patch {
    from: [i32; 2],
    side: i32,
    columns: Vec<Column>,
}

impl Patch {
    /// Reads the columns within `reach` blocks of a ride at `pos`, see [`crate::physics::Ride::reach`].
    pub fn read(blocks: &impl Blocks, pos: [f64; 3], reach: i32) -> Self {
        let side = 2 * reach + 1;
        let centre = [pos[0].floor() as i32, pos[2].floor() as i32];
        let from = [centre[0] - reach, centre[1] - reach];
        let mut columns = vec![
            Column {
                top: pos[1],
                surface: Surface::default(),
                wall: false,
                known: false
            };
            (side * side) as usize
        ];
        // Y of the nearest ground on the way from the ride to each column. A hill is a chain of small steps, a wall a big one.
        let mut near = vec![pos[1]; columns.len()];
        let index = |dx: i32, dz: i32| ((dz + reach) * side + dx + reach) as usize;
        for ring in 0..=reach {
            for dz in -ring..=ring {
                for dx in -ring..=ring {
                    if dx.abs().max(dz.abs()) != ring {
                        continue;
                    }
                    let step = near[index(dx - dx.signum(), dz - dz.signum())];
                    // smoothing lets the ride sink a little at the edge of a ledge, which it still stands on
                    let up = if ring == 0 { LEDGE } else { STEP_UP };
                    let column = read_column(blocks, centre[0] + dx, centre[1] + dz, step, up);
                    near[index(dx, dz)] = match ring {
                        // on the edge of a cliff the ride still stands at its own height, not at the bottom
                        0 => pos[1].max(if column.wall { step } else { column.top }),
                        _ if column.wall => step,
                        _ => column.top,
                    };
                    columns[index(dx, dz)] = column;
                }
            }
        }
        Self {
            from,
            side,
            columns,
        }
    }

    /// Whether the game holds the ground here. A ride waits at the edge of what it doesn't.
    pub fn known(&self, x: f64, z: f64) -> bool {
        self.column(x.floor() as i32, z.floor() as i32).known
    }

    fn column(&self, x: i32, z: i32) -> Column {
        let at = |v: i32, from: i32| (v - from).clamp(0, self.side - 1);
        self.columns[(at(z, self.from[1]) * self.side + at(x, self.from[0])) as usize]
    }
}

fn read_column(blocks: &impl Blocks, x: i32, z: i32, near: f64, step_up: f64) -> Column {
    if !blocks.loaded(x, z) {
        return Column {
            top: near,
            surface: Surface::default(),
            wall: false,
            known: false,
        };
    }
    let head = near + STEP_UP + HEADROOM;
    let highest = head.floor() as i32;
    let mut low = None;
    for y in (near.floor() as i32 - DROP..=highest).rev() {
        let block = blocks.block(x, y, z);
        if block.top <= 0.0 {
            continue;
        }
        let top = f64::from(y) + block.top;
        if top <= near + step_up {
            low = Some((top, block.surface));
            break;
        }
        // the ride would bang into this one, only water higher up is passed through
        if f64::from(y) < head && block.surface != Surface::Water {
            let mut top = top;
            for above in y + 1..=highest + WALL_TOP {
                let more = blocks.block(x, above, z).top;
                if more <= 0.0 {
                    break;
                }
                top = f64::from(above) + more;
            }
            return Column {
                top,
                surface: block.surface,
                wall: true,
                known: true,
            };
        }
    }
    let (top, surface) = low.unwrap_or((near - f64::from(DROP), Surface::Bare));
    Column {
        top,
        surface,
        wall: false,
        known: true,
    }
}

impl Terrain for Patch {
    fn height(&self, x: f64, z: f64) -> f64 {
        let (cx, cz) = (x.floor() as i32, z.floor() as i32);
        let here = self.column(cx, cz);
        let (mut sum, mut weights) = (0.0, 0.0);
        // as in `read`: ground of the nearest column on the way here. What lies beyond a cliff is no part of this slope.
        let mut near = [[here.top; SMOOTHED]; SMOOTHED];
        for ring in 0..=SMOOTHED_REACH {
            for dz in -ring..=ring {
                for dx in -ring..=ring {
                    if dx.abs().max(dz.abs()) != ring {
                        continue;
                    }
                    let at = |dx: i32, dz: i32| {
                        (
                            (dz + SMOOTHED_REACH) as usize,
                            (dx + SMOOTHED_REACH) as usize,
                        )
                    };
                    let (row, cell) = at(dx - dx.signum(), dz - dz.signum());
                    let step = near[row][cell];
                    let column = self.column(cx + dx, cz + dz);
                    let ground = !column.wall && (here.wall || (column.top - step).abs() <= LEDGE);
                    let (row, cell) = at(dx, dz);
                    near[row][cell] = if ground { column.top } else { step };
                    let (ox, oz) = (f64::from(cx + dx) + 0.5 - x, f64::from(cz + dz) + 0.5 - z);
                    let k = 1.0 - (ox * ox + oz * oz) / (SMOOTHING * SMOOTHING);
                    if k > 0.0 && ground {
                        sum += column.top * k * k;
                        weights += k * k;
                    }
                }
            }
        }
        // walls all around: the ride stands on whatever it stood on
        if weights > 0.0 {
            sum / weights
        } else {
            here.top
        }
    }

    fn surface(&self, x: f64, z: f64) -> Surface {
        self.column(x.floor() as i32, z.floor() as i32).surface
    }

    fn floor(&self, x: f64, z: f64) -> f64 {
        // a body that only touches a block's side doesn't stand on it
        let half = BODY - 1e-4;
        let cells = |v: f64| (v - half).floor() as i32..=(v + half).floor() as i32;
        let mut top = f64::NEG_INFINITY;
        for i in cells(x) {
            for j in cells(z) {
                let column = self.column(i, j);
                if !column.wall {
                    top = top.max(column.top);
                }
            }
        }
        if top.is_finite() {
            top
        } else {
            self.height(x, z)
        }
    }

    fn obstacles(&self, x: f64, z: f64, reach: f64, visit: &mut dyn FnMut(Obstacle)) {
        for (i, column) in self.columns.iter().enumerate().filter(|(_, c)| c.wall) {
            let i = i as i32;
            let at = [self.from[0] + i % self.side, self.from[1] + i / self.side]
                .map(|v| f64::from(v) + 0.5);
            if (at[0] - x).abs() <= reach && (at[1] - z).abs() <= reach {
                visit(Obstacle {
                    x: at[0],
                    z: at[1],
                    radius: WALL_RADIUS,
                    top: column.top,
                });
            }
        }
    }
}
