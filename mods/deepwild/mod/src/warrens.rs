//! Brood Warrens: a nest of bugs far below the ground. `layout` draws the nest from a seed, this file finds a cave that it
//! opens into. `acid` is what fills its pools.
mod acid;
mod bugs;
mod feelers;
mod gear;
mod grown;
mod layout;
mod place;
mod pops;
mod scent;
mod spit;
mod spray;

use crate::{
    Pos,
    ground::{Old, old},
};
use layout::{Axis, CRACK, Layout, Tile};
use mod_api::*;
use place::{Place, shared};
use crate::place::{Drawn, Version};
use std::{
    collections::{BTreeMap, HashMap},
    ops::RangeInclusive,
    sync::Arc,
};

pub use acid::{burn, looks, murk, steer};
pub use bugs::{clear, damage, drops, experience, interact, join, leave, tick};
pub use feelers::reset as reset_feelers;
pub use gear::{click, strike, sweep};
pub use scent::{broke, follow};
pub use spray::providers;
pub use grown::{advance, animate, startle};
pub use pops::{hold, release};
pub const ID: &str = "deepwild:brood_warrens";
const SLIME: &str = "deepwild:brood_slime";
/// Where the floor of the crack may lie above the bottom of the world.
const DEPTH: RangeInclusive<i32> = 33..=50;
/// How high the cave has to be in which the crack opens.
const CAVE: i32 = 4;
/// So far around the crack the caves of the world stay open to the nest.
const OPEN: f64 = 11.;

/// The mobs of the nest. Acid does not hurt them.
pub fn bug(kind: &str) -> bool {
    kind.starts_with("deepwild:brood_")
}

type Keys = Arc<BTreeMap<&'static str, BlockKey>>;
type State = (&'static str, &'static [(&'static str, &'static str)]);

pub fn register(r: &mut dyn Registrar) {
    acid::register(r);
    gear::register(r);
    grown::register(r);
    feelers::register(r);
    spray::register(r);
    pops::register(r);
    let slime = r.block_key(SLIME);
    r.block_part(slime, Slime);
    let keys = Tile::every().map(|tile| block(tile).0).map(|name| (name, r.block_key(name))).collect();
    r.register_structure_type("brood_warrens", Warrens(Arc::new(keys)));
}

/// Holds on to feet a little, less than honey.
struct Slime;
#[mod_api::horizon_part]
impl BlockPart for Slime {
    fn block_speed_factor(&self, _: &dyn LoopContext, e: &mut BlockSpeedFactorEvent) {
        e.factor = 0.55;
    }
    fn block_jump_factor(&self, _: &dyn LoopContext, e: &mut BlockJumpFactorEvent) {
        e.factor = 0.75;
    }
}

fn block(tile: Tile) -> State {
    match tile {
        Tile::Shell | Tile::Rock => ("minecraft:deepslate", &[]),
        Tile::Air => ("minecraft:cave_air", &[]),
        Tile::Flesh => ("deepwild:brood_flesh", &[]),
        Tile::Bumps => ("deepwild:brood_bumps", &[]),
        Tile::Vein => ("deepwild:brood_flesh_vein", &[]),
        Tile::Slime => (SLIME, &[]),
        Tile::Stones => ("deepwild:gizzard_stone", &[]),
        Tile::Chitin => ("deepwild:chitin", &[]),
        // Its axis is added by `state`.
        Tile::Rib(_) => ("deepwild:chitin_rib", &[]),
        Tile::Acid => (acid::ID, &[]),
        Tile::Fall => (acid::ID, &[("level", "8")]),
        Tile::Eggs(0) => ("deepwild:brood_eggs", &[("eggs", "empty")]),
        Tile::Eggs(1) => ("deepwild:brood_eggs", &[("eggs", "1")]),
        Tile::Eggs(2) => ("deepwild:brood_eggs", &[("eggs", "2")]),
        Tile::Eggs(_) => ("deepwild:brood_eggs", &[("eggs", "4")]),
        Tile::Feelers => ("deepwild:brood_feelers", &[]),
        Tile::Fringe => ("deepwild:brood_fringe", &[]),
        Tile::Gland => ("deepwild:acid_gland", &[]),
        Tile::Cocoon => ("deepwild:cocoon", &[]),
        Tile::Sinew(0) => ("deepwild:brood_sinew", &[("thickness", "thick")]),
        Tile::Sinew(1) => ("deepwild:brood_sinew", &[("thickness", "middle")]),
        Tile::Sinew(_) => ("deepwild:brood_sinew", &[("thickness", "thin")]),
    }
}

