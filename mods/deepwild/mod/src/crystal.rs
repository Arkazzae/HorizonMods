//! Crystal Caves: a hall under dripstone caves where trees of crystal hang from the roof over a lake. A shaft lets the sun
//! in at noon. `room` draws trees, `layout` the whole hall from a seed, and `saplings` grows trees of the player.
mod layout;
mod room;
mod saplings;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind},
    place::{Drawn, Place, Site},
};
use layout::Layout;
use mod_api::*;
use room::{Axis, Growth, Hue, Tile};

pub const ID: &str = "deepwild:crystal_caves";
/// Points that should all lie in dripstone caves.
const PROBES: [Pos; 9] = [
    [70, 24, 66],
    [30, 20, 66],
    [110, 20, 66],
    [70, 20, 26],
    [70, 20, 106],
    [58, 14, 144],
    [40, 34, 40],
    [100, 34, 90],
    [70, 40, 66],
];
/// Rock that has to stay between the hall and the open sky.
const COVER: i32 = 6;
/// The hall ends here, the rest is shaft.
const ROOF: i32 = 60;

pub fn register(r: &mut dyn Registrar) {
    saplings::register(r);
    cave::register::<Layout>(r, "crystal_caves");
}
pub fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, part: [Pos; 2]) {
    cave::mend::<Layout>(h, l, piece, part);
}
/// Whether a sloth can hold on to a block.
pub fn holds(name: &str) -> bool {
    let kinds = ["_crystal", "_crystal_log"];
    name.strip_prefix("deepwild:").is_some_and(|name| kinds.iter().any(|kind| name.ends_with(kind)))
}

pub const HUES: [&str; 3] = ["violet", "rose", "honey"];
const WAYS: [&str; 6] = ["up", "down", "east", "west", "south", "north"];

fn crystal(hue: Hue) -> &'static str {
    ["deepwild:violet_crystal", "deepwild:rose_crystal", "deepwild:honey_crystal"][hue as usize]
}
fn log(hue: Hue) -> &'static str {
    ["deepwild:violet_crystal_log", "deepwild:rose_crystal_log", "deepwild:honey_crystal_log"][hue as usize]
}
fn small(what: Growth, hue: Hue) -> &'static str {
    let names = match what {
        Growth::Bud => ["deepwild:violet_crystal_bud", "deepwild:rose_crystal_bud", "deepwild:honey_crystal_bud"],
        Growth::Cluster => {
            ["deepwild:violet_crystal_cluster", "deepwild:rose_crystal_cluster", "deepwild:honey_crystal_cluster"]
        }
        Growth::Drops => ["deepwild:violet_crystal_drops", "deepwild:rose_crystal_drops", "deepwild:honey_crystal_drops"],
        Growth::Spear => ["deepwild:violet_crystal_spear", "deepwild:rose_crystal_spear", "deepwild:honey_crystal_spear"],
    };
    names[hue as usize]
}

/// A direction of `room::SIX`, turned with the cave.
fn facing(place: Place, way: u8) -> &'static str {
    let [x, _, z] = room::SIX[usize::from(way)];
    if way < 2 {
        return WAYS[usize::from(way)];
    }
    let turned = place.flat([x, z]);
    let at = room::SIX.iter().skip(2).position(|[x, _, z]| [*x, *z] == turned).unwrap_or_default();
    WAYS[at + 2]
}
fn axis(place: Place, axis: Axis) -> &'static str {
    match (axis, place.turn & 1) {
        (Axis::Y, _) => "y",
        (Axis::X, 0) | (Axis::Z, 1..) => "x",
        _ => "z",
    }
}

impl Cave for Layout {
    type Tile = Tile;
    const SITE: Site =
        Site { middle: layout::MIDDLE, probes: &PROBES, enough: 5, top: ROOF + COVER, any_height: true };
    const INSIDE: i32 = ROOF;
    const SPILLED: &[&str] = &["minecraft:dripstone_block", "minecraft:pointed_dripstone"];

