//! Hidden Oasis: a structure under deserts and badlands. A canyon leads down to two loops of caves around a pool, and
//! glass that lightning made brings daylight there. `layout` draws the caves from a seed, this file finds a place for
//! them away from `nests`, `light` is what the glass does, `plants` keeps its plants alive, and `fauna` its animals.
pub mod fauna;
mod layout;
mod light;
mod nests;
mod plants;

use crate::{
    Pos,
    cave::{self, Block, Cave, Kind, Spot},
    place::{Drawn, Place, Site},
};
#[cfg(test)]
pub use fauna::{ANTLION, JERBOA, LACEWING, SANDGROUSE};
use layout::{Band, GROUND, INSIDE, Key, Layout, MID, Plan, SIDES, SKY, Tile, UP};
use mod_api::*;
use std::{collections::HashMap, sync::OnceLock};

pub const ID: &str = "deepwild:hidden_oasis";
/// The ground may lie so much lower or higher than at the mouth of the canyon, along the canyon and above the caves.
const LEVEL: std::ops::RangeInclusive<i32> = -10..=22;
const ROOF: std::ops::RangeInclusive<i32> = -12..=SKY - GROUND - 2;
/// So many drawings are tried in one place, each of them turned in eight ways.
const DRAWINGS: i64 = 4;
/// Free blocks between the lowest cave and the bottom of the world.
const BOTTOM: i32 = 5;
/// Glass of the same oasis is looked at when a chunk this far away was loaded.
const NEAR: i32 = 12;
type Property = (&'static str, &'static str);

/// Whether Food & Festivities is there with its date palms. Without it, jungle wood stands in for them.
static PALMS: OnceLock<bool> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, cx: &RegistrationContext) {
    let _ = PALMS.set(cx.mods().get("foodandfestivities").is_some());
    fauna::register(r);
    light::register(r);
    plants::register(r);
    cave::register::<Layout>(r, "hidden_oasis");
}
pub fn clear() {
    light::clear();
    fauna::clear();
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    plants::tick(h, l);
    light::tick(h, l);
    fauna::tick(h, l);
}
pub fn strike(h: &dyn ServerHost, e: &LightningStrikeEvent<'_>) {
    light::strike(h, e.pos);
}
pub fn mend(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, part: [Pos; 2]) {
    cave::mend::<Layout>(h, l, piece, part);
}
/// A chunk of an oasis was loaded: its glass has to learn what time it is.
pub fn found(h: &dyn ServerHost, l: LevelRef, pieces: &[Compound], [x, z]: [i32; 2]) {
    let (Some(place), Some(now)) = (pieces.first().and_then(Place::read), l.game_time(h)) else { return };
    let cave = Layout::drawn().get(place.seed);
    let cave = cave.get_or_init(|| Layout::draw(place.seed as u64));
    let close = |at: i32, chunk: i32| (at - chunk * 16 - 8).abs() <= NEAR;
    let glass = cave.bolts.iter().map(|at| place.world(*at));
    light::loaded(glass.filter(|at| close(at[0], x) && close(at[2], z)), now);
}

fn flag(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}
/// The sides of a piece of glass after the oasis has been turned.
fn joins(place: Place, bits: u8) -> [bool; 6] {
    let mut on = [false; 6];
    for (side, [x, y, z]) in SIDES.into_iter().enumerate() {
        let [x, z] = place.flat([x, z]);
        on[SIDES.iter().position(|by| *by == [x, y, z]).unwrap_or_default()] = bits >> side & 1 == 1;
    }
    on
}
fn glass(name: &'static str, place: Place, bits: u8) -> Block {
    let glow = (name == light::TUBE).then_some(("glow", "dark"));
    (name, light::properties(joins(place, bits)).chain(glow).collect())
}
fn band(band: Band) -> &'static str {
    match band {
        Band::Smooth => "minecraft:smooth_sandstone",
        Band::Sandstone => "minecraft:sandstone",
        Band::RedSmooth => "minecraft:smooth_red_sandstone",
        Band::RedSandstone => "minecraft:red_sandstone",
        Band::Clay => "minecraft:terracotta",
        Band::Orange => "minecraft:orange_terracotta",
        Band::White => "minecraft:white_terracotta",
        Band::Yellow => "minecraft:yellow_terracotta",
    }
}

