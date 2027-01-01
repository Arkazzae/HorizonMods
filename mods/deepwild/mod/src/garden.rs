//! Fern Gardens: a structure that opens inside lush caves, so it works in any world and in new chunks of old ones.
//! `layout` draws the garden from a seed, this file finds a place for it and joins it with the caves around it.
mod layout;
mod plants;
mod tree_fern;
mod trees;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind},
    place::{Chambers, Drawn, Place, Site, Version},
};
use layout::{Layout, Tile};
use mod_api::*;

pub const ID: &str = "deepwild:fern_gardens";
/// The middle of the garden, between its two halls.
const MIDDLE: Pos = [0, 5, 20];
/// Rock that has to stay between the garden and the open sky.
const COVER: i32 = 8;
type State = (&'static str, &'static [(&'static str, &'static str)]);

pub fn register(r: &mut dyn Registrar) {
    plants::register(r);
    tree_fern::register(r);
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
        // `Layout::block` adds the properties of these three.
        Tile::RiverFern { .. } => ("deepwild:river_fern", &[]),
        Tile::Fiddleheads { .. } => (plants::FIDDLEHEADS, &[]),
        Tile::RockFern { .. } => (plants::ROCK_FERN, &[]),
        Tile::FernLog => (tree_fern::LOG, &[]),
        Tile::FernLeaves => (plants::CROWN, &[("persistent", "true")]),
        Tile::FernTip => (plants::TREE_FRONDS, &[]),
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
        probes: layout::probes,
        enough: 7,
        top: layout::Y.end + COVER,
        any_height: false,
    };
    const NEWEST: Version = Version::Zoned;
    fn draw(seed: u64) -> Self {
        Self::new(seed)
    }
    /// Keeps away from trial chambers, which would cut through the halls.
    fn place(context: &mut dyn GenerationContext) -> Option<Place> {
        let chambers = Chambers::near(context.seed(), context.chunk());
        let clear = |place: Place| {
            let low = place.world([layout::X.start, layout::Y.start, layout::Z.start]);
            let high = place.world([layout::X.end - 1, layout::Y.end - 1, layout::Z.end - 1]);
            chambers.leave(low, high)
        };
        Place::search_where(context, &Self::SITE, clear, Self::fits)
    }
    fn versioned(seed: i64, version: Version) -> Self {
        Self::build(seed as u64, version)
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
    fn block(tile: Tile, deep: bool, place: Place) -> Block {
        let (name, properties) = block(tile);
        match tile {
            Tile::Stone if deep => ("minecraft:deepslate", Vec::new()),
            Tile::RiverFern { part, turn } => (name, vec![("part", part), ("turn", plants::TURNS[usize::from(turn)])]),
            Tile::Fiddleheads { turn } => (name, vec![("turn", plants::TURNS[usize::from(turn)])]),
            // It looks away from its wall, whichever way the garden is turned.
            Tile::RockFern { wall } => {
                let facing = match place.flat([[0, 1], [-1, 0], [0, -1], [1, 0]][usize::from(wall)]) {
                    [1, _] => "east",
                    [-1, _] => "west",
                    [_, 1] => "south",
                    _ => "north",
                };
                (name, vec![("facing", facing)])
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
    fn rock_ferns_keep_their_wall_behind_them() {
        let ways = [("east", [1, 0]), ("west", [-1, 0]), ("south", [0, 1]), ("north", [0, -1])];
        for turn in 0..8 {
            let place = Place::around([100, -20, -300], MIDDLE, 5, turn);
            for (wall, [x, z]) in [[0, -1], [1, 0], [0, 1], [-1, 0]].into_iter().enumerate() {
                let (_, properties) = <Layout as Cave>::block(Tile::RockFern { wall: wall as u8 }, false, place);
                let (_, [a, b]) = ways.iter().find(|(name, _)| properties == [("facing", *name)]).unwrap();
                let ([from, _, to], [u, _, v]) = (place.world([4, 2, 9]), place.world([4 + x, 2, 9 + z]));
                assert_eq!([u - from, v - to], [-a, -b], "wall {wall}, turn {turn}");
            }
        }
    }

    #[test]
    fn old_gardens_keep_their_drawing() {
        let sum = |version| {
            let garden = Layout::versioned(20261228, version);
            let mut hash = 0xcbf2_9ce4_8422_2325_u64;
            for at in layout::Y.flat_map(|y| layout::Z.flat_map(move |z| layout::X.map(move |x| [x, y, z]))) {
                for byte in format!("{:?}", garden.tile(at)).bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                }
            }
            hash
        };
        // From the release before gardens had zones.
        assert_eq!([Version::Original, Version::Current].map(sum), [0x2516_4807_4059_febb, 0x780f_b1b1_5de5_95b8]);
    }

    #[test]
    fn probes_lie_in_the_open() {
        let layout = Layout::new(5);
        for pos in layout::probes(5) {
            assert!(layout.tile(pos).is_some_and(|t| !t.rock()), "{pos:?}");
        }
    }
}
