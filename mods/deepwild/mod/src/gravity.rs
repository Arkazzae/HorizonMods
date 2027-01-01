//! Gravity Caves: a hall on the bedrock where the way things fall comes and goes like a tide. `layout` draws it from a seed,
//! this file finds a place for it, `field` says which way things fall, and `ceiling` and `flight` let players live with it.
pub mod ceiling;
pub mod dust;
pub mod fauna;
pub mod field;
pub mod flight;
mod layout;
pub mod legs;
mod lift;
mod ways;
pub mod wood;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind},
    place::{Chambers, Drawn, Place, Site},
};
use layout::{Layout, RING, ROOF, SIZE, Tile, Wood};
use mod_api::*;

pub const ID: &str = "deepwild:gravity_caves";
/// Rock that has to stay between the cave and the open sky.
const COVER: i32 = 8;
/// So many of the probes have to lie in the right biome.
const ENOUGH: usize = 7;
/// What mines of the world are built of.
const MINE: [&str; 11] = [
    "minecraft:oak_planks",
    "minecraft:oak_log",
    "minecraft:oak_fence",
    "minecraft:dark_oak_planks",
    "minecraft:dark_oak_log",
    "minecraft:dark_oak_fence",
    "minecraft:rail",
    "minecraft:torch",
    "minecraft:wall_torch",
    "minecraft:cobweb",
    "minecraft:iron_chain",
];

pub fn register(r: &mut dyn Registrar) {
    cave::register::<Layout>(r, "gravity_caves");
    dust::register(r);
    fauna::shardling::register(r);
    field::register(r);
}
pub fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, part: [Pos; 2]) {
    cave::mend::<Layout>(h, l, piece, part);
}

fn name(tile: Tile) -> &'static str {
    match tile {
        Tile::Air => "minecraft:cave_air",
        Tile::Noctite => "deepwild:noctite",
        Tile::Dusty => "deepwild:dusty_noctite",
        Tile::Edge => "deepwild:deepslate_noctite",
        Tile::Ore => "deepwild:loftite_ore",
        Tile::Umbrite => "deepwild:umbrite",
        Tile::Hollow => "deepwild:hollow_umbrite",
        Tile::DustyUmbrite => "deepwild:dusty_umbrite",
        Tile::Broken => "deepwild:broken_umbrite",
        Tile::Heart => "deepwild:ring_heart",
        Tile::Threads { .. } => "deepwild:silver_threads",
        Tile::Planks(Wood::Oak) => "minecraft:oak_planks",
        Tile::Planks(Wood::Fading) => "deepwild:fading_planks",
        Tile::Planks(Wood::Turning) => "deepwild:turning_planks",
        Tile::Planks(Wood::Turned) => "deepwild:noctite_planks",
        Tile::Log(Wood::Oak) => "minecraft:oak_log",
        Tile::Log(Wood::Fading) => "deepwild:fading_log",
        Tile::Log(Wood::Turning) => "deepwild:turning_log",
        Tile::Log(Wood::Turned) => "deepwild:noctite_log",
        Tile::Fence => "minecraft:oak_fence",
        Tile::Rail => "minecraft:rail",
        Tile::Lantern => "minecraft:lantern",
        Tile::Torch => "minecraft:torch",
        Tile::Cobweb => "minecraft:cobweb",
        Tile::Chest => "minecraft:chest",
        Tile::Rubble => "minecraft:cobbled_deepslate",
    }
}

