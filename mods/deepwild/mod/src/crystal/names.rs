//! The blocks of the game that the drawings of the Crystal Caves are made of.
use super::{geodes, room};
use crate::{cave::Block, place::Place};
use room::{Axis, Hue};

pub const HUES: [&str; 3] = ["violet", "rose", "honey"];
/// The sides of `room::SIX`.
pub const WAYS: [&str; 6] = ["up", "down", "east", "west", "south", "north"];

/// One name for each colour.
macro_rules! hued {
    ($before:literal, $after:literal) => {
        [
            concat!("deepwild:", $before, "violet", $after),
            concat!("deepwild:", $before, "rose", $after),
            concat!("deepwild:", $before, "honey", $after),
        ]
    };
}
pub const CRYSTAL: [&str; 3] = hued!("", "_crystal");
const LOG: [&str; 3] = hued!("", "_crystal_log");
pub const PALE: [&str; 3] = hued!("pale_", "_crystal");
pub const DEEP: [&str; 3] = hued!("deep_", "_crystal");
pub const DRUSE: [&str; 3] = hued!("", "_druse");
pub const POINTED: [&str; 3] = hued!("pointed_", "_crystal");
pub const MILKY: &str = "deepwild:milky_crystal";
pub const BLACK: &str = "deepwild:black_crystal";
pub const BLACK_DRUSE: &str = "deepwild:black_druse";
pub const BLACK_POINTED: &str = "deepwild:pointed_black_crystal";

/// Whether a sloth can hold on to a block.
pub fn holds(name: &str) -> bool {
    name == MILKY || name == BLACK || [CRYSTAL, LOG, PALE, DEEP].iter().any(|all| all.contains(&name))
}
/// The colour of a crystal that a sloth hangs on.
pub fn hue(name: &str) -> Option<&'static str> {
    [CRYSTAL, PALE, DEEP].iter().find_map(|all| all.iter().position(|n| *n == name)).map(|n| HUES[n])
}

fn small(what: room::Growth, hue: Hue) -> &'static str {
    let names = match what {
        room::Growth::Bud => hued!("", "_crystal_bud"),
        room::Growth::Cluster => hued!("", "_crystal_cluster"),
        room::Growth::Drops => hued!("", "_crystal_drops"),
        room::Growth::Spear => hued!("", "_crystal_spear"),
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
fn flag(lit: bool) -> &'static str {
    if lit { "true" } else { "false" }
}

/// The blocks of the old hall with trees, which saplings still grow into.
pub fn hall(tile: room::Tile, deep: bool, place: Place) -> Block {
    use room::Tile;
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
        Tile::Log(hue, _) => LOG[hue as usize],
        Tile::Crystal(hue) => CRYSTAL[hue as usize],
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
        properties.push(("lit", flag(look != tile)));
    }
    (name, properties)
}

/// The blocks of the geodes, in the one colour of their cave.
pub fn geode(tile: geodes::Tile, hue: Hue, deep: bool, place: Place) -> Block {
    use geodes::{Growth, Part, Tile};
    // The low ones are one block with three looks, and the parts of a tall one another.
    let kind = |what: Growth| match what {
        Growth::Druse => ("look", "druse"),
        Growth::Cluster => ("look", "cluster"),
        Growth::Bud => ("look", "bud"),
        Growth::Base => ("thickness", "base"),
        Growth::Middle => ("thickness", "middle"),
        Growth::Frustum => ("thickness", "frustum"),
        Growth::Tip => ("thickness", "tip"),
    };
    let hue = hue as usize;
    match tile {
        Tile::Air => ("minecraft:cave_air", Vec::new()),
        Tile::Stone if deep => ("minecraft:deepslate", Vec::new()),
        Tile::Stone => ("minecraft:stone", Vec::new()),
        Tile::Tuff => ("minecraft:tuff", Vec::new()),
        Tile::Basalt => ("minecraft:smooth_basalt", Vec::new()),
        Tile::Calcite => ("minecraft:calcite", Vec::new()),
        Tile::Crystal(Part::Milk, ..) => (MILKY, Vec::new()),
        Tile::Crystal(part, way, lit) => {
            (if part == Part::Pale { PALE[hue] } else { DEEP[hue] }, vec![("axis", axis(place, way)), ("lit", flag(lit))])
        }
        Tile::Small(what, way, lit) => {
            let name = if what.tall() { POINTED[hue] } else { DRUSE[hue] };
            (name, vec![("facing", facing(place, way)), kind(what), ("lit", flag(lit))])
        }
        Tile::Dark(way) => (BLACK, vec![("axis", axis(place, way))]),
        Tile::Shade(what, way) => {
            (if what.tall() { BLACK_POINTED } else { BLACK_DRUSE }, vec![("facing", facing(place, way)), kind(what)])
        }
        Tile::Barrel => ("minecraft:barrel", vec![("facing", "up")]),
        Tile::Gold => ("minecraft:raw_gold_block", Vec::new()),
        Tile::Bone(way) => ("minecraft:bone_block", vec![("axis", axis(place, way))]),
        Tile::Diamond if deep => ("minecraft:deepslate_diamond_ore", Vec::new()),
        Tile::Diamond => ("minecraft:diamond_ore", Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_turn_with_the_cave() {
        for turn in 0..8 {
            let place = Place { seed: 0, origin: [0; 3], turn };
            for way in 0..6 {
                let at = place.world(room::SIX[usize::from(way)]);
                let at = room::SIX.iter().position(|side| *side == at).unwrap();
                assert_eq!(facing(place, way), WAYS[at]);
            }
            let along = place.flat([1, 0]);
            assert_eq!(axis(place, Axis::X), if along[0] == 0 { "z" } else { "x" });
        }
    }

    #[test]
    fn sloths_hang_from_large_crystals_only() {
        for (n, name) in HUES.into_iter().enumerate() {
            assert!([CRYSTAL, LOG, PALE, DEEP].iter().all(|all| holds(all[n])));
            assert!([CRYSTAL, PALE, DEEP].iter().all(|all| hue(all[n]) == Some(name)));
            assert!(!holds(DRUSE[n]) && !holds(POINTED[n]));
            assert!(room::GROWTHS.into_iter().all(|what| !holds(small(what, room::HUES[n]))));
        }
        assert!(holds(MILKY) && hue(MILKY).is_none() && !holds("minecraft:stone"));
    }
}
