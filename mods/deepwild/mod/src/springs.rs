//! Hot Springs: a structure under snowy land with a chimney that is open to the sky.
//! `layout` draws the cave from a seed and this file finds a place for it. `plants` keeps its plants alive, `bath` is what
//! hot water does to whoever or whatever lies in it, and `geyser` throws them out.
mod bath;
mod geyser;
mod layout;
mod plants;
mod plan;
pub mod springback;
mod steam;

use crate::{
    Pos,
    ground::{Old, old},
};
use crate::place::Version;
use plan::Plan;
use layout::{Heat, Layout, Part, RISE, SIDES, SPRING, Tile};
use mod_api::*;
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    sync::{Arc, Mutex, OnceLock},
};

pub use bath::{bathe, fill, finish};
pub use geyser::soft_landing;
pub use plants::animate;
pub use steam::providers;
pub const ID: &str = "deepwild:hot_springs";
/// Marks the pieces near the surface, which keep the biome of the land.
pub const OUTSIDE: &str = "Outside";
/// The caves with their own biome end here, the rest is chimney and tunnel.
const INSIDE: i32 = 28;
/// How far the ground lies above the bottom of the cave.
const DEPTH: Range<i32> = 40..52;
/// Rock over the tunnel before it reaches the surface.
const COVER: i32 = 5;

type Keys = Arc<BTreeMap<&'static str, BlockKey>>;
type State = (&'static str, &'static [(&'static str, &'static str)]);

pub fn register(r: &mut dyn Registrar) {
    plants::register(r);
    geyser::register(r);
    steam::register(r);
    let names = Tile::every().map(|tile| block(tile).0).chain(["minecraft:cave_air", "minecraft:deepslate"]);
    let keys = names.map(|name| (name, r.block_key(name))).collect();
    r.register_structure_type("hot_springs", Springs(Arc::new(keys)));
}

pub fn clear() {
    bath::clear();
    geyser::clear();
}

fn block(tile: Tile) -> State {
    const WET: &[(&str, &str)] = &[("waterlogged", "true")];
    match tile {
        Tile::Shell | Tile::Rock => ("minecraft:stone", &[]),
        Tile::Air => ("minecraft:air", &[]),
        Tile::Water => ("minecraft:water", &[]),
        Tile::Boil => ("minecraft:bubble_column", &[("drag", "false")]),
        Tile::Soul => ("minecraft:soul_sand", &[]),
        Tile::Geyser => (geyser::ID, &[]),
        Tile::Magma => ("minecraft:magma_block", &[]),
        Tile::Travertine => ("deepwild:travertine", &[]),
        // Its properties are added by `state`.
        Tile::Rim { .. } => ("deepwild:travertine_rim", &[]),
        Tile::Mat(Heat::Rust) => ("deepwild:rust_mat", &[]),
        Tile::Mat(Heat::Ochre) => ("deepwild:ochre_mat", &[]),
        Tile::Mat(Heat::Algae) => ("deepwild:algae_mat", &[]),
        Tile::Mat(Heat::Scalding) => ("deepwild:sinter", &[]),
        Tile::Film(Heat::Rust) => ("deepwild:rust_film", WET),
        Tile::Film(Heat::Ochre) => ("deepwild:ochre_film", WET),
        Tile::Film(Heat::Algae) => ("deepwild:algae_film", WET),
        Tile::Film(Heat::Scalding) => ("deepwild:azure_film", WET),
        Tile::Lily => ("deepwild:snowmelt_lily", WET),
        // Its properties are added by `state`.
        Tile::Horsetail { .. } => (plants::HORSETAIL, &[]),
        Tile::Embercup => ("deepwild:embercup", &[]),
        // Its properties are added by `state`.
        Tile::Pointed { .. } => ("deepwild:pointed_travertine", &[]),
        Tile::Snow => ("minecraft:snow_block", &[]),
    }
}

/// Where one spring lies and what it looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    seed: i64,
    version: Version,
    origin: Pos,
    /// Bits: swap x and z, mirror x, mirror z.
    turn: u8,
    /// The ground at the chimney and at the exit, above the origin.
    rise: i32,
    exit: i32,
}

impl Place {
    fn flat(self, [x, z]: [i32; 2]) -> [i32; 2] {
        let [x, z] = [(x, 2), (z, 4)].map(|(v, bit)| if self.turn & bit == 0 { v } else { -v });
        if self.turn & 1 == 0 { [x, z] } else { [z, x] }
    }
    fn world(self, [x, y, z]: Pos) -> Pos {
        let [x, z] = self.flat([x, z]);
        [self.origin[0] + x, self.origin[1] + y, self.origin[2] + z]
    }
    fn local(self, pos: Pos) -> Pos {
        let [x, y, z] = std::array::from_fn(|i| pos[i] - self.origin[i]);
        let (x, z) = if self.turn & 1 == 0 { (x, z) } else { (z, x) };
        let [x, z] = [(x, 2), (z, 4)].map(|(v, bit)| if self.turn & bit == 0 { v } else { -v });
        [x, y, z]
    }
    fn layout(self) -> Layout {
        Layout::build(self.seed as u64, self.rise, self.exit, self.version)
    }
}

