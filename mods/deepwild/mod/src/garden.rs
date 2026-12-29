//! Fern Gardens: a structure that opens inside lush caves, so it works in any world and in new chunks of old ones.
//! `layout` draws the garden from a seed, this file finds a place for it and joins it with the caves around it.
mod layout;
mod plants;
mod trees;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind},
    place::{Drawn, Place, Site},
};
use layout::{Layout, Tile};
use mod_api::*;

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
/// Rock that has to stay between the garden and the open sky.
const COVER: i32 = 8;
type State = (&'static str, &'static [(&'static str, &'static str)]);

pub fn register(r: &mut dyn Registrar) {
    plants::register(r);
    cave::register::<Layout>(r, "fern_gardens");
}
pub fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, part: [Pos; 2]) {
    cave::mend::<Layout>(h, l, piece, part);
}

fn block(tile: Tile) -> State {
    match tile {
        Tile::Air => ("minecraft:cave_air", &[]),
        Tile::Stone => ("minecraft:stone", &[]),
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
        // Its properties are added by `Layout::block`.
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

impl Cave for Layout {
    type Tile = Tile;
    const SITE: Site = Site {
        middle: MIDDLE,
        probes: &PROBES,
        enough: 7,
        top: layout::Y.end + COVER,
        any_height: false,
    };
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
        self.outline().map(|column| (column, [layout::Y.start, layout::Y.end - 1])).collect()
    }
    fn loose(&self, at: Pos) -> bool {
        self.loose(at)
    }
    fn every() -> Vec<Tile> {
        Tile::every().collect()
    }
    fn kind(tile: Tile) -> Kind {
        match tile {
            Tile::Air => Kind::Air,
            tile if tile.plain() => Kind::Plain,
            _ => Kind::Other,
        }
    }
    fn block(tile: Tile, deep: bool, _: Place) -> Block {
        let (name, properties) = block(tile);
        match tile {
            Tile::Stone if deep => ("minecraft:deepslate", Vec::new()),
            Tile::RiverFern { part, turn } => {
                let turn = ["0", "1", "2", "3"][usize::from(turn)];
                (name, vec![("part", part), ("turn", turn)])
            }
            _ => (name, properties.to_vec()),
        }
    }
    /// Clay belongs to the banks, and everything that is no rock grows on moss.
    fn mended(tile: Tile) -> Option<Tile> {
        match tile {
            Tile::Clay | Tile::Mud => None,
            tile if tile.rock() => Some(tile),
            _ => Some(Tile::Moss),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_garden_stays_near_its_start() {
        cave::stays_near_its_start::<Layout>();
    }

    #[test]
    fn probes_lie_in_the_open() {
        let layout = Layout::new(5);
        for pos in PROBES {
            assert!(layout.tile(pos).is_some_and(|t| !t.rock()), "{pos:?}");
        }
    }
}
