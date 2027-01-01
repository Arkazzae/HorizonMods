use super::{
    carve::{Fill, Plan, World, carve},
    chart::{BOTTOM, Chart, WATER},
    grow::{blocks, grow},
};
use crate::Pos;
use std::collections::{HashMap, HashSet};

const SEED: i64 = 5;
/// Hills with a few dry caves and one with lava, so that the water has something to run into.
#[derive(Default)]
struct Hills {
    put: HashMap<Pos, &'static str>,
    chunk: [i32; 2],
}
fn ground(x: i32, z: i32) -> i32 {
    84 + ((x as f32 / 60.).sin() * 22. + (z as f32 / 47.).cos() * 16.) as i32
}
fn hole(at: Pos) -> bool {
    let [x, y, z] = at.map(|v| v as f32);
    (x / 9.).sin() + (y / 7.).sin() + (z / 8.).cos() > 1.7
}
impl Hills {
    fn at(&self, at: Pos) -> &'static str {
        self.put.get(&at).copied().unwrap_or_else(|| match at[1] {
            ..=-61 => "minecraft:bedrock",
            y if y >= ground(at[0], at[2]) => "minecraft:air",
            ..-40 if hole(at) => "minecraft:lava",
            _ if hole(at) => "minecraft:cave_air",
            y if y >= ground(at[0], at[2]) - 3 => "minecraft:dirt",
            ..0 => "minecraft:deepslate",
            _ => "minecraft:stone",
        })
    }
}
impl World for Hills {
    fn height(&mut self, x: i32, z: i32) -> Option<i32> {
        Some(ground(x, z))
    }
    fn name(&mut self, at: Pos) -> &'static str {
        self.at(at)
    }
    fn put(&mut self, at: Pos, name: &'static str) {
        assert_eq!([at[0] >> 4, at[2] >> 4], self.chunk, "a chunk changed another one");
        self.put.insert(at, name);
    }
}
fn middle() -> [i32; 2] {
    let chart = Chart::of(SEED);
    let all = (-3..3).flat_map(|x| (-3..3).map(move |z| [x * 800, z * 800]));
    all.filter_map(|[x, z]| chart.near(x, z)).map(|sea| sea.middle).next().expect("no sea near the start of the world")
}
/// The squares of chunks that the tests carve: the shore with its caves, and the deep.
fn carved(at: [i32; 2], order: impl Fn(Vec<[i32; 2]>) -> Vec<[i32; 2]>) -> Hills {
    let mut world = Hills::default();
    let [x, z] = at.map(|v| v >> 4);
    for chunk in order((-3..3).flat_map(|a| (-3..3).map(move |b| [x + a, z + b])).collect()) {
        world.chunk = chunk;
        carve(&mut world, SEED, chunk);
    }
    world
}
fn places() -> [[i32; 2]; 3] {
    let [x, z] = middle();
    [[x, z], [x - 255, z + 10], [x + 30, z - 350]]
}

