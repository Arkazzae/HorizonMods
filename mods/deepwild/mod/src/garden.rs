//! Fern Gardens: a structure that opens inside lush caves, so it works in any world and in new chunks of old ones.
//! `layout` draws the garden from a seed, this file finds a place for it and joins it with the caves around it.
mod layout;
mod plants;
mod trees;

use crate::{
    Pos,
    ground::{Old, old},
};
use layout::{Layout, Tile};
use mod_api::*;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex, OnceLock},
};

pub const ID: &str = "deepwild:fern_gardens";
/// The middle of the garden, between its two halls.
const MIDDLE: Pos = [0, 5, 20];
/// Points that should all lie in lush caves.
const PROBES: [Pos; 11] = [
    [-1, 5, 0],
    [-1, 5, 43],
    [-28, 4, 17],
    [24, 4, 18],
    [-8, 5, -28],
    [-9, 5, 64],
    [2, 4, 22],
    [-12, 5, -12],
    [12, 5, -12],
    [-12, 5, 50],
    [12, 5, 38],
];
const ENOUGH: usize = 7;
/// Rock that has to stay between the garden and the open sky.
const COVER: i32 = 8;

type Keys = Arc<BTreeMap<&'static str, BlockKey>>;
type State = (&'static str, &'static [(&'static str, &'static str)]);

pub fn register(r: &mut dyn Registrar) {
    plants::register(r);
    let keys = Tile::every()
        .map(|tile| block(tile).0)
        .map(|name| (name, r.block_key(name)));
    let gardens = Gardens(Arc::new(keys.collect()));
    r.register_structure_type("fern_gardens", gardens);
}

fn block(tile: Tile) -> State {
    match tile {
        Tile::Air => ("minecraft:cave_air", &[]),
        Tile::Stone => ("minecraft:stone", &[]),
        Tile::Deepslate => ("minecraft:deepslate", &[]),
        Tile::Tuff => ("minecraft:tuff", &[]),
        Tile::Cobble => ("minecraft:mossy_cobblestone", &[]),
        Tile::Moss => ("minecraft:moss_block", &[]),
        Tile::Mud => ("minecraft:mud", &[]),
        Tile::Clay => ("minecraft:clay", &[]),
        Tile::Water => ("minecraft:water", &[]),
        Tile::Falling => ("minecraft:water", &[("level", "8")]),
        Tile::Cascade => ("minecraft:water", &[("level", "1")]),
        Tile::Fern => ("minecraft:fern", &[]),
        Tile::Grass => ("minecraft:short_grass", &[]),
        Tile::Carpet => ("minecraft:moss_carpet", &[]),
        Tile::Azalea => ("minecraft:flowering_azalea", &[]),
        Tile::LilyPad => ("minecraft:lily_pad", &[]),
        // The oldest age, so that the vines stay as they are.
        Tile::CaveVine {
            tip: true,
            lit: true,
        } => (
            "minecraft:cave_vines",
            &[("age", "25"), ("berries", "true")],
        ),
        Tile::CaveVine {
            tip: true,
            lit: false,
        } => ("minecraft:cave_vines", &[("age", "25")]),
        Tile::CaveVine {
            tip: false,
            lit: true,
        } => ("minecraft:cave_vines_plant", &[("berries", "true")]),
        Tile::CaveVine {
            tip: false,
            lit: false,
        } => ("minecraft:cave_vines_plant", &[]),
        Tile::GlowVine { tip: true } => ("deepwild:glowing_vines", &[("part", "tip")]),
        Tile::GlowVine { tip: false } => ("deepwild:glowing_vines", &[("part", "body")]),
        Tile::Strand { tip: true } => ("deepwild:willow_fronds", &[("part", "tip")]),
        Tile::Strand { tip: false } => ("deepwild:willow_fronds", &[("part", "body")]),
        Tile::Glowcaps => ("deepwild:glowcaps", &[]),
        Tile::Lamp => ("deepwild:lamp_plant", &[]),
        // Its properties are added by `state`.
        Tile::RiverFern { .. } => ("deepwild:river_fern", &[]),
        Tile::WillowLeaves => ("deepwild:willow_leaves", &[("persistent", "true")]),
        Tile::Leaves => ("minecraft:azalea_leaves", &[("persistent", "true")]),
        Tile::Flowering => (
            "minecraft:flowering_azalea_leaves",
            &[("persistent", "true")],
        ),
        Tile::Blooming => ("deepwild:blooming_azalea_leaves", &[("persistent", "true")]),
        Tile::DarkLog => ("minecraft:dark_oak_log", &[]),
        Tile::DarkWood => ("minecraft:dark_oak_wood", &[]),
        Tile::OakLog => ("minecraft:oak_log", &[]),
        Tile::OakWood => ("minecraft:oak_wood", &[]),
    }
}

