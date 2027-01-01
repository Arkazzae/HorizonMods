//! A map of the currents around the camera, for the shaders. Water that fills its bed looks still to the game, so nothing
//! in the meshes tells which way a stream runs.
use super::guests;
use super::world::{self, Later, Patch};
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

/// The words of a chunk, None without water.
pub(super) type Tile = Option<Box<[u32; 256]>>;
/// The world of somebody else.
const GUEST: u64 = u64::MAX;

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

pub(super) fn tile(patch: Option<&Patch>) -> Tile {
    let patch = patch?;
    let tile = Box::new(std::array::from_fn(|i| word(patch, i as i32 & 15, i as i32 >> 4)));
    tile.iter().any(|&word| word != 0).then_some(tile)
}

fn found(at: [i32; 2], guest: bool) -> Result<Tile, Later> {
    if guest { guests::heard(at).ok_or(Later) } else { world::ready(at[0], at[1]).map(|patch| tile(patch.as_deref())) }
}

/// The current at a place as a guest knows it, if its water is at this height.
pub(super) fn heard_flow(x: i32, y: i32, z: i32) -> Option<[f32; 2]> {
    let word = guests::heard([x >> 4, z >> 4])??[((z & 15) << 4 | x & 15) as usize];
    let level = (word >> 24) as i32 + LOWEST;
    let way = |byte: u32| f32::from(byte as u8 as i8) / 127. * FASTEST;
    (word != 0 && (level - 6..=level + 1).contains(&y)).then(|| [way(word), way(word >> 8)])
}

impl Map {
    /// Takes up to `most` chunks into the map, the nearest first. True if anything in it has changed.
    pub fn step(&mut self, center: [i32; 2], most: usize) -> bool {
        let guest = world::id() == 0 && guests::is_guest();
        let world = if guest { GUEST } else { world::id() };
        let mut changed = self.world != world || self.center != center;
        if self.world != world {
            self.tiles.clear();
        }
        (self.world, self.center) = (world, center);
        if world == 0 {
            return changed;
        }
        if guest && changed {
            guests::leave_behind(center);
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
            // A plan that is still being made brings its chunks later, and so does a slow server.
            let Ok(tile) = found(at, guest) else { continue };
            changed |= tile.is_some();
            self.tiles.insert(at, tile);
        }
        changed
    }

    fn corner(&self) -> [i32; 2] {
        self.center.map(|c| c - CHUNKS / 2)
    }

    /// The whole map. `coast` has the words of a chunk by the sea, which fill what no stream takes.
    pub fn words<'a>(&self, coast: impl Fn([i32; 2]) -> Option<&'a [u32; 256]>) -> Vec<u32> {
        let mut words = vec![0; WORDS];
        let corner = self.corner();
        words[..3].copy_from_slice(&[(corner[0] * 16) as u32, (corner[1] * 16) as u32, SIDE as u32]);
        for i in 0..CHUNKS * CHUNKS {
            let [x, z] = [i % CHUNKS, i / CHUNKS];
            let at = [corner[0] + x, corner[1] + z];
            let (stream, coast) = (self.tiles.get(&at).and_then(Option::as_deref), coast(at));
            if stream.is_none() && coast.is_none() {
                continue;
            }
            for k in 0..256 {
                let word = stream.map_or(0, |tile| tile[k]);
                let start = HEAD + ((z * 16 + k as i32 / 16) * SIDE + x * 16) as usize;
                words[start + k % 16] = if word == 0 { coast.map_or(0, |tile| tile[k]) } else { word };
            }
        }
        words
    }
}