/// A spring covers some thirty chunks, which are placed one by one on several threads.
fn layout(place: Place) -> Arc<OnceLock<Layout>> {
    type Kept = Vec<(Place, Arc<OnceLock<Layout>>)>;
    static KEPT: Mutex<Kept> = Mutex::new(Vec::new());
    let mut kept = KEPT.lock().unwrap();
    if let Some(at) = kept.iter().position(|(p, _)| *p == place) {
        return kept[at].1.clone();
    }
    if kept.len() == 4 {
        kept.remove(0);
    }
    kept.push((place, Arc::default()));
    kept[kept.len() - 1].1.clone()
}

struct Springs(Keys);

impl StructureType for Springs {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let chunk = context.chunk();
        let place = crate::ocean::is_far(context.seed(), chunk.x * 16 + 8, chunk.z * 16 + 8, 90).then(|| search(context))??;
        let layout = layout(place);
        let layout = layout.get_or_init(|| place.layout());
        // Pieces of one chunk each, so that their boxes follow the outline of the cave.
        let mut boxes = BTreeMap::<([i32; 2], bool), BoundingBox>::new();
        for ([x, z], [low, high]) in layout.outline() {
            for (outside, from, to) in [(false, low, high.min(INSIDE - 1)), (true, low.max(INSIDE), high)] {
                if from > to {
                    continue;
                }
                let corner = place.world([x, from, z]);
                let column = BoundingBox::new(corner, place.world([x, to, z]));
                boxes
                    .entry(([corner[0] >> 4, corner[2] >> 4], outside))
                    .and_modify(|b| b.encapsulate(&column))
                    .or_insert(column);
            }
        }
        let pieces = boxes.into_iter().map(|((_, outside), bounds)| {
            Arc::new(Piece { place, bounds, outside, keys: self.0.clone() }) as _
        });
        Some(FoundStructure {
            position: place.world([SPRING[0], place.rise, SPRING[1]]),
            pieces: pieces.collect(),
        })
    }

    fn load_piece(
        &self,
        _: &dyn BlockMetadata,
        tag: &Compound,
    ) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let numbers = |key: &str| match tag.get(&key.into()) {
            Some(Tag::IntArray(numbers)) => Ok(numbers.as_slice()),
            _ => Err(StructureError(format!("a hot spring has no {key}"))),
        };
        let Some(Tag::Long(seed)) = tag.get(&"Seed".into()) else {
            return Err(StructureError("a hot spring has no seed".into()));
        };
        let (&[x, y, z, turn, rise, exit], &[a, b, c, d, e, f]) = (numbers("Place")?, numbers("BB")?)
        else {
            return Err(StructureError("a hot spring has no place".into()));
        };
        if !(0..8).contains(&turn) || !RISE.contains(&rise) || !RISE.contains(&exit) {
            return Err(StructureError("the place of a hot spring is out of range".into()));
        }
        Ok(Arc::new(Piece {
            place: Place { version: Version::read(tag), seed: *seed, origin: [x, y, z], turn: turn as u8, rise, exit },
            bounds: BoundingBox::new([a, b, c], [d, e, f]),
            outside: tag.get(&OUTSIDE.into()).is_some(),
            keys: self.0.clone(),
        }))
    }
}

/// Looks for dry, fairly level ground with room below it.
fn search(context: &mut dyn GenerationContext) -> Option<Place> {
    let chunk = context.chunk();
    let seed = context.random().next_long();
    let plan = Plan::new(seed as u64, Version::Current);
    let depth = DEPTH.start + context.random().next_int_bound(DEPTH.end - DEPTH.start);
    let turn = context.random().next_int_bound(8);
    let middle = [chunk.x * 16 + 8, chunk.z * 16 + 8];
    let ground = dry(context, middle)?;
    if !context.column_has_valid_biome(middle[0], middle[1], ground, ground) {
        return None;
    }
    (0..8).map(|i| ((turn + i) % 8) as u8).find_map(|turn| {
        let mut place = Place { version: Version::Current, seed, origin: [0, ground - depth, 0], turn, rise: depth, exit: depth };
        let [x, z] = place.flat(SPRING);
        place.origin = [middle[0] - x, ground - depth, middle[1] - z];
        if place.origin[1] < context.min_y() + 6 {
            return None;
        }
        let at = |[x, z]: [i32; 2]| {
            let [x, _, z] = place.world([x, 0, z]);
            [x, z]
        };
        let exit = dry(context, at(plan.exit()))? - place.origin[1];
        if !RISE.contains(&exit) {
            return None;
        }
        let covered = Layout::tunnel(&plan, exit).into_iter().all(|[x, y, z]| {
            let [x, z] = at([x, z]);
            context.base_height(x, z, HeightmapType::OceanFloorWg) >= place.origin[1] + y + COVER
        });
        covered.then_some(Place { exit, ..place })
    })
}