/// A nest covers some fifty chunks, which are placed one by one on several threads.
fn layout(seed: i64, version: Version) -> Arc<Layout> {
    static DRAWN: Drawn<Arc<Layout>> = Drawn::new();
    DRAWN.for_version(seed, version).get_or_init(|| Arc::new(Layout::build(seed as u64, version))).clone()
}

struct Warrens(Keys);

impl StructureType for Warrens {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let place = search(context)?;
        let boxes = place.boxes(layout(place.seed, place.version).outline());
        let piece = |bounds| Arc::new(Piece { place, bounds, keys: self.0.clone() }) as _;
        Some(FoundStructure {
            position: place.world(CRACK),
            pieces: boxes.into_iter().map(piece).collect(),
        })
    }

    fn load_piece(&self, _: &dyn BlockMetadata, tag: &Compound) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let (place, bounds) = Place::load(tag)?;
        Ok(Arc::new(Piece { place, bounds, keys: self.0.clone() }))
    }
}

/// Looks for a cave around the start, and turns the nest so that none of its chambers reaches a biome it must not touch.
fn search(context: &mut dyn GenerationContext) -> Option<Place> {
    let chunk = context.chunk();
    let seed = context.random().next_long();
    let turn = context.random().next_int_bound(8);
    search_from(context, [chunk.x, chunk.z], seed, turn, |context, [x, y, z]| context.column_has_valid_biome(x, z, y, y))
}
/// The columns of the nest that would start in a chunk with these random numbers, if every biome lets it.
pub fn columns(context: &mut dyn GenerationContext, start: [i32; 2], seed: i64, turn: i32) -> Option<Vec<([i32; 2], [i32; 2])>> {
    let place = search_from(context, start, seed, turn, |_, _| true)?;
    let world = |([x, z], [low, high]): ([i32; 2], [i32; 2])| {
        let [[x, low, z], [_, high, _]] = [low, high].map(|y| place.world([x, y, z]));
        ([x, z], [low, high])
    };
    Some(layout(place.seed, place.version).outline().into_iter().map(world).collect())
}
fn search_from(
    context: &mut dyn GenerationContext,
    start: [i32; 2],
    seed: i64,
    turn: i32,
    right: fn(&mut dyn GenerationContext, Pos) -> bool,
) -> Option<Place> {
    let rooms = layout::chambers(seed as u64);
    let near = [0, -12, 12, -24, 24];
    let spots = near.into_iter().flat_map(|x| near.map(|z| [start[0] * 16 + 8 + x, start[1] * 16 + 8 + z]));
    spots.into_iter().find_map(|[x, z]| {
        let y = cave(&context.noise_column(x, z), context.min_y())?;
        (0..8).map(|i| ((turn + i) % 8) as u8).find_map(|turn| {
            let place = Place::around(CRACK, [x, y, z], seed, turn);
            let fits = rooms.iter().all(|&at| right(context, place.world(at)));
            fits.then_some(place)
        })
    })
}

/// The floor of a dry cave that is high enough to walk in.
fn cave(column: &NoiseColumn, bottom: i32) -> Option<i32> {
    let open = |y| column.get(y) == NoiseBlock::Air;
    DEPTH.map(|up| bottom + up).find(|&y| column.get(y - 1).is_solid() && (y..y + CAVE).all(open))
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
        let Tile::Rib(axis) = tile else {
            return context.state_with(self.keys[name], properties);
        };
        // The ribs turn with the nest.
        let axis = match axis {
            Axis::Y => "y",
            Axis::X | Axis::Z if (axis == Axis::X) == (self.place.turn & 1 == 0) => "x",
            Axis::X | Axis::Z => "z",
        };
        context.state_with(self.keys[name], &[("axis", axis)])
    }
}

/// What a mineshaft is made of. Other structures never overwrite it, but the brood eats its way through.
const MINE: [&str; 6] = ["planks", "_log", "fence", "rail", "cobweb", "chain"];

fn of_a_mine(context: &dyn PieceContext, state: BlockState) -> bool {
    let name = context.metadata().name(state.block());
    name.is_ok_and(|name| MINE.iter().any(|part| name.contains(part)))
}

/// Whether something of the world stays where the nest wants a tile. `mine` says that it is part of a mineshaft.
fn stays(tile: Tile, old: Old, mine: bool, open: bool) -> bool {
    if mine {
        return tile == Tile::Shell;
    }
    match (tile, old) {
        (_, Old::Built) => true,
        (Tile::Shell, Old::Fluid | Old::Heap) => false,
        (Tile::Shell, _) | (Tile::Rock, Old::Rock) => true,
        (_, Old::Air | Old::Plant) => open && tile.solid(),
        _ => false,
    }
}