/// Where one garden stands and what it looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    seed: i64,
    origin: Pos,
    /// Bits: swap x and z, mirror x, mirror z.
    turn: u8,
}

impl Place {
    /// Puts the middle of a garden at `pos`.
    fn around(pos: Pos, seed: i64, turn: u8) -> Self {
        let place = Self {
            seed,
            origin: [0; 3],
            turn,
        };
        let middle = place.world(MIDDLE);
        Self {
            origin: std::array::from_fn(|i| pos[i] - middle[i]),
            ..place
        }
    }
    fn sides(self) -> [i32; 2] {
        [2, 4].map(|bit| if self.turn & bit == 0 { 1 } else { -1 })
    }
    fn world(self, [x, y, z]: Pos) -> Pos {
        let [mirror_x, mirror_z] = self.sides();
        let (x, z) = (x * mirror_x, z * mirror_z);
        let (x, z) = if self.turn & 1 == 0 { (x, z) } else { (z, x) };
        [self.origin[0] + x, self.origin[1] + y, self.origin[2] + z]
    }
    /// Reads the place from a saved piece.
    fn read(tag: &Compound) -> Option<Self> {
        let get = |key: &str| tag.get(&key.into());
        let (Some(Tag::Long(seed)), Some(Tag::Byte(turn)), Some(Tag::IntArray(origin))) =
            (get("Seed"), get("Turn"), get("Origin"))
        else {
            return None;
        };
        Some(Self {
            seed: *seed,
            origin: origin.as_slice().try_into().ok()?,
            turn: *turn as u8,
        })
    }
    fn local(self, pos: Pos) -> Pos {
        let [x, y, z] = std::array::from_fn(|i| pos[i] - self.origin[i]);
        let (x, z) = if self.turn & 1 == 0 { (x, z) } else { (z, x) };
        let [mirror_x, mirror_z] = self.sides();
        [x * mirror_x, y, z * mirror_z]
    }
}

/// A garden covers up to seventy chunks, which are placed one by one on several threads.
fn layout(seed: i64) -> Arc<OnceLock<Layout>> {
    type Kept = Vec<(i64, Arc<OnceLock<Layout>>)>;
    static KEPT: Mutex<Kept> = Mutex::new(Vec::new());
    let mut kept = KEPT.lock().unwrap();
    if let Some(at) = kept.iter().position(|(s, _)| *s == seed) {
        return kept[at].1.clone();
    }
    if kept.len() == 4 {
        kept.remove(0);
    }
    kept.push((seed, Arc::default()));
    kept[kept.len() - 1].1.clone()
}

struct Gardens(Keys);

impl StructureType for Gardens {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let place = search(context)?;
        let layout = layout(place.seed);
        let layout = layout.get_or_init(|| Layout::new(place.seed as u64));
        // One piece for each chunk, so that their boxes follow the outline of the garden.
        let mut boxes = BTreeMap::<[i32; 2], BoundingBox>::new();
        for [x, z] in layout.outline() {
            let low = place.world([x, layout::Y.start, z]);
            let high = place.world([x, layout::Y.end - 1, z]);
            let column = BoundingBox::new(low, high);
            boxes
                .entry([low[0] >> 4, low[2] >> 4])
                .and_modify(|b| b.encapsulate(&column))
                .or_insert(column);
        }
        Some(FoundStructure {
            position: place.world(MIDDLE),
            pieces: boxes
                .into_values()
                .map(|bounds| {
                    Arc::new(Piece {
                        place,
                        bounds,
                        keys: self.0.clone(),
                    }) as _
                })
                .collect(),
        })
    }

    fn load_piece(
        &self,
        _: &dyn BlockMetadata,
        tag: &Compound,
    ) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let sides = match tag.get(&"BB".into()) {
            Some(Tag::IntArray(sides)) => sides.as_slice(),
            _ => &[],
        };
        let (Some(place), &[a, b, c, d, e, f]) = (Place::read(tag), sides) else {
            return Err(StructureError("a garden has no place".into()));
        };
        Ok(Arc::new(Piece {
            place,
            bounds: BoundingBox::new([a, b, c], [d, e, f]),
            keys: self.0.clone(),
        }))
    }
}