/// The first free block above the ground, unless there is water on it.
fn dry(context: &mut dyn GenerationContext, [x, z]: [i32; 2]) -> Option<i32> {
    let ground = context.base_height(x, z, HeightmapType::OceanFloorWg);
    (context.base_height(x, z, HeightmapType::WorldSurfaceWg) == ground).then_some(ground)
}

#[derive(Debug)]
struct Piece {
    place: Place,
    bounds: BoundingBox,
    outside: bool,
    keys: Keys,
}

impl Piece {
    fn state(&self, context: &dyn PieceContext, tile: Tile) -> BlockState {
        let (name, properties) = block(tile);
        if let Tile::Pointed { up, part } = tile {
            let way = if up { "up" } else { "down" };
            let part = match part {
                Part::Base => "base",
                Part::Middle => "middle",
                Part::Frustum => "frustum",
                Part::Tip => "tip",
            };
            return context.state_with(self.keys[name], &[("vertical_direction", way), ("thickness", part)]);
        }
        if let Tile::Horsetail { above, below } = tile {
            let [above, below] = [above, below].map(|v| if v { "true" } else { "false" });
            return context.state_with(self.keys[name], &[("above", above), ("below", below)]);
        }
        let Tile::Rim { sides, wet } = tile else {
            return context.state_with(self.keys[name], properties);
        };
        // The open sides turn with the cave.
        let mut properties = vec![("wet", if wet { "true" } else { "false" })];
        for (name, side) in ["north", "east", "south", "west"].into_iter().zip(SIDES) {
            let open = (0..4).any(|i| sides >> i & 1 == 1 && self.place.flat(SIDES[i]) == side);
            properties.push((name, if open { "true" } else { "false" }));
        }
        context.state_with(self.keys[name], &properties)
    }
}

impl StructurePiece for Piece {
    fn bounding_box(&self) -> BoundingBox {
        self.bounds
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let layout = layout(self.place);
        let layout = layout.get_or_init(|| self.place.layout());
        let mut states = HashMap::new();
        let mut olds = HashMap::new();
        let [cave_air, deepslate] =
            ["minecraft:cave_air", "minecraft:deepslate"].map(|name| context.state(self.keys[name]));
        let (clip, own) = (context.chunk_box(), self.bounds);
        let range = |i: usize| clip.min[i].max(own.min[i])..=clip.max[i].min(own.max[i]);
        for x in range(0) {
            for z in range(2) {
                for y in range(1) {
                    let pos = [x, y, z];
                    let local = self.place.local(pos);
                    let Some(tile) = layout.tile(local) else { continue };
                    let Some(state) = context.block(pos) else { continue };
                    let old = *olds.entry(state).or_insert_with(|| old(context, state));
                    let stays = match tile {
                        Tile::Shell => !matches!(old, Old::Fluid | Old::Heap),
                        Tile::Rock => matches!(old, Old::Rock | Old::Built),
                        _ => old == Old::Built,
                    };
                    if stays {
                        continue;
                    }
                    let state = match tile {
                        Tile::Air if !self.outside => cave_air,
                        Tile::Shell | Tile::Rock if y < 0 => deepslate,
                        _ => *states.entry(tile).or_insert_with(|| self.state(context, tile)),
                    };
                    context.set_block(pos, state);
                    if tile == Tile::Geyser {
                        context.block_entity(pos, geyser::saved());
                    }
                }
            }
        }
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        let Place { seed, version, origin: [x, y, z], turn, rise, exit } = self.place;
        version.save(tag);
        tag.insert("Seed".into(), Tag::Long(seed));
        tag.insert("Place".into(), Tag::IntArray(vec![x, y, z, i32::from(turn), rise, exit]));
        if self.outside {
            tag.insert(OUTSIDE.into(), Tag::Byte(1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_turn_there_and_back() {
        for turn in 0..8 {
            let place = Place { version: Version::Current, seed: 1, origin: [100, -20, -300], turn, rise: 44, exit: 44 };
            for pos in [[0, 0, 0], [SPRING[0], 9, SPRING[1]], [63, 40, 5]] {
                assert_eq!(place.local(place.world(pos)), pos);
            }
        }
    }

    #[test]
    fn a_spring_stays_near_its_start() {
        // The game looks for the starts of a chunk within eight chunks.
        for turn in 0..8 {
            let mut place = Place { version: Version::Current, seed: 1, origin: [0; 3], turn, rise: 44, exit: 44 };
            let [x, z] = place.flat(SPRING);
            place.origin = [8 - x, 0, 8 - z];
            for ([x, z], _) in place.layout().outline() {
                let [x, _, z] = place.world([x, 0, z]);
                assert!((x >> 4).abs().max((z >> 4).abs()) <= 8, "{x} {z}");
            }
        }
    }
}
