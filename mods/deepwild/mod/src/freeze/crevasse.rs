//! The Glacier Crevasse: one deep crack in Ice Caves with a frozen lake at its bottom. The walls are the rock of the
//! world with its own bands of calcite. `plan` decides what differs from seed to seed and `layout` draws it.
mod bed;
mod layout;
mod plan;
pub mod whale;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind},
    crystal::room::{Axis, SIX},
    place::{Drawn, Place, Site},
};
use layout::{Age, Layout, Spike, Tile};
use mod_api::*;

pub const ID: &str = "deepwild:glacier_crevasse";
/// Rock that has to stay between the crevasse and the open sky.
const COVER: i32 = 6;
const PACKED: &str = "minecraft:packed_ice";
const BLUE: &str = "minecraft:blue_ice";

pub fn register(r: &mut dyn Registrar) {
    cave::register::<Layout>(r, "glacier_crevasse");
    whale::register(r);
}
pub fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, part: [Pos; 2]) {
    cave::mend::<Layout>(h, l, piece, part);
}

fn ice(age: Age) -> &'static str {
    match age {
        Age::Young => PACKED,
        Age::Old => BLUE,
        Age::Oldest => crate::ICE,
    }
}
/// A direction of `SIX`, turned with the crevasse.
fn mount(place: Place, way: u8) -> &'static str {
    let [x, _, z] = SIX[usize::from(way)];
    match place.flat([x, z]) {
        [1, _] => "east",
        [-1, _] => "west",
        [_, 1] => "south",
        _ => "north",
    }
}

impl Cave for Layout {
    type Tile = Tile;
    const SITE: Site =
        Site { middle: layout::MIDDLE, probes: plan::probes, enough: 6, top: layout::SIZE[1] + COVER, any_height: true };
    const SPILLED: &[&str] = &[PACKED, "minecraft:stone", "minecraft:deepslate", "minecraft:tuff", "minecraft:icicle"];

    fn draw(seed: u64) -> Self {
        Self::new(seed)
    }
    fn drawn() -> &'static Drawn<Self> {
        static DRAWN: Drawn<Layout> = Drawn::new();
        &DRAWN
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
        Tile::every()
    }
    fn kind(tile: Tile) -> Kind {
        match tile {
            Tile::Air => Kind::Air,
            tile if tile.rock() => Kind::Plain,
            _ => Kind::Other,
        }
    }
    /// Calcite, stone and ores stay in the walls. Only ice turns into older ice.
    fn keeps(tile: Tile, rock: &str) -> bool {
        let old_enough = |age: Age| match rock {
            PACKED => age == Age::Young,
            BLUE => age != Age::Oldest,
            _ => true,
        };
        match tile {
            Tile::Wall(age) | Tile::Ledge(age) => old_enough(age),
            Tile::Soil(age) => matches!(rock, PACKED | BLUE | crate::ICE | "minecraft:calcite") && old_enough(age),
            _ => false,
        }
    }
    fn block(tile: Tile, _deep: bool, place: Place) -> Block {
        let plain = |name| (name, Vec::new());
        match tile {
            Tile::Air => plain("minecraft:cave_air"),
            Tile::Water => plain("minecraft:water"),
            Tile::Sheet => plain("minecraft:ice"),
            Tile::Wall(age) | Tile::Ledge(age) | Tile::Soil(age) | Tile::Ice(age) => plain(ice(age)),
            Tile::Lamp => plain("deepwild:ice_crystal_lamp"),
            Tile::Bone(axis) => {
                let along = match (axis, place.turn & 1) {
                    (Axis::Y, _) => "y",
                    (Axis::X, 0) | (Axis::Z, 1..) => "x",
                    _ => "z",
                };
                ("minecraft:bone_block", vec![("axis", along)])
            }
            Tile::Whale(bed) => whale::block(bed, place),
            Tile::Hide(high) => (whale::HIDE, vec![("high", ["1", "2", "3", "4"][usize::from(high).clamp(1, 4) - 1])]),
            Tile::Icicle(part, top) => {
                let part = match part {
                    Spike::Base => "base",
                    Spike::Middle => "middle",
                    Spike::Frustum => "frustum",
                    Spike::Tip => "tip",
                };
                let top = if top { "true" } else { "false" };
                ("minecraft:icicle", vec![("thickness", part), ("vertical_direction", "down"), ("attached", top)])
            }
            Tile::Crystal(up) => ("minecraft:ice_crystal", vec![("facing", if up { "up" } else { "down" })]),
            Tile::Snow(layers) => {
                ("minecraft:snow", vec![("layers", ["1", "2", "3", "4"][usize::from(layers).clamp(1, 4) - 1])])
            }
            Tile::Moss => plain("deepwild:frost_moss"),
            Tile::Flower => plain("deepwild:frost_flower"),
            Tile::Fern => plain("deepwild:ice_fern"),
            Tile::Mimosa => plain(crate::flora::MIMOSA),
            Tile::Heart => plain(crate::flora::HEART),
            Tile::Blossom(way) => (crate::flora::BLOSSOM, vec![("mount", mount(place, way))]),
        }
    }
    /// Large icicles of the chunks around it end at the border of a chunk. What is left of them goes.
    fn mended(tile: Tile) -> Option<Tile> {
        (tile == Tile::Air).then_some(tile)
    }
    fn grows(tile: Tile) -> Option<Pos> {
        tile.grows()
    }
    fn saved(tile: Tile) -> Option<Compound> {
        matches!(tile, Tile::Whale(_)).then(whale::saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Place = Place { seed: 0, origin: [0; 3], turn: 0 };

    #[test]
    fn it_stays_near_its_start() {
        cave::stays_near_its_start::<Layout>();
    }

    #[test]
    fn walls_are_the_rock_of_the_world() {
        for age in [Age::Young, Age::Old, Age::Oldest] {
            for rock in ["minecraft:calcite", crate::ICE] {
                assert!(Layout::keeps(Tile::Wall(age), rock) && Layout::keeps(Tile::Soil(age), rock));
            }
            assert!(Layout::keeps(Tile::Ledge(age), "minecraft:deepslate_diamond_ore"));
            // Frost plants would fall off stone.
            assert!(!Layout::keeps(Tile::Soil(age), "minecraft:stone"));
            assert!(!Layout::keeps(Tile::Ice(age), "minecraft:stone") && !Layout::keeps(Tile::Air, "minecraft:stone"));
            assert_eq!(Layout::keeps(Tile::Wall(age), PACKED), age == Age::Young);
        }
    }

    #[test]
    fn every_block_has_its_files() {
        for tile in Tile::every() {
            if let Some(name) = Layout::block(tile, true, HERE).0.strip_prefix("deepwild:") {
                let file = std::path::Path::new("assets/deepwild/blockstates").join(format!("{name}.json"));
                assert!(file.exists(), "{name}");
            }
        }
    }

    #[test]
    fn blossoms_turn_with_the_crevasse() {
        for turn in 0..8 {
            let place = Place { turn, ..HERE };
            for way in 2..6 {
                let to = place.world(SIX[usize::from(way)]);
                let name = [("east", [1, 0, 0]), ("west", [-1, 0, 0]), ("south", [0, 0, 1]), ("north", [0, 0, -1])];
                assert!(name.contains(&(mount(place, way), to)));
            }
        }
    }
}