    fn draw(seed: u64) -> Self {
        Self::new(seed)
    }
    fn drawn() -> &'static Drawn<Self> {
        static DRAWN: Drawn<Layout> = Drawn::new();
        &DRAWN
    }
    /// The shaft has to come out on dry land, and not further up than it is drawn.
    fn fits(context: &mut dyn GenerationContext, place: Place) -> bool {
        let cave = Self::drawn().get(place.seed);
        let [x, z] = cave.get_or_init(|| Self::draw(place.seed as u64)).shaft;
        [[0, 0], [5, 0], [-5, 0], [0, 5], [0, -5]].into_iter().all(|[a, b]| {
            let [x, _, z] = place.world([x + a, 0, z + b]);
            let ground = context.base_height(x, z, HeightmapType::OceanFloorWg);
            let dry = context.base_height(x, z, HeightmapType::WorldSurfaceWg) == ground;
            dry && (ROOF + COVER..layout::SHAFT_TOP - 4).contains(&(ground - place.origin[1]))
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
        Tile::every()
    }
    fn kind(tile: Tile) -> Kind {
        match tile {
            Tile::Air => Kind::Air,
            tile if tile.plain() => Kind::Plain,
            _ => Kind::Other,
        }
    }
    fn block(tile: Tile, deep: bool, place: Place) -> Block {
        let look = tile.dark();
        let name = match look {
            Tile::Air => "minecraft:cave_air",
            Tile::Water => "minecraft:water",
            Tile::Stone if deep => "minecraft:deepslate",
            Tile::Stone => "minecraft:stone",
            Tile::Cobble if deep => "minecraft:cobbled_deepslate",
            Tile::Cobble | Tile::Tuff => "minecraft:tuff",
            Tile::Basalt => "minecraft:smooth_basalt",
            Tile::Calcite => "minecraft:calcite",
            Tile::Gravel => "minecraft:gravel",
            Tile::Log(hue, _) => log(hue),
            Tile::Crystal(hue) => crystal(hue),
            Tile::Small(what, hue, _) => small(what, hue),
            Tile::Prism => "deepwild:sun_prism",
            Tile::Diamond if deep => "minecraft:deepslate_diamond_ore",
            Tile::Diamond => "minecraft:diamond_ore",
            Tile::Bone(_) => "minecraft:bone_block",
            Tile::Barrel => "minecraft:barrel",
            Tile::Gold => "minecraft:raw_gold_block",
            Tile::Lit(_) | Tile::LitSmall(..) => unreachable!("{tile:?} is dark here"),
        };
        let mut properties = match look {
            Tile::Log(_, way) | Tile::Bone(way) => vec![("axis", axis(place, way))],
            Tile::Small(_, _, way) => vec![("facing", facing(place, way))],
            Tile::Barrel => vec![("facing", "up")],
            _ => Vec::new(),
        };
        if matches!(look, Tile::Crystal(_) | Tile::Small(..)) {
            properties.push(("lit", if look == tile { "false" } else { "true" }));
        }
        (name, properties)
    }
    fn mended(tile: Tile) -> Option<Tile> {
        (tile != Tile::Water).then_some(tile)
    }
    fn grows(tile: Tile) -> Option<Pos> {
        let Tile::Small(_, _, way) = tile.dark() else { return None };
        Some(room::SIX[usize::from(way)])
    }
    fn saved(tile: Tile) -> Option<Compound> {
        let text = |s: &str| Tag::String(s.into());
        (tile == Tile::Barrel).then(|| {
            Compound::from([
                ("id".into(), text("minecraft:barrel")),
                ("LootTable".into(), text("deepwild:chests/crystal_stash")),
            ])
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
    fn directions_turn_with_the_cave() {
        for turn in 0..8 {
            let place = Place { seed: 0, origin: [0; 3], turn };
            for way in 0..6 {
                let [x, y, z] = place.world(room::SIX[usize::from(way)]);
                let at = room::SIX.iter().position(|side| *side == [x, y, z]).unwrap();
                assert_eq!(facing(place, way), WAYS[at]);
            }
            let along = place.flat([1, 0]);
            assert_eq!(axis(place, Axis::X), if along[0] == 0 { "z" } else { "x" });
        }
    }

    #[test]
    fn every_block_has_its_files() {
        for tile in Tile::every() {
            let (name, _) = Layout::block(tile, true, Place { seed: 0, origin: [0; 3], turn: 0 });
            if let Some(name) = name.strip_prefix("deepwild:") {
                assert!(std::path::Path::new("assets/deepwild/blockstates").join(format!("{name}.json")).exists(), "{name}");
            }
        }
    }

    #[test]
    fn sloths_hang_from_trees_only() {
        for hue in room::HUES {
            assert!(holds(crystal(hue)) && holds(log(hue)));
            assert!(room::GROWTHS.into_iter().all(|what| !holds(small(what, hue))));
        }
        assert!(!holds("minecraft:stone"));
    }
}
