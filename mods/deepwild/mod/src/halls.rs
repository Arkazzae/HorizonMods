//! Mushroom Halls: a structure under dark forests and mushroom fields, where a giant mushroom at the surface hints at
//! what is below. `layout` draws the hall from a seed, `fungi` keeps its mushrooms alive, `mold` is the danger in the
//! dark, `spores` is what flies in the air, and `solid` gives the mushrooms of the game a body.
mod fungi;
mod layout;
pub mod mold;
pub mod solid;
pub mod spores;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind},
    mobs::Point,
    place::{Drawn, Place, Site},
};
use layout::{Layout, RING, SIDES, Small, Tile, UP, Wall, Way};
use mod_api::*;
use std::sync::Mutex;

pub const ID: &str = "deepwild:mushroom_halls";
/// Points that should all lie under the forest.
const PROBES: [Pos; 9] = [
    [40, 10, 37],
    [16, 21, 37],
    [63, 6, 33],
    [40, 24, 14],
    [40, 12, 64],
    [60, 12, 54],
    [22, 12, 18],
    [40, 30, 37],
    [44, 14, 72],
];
/// Rock that has to stay between the hall and the open sky.
const COVER: i32 = 6;
const COMPASS: [&str; 4] = ["north", "east", "south", "west"];

/// The halls of the chunks that have been loaded, for the Caplings.
static FOUND: Mutex<Vec<Place>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    fungi::register(r);
    mold::register(r);
    spores::register(r);
    cave::register::<Layout>(r, "mushroom_halls");
}
pub fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, part: [Pos; 2]) {
    cave::mend::<Layout>(h, l, piece, part);
}
pub fn found(pieces: &[Compound]) {
    let mut found = FOUND.lock().unwrap();
    if let Some(place) = pieces.first().and_then(Place::read)
        && !found.contains(&place)
    {
        found.push(place);
    }
}
pub fn clear() {
    FOUND.lock().unwrap().clear();
}
/// The middle of the closest fairy ring.
pub fn ring(from: Point) -> Option<Point> {
    let far = |a: &Point| crate::mobs::distance(*a, from);
    let rings = FOUND.lock().unwrap().iter().map(|place| place.world(RING)).collect::<Vec<_>>();
    let middles = rings.into_iter().map(|[x, y, z]| [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]);
    middles.min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// The number of a side after the hall has been turned.
fn turned(place: Place, side: usize) -> usize {
    let side = place.flat(SIDES[side]);
    SIDES.iter().position(|s| *s == side).unwrap_or_default()
}
type Property = (&'static str, &'static str);
fn flag(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}
/// Properties of a block that has something on some of its sides.
fn compass(place: Place, bits: u8) -> impl Iterator<Item = Property> {
    let mut on = [false; 4];
    for side in 0..4 {
        on[turned(place, side)] = bits >> side & 1 == 1;
    }
    COMPASS.into_iter().zip(on.map(flag))
}
fn sides(place: Place, bits: u8, up: bool, down: bool) -> Vec<Property> {
    compass(place, bits).chain([("up", flag(up)), ("down", flag(down))]).collect()
}
/// Where gills run after the hall has been turned.
fn runs(place: Place, way: Way) -> Property {
    let [x, _] = place.flat(if way == Way::X { [1, 0] } else { [0, 1] });
    ("east_west", flag(x != 0))
}

impl Cave for Layout {
    type Tile = Tile;
    const SITE: Site =
        Site { middle: [40, 12, 37], probes: &PROBES, enough: 6, top: layout::Y.end + COVER, any_height: true };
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
        self.outline().collect()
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
        let name = match tile {
            Tile::Air => "minecraft:cave_air",
            Tile::Stone if deep => "minecraft:deepslate",
            Tile::Stone => "minecraft:stone",
            Tile::Cobble if deep => "minecraft:cobbled_deepslate",
            Tile::Tuff | Tile::Cobble => "minecraft:tuff",
            Tile::Basalt => "minecraft:smooth_basalt",
            Tile::Mycelium => "minecraft:mycelium",
            Tile::Podzol => "minecraft:podzol",
            Tile::Dirt => "minecraft:dirt",
            Tile::Coarse => "minecraft:coarse_dirt",
            Tile::Rooted => "minecraft:rooted_dirt",
            Tile::Stem => "minecraft:mushroom_stem",
            Tile::Red(_) => "minecraft:red_mushroom_block",
            Tile::Brown(_) => "minecraft:brown_mushroom_block",
            Tile::RedGills(_) => "deepwild:red_mushroom_gills",
            Tile::BrownGills(_) => "deepwild:brown_mushroom_gills",
            Tile::Inkcap => "deepwild:inkcap_block",
            Tile::Hem(..) => "deepwild:inkcap_hem",
            Tile::Chanterelle(..) => "deepwild:chanterelle_block",
            Tile::Lamp => "deepwild:glowcap_block",
            Tile::Gills(..) => "deepwild:glowcap_gills",
            Tile::Small(Small::Red) => "minecraft:red_mushroom",
            Tile::Small(Small::Brown) => "minecraft:brown_mushroom",
            Tile::Small(Small::Crimson) => "minecraft:crimson_fungus",
            Tile::Small(Small::Warped) => "minecraft:warped_fungus",
            Tile::Small(Small::Chanterelle) => fungi::CHANTERELLE,
            Tile::Small(Small::Inkcap) => fungi::INKCAP,
            Tile::Small(Small::Coral) => fungi::CORAL,
            Tile::Small(Small::Glowcaps) => "deepwild:glowcaps",
            Tile::Wall(Wall::Shelf | Wall::BigShelf, _) => "minecraft:shelf_mushroom",
            Tile::Wall(Wall::Mane, _) => fungi::MANE,
            Tile::Wall(Wall::Oyster, _) => fungi::OYSTER,
            Tile::Hyphae => fungi::HYPHAE,
            Tile::Mold(..) => mold::MOLD,
            Tile::Film(_) => mold::FILM,
        };
        let properties = match tile {
            Tile::Red(bits) | Tile::Brown(bits) => sides(place, bits, true, true),
            Tile::Film(bits) => sides(place, bits, bits & UP != 0, false),
            Tile::RedGills(way) | Tile::BrownGills(way) => vec![runs(place, way)],
            Tile::Hem(bits, way) => compass(place, bits).chain([runs(place, way)]).collect(),
            Tile::Chanterelle(lit, way) | Tile::Gills(lit, way) => vec![("lit", flag(lit)), runs(place, way)],
            Tile::Mold(age, joins) => {
                let joins = joins.into_iter().enumerate().map(|(side, join)| (COMPASS[turned(place, side)], mold::JOINS[usize::from(join)]));
                joins.chain([("age", mold::AGES[usize::from(age)])]).collect()
            }
            Tile::Wall(what, side) => {
                let mut all = vec![("facing", COMPASS[turned(place, usize::from(side))])];
                match what {
                    Wall::Shelf => all.push(("age", "0")),
                    Wall::BigShelf => all.push(("age", "1")),
                    Wall::Mane | Wall::Oyster => {}
                }
                all
            }
            _ => Vec::new(),
        };
        (name, properties)
    }
    fn mended(tile: Tile) -> Option<Tile> {
        tile.rock().then_some(tile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hall_stays_near_its_start() {
        cave::stays_near_its_start::<Layout>();
    }

    #[test]
    fn probes_lie_in_the_open() {
        let layout = Layout::new(5);
        for pos in PROBES {
            assert!(layout.tile(pos).is_some_and(|t| !t.rock()), "{pos:?}");
        }
    }

    #[test]
    fn what_hangs_on_a_wall_turns_with_the_hall() {
        for turn in 0..8 {
            let place = Place { seed: 0, origin: [0; 3], turn };
            for (side, out) in SIDES.into_iter().enumerate() {
                let facing = Layout::block(Tile::Wall(Wall::Mane, side as u8), false, place).1[0].1;
                let [x, _, z] = place.world([out[0], 0, out[1]]);
                let at = SIDES.iter().position(|s| *s == [x, z]).unwrap();
                assert_eq!(facing, COMPASS[at], "{turn} {side}");
                // A film lies on the wall that the same block would look away from.
                let on = Layout::block(Tile::Film(1 << side), false, place).1;
                assert_eq!(on.iter().filter(|(_, v)| *v == "true").collect::<Vec<_>>(), [&(COMPASS[at], "true")]);
            }
        }
    }
}