#[test]
fn water_stays_where_it_is() {
    for place in places() {
        let world = carved(place, |all| all);
        let [low, high] = [-3, 3].map(|v| place.map(|n| ((n >> 4) + v) * 16));
        let within = |at: Pos| at[0] > low[0] && at[0] < high[0] - 1 && at[2] > low[1] && at[2] < high[1] - 1;
        let mut wet = 0;
        for (at, _) in world.put.iter().filter(|(at, name)| **name == "minecraft:water" && within(**at)) {
            wet += 1;
            assert!(at[1] <= WATER, "water over the sea at {at:?}");
            for by in [[0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
                let next = std::array::from_fn(|i| at[i] + by[i]);
                let name = world.at(next);
                assert!(!name.ends_with("air"), "water at {at:?} would run to {next:?}");
            }
            for by in [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
                assert_ne!(world.at(std::array::from_fn(|i| at[i] + by[i])), "minecraft:lava", "lava at {at:?}");
            }
        }
        assert!(wet > 4_000, "only {wet} blocks of water around {place:?}");
    }
}

#[test]
fn chunks_fit_together_in_any_order() {
    let [deep, ..] = places();
    let [a, b] = [carved(deep, |all| all), carved(deep, |all| all.into_iter().rev().collect())];
    assert!(a.put == b.put);
}

#[test]
fn the_sea_is_deep_and_its_caves_lead_to_it() {
    let chart = Chart::of(SEED);
    let [x, z] = middle();
    let sea = chart.near(x, z).unwrap();
    let floors: Vec<f32> = (-16..16).flat_map(|a| (-16..16).map(move |b| [x + a * 14, z + b * 14])).map(|[x, z]| sea.column(x, z, 200).floor).collect();
    assert!(floors.iter().any(|floor| *floor < BOTTOM as f32 + 6.));
    let net = sea.net();
    assert!(net.streams.len() > 30 && net.pockets.len() > 60 && net.wells.len() > 8);
    for stream in &net.streams {
        let [from, to] = [0, stream.points.len() - 1].map(|n| stream.points[n].map(|v| v as i32));
        assert!(sea.inside(to[0], to[2]) > sea.inside(from[0], from[2]) - 60., "{from:?} to {to:?}");
    }
}

#[test]
fn a_well_reaches_the_sky() {
    let chart = Chart::of(SEED);
    let [x, z] = middle();
    let sea = chart.near(x, z).unwrap();
    let mut open = 0;
    for [x, y, z] in sea.net().wells.iter().filter(|[x, _, z]| (64..=88).contains(&ground(*x, *z))) {
        let plan = Plan::new(SEED, [x >> 4, z >> 4], |x, z| Some(ground(x, z))).unwrap();
        let line: HashSet<Fill> = (*y..ground(*x, *z)).map(|up| plan.get([*x, up, *z])).collect();
        assert!(!line.contains(&Fill::Rock), "the well at {x} {z} is closed");
        open += 1;
    }
    assert!(open > 2, "{open}");
}

#[test]
fn plants_stand_hang_and_stay_in_the_water() {
    let mut count: HashMap<&str, usize> = HashMap::new();
    let known: HashSet<&str> = blocks().collect();
    for place in places() {
        let mut world = carved(place, |all| all);
        let [x, z] = place.map(|v| v >> 4);
        let bare = world.put.clone();
        for chunk in (-3..3).flat_map(|a| (-3..3).map(move |b| [x + a, z + b])) {
            world.chunk = chunk;
            assert_eq!(grow(&mut world, SEED, chunk), Some(true));
        }
        let plain = |at: Pos| world.at(at).split('[').next().unwrap_or_default();
        for (at @ [x, y, z], name) in world.put.iter().filter(|(at, name)| bare.get(*at) != Some(*name)) {
            assert!(known.contains(name), "{name} is not declared");
            *count.entry(plain(*at)).or_default() += 1;
            let [above, below] = [1, -1].map(|by| plain([*x, y + by, *z]));
            let bare = |name: &str| name == "minecraft:water" || name.ends_with("air");
            match plain(*at) {
                "deepwild:star_kelp" => assert!(matches!(above, "deepwild:star_kelp" | "deepwild:star_bud") && !bare(below), "{at:?}"),
                "deepwild:star_bud" => assert!(above == "minecraft:water" && below == "deepwild:star_kelp", "{at:?}"),
                "deepwild:tube_worms" | "deepwild:ribbon_weed" => assert!(!bare(below), "{name} over {below} at {at:?}"),
                "deepwild:air_bell" | "deepwild:air_bell_stem" => assert!(!bare(above), "{name} under {above} at {at:?}"),
                "minecraft:bubble_column" => assert!(matches!(below, "deepwild:vent" | "minecraft:bubble_column"), "{at:?} over {below}"),
                _ => {}
            }
        }
    }
    for name in ["deepwild:star_bud", "deepwild:vent", "deepwild:tube_worms", "deepwild:ribbon_weed", "deepwild:air_bell", "minecraft:pointed_dripstone"] {
        assert!(count.get(name).is_some_and(|n| *n > 4), "{name}: {count:?}");
    }
}

#[test]
fn a_crack_is_a_hole_in_a_wall_beside_water() {
    let [_, [x, z], _] = places();
    let plans = (-6..6).flat_map(|a| (-6..6).map(move |b| [(x >> 4) + a, (z >> 4) + b])).filter_map(|chunk| Plan::new(SEED, chunk, |x, z| Some(ground(x, z))));
    let mut found = 0;
    for plan in plans {
        let Some(den) = plan.den else { continue };
        found += 1;
        let [x, y, z] = den.at;
        let at = |deep: i32, rise: i32, side: i32| plan.get([x - den.out[0] * deep + den.out[1] * side, y + rise, z - den.out[1] * deep + den.out[0] * side]);
        assert_eq!([at(-1, 0, 0), at(0, 0, 0), at(1, 0, 0), at(2, 0, 0)], [Fill::Water, Fill::Water, Fill::Water, Fill::Rock]);
        assert!([at(0, 1, 0), at(0, -1, 0), at(0, 0, 1), at(0, 0, -1)].iter().all(|fill| *fill == Fill::Rock));
    }
    assert!(found > 5, "{found}");
}
