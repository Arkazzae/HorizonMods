//! Crystal Caves: burst geodes under dripstone caves, with beams of crystal to walk on and one small geode of black
//! crystal. Each cave has one colour. Saved caves from before keep their hall with trees of crystal.
//! `geodes` draws the cave, `layout` the old hall with the trees of `room`, and `saplings` grows trees of the player.
mod geodes;
mod layout;
mod names;
mod plan;
pub(crate) mod room;
pub mod saplings;
mod small;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind},
    place::{Chambers, Drawn, Place, Site, Version},
};
use geodes::Geodes;
use layout::Layout;
use mod_api::*;
pub use names::{BLACK, BLACK_DRUSE, BLACK_POINTED, HUES, holds, hue};
use room::Hue;

pub const ID: &str = "deepwild:crystal_caves";
/// Rock that has to stay between the cave and the open sky.
const COVER: i32 = 6;

pub fn register(r: &mut dyn Registrar) {
    saplings::register(r);
    small::register(r);
    cave::register::<Crystals>(r, "crystal_caves");
}
pub fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, part: [Pos; 2]) {
    cave::mend::<Crystals>(h, l, piece, part);
}

/// The colour of the crystals around a place. Looks at every second block.
pub fn near(h: &dyn ServerHost, l: LevelRef, at: Pos) -> Option<&'static str> {
    let mut around: Vec<Pos> = (0..1331).map(|n| [n % 11, n / 11 % 11, n / 121].map(|v| v * 2 - 10)).collect();
    around.sort_by_key(|d| d.iter().map(|v| v * v).sum::<i32>());
    around.into_iter().find_map(|d| {
        let block = l.block(h, std::array::from_fn(|i| at[i] + d[i]))?;
        hue(&block.id(h).to_string())
    })
}

/// A cave of today, or one from before the geodes.
enum Crystals {
    Geodes(Geodes),
    Hall(Layout),
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Tile {
    Geode(Hue, geodes::Tile),
    Hall(room::Tile),
}

/// The middle of the large geode and a ring around it.
fn probes(_: u64) -> Vec<Pos> {
    let [x, y, z] = geodes::MIDDLE;
    let ring = [[48, 0], [34, 34], [0, 48], [-34, 34], [-48, 0], [-34, -34], [0, -48], [34, -34]];
    [[0, 0]].into_iter().chain(ring).map(|[a, b]| [x + a, y, z + b]).collect()
}

impl Cave for Crystals {
    type Tile = Tile;
    const SITE: Site =
        Site { middle: geodes::MIDDLE, probes, enough: 5, top: geodes::SIZE[1] + COVER, any_height: true };
    const SPILLED: &[&str] = &["minecraft:dripstone_block", "minecraft:pointed_dripstone"];
    const NEWEST: Version = Version::Geodes;

    fn draw(seed: u64) -> Self {
        Self::Geodes(Geodes::new(seed))
    }
    fn versioned(seed: i64, version: Version) -> Self {
        match version {
            Version::Geodes => Self::draw(seed as u64),
            version => Self::Hall(Layout::build(seed as u64, version)),
        }
    }
    fn drawn() -> &'static Drawn<Self> {
        static DRAWN: Drawn<Crystals> = Drawn::new();
        &DRAWN
    }
    /// Keeps away from trial chambers, which would cut through the geodes.
    fn place(context: &mut dyn GenerationContext) -> Option<Place> {
        let chambers = Chambers::near(context.seed(), context.chunk());
        let clear = |place: Place| chambers.leave(place.world([0; 3]), place.world(geodes::SIZE.map(|n| n - 1)));
        Place::search_where(context, &Self::SITE, clear, Self::fits)
    }
    fn tile(&self, at: Pos) -> Option<Tile> {
        match self {
            Self::Geodes(cave) => cave.tile(at).map(|tile| Tile::Geode(cave.hue, tile)),
            Self::Hall(hall) => hall.tile(at).map(Tile::Hall),
        }
    }
    fn outline(&self) -> Vec<([i32; 2], [i32; 2])> {
        match self {
            Self::Geodes(cave) => cave.outline(),
            Self::Hall(hall) => hall.outline(),
        }
    }
    fn loose(&self, at: Pos) -> bool {
        match self {
            Self::Geodes(cave) => cave.loose(at),
            Self::Hall(hall) => hall.loose(at),
        }
    }
    fn every() -> Vec<Tile> {
        let geodes = room::HUES.into_iter().flat_map(|hue| geodes::Tile::every().into_iter().map(move |tile| Tile::Geode(hue, tile)));
        geodes.chain(room::Tile::every().into_iter().map(Tile::Hall)).collect()
    }
    fn kind(tile: Tile) -> Kind {
        match tile {
            Tile::Geode(_, geodes::Tile::Air) | Tile::Hall(room::Tile::Air) => Kind::Air,
            Tile::Geode(_, tile) if tile.plain() => Kind::Plain,
            Tile::Hall(tile) if tile.plain() => Kind::Plain,
            _ => Kind::Other,
        }
    }
    fn block(tile: Tile, deep: bool, place: Place) -> Block {
        match tile {
            Tile::Geode(hue, tile) => names::geode(tile, hue, deep, place),
            Tile::Hall(tile) => names::hall(tile, deep, place),
        }
    }
    fn mended(tile: Tile) -> Option<Tile> {
        (tile != Tile::Hall(room::Tile::Water)).then_some(tile)
    }
    fn grows(tile: Tile) -> Option<Pos> {
        let way = match tile {
            Tile::Geode(_, geodes::Tile::Small(_, way, _) | geodes::Tile::Shade(_, way)) => way,
            Tile::Hall(tile) => match tile.dark() {
                room::Tile::Small(_, _, way) => way,
                _ => return None,
            },
            _ => return None,
        };
        Some(room::SIX[usize::from(way)])
    }
    fn saved(tile: Tile) -> Option<Compound> {
        let text = |s: &str| Tag::String(s.into());
        matches!(tile, Tile::Hall(room::Tile::Barrel) | Tile::Geode(_, geodes::Tile::Barrel)).then(|| {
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
        cave::stays_near_its_start::<Crystals>();
    }

    #[test]
    fn saved_halls_keep_their_trees() {
        for version in [Version::Original, Version::Current] {
            assert!(matches!(Crystals::versioned(5, version), Crystals::Hall(_)));
        }
        assert!(matches!(Crystals::versioned(5, Version::Geodes), Crystals::Geodes(_)));
    }

    /// The names and the properties of every block are in its blockstate file.
    #[test]
    fn every_block_has_its_files() {
        for tile in Crystals::every() {
            let (name, properties) = Crystals::block(tile, true, Place { seed: 0, origin: [0; 3], turn: 0 });
            let Some(name) = name.strip_prefix("deepwild:") else { continue };
            let file = std::path::Path::new("assets/deepwild/blockstates").join(format!("{name}.json"));
            let states = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{name}: {e}"));
            for (key, value) in properties {
                assert!(key == "lit" || states.contains(&format!("{key}={value}")), "{name} has no {key}={value}");
            }
        }
    }
}