impl Cave for Layout {
    type Tile = Tile;
    const SITE: Site = Site { middle: RING, probes: |_| layout::probes(), enough: ENOUGH, top: SIZE[1] + COVER, any_height: false };
    const INSIDE: i32 = ROOF;
    fn draw(seed: u64) -> Self {
        Self::new(seed)
    }
    fn drawn() -> &'static Drawn<Self> {
        static DRAWN: Drawn<Layout> = Drawn::new();
        &DRAWN
    }
    /// It always stands on the bottom of the world, so only the way it is turned and a few steps to the side are open.
    fn place(context: &mut dyn GenerationContext) -> Option<Place> {
        let chunk = context.chunk();
        let seed = context.random().next_long();
        let chambers = Chambers::near(context.seed(), chunk);
        let bottom = context.min_y();
        let sides = [[0, 0], [-24, 0], [24, 0], [0, -24], [0, 24]];
        let places = sides.into_iter().flat_map(|[x, z]| {
            let middle = [chunk.x * 16 + 8 + x, bottom + RING[1], chunk.z * 16 + 8 + z];
            (0..8).map(move |turn| Place::around(middle, RING, seed, turn ^ (seed & 7) as u8))
        });
        places.into_iter().find(|place| {
            let far = place.world([SIZE[0] - 1, SIZE[1] - 1, SIZE[2] - 1]);
            let mut right = 0;
            chambers.leave(place.world([0; 3]), far)
                && layout::probes().into_iter().all(|probe| {
                    let [x, y, z] = place.world(probe);
                    right += usize::from(context.column_has_valid_biome(x, z, y, y));
                    context.base_height(x, z, HeightmapType::OceanFloorWg) > bottom + Self::SITE.top
                })
                && right >= ENOUGH
        })
    }
    fn tile(&self, at: Pos) -> Option<Tile> {
        self.tile(at)
    }
    fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        self.outline()
    }
    fn loose(&self, at: Pos) -> bool {
        self.loose(at)
    }
    fn every() -> Vec<Tile> {
        Tile::ALL.to_vec()
    }
    fn kind(tile: Tile) -> Kind {
        if tile == Tile::Air { Kind::Air } else { Kind::Other }
    }
    fn block(tile: Tile, _deep: bool, place: Place) -> Block {
        let along = place.flat([1, 0])[0] != 0;
        let properties = match tile {
            Tile::Heart => vec![("way", "still"), ("wild", "true")],
            Tile::Threads { hangs } => vec![("hangs", if hangs { "true" } else { "false" })],
            Tile::Log(_) => vec![("axis", "y")],
            Tile::Rail => vec![("shape", if along { "east_west" } else { "north_south" })],
            Tile::Lantern => vec![("hanging", "true")],
            _ => Vec::new(),
        };
        (name(tile), properties)
    }
    fn mended(tile: Tile) -> Option<Tile> {
        tile.rock().then_some(tile)
    }
    /// What lies on the floor or hangs from the roof goes where that is missing.
    fn grows(tile: Tile) -> Option<Pos> {
        match tile {
            Tile::Threads { hangs } => Some([0, if hangs { -1 } else { 1 }, 0]),
            _ => None,
        }
    }
    /// A mine of the world that runs through the hall ends at its walls.
    fn clears(old: &str) -> bool {
        MINE.contains(&old)
    }
    fn saved(tile: Tile) -> Option<Compound> {
        let text = |s: &str| Tag::String(s.into());
        (tile == Tile::Chest).then(|| {
            Compound::from([("id".into(), text("minecraft:chest")), ("LootTable".into(), text("deepwild:chests/drifting_mine"))])
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cave_stays_near_its_start() {
        cave::stays_near_its_start::<Layout>();
    }

    #[test]
    fn every_block_has_its_files() {
        for tile in Tile::ALL {
            let Some(name) = name(tile).strip_prefix("deepwild:") else { continue };
            let files = ["data/deepwild/horizon/block", "assets/deepwild/blockstates"].map(|folder| {
                std::fs::read_to_string(format!("{folder}/{name}.json")).unwrap_or_else(|_| panic!("{folder}/{name}"))
            });
            let (_, properties) = Layout::block(tile, true, Place { seed: 0, origin: [0; 3], turn: 0 });
            assert!(properties.iter().all(|(key, _)| files.iter().any(|text| text.contains(key))), "{name}: {properties:?}");
        }
    }
}