/// Tries a few places around the start and all ways to turn the garden.
fn search(context: &mut dyn GenerationContext) -> Option<Place> {
    let chunk = context.chunk();
    let seed = context.random().next_long();
    let mut known = HashMap::<Pos, bool>::new();
    let mut lush = |context: &mut dyn GenerationContext, pos: Pos| {
        let cell = pos.map(|n| n >> 3);
        *known.entry(cell).or_insert_with(|| {
            let [x, y, z] = cell.map(|n| n * 8 + 4);
            context.column_has_valid_biome(x, z, y, y)
        })
    };
    let mut found = Vec::new();
    for y in (context.min_y() + 11..=40).step_by(8) {
        for (dx, dz) in [0, -24, 24]
            .into_iter()
            .flat_map(|x| [0, -24, 24].map(|z| (x, z)))
        {
            let middle = [chunk.x * 16 + 8 + dx, y + MIDDLE[1], chunk.z * 16 + 8 + dz];
            if !lush(context, middle) {
                continue;
            }
            for turn in 0..8 {
                let place = Place::around(middle, seed, turn ^ (seed & 7) as u8);
                let score = PROBES
                    .iter()
                    .filter(|p| lush(context, place.world(**p)))
                    .count();
                if score >= ENOUGH {
                    found.push((score, place));
                }
            }
        }
    }
    found.sort_by_key(|(score, _)| Reverse(*score));
    found
        .into_iter()
        .map(|(_, place)| place)
        .take(12)
        .find(|place| {
            let [x, y, z] = place.world(MIDDLE);
            context.column_has_valid_biome(x, z, y, y)
                && PROBES.iter().all(|probe| {
                    let [x, _, z] = place.world(*probe);
                    let top = place.origin[1] + layout::Y.end + COVER;
                    context.base_height(x, z, HeightmapType::OceanFloorWg) > top
                })
        })
}

/// Veins and pools of the world that would stand out as patches in the green walls.
const PALE: [&str; 7] = [
    "minecraft:granite",
    "minecraft:diorite",
    "minecraft:andesite",
    "minecraft:calcite",
    "minecraft:smooth_basalt",
    "minecraft:dirt",
    "minecraft:clay",
];

/// Whether rock is deepslate here. Between y = 0 and 8 it mixes with stone, as in the world around.
fn deep([x, y, z]: Pos) -> bool {
    let mixed = [x, y, z].iter().fold(0x9e37_79b9_u32, |hash, n| {
        (hash ^ *n as u32).wrapping_mul(0x0100_0193).rotate_left(13)
    });
    y < (mixed.wrapping_mul(0x85eb_ca6b) >> 29) as i32 + 1
}

/// The rock that a tile is at this height.
fn settle(tile: Tile, pos: Pos) -> Tile {
    match tile {
        Tile::Stone if deep(pos) => Tile::Deepslate,
        other => other,
    }
}

/// Chunks beside a garden are decorated after it and spill their veins and clay over its walls and banks.
/// Paints them over in the part of a saved piece between `min` and `max`. Only for chunks nobody has been to.
pub(crate) fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, [min, max]: [Pos; 2]) {
    let spilled = PALE.map(|name| h.block_state_id(name));
    let Some(place) = Place::read(piece) else {
        return;
    };
    let layout = layout(place.seed);
    let layout = layout.get_or_init(|| Layout::new(place.seed as u64));
    for x in min[0]..max[0] {
        for z in min[2]..max[2] {
            for y in min[1]..max[1] {
                let pos = [x, y, z];
                let tile = match layout.tile(place.local(pos)) {
                    None | Some(Tile::Clay | Tile::Mud) => continue,
                    Some(tile) if tile.rock() => settle(tile, pos),
                    Some(_) => Tile::Moss,
                };
                let found = l.block_state(h, pos);
                if found.is_some()
                    && spilled.contains(&found)
                    && let Some(state) = h.block_state_id(block(tile).0)
                {
                    let _ = l.set_block(h, pos, state, BlockUpdateFlags::CLIENTS);
                }
            }
        }
    }
}

