//! The game's blocks as `crate::physics` reads them, on either side.

use std::{cell::RefCell, collections::HashMap};

use crate::physics::{Block, Blocks, Surface, tuning::water};
use mod_api::{BlockState, Host, LevelRef};

/// What one block state is like for a ride.
#[derive(Clone, Copy)]
struct Look {
    /// Height of its collision box.
    top: f64,
    surface: Surface,
    /// Layers of snow. The lowest has no collision box, so what is seen is one layer higher than what one stands on.
    layers: bool,
    /// Eighths of a fluid in it, up to nine for one that fills it, or zero.
    fluid: u8,
}

/// Reads one level. It remembers what each block state is like, so make a new one for every read of the ground.
pub struct Ground<'a> {
    host: &'a dyn Host,
    level: LevelRef,
    /// A height at which the level surely has blocks, to ask which chunks it holds.
    height: i32,
    known: RefCell<HashMap<BlockState, Look>>,
    loaded: RefCell<HashMap<(i32, i32), bool>>,
}

impl<'a> Ground<'a> {
    /// To read the level around a place.
    pub fn new(host: &'a dyn Host, level: LevelRef, near: [f64; 3]) -> Self {
        let height = near[1].floor() as i32;
        Self {
            host,
            level,
            height,
            known: RefCell::default(),
            loaded: RefCell::default(),
        }
    }

    fn look(&self, state: BlockState, [x, y, z]: [i32; 3]) -> Look {
        if let Some(&known) = self.known.borrow().get(&state) {
            return known;
        }
        let name = state.block().id(self.host).to_string();
        let name = name.split_once(':').map_or("", |(_, name)| name);
        let surface = if name.ends_with("ice") {
            Surface::Ice
        } else if name == "powder_snow" {
            Surface::Powder
        } else if name == "snow" || name == "snow_block" {
            Surface::Packed
        } else {
            Surface::Bare
        };
        let [x0, y0, z0] = [x, y, z].map(f64::from);
        let cell = [x0 + 0.01, y0, z0 + 0.01, x0 + 0.99, y0 + 0.99, z0 + 0.99];
        let top = if surface == Surface::Powder {
            // people sink in it, runners and wide hooves don't; a hair higher, or the driver's feet freeze in it
            1.02
        } else {
            self.level
                .collision_boxes(self.host, cell)
                .map_or(0.0, |boxes| {
                    // a fence below reaches up into this cell: it is the fence's height, not ours
                    boxes
                        .iter()
                        .filter(|b| b[1] >= y0 - 1e-6)
                        .map(|b| b[4] - y0)
                        .fold(0.0, f64::max)
                })
        };
        let fluid = self
            .level
            .fluid_state(self.host, [x, y, z])
            .filter(|f| !f.is_empty())
            .map_or(0, |f| f.amount);
        let known = Look {
            top,
            surface,
            layers: name == "snow",
            fluid,
        };
        self.known.borrow_mut().insert(state, known);
        known
    }

    fn at(&self, pos: [i32; 3]) -> Option<Look> {
        Some(self.look(self.level.block_state(self.host, pos)?, pos))
    }

    /// Y of the snow in a column near the given height, as one sees it. `None` where something else lies on top.
    pub fn snow(&self, x: f64, y: f64, z: f64) -> Option<f64> {
        let (top, surface) = self.visible_top(x.floor() as i32, y, z.floor() as i32)?;
        matches!(surface, Surface::Packed | Surface::Powder).then_some(top)
    }

    /// The visible solid surface in this column, including the top snow layer.
    pub fn visible_top(&self, x: i32, y: f64, z: i32) -> Option<(f64, Surface)> {
        let from = (y + 0.6).floor() as i32;
        for y in (from - 2..=from).rev() {
            let look = self.at([x, y, z])?;
            if look.layers {
                return Some((f64::from(y) + look.top + 0.125, look.surface));
            }
            if look.fluid > 0 {
                return None;
            }
            if look.top > 0.0 {
                return Some((f64::from(y) + look.top, look.surface));
            }
        }
        None
    }

    /// The block whose crumbs fly from under a ride at this place.
    pub fn crumbs(&self, at: [f64; 3]) -> Option<(BlockState, [i32; 3])> {
        let [x, y, z] = [at[0], at[1] + 0.05, at[2]].map(|v| v.floor() as i32);
        [y, y - 1].into_iter().find_map(|y| {
            let state = self.level.block_state(self.host, [x, y, z])?;
            let look = self.look(state, [x, y, z]);
            (look.layers || look.top > 0.0).then_some((state, [x, y, z]))
        })
    }
}

impl Blocks for Ground<'_> {
    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        let Some(look) = self.at([x, y, z]) else {
            return Block::default();
        };
        let above =
            |wanted: fn(&Look) -> bool| self.at([x, y + 1, z]).is_some_and(|look| wanted(&look));
        if look.fluid > 0 && look.top < 1.0 {
            // a ride floats at the surface; what is deeper, and water too shallow to float in, it goes through
            let height = f64::from(look.fluid) / 9.0 - water::DRAFT;
            if height > look.top && !above(|look| look.fluid > 0) {
                return Block {
                    top: height,
                    surface: Surface::Water,
                };
            }
        }
        // a single layer of snow has no collision box, nor has the snow on a stair or around a plant, but it is what the
        // runners touch
        let snowed = look.top > 0.0 && look.surface == Surface::Bare && above(|look| look.layers);
        Block {
            top: look.top,
            surface: if snowed {
                Surface::Packed
            } else {
                look.surface
            },
        }
    }

    fn loaded(&self, x: i32, z: i32) -> bool {
        let chunk = (x >> 4, z >> 4);
        *self
            .loaded
            .borrow_mut()
            .entry(chunk)
            .or_insert_with(|| self.level.is_loaded(self.host, [x, self.height, z]))
    }
}