impl Cave for Layout {
    type Tile = Tile;
    // It has its own search, see `place`.
    const SITE: Site = Site { middle: [MID, GROUND, MID], probes: |_| vec![], enough: 0, top: 0, any_height: false };
    const INSIDE: i32 = INSIDE;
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
        if tile == Tile::Air { Kind::Air } else { Kind::Other }
    }
    fn block(tile: Tile, deep: bool, place: Place) -> Block {
        let palms = PALMS.get() == Some(&true);
        let palm = |own, other| if palms { own } else { other };
        let name = match tile {
            Tile::Tube(bits) => return glass(light::TUBE, place, bits),
            Tile::Vein(rock, bits) => return glass(light::host(band(rock)), place, bits),
            Tile::SandVein(bits) => return glass(light::host("minecraft:sand"), place, bits),
            Tile::Buried(bits) => {
                return glass(light::host(if deep { "minecraft:deepslate" } else { "minecraft:stone" }), place, bits);
            }
            Tile::Air => "minecraft:air",
            Tile::Water => "minecraft:water",
            Tile::Sand => "minecraft:sand",
            Tile::RedSand => "minecraft:red_sand",
            Tile::Wet => "deepwild:wet_sand",
            Tile::Sprout => "deepwild:sprouting_sand",
            Tile::Rock(rock) => band(rock),
            Tile::Shard => "deepwild:fulgurite_shard",
            Tile::Fall(_) => "deepwild:sandfall",
            Tile::Loose(_) => "deepwild:loose_sand",
            Tile::Stalk => "deepwild:papyrus_stalk",
            Tile::Papyrus => "deepwild:papyrus",
            Tile::Pear => "deepwild:prickly_pear",
            Tile::Queen => "deepwild:night_queen",
            Tile::Firefly => "minecraft:firefly_bush",
            Tile::DeadBush => "minecraft:dead_bush",
            Tile::ShortGrass => "minecraft:short_dry_grass",
            Tile::TallGrass => "minecraft:tall_dry_grass",
            Tile::Log => palm("foodandfestivities:trunk", "minecraft:jungle_log"),
            Tile::Leaves => palm("foodandfestivities:leaves", "minecraft:jungle_leaves"),
            Tile::Dates => palm("foodandfestivities:cluster", "minecraft:jungle_leaves"),
            Tile::Barrel => "minecraft:barrel",
            Tile::Planks => "minecraft:stripped_acacia_log",
            Tile::Suspicious => "minecraft:suspicious_sand",
            Tile::Rim => "minecraft:smooth_sandstone_slab",
        };
        let properties = match tile {
            Tile::Fall(foot) => vec![("part", if foot { "foot" } else { "body" })],
            Tile::Loose(high) => vec![("layers", LAYERS[usize::from(high) - 1])],
            Tile::Pear => vec![("ripe", "true")],
            Tile::Leaves | Tile::Dates if !palms => vec![("persistent", "true")],
            Tile::Barrel => vec![("facing", "up")],
            _ => Vec::new(),
        };
        (name, properties)
    }
    fn mended(tile: Tile) -> Option<Tile> {
        matches!(tile, Tile::Rock(_)).then_some(tile)
    }
    fn saved(tile: Tile) -> Option<Compound> {
        let (id, loot) = match tile {
            Tile::Barrel => ("minecraft:barrel", "deepwild:chests/lost_caravan"),
            Tile::Suspicious => ("minecraft:brushable_block", "deepwild:archaeology/lost_caravan"),
            _ => return None,
        };
        let text = |text: &str| Tag::String(text.into());
        Some(Compound::from([("id".into(), text(id)), ("LootTable".into(), text(loot))]))
    }

    /// Glass lies in the very rock it runs through, and ends right above the ground.
    fn minds(tile: Tile, outside: bool) -> bool {
        matches!(tile, Tile::Buried(_) | Tile::Rim) || outside && matches!(tile, Tile::Tube(_) | Tile::Vein(..) | Tile::SandVein(_))
    }
    fn fitted(tile: Tile, Spot { old, above }: Spot, place: Place) -> Option<Block> {
        let bits = match tile {
            Tile::Rim => return (above == 0).then(|| Self::block(tile, false, place)),
            Tile::Tube(bits) | Tile::Vein(_, bits) | Tile::SandVein(bits) | Tile::Buried(bits) => bits,
            _ => return None,
        };
        if above > 0 {
            return None;
        }
        let bits = if above == 0 { bits & !UP } else { bits };
        let sandy = matches!(old, "minecraft:sand" | "minecraft:red_sand");
        let open = above == 0 || matches!(old, "minecraft:air" | "minecraft:cave_air" | "minecraft:water" | "minecraft:lava");
        let name = match tile {
            _ if open => light::TUBE,
            Tile::Tube(_) => light::TUBE,
            // The rock around it was painted.
            Tile::Vein(rock, _) if !sandy && !old.ends_with("terracotta") => light::host(band(rock)),
            _ => light::host(old),
        };
        Some(glass(name, place, bits))
    }
    /// Near the ground the walls are what the land is made of. The coloured rock only starts further down.
    fn in_land(tile: Tile, old: &str) -> Option<Tile> {
        let red = old.ends_with("terracotta") || old.starts_with("minecraft:red_sand");
        match tile {
            Tile::Rock(_) if red || old == "minecraft:sandstone" => None,
            Tile::Rock(_) if old == "minecraft:sand" => Some(Tile::Rock(Band::Sandstone)),
            Tile::Sand if red => Some(Tile::RedSand),
            _ => Some(tile),
        }
    }
    fn fittings() -> Vec<&'static str> {
        light::HOSTS.into_iter().map(|(_, host)| host).collect()
    }

    /// Looks for fairly level desert with no other cave biome below it. The list of biomes in the structure's file also
    /// has rivers, because an oasis may lie under one.
    fn place(context: &mut dyn GenerationContext) -> Option<Place> {
        let chunk = context.chunk();
        let seed = context.random().next_long();
        let middle = [chunk.x * 16 + 8, chunk.z * 16 + 8];
        let mut known = HashMap::<[i32; 2], (i32, bool)>::new();
        // The first free block above the ground, and whether there is no water on it.
        let mut ground = |context: &mut dyn GenerationContext, at @ [x, z]: [i32; 2]| {
            *known.entry(at).or_insert_with(|| {
                let ground = context.base_height(x, z, HeightmapType::OceanFloorWg);
                (ground, context.base_height(x, z, HeightmapType::WorldSurfaceWg) == ground)
            })
        };
        let (high, dry) = ground(context, middle);
        if !dry || !context.column_has_valid_biome(middle[0], middle[1], high, high) {
            return None;
        }
        let mut nests = None;
        (0..DRAWINGS * 8).find_map(|n| {
            let seed = seed.wrapping_add(n / 8);
            let plan = Plan::new(seed as u64);
            let mut place = Place::around([middle[0], 0, middle[1]], [MID, 0, MID], seed, ((n ^ seed) & 7) as u8);
            let at = |[x, z]: [i32; 2]| {
                let [x, _, z] = place.world([x, 0, z]);
                [x, z]
            };
            let (mouth, dry) = ground(context, at(plan.mouth()));
            let low = mouth - GROUND;
            if !dry || low < context.min_y() + BOTTOM {
                return None;
            }
            // The canyon and the well are open to the sky, everything else only has glass.
            let rooms = plan.rooms.iter().map(|room| ([room.x as i32, room.z as i32], room.y, room.key == Key::Cistern));
            let gorge = plan.gorge().map(|spot| (spot, GROUND, true));
            for (spot, y, open) in rooms.chain(gorge) {
                let [x, z] = at(spot);
                let (ground, dry) = ground(context, [x, z]);
                let level = if y == GROUND { LEVEL } else { ROOF };
                let fits = level.contains(&(ground - mouth)) && (dry || !open);
                if !fits || !context.column_has_valid_biome(x, z, low + y, low + y) {
                    return None;
                }
            }
            place.origin[1] = low;
            let nests = nests.get_or_insert_with(|| nests::around(context));
            let cut = !nests.is_empty() && {
                let drawn = Self::drawn().get(seed);
                let cave = drawn.get_or_init(|| Self::draw(seed as u64));
                let columns = || cave.outline().map(|([x, z], [low, high])| {
                    let [[x, low, z], [_, high, _]] = [low, high].map(|y| place.world([x, y, z]));
                    ([x, z], [low, high])
                });
                nests.iter().any(|nest| nests::meets(nest, columns()))
            };
            (!cut).then_some(place)
        })
    }
}
const LAYERS: [&str; 8] = ["l1", "l2", "l3", "l4", "l5", "l6", "l7", "l8"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oasis_stays_near_its_start() {
        // The game looks for the starts of a chunk within eight chunks.
        for seed in [5, 6, 7] {
            let outline: Vec<_> = Layout::new(seed).outline().collect();
            for turn in 0..8 {
                let place = Place::around([8, 0, 8], [MID, 0, MID], 5, turn);
                for ([x, z], _) in &outline {
                    let [x, _, z] = place.world([*x, 0, *z]);
                    assert!((x >> 4).abs().max((z >> 4).abs()) <= 8, "{x} {z}");
                }
            }
        }
    }

    #[test]
    fn glass_turns_with_the_oasis() {
        for turn in 0..8 {
            let place = Place { seed: 0, origin: [0; 3], turn };
            for (side, by) in SIDES.into_iter().enumerate() {
                let on = joins(place, 1 << side);
                assert_eq!(on.iter().filter(|on| **on).count(), 1);
                assert_eq!(SIDES[on.iter().position(|on| *on).unwrap()], place.world(by));
            }
        }
    }

    #[test]
    fn glass_fits_into_the_ground() {
        let place = Place { seed: 0, origin: [0; 3], turn: 0 };
        let fitted = |tile, old, above| Layout::fitted(tile, Spot { old, above }, place).map(|(name, _)| name);
        let through = Tile::Buried(UP | layout::DOWN);
        assert_eq!(fitted(through, "minecraft:stone", -9), Some("deepwild:fulgurite_stone"));
        assert_eq!(fitted(through, "minecraft:sand", -1), Some("deepwild:fulgurite_sand"));
        assert_eq!(fitted(through, "minecraft:cave_air", -20), Some(light::TUBE));
        assert_eq!(fitted(through, "minecraft:air", 1), None);
        let (name, properties) = Layout::fitted(through, Spot { old: "minecraft:dead_bush", above: 0 }, place).unwrap();
        assert_eq!(name, light::TUBE);
        assert!(properties.contains(&("up", "false")) && properties.contains(&("down", "true")));
        assert_eq!([-1, 0, 1].map(|above| fitted(Tile::Rim, "minecraft:air", above).is_some()), [false, true, false]);
    }

    #[test]
    fn walls_match_the_land() {
        let rock = Tile::Rock(Band::Smooth);
        assert_eq!(Layout::in_land(rock, "minecraft:orange_terracotta"), None);
        assert_eq!(Layout::in_land(rock, "minecraft:stone"), Some(rock));
        assert_eq!(Layout::in_land(rock, "minecraft:sand"), Some(Tile::Rock(Band::Sandstone)));
        assert_eq!(Layout::in_land(Tile::Sand, "minecraft:red_sand"), Some(Tile::RedSand));
        assert_eq!(Layout::in_land(Tile::Sand, "minecraft:sand"), Some(Tile::Sand));
    }

    #[test]
    fn every_room_has_its_plan() {
        let plan = Plan::new(3);
        for key in [Key::Oasis, Key::Cistern, Key::Caravan] {
            assert_eq!(plan.room(key).key, key);
        }
    }
}
