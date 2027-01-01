//! A map of the currents around the camera, for the shaders. Water that fills its bed looks still to the game, so nothing
//! in the meshes tells which way a stream runs.
use super::world::{self, Patch};
use std::collections::HashMap;

/// Blocks along the side of the map.
pub const SIDE: i32 = 256;
const CHUNKS: i32 = SIDE / 16;
/// The corner of the map and its side come first.
const HEAD: usize = 4;
pub const WORDS: usize = HEAD + (SIDE * SIDE) as usize;
/// Level a stream can have at least.
const LOWEST: i32 = 62;
/// Fastest current that fits into a byte.
const FASTEST: f32 = 2.5;

type Tile = Option<Box<[u32; 256]>>;

#[derive(Default)]
pub struct Map {
    world: u64,
    center: [i32; 2],
    tiles: HashMap<[i32; 2], Tile>,
}

fn word(patch: &Patch, x: i32, z: i32) -> u32 {
    let Some((shape, level)) = patch.at(x, z).and_then(|shape| Some((shape, shape.water?))) else { return 0 };
    let way = shape.flow.map(|v| u32::from((v / FASTEST * 127.).clamp(-127., 127.).round() as i8 as u8));
    let shore = (-shape.shore * 8.).clamp(1., 255.) as u32;
    way[0] | way[1] << 8 | shore << 16 | ((level - LOWEST).clamp(0, 255) as u32) << 24
}

impl Map {
    /// Takes up to `most` chunks into the map, the nearest first. True if anything in it has changed.
    pub fn step(&mut self, center: [i32; 2], most: usize) -> bool {
        let world = world::id();
        let mut changed = self.world != world || self.center != center;
        if self.world != world {
            self.tiles.clear();
        }
        (self.world, self.center) = (world, center);
        if world == 0 {
            return changed;
        }
        let far = |[x, z]: [i32; 2]| (x - center[0]).abs().max((z - center[1]).abs());
        self.tiles.retain(|&at, _| far(at) <= CHUNKS);
        let corner = self.corner();
        let mut missing: Vec<[i32; 2]> = (0..CHUNKS * CHUNKS)
            .map(|i| [corner[0] + i % CHUNKS, corner[1] + i / CHUNKS])
            .filter(|at| !self.tiles.contains_key(at))
            .collect();
        missing.sort_unstable_by_key(|&at| far(at));
        for at in missing.into_iter().take(most) {
            // A plan that is still being made brings its chunks later.
            let Ok(patch) = world::ready(at[0], at[1]) else { continue };
            let tile = patch.map(|patch| Box::new(std::array::from_fn(|i| word(&patch, i as i32 & 15, i as i32 >> 4))));
            changed |= tile.is_some();
            self.tiles.insert(at, tile);
        }
        changed
    }

    fn corner(&self) -> [i32; 2] {
        self.center.map(|c| c - CHUNKS / 2)
    }

    pub fn words(&self) -> Vec<u32> {
        let mut words = vec![0; WORDS];
        if self.world == 0 {
            return words;
        }
        let corner = self.corner();
        words[..3].copy_from_slice(&[(corner[0] * 16) as u32, (corner[1] * 16) as u32, SIDE as u32]);
        for (&[x, z], tile) in &self.tiles {
            let [x, z] = [x - corner[0], z - corner[1]];
            let (Some(tile), true) = (tile, (0..CHUNKS).contains(&x) && (0..CHUNKS).contains(&z)) else { continue };
            for (row, line) in tile.chunks_exact(16).enumerate() {
                let start = HEAD + ((z * 16 + row as i32) * SIDE + x * 16) as usize;
                words[start..start + 16].copy_from_slice(line);
            }
        }
        words
    }
}