#[derive(Debug)]
struct Piece {
    place: Place,
    bounds: BoundingBox,
    keys: Keys,
}

impl Piece {
    fn state(&self, context: &dyn PieceContext, tile: Tile) -> BlockState {
        let (name, properties) = block(tile);
        if let Tile::RiverFern { part, turn } = tile {
            let turn = ["0", "1", "2", "3"][usize::from(turn)];
            return context.state_with(self.keys[name], &[("part", part), ("turn", turn)]);
        }
        context.state_with(self.keys[name], properties)
    }
}

impl StructurePiece for Piece {
    fn bounding_box(&self) -> BoundingBox {
        self.bounds
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let layout = layout(self.place.seed);
        let layout = layout.get_or_init(|| Layout::new(self.place.seed as u64));
        let mut states = HashMap::new();
        let mut olds = HashMap::new();
        let (clip, own) = (context.chunk_box(), self.bounds);
        let range = |i: usize| clip.min[i].max(own.min[i])..=clip.max[i].min(own.max[i]);
        for x in range(0) {
            for z in range(2) {
                for y in range(1) {
                    let pos = [x, y, z];
                    let local = self.place.local(pos);
                    let Some(tile) = layout.tile(local) else {
                        continue;
                    };
                    let Some(state) = context.block(pos) else {
                        continue;
                    };
                    let (old, pale) = *olds.entry(state).or_insert_with(|| {
                        let name = context.metadata().name(state.block());
                        (old(context, state), name.is_ok_and(|n| PALE.contains(&n)))
                    });
                    let stays = match old {
                        Old::Built => true,
                        Old::Rock => tile.plain() && !pale,
                        // Caves of the world open into the garden wherever its rock carries nothing.
                        Old::Air => tile == Tile::Air || layout.loose(local),
                        Old::Plant => layout.loose(local),
                        Old::Fluid | Old::Heap => false,
                    };
                    if stays {
                        continue;
                    }
                    let tile = settle(tile, pos);
                    let state = *states
                        .entry(tile)
                        .or_insert_with(|| self.state(context, tile));
                    context.set_block(pos, state);
                }
            }
        }
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        tag.insert("Seed".into(), Tag::Long(self.place.seed));
        tag.insert("Origin".into(), Tag::IntArray(self.place.origin.to_vec()));
        tag.insert("Turn".into(), Tag::Byte(self.place.turn as i8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stone_mixes_into_deepslate() {
        let share = |y| (0..400).filter(|n| deep([n % 20, y, n / 20])).count();
        assert_eq!((share(-1), share(0), share(8)), (400, 400, 0));
        assert!((1..8).all(|y| share(y).abs_diff(400 - 50 * y as usize) < 40));
    }

    #[test]
    fn places_turn_there_and_back() {
        for turn in 0..8 {
            let place = Place::around([100, -20, -300], 5, turn);
            assert_eq!(place.world(MIDDLE), [100, -20, -300]);
            for pos in PROBES {
                assert_eq!(place.local(place.world(pos)), pos);
            }
        }
    }

    #[test]
    fn a_garden_stays_near_its_start() {
        // The game looks for the starts of a chunk within eight chunks.
        for turn in 0..8 {
            let place = Place::around([24, 0, 24], 5, turn);
            for [x, z] in Layout::new(5).outline() {
                let [x, _, z] = place.world([x, 0, z]);
                assert!((x >> 4).abs().max((z >> 4).abs()) <= 8, "{x} {z}");
            }
        }
    }

    #[test]
    fn probes_lie_in_the_open() {
        let layout = Layout::new(5);
        for pos in PROBES {
            assert!(layout.tile(pos).is_some_and(|t| !t.rock()), "{pos:?}");
        }
    }
}