impl StructurePiece for Piece {
    fn bounding_box(&self) -> BoundingBox {
        self.bounds
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let layout = layout(self.place.seed, self.place.version);
        let (mut states, mut olds) = (HashMap::new(), HashMap::new());
        let [xs, ys, zs] = shared(context.chunk_box(), self.bounds);
        for x in xs {
            for z in zs.clone() {
                for y in ys.clone() {
                    let pos = [x, y, z];
                    let local = self.place.local(pos);
                    let Some(tile) = layout.tile(local) else { continue };
                    let Some(state) = context.block(pos) else { continue };
                    let (old, mine) = *olds.entry(state).or_insert_with(|| (old(context, state), of_a_mine(context, state)));
                    if stays(tile, old, mine, near_crack(local) && !layout.holds(local)) {
                        continue;
                    }
                    let state = *states.entry(tile).or_insert_with(|| self.state(context, tile));
                    if context.set_block(pos, state) && tile == Tile::Feelers {
                        context.block_entity(pos, feelers::saved());
                    }
                }
            }
        }
        let [xs, ys, zs] = shared(context.chunk_box(), self.bounds);
        for (kind, at) in layout.dwellers() {
            let at = self.place.point(at);
            let [x, y, z] = at.map(|v| v.floor() as i32);
            if xs.contains(&x) && ys.contains(&y) && zs.contains(&z) {
                // The keeper looks out of the hall, which is to +z in the drawing.
                let [from, to] = [[0., 0., 0.], [0., 0., 1.]].map(|p| self.place.point(p));
                let yaw = (from[0] - to[0]).atan2(to[2] - from[2]).to_degrees() as f32;
                context.entity(dweller(kind, at, yaw));
            }
        }
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        self.place.save(tag)
    }
}

fn dweller(kind: bugs::Kind, at: [f64; 3], yaw: f32) -> Compound {
    let list = |tags: Vec<Tag>| Tag::List(tags.into());
    Compound::from([
        ("id".into(), Tag::String(kind.id().into())),
        ("Pos".into(), list(at.map(|v| Tag::Double(v.to_bits())).to_vec())),
        ("Rotation".into(), list([yaw, 0.].map(|v: f32| Tag::Float(v.to_bits())).to_vec())),
        ("PersistenceRequired".into(), Tag::Byte(1)),
    ])
}

fn near_crack([x, y, z]: Pos) -> bool {
    f64::from(x - CRACK[0]).hypot(f64::from(z - CRACK[2])) < OPEN && y >= CRACK[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nest_stays_near_its_start_and_above_the_bottom_of_the_world() {
        let outline = layout(5, Version::Current).outline();
        for turn in 0..8 {
            for corner in [-16, 32] {
                let place = Place::around(CRACK, [corner, -64 + DEPTH.start(), corner], 5, turn);
                for ([x, z], [low, _]) in &outline {
                    let [x, y, z] = place.world([*x, *low, *z]);
                    // The game looks for the starts of a chunk within eight chunks. Bedrock ends at -60.
                    assert!((x >> 4).abs().max((z >> 4).abs()) <= 8, "{x} {z}");
                    assert!(y > -60, "{y}");
                }
            }
        }
    }

    #[test]
    fn a_crack_needs_a_dry_cave() {
        let column = |from: usize, kind: NoiseBlock| {
            let mut blocks = vec![NoiseBlock::Solid; 120];
            blocks[from..from + 5].fill(kind);
            NoiseColumn::new(-64, blocks)
        };
        assert_eq!(cave(&column(40, NoiseBlock::Air), -64), Some(-24));
        assert_eq!(cave(&column(20, NoiseBlock::Air), -64), None);
        assert_eq!(cave(&column(40, NoiseBlock::Water), -64), None);
    }

    #[test]
    fn caves_stay_open_only_at_the_crack() {
        assert!(stays(Tile::Flesh, Old::Air, false, true) && !stays(Tile::Flesh, Old::Air, false, false));
        assert!(!stays(Tile::Shell, Old::Fluid, false, true) && !stays(Tile::Air, Old::Rock, false, true));
        assert!(stays(Tile::Air, Old::Built, false, true) && !stays(Tile::Air, Old::Built, true, true));
        assert!(!stays(Tile::Rock, Old::Built, true, false) && stays(Tile::Shell, Old::Built, true, false));
        assert!(near_crack(CRACK) && !near_crack(layout::BED));
    }
}
