//! Carves the Storm Caves. A feature does it, so the caves are there before structures, ores and plants, and it can see
//! the water around them. Every chunk only changes itself.
use super::{
    DIMENSION,
    light::{self, SIDES, TUBE},
    plan::{self, Bolt, Near, Passage, Quick, SHELL, beside, chance, noise},
    plants::{FLOWER, STONES},
};
use crate::Pos;
use mod_api::*;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

pub const DESERT: &str = "minecraft:desert";
pub const BADLANDS: [&str; 3] = ["minecraft:badlands", "minecraft:eroded_badlands", "minecraft:wooded_badlands"];
/// The land is looked at in squares of four blocks, this many beyond the chunk. Passages get thin where it ends.
const MARGIN: i32 = 4;
const WIDE: usize = (4 + 2 * MARGIN) as usize;
/// A slot is open to the sky where its floor lies less than this under the ground.
const SHALLOW: i32 = 15;
const SHARD: &str = "deepwild:fulgurite_shard";
pub const GRASS: [&str; 3] = ["minecraft:short_dry_grass", "minecraft:tall_dry_grass", "minecraft:dead_bush"];

/// The layers of the walls, from below.
const PALE: [&str; 18] = [
    "smooth_sandstone", "sandstone", "smooth_sandstone", "smooth_sandstone", "sandstone", "orange_terracotta", "smooth_sandstone", "sandstone",
    "smooth_sandstone", "white_terracotta", "smooth_sandstone", "sandstone", "smooth_sandstone", "yellow_terracotta", "smooth_sandstone", "sandstone",
    "terracotta", "smooth_sandstone",
];
const RED: [&str; 16] = [
    "red_sandstone", "smooth_red_sandstone", "orange_terracotta", "smooth_red_sandstone", "red_sandstone", "terracotta", "smooth_red_sandstone",
    "yellow_terracotta", "red_sandstone", "smooth_red_sandstone", "orange_terracotta", "terracotta", "red_sandstone", "white_terracotta",
    "smooth_red_sandstone", "orange_terracotta",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Land {
    Other,
    Desert,
    Badlands,
}
/// What is in the world before the caves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Old {
    Air,
    Fluid,
    /// Stone that gets the colours of the desert near a passage.
    Plain,
    /// Rock that keeps its colour.
    Rock,
    /// Sand and gravel, which would fall into a passage.
    Heap,
    Other,
}
fn old(name: &str) -> Old {
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "air" | "cave_air" | "void_air" => Old::Air,
        "water" | "lava" | "seagrass" | "tall_seagrass" | "kelp" | "kelp_plant" | "bubble_column" => Old::Fluid,
        "stone" | "granite" | "diorite" | "andesite" | "dirt" | "coarse_dirt" => Old::Plain,
        "deepslate" | "tuff" | "calcite" | "sandstone" | "red_sandstone" | "dripstone_block" | "smooth_basalt" => Old::Rock,
        "sand" | "red_sand" | "gravel" | "suspicious_sand" => Old::Heap,
        name if name.ends_with("terracotta") && !name.contains("glazed") => Old::Rock,
        _ => Old::Other,
    }
}

/// The world as the caves need it, so that tests can do without the game.
trait World {
    /// What a block is, and the block with glass that fits into it.
    fn look(&mut self, at: Pos) -> (Old, &'static str);
    fn height(&mut self, x: i32, z: i32) -> Option<i32>;
    fn land(&mut self, at: Pos) -> Land;
    fn put(&mut self, at: Pos, name: &str, properties: &[(&str, &str)]) -> bool;
}

pub struct Caves(HashMap<&'static str, BlockKey>);
pub fn register(r: &mut dyn Registrar) {
    let rocks = light::HOSTS.into_iter().flat_map(|(rock, host)| [rock, host]);
    let all = rocks.chain(GRASS).chain([TUBE, SHARD, FLOWER, STONES, "minecraft:air", "minecraft:cave_air"]);
    let keys = all.map(|name| (name, r.block_key(name))).collect();
    r.register_feature_type("storm_caves", vec![], Caves(keys));
}
impl FeatureType for Caves {
    fn place(&self, context: &mut dyn FeatureContext, origin: Pos) -> Result<bool, FeatureError> {
        if context.dimension() != Some(DIMENSION) {
            return Ok(false);
        }
        let Some(seed) = context.seed() else { return Ok(false) };
        Ok(carve(&mut Region { context, keys: &self.0, known: HashMap::new() }, seed, [origin[0] >> 4, origin[2] >> 4]).unwrap_or(false))
    }
}
struct Region<'a> {
    context: &'a mut dyn FeatureContext,
    keys: &'a HashMap<&'static str, BlockKey>,
    known: HashMap<BlockState, (Old, &'static str)>,
}
impl World for Region<'_> {
    fn look(&mut self, at: Pos) -> (Old, &'static str) {
        let Some(state) = self.context.block(at) else { return (Old::Other, TUBE) };
        *self.known.entry(state).or_insert_with(|| {
            let name = self.context.metadata().name(state.block()).unwrap_or_default();
            (old(name), light::host(name))
        })
    }
    fn height(&mut self, x: i32, z: i32) -> Option<i32> {
        self.context.height(HeightmapType::WorldSurfaceWg, x, z)
    }
    fn land(&mut self, at: Pos) -> Land {
        let at = at.map(|v| v >> 2);
        if self.context.noise_biome_is(at, DESERT) == Some(true) {
            Land::Desert
        } else if BADLANDS.iter().any(|id| self.context.noise_biome_is(at, id) == Some(true)) {
            Land::Badlands
        } else {
            Land::Other
        }
    }
    fn put(&mut self, at: Pos, name: &str, properties: &[(&str, &str)]) -> bool {
        let Some(key) = self.keys.get(name) else { return false };
        let state = self.context.state_with(*key, properties);
        self.context.set_block(at, state, BlockUpdateFlags::CLIENTS)
    }
}

/// The open ends of the glass in a chunk, where the light falls out.
pub fn tips(seed: i64, chunk: [i32; 2]) -> Vec<Pos> {
    bolts(seed, chunk).into_iter().map(|b| [b.at[0], b.roof - b.hang, b.at[1]]).collect()
}
fn bolts(seed: i64, chunk: [i32; 2]) -> Vec<Bolt> {
    let all = plan::lights(seed, chunk);
    all.iter().flat_map(|l| &l.bolts).filter(|b| b.at.map(|v| v >> 4) == chunk).copied().collect()
}

/// A column of the chunk: the ground, how far the desert is around it, and the passages under it.
struct Column {
    ground: i32,
    thin: f32,
    land: Land,
    near: Vec<(Arc<Passage>, Near, Option<f32>)>,
}
impl Column {
    fn depth(&self, at: Pos) -> f32 {
        self.near.iter().map(|(p, near, top)| p.depth(at, *near, self.thin, *top)).fold(f32::MIN, f32::max)
    }
    /// Whether a block lies in a slot that is open to the sky.
    fn is_slot(&self) -> bool {
        self.near.iter().any(|(_, _, top)| top.is_some())
    }
}

struct Chunk<'a> {
    world: &'a mut dyn World,
    seed: u64,
    /// The blocks that were asked for, as they were before the caves.
    before: HashMap<Pos, (Old, &'static str), Quick>,
    /// What the caves put there, by the name of its rock.
    now: HashMap<Pos, &'static str, Quick>,
}
const AIR: &str = "minecraft:cave_air";
impl Chunk<'_> {
    fn old(&mut self, at: Pos) -> Old {
        self.look(at).0
    }
    fn look(&mut self, at: Pos) -> (Old, &'static str) {
        *self.before.entry(at).or_insert_with(|| self.world.look(at))
    }
    fn put(&mut self, at: Pos, name: &'static str) {
        if self.world.put(at, name, &[]) {
            self.now.insert(at, name);
        }
    }
    fn is_air(&mut self, at: Pos) -> bool {
        match self.now.get(&at) {
            Some(name) => *name == AIR || *name == "minecraft:air",
            None => self.old(at) == Old::Air,
        }
    }
    /// The rock that glass can lie in, or nothing for air, water and what others put there.
    fn host(&mut self, at: Pos) -> Option<&'static str> {
        if let Some(name) = self.now.get(&at) {
            return (*name != AIR && *name != "minecraft:air").then(|| light::host(name));
        }
        let (kind, host) = self.look(at);
        matches!(kind, Old::Plain | Old::Rock | Old::Heap).then_some(host)
    }
    fn glass(&mut self, at: Pos, joins: u8, far: i32) -> bool {
        let Some(host) = self.host(at) else { return false };
        let [a, b, c, d, e, f] = light::sides(joins.into());
        self.world.put(at, host, &[a, b, c, d, e, f, ("beat", light::beat(far))])
    }
    fn tube(&mut self, at: Pos, joins: u8) {
        let [a, b, c, d, e, f] = light::sides(joins.into());
        self.world.put(at, TUBE, &[a, b, c, d, e, f, ("glow", "dark")]);
    }
}
const UP: u8 = 1;
const DOWN: u8 = 2;

/// How much of the desert lies around each column, from 0 to 1, and which one it is.
fn lands(world: &mut dyn World, chunk: [i32; 2]) -> Option<Vec<(f32, Land)>> {
    let corner = chunk.map(|v| v * 16);
    let mut all = [[Land::Other; WIDE]; WIDE];
    for (i, row) in all.iter_mut().enumerate() {
        for (k, land) in row.iter_mut().enumerate() {
            let [x, z] = [corner[0] + (i as i32 - MARGIN) * 4 + 2, corner[1] + (k as i32 - MARGIN) * 4 + 2];
            let y = world.height(x, z)?;
            *land = world.land([x, y, z]);
        }
    }
    if all.iter().flatten().all(|land| *land == Land::Other) {
        return None;
    }
    let first = all[0][0];
    if all.iter().flatten().all(|land| *land == first) {
        return Some(vec![(1., first); 256]);
    }
    let reach = MARGIN as f32 * 4. - 2.;
    let share = |n: usize| {
        let [x, z] = [n / 16, n % 16].map(|v| v as f32 + 0.5 + MARGIN as f32 * 4.);
        let (mut sum, mut dry, mut red) = (0., 0., 0.);
        for (i, row) in all.iter().enumerate() {
            for (k, land) in row.iter().enumerate() {
                let off = (i as f32 * 4. + 2. - x).hypot(k as f32 * 4. + 2. - z);
                let weight = (1. - off / reach).max(0.);
                sum += weight;
                dry += if *land == Land::Desert { weight } else { 0. };
                red += if *land == Land::Badlands { weight } else { 0. };
            }
        }
        ((dry + red) / sum, if red > dry { Land::Badlands } else { Land::Desert })
    };
    Some((0..256).map(share).collect())
}

/// The colour of a wall. Deep down the rock keeps its own.
fn layer(seed: u64, land: Land, [x, y, z]: Pos) -> Option<&'static str> {
    let at = [x as f32, y as f32, z as f32];
    if at[1] < 20. + 22. * noise(seed ^ 1, [at[0] / 9., at[1] / 5., at[2] / 9.]) {
        return None;
    }
    let slope = noise(seed ^ 2, [at[0] / 15., 0., at[2] / 15.]) * 6. + noise(seed ^ 3, [at[0] / 5., 0., at[2] / 5.]) * 1.4;
    let list: &[&str] = if land == Land::Badlands { &RED } else { &PALE };
    let name = list[((at[1] * 0.78 + slope) as i32).rem_euclid(list.len() as i32) as usize];
    light::HOSTS.iter().map(|(rock, _)| *rock).find(|rock| rock.strip_prefix("minecraft:") == Some(name))
}

fn carve(world: &mut dyn World, seed: i64, chunk: [i32; 2]) -> Option<bool> {
    let passages = plan::passages(seed, chunk);
    if passages.is_empty() {
        return Some(false);
    }
    let lands = lands(world, chunk)?;
    let corner = chunk.map(|v| v * 16);
    let mut columns: Vec<Column> = Vec::new();
    for (n, (share, land)) in lands.into_iter().enumerate() {
        let [x, z] = [corner[0] + n as i32 / 16, corner[1] + n as i32 % 16];
        let ground = world.height(x, z)?;
        // A passage ends a little before the desert does.
        let thin = ((share - 0.4) * 2.6).clamp(0., 1.);
        let near = passages.iter().filter(|_| thin > 0.).filter_map(|p| {
            let near = p.near(x, z)?;
            let cover = ground as f32 - near.floor;
            let bends = 4. * noise(seed as u64 ^ 4, [x as f32 / 7., 0., z as f32 / 7.]);
            let open = p.slot && cover < SHALLOW as f32 + bends;
            // Where the slot has come up to the ground there is nothing left to carve.
            (!p.slot || cover > 0.5).then(|| (p.clone(), near, open.then_some(cover + 3.)))
        });
        let near = near.collect();
        columns.push(Column { ground, thin, land, near });
    }
    let c = &mut Chunk { world, seed: seed as u64, before: HashMap::default(), now: HashMap::default() };
    let at = |n: usize, y: i32| [corner[0] + n as i32 / 16, y, corner[1] + n as i32 % 16];
    let mut floors = Vec::new();
    let mut walls: BTreeMap<Pos, usize> = BTreeMap::new();
    for (n, column) in columns.iter().enumerate() {
        let Some(low) = column.near.iter().map(|(_, near, _)| near.floor).reduce(f32::min) else { continue };
        let high = column.near.iter().map(|(p, near, top)| near.floor + top.unwrap_or(if p.slot { 9. } else { 14. })).fold(f32::MIN, f32::max);
        let top = (high as i32 + SHELL as i32).min(column.ground + 1);
        for y in low as i32 - 4..=top {
            let at = at(n, y);
            let depth = column.depth(at);
            if depth <= -SHELL || (depth > 0. && y >= column.ground) {
                continue;
            }
            let free = depth > 0. && {
                // A wall of rock stays in front of water and lava.
                let dry = c.old(at) != Old::Fluid && SIDES.iter().all(|(_, by)| c.old(beside(at, *by)) != Old::Fluid);
                dry && matches!(c.old(at), Old::Plain | Old::Rock | Old::Heap)
            };
            if free {
                c.put(at, AIR);
            } else if c.old(at) != Old::Air {
                walls.insert(at, n);
                // How thick the coloured layer is.
                let thick = 2.4 + 2.4 * noise(c.seed ^ 5, at.map(|v| v as f32 / 4.));
                if -depth < thick
                    && c.old(at) == Old::Plain
                    && let Some(rock) = layer(c.seed, column.land, at)
                {
                    c.put(at, rock);
                }
            }
        }
    }
    let red = |n: usize| columns[n].land == Land::Badlands;
    for (at, n) in &walls {
        let heap = |c: &mut Chunk| !c.now.contains_key(at) && c.old(*at) == Old::Heap;
        let [above, below] = [[0, 1, 0], [0, -1, 0]].map(|by| c.now.get(&beside(*at, by)) == Some(&AIR));
        if below && heap(c) {
            // Sand over a passage would come down.
            c.put(*at, if red(*n) { "minecraft:red_sandstone" } else { "minecraft:sandstone" });
        } else if above && !below && !c.is_air(beside(*at, [0, -1, 0])) {
            let [x, y, z] = at.map(|v| v as f32 / 3.);
            let solid = matches!(c.old(*at), Old::Plain | Old::Rock | Old::Heap);
            if solid && noise(c.seed ^ 6, [x, y, z]) < 0.7 {
                c.put(*at, if red(*n) { "minecraft:red_sand" } else { "minecraft:sand" });
                floors.push((*at, *n));
            }
        }
    }

    let lights = plan::lights(seed, chunk);
    let inside = |at: Pos| [at[0] >> 4, at[2] >> 4] == chunk;
    let mut glass: BTreeMap<Pos, (u8, i32)> = BTreeMap::new();
    for (at, g) in lights.iter().flat_map(|l| &l.veins).filter(|(at, _)| inside(*at)) {
        glass.entry(*at).or_insert((0, g.far)).0 |= g.joins;
    }
    let mut lit = Vec::new();
    for bolt in bolts(seed, chunk) {
        let [x, z] = bolt.at;
        let n = ((x - corner[0]) * 16 + z - corner[1]) as usize;
        let Column { ground, thin, .. } = columns[n];
        let hangs = bolt.roof - bolt.hang..bolt.roof;
        let dry = (bolt.floor..ground).all(|y| matches!(c.old([x, y, z]), Old::Air | Old::Plain | Old::Rock | Old::Heap));
        let fits = thin > 0.75 && dry && bolt.roof + 3 < ground && !c.is_air([x, ground - 1, z]);
        if !fits || !hangs.clone().all(|y| c.is_air([x, y, z])) || c.is_air([x, bolt.roof, z]) {
            continue;
        }
        for y in hangs {
            c.tube([x, y, z], if y == bolt.roof - bolt.hang { UP } else { UP | DOWN });
        }
        let veins = glass.remove(&[x, bolt.roof, z]).map_or(0, |(joins, _)| joins);
        for y in bolt.roof..ground {
            let joins = UP | DOWN | if y == bolt.roof { veins } else { 0 };
            if !c.glass([x, y, z], joins, bolt.roof - y) {
                c.tube([x, y, z], UP | DOWN);
            }
        }
        // The end sticks out of the sand, sometimes as high as a fence.
        let tall = 1 + i32::from(chance(c.seed ^ 7, [x, 0, z]) < 0.55);
        for y in 0..tall {
            c.tube([x, ground + y, z], if y + 1 == tall { DOWN } else { UP | DOWN });
        }
        lit.push([x, bolt.floor, z]);
    }
    for (at, (joins, far)) in &glass {
        let column = &columns[((at[0] - corner[0]) * 16 + at[2] - corner[1]) as usize];
        if column.thin <= 0. || at[1] >= column.ground {
            continue;
        }
        // Where another cave or its water comes close, a vein brings its own rock, as long as that has something to hold
        // on to. Otherwise the glass behind it would be cut off from the light.
        if matches!(c.old(*at), Old::Air | Old::Fluid) && c.now.get(at).is_none() {
            let rests = SIDES.iter().any(|(_, by)| {
                let next = beside(*at, *by);
                !glass.contains_key(&next) && !c.now.contains_key(&next) && matches!(c.old(next), Old::Plain | Old::Rock)
            });
            if rests {
                let rock = layer(c.seed, column.land, *at).unwrap_or(if at[1] < 0 { "minecraft:deepslate" } else { "minecraft:stone" });
                c.put(*at, rock);
            }
        }
        c.glass(*at, *joins, *far);
    }

    // Plants stand where light falls in, and a few of them everywhere.
    for (at, n) in floors {
        let on = beside(at, [0, 1, 0]);
        let near = |reach: i32| lit.iter().any(|b| (b[0] - on[0]).pow(2) + (b[2] - on[2]).pow(2) < reach * reach && (b[1] - on[1]).abs() < 4);
        let luck = chance(c.seed ^ 8, on);
        let open = columns[n].is_slot();
        // The flower and the stones have dice of their own. They want some light, and now and then get by without.
        let rare = chance(c.seed ^ 9, on);
        let lit_up = near(7) || open;
        let name = if near(3) && luck > 0.88 {
            Some(SHARD)
        } else if rare < if lit_up { 0.022 } else { 0.002 } {
            Some(FLOWER)
        } else if rare > if lit_up { 0.97 } else { 0.992 } {
            Some(STONES)
        } else {
            let share = if near(6) { 0.3 } else if open { 0.1 } else { 0.03 };
            (luck < share).then(|| GRASS[(luck / share * 9.) as usize / 4])
        };
        if let Some(name) = name
            && lit.iter().all(|b| [b[0], b[2]] != [on[0], on[2]])
        {
            c.world.put(on, name, &[]);
        }
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const SEED: i64 = 20270101;
    /// A flat desert with a flooded cave under a part of it.
    #[derive(Default)]
    struct Flat(HashMap<Pos, String>, [i32; 2]);
    const GROUND: i32 = 70;
    fn lake([x, y, z]: Pos) -> bool {
        (x - 60).pow(2) + (y - 33).pow(2) * 9 + z.pow(2) < 28 * 28
    }
    impl Flat {
        fn name(&self, at: Pos) -> String {
            self.0.get(&at).cloned().unwrap_or_else(|| {
                let name = match at[1] {
                    GROUND.. => "air",
                    _ if lake(at) => "water",
                    66.. => "sand",
                    61.. => "sandstone",
                    0.. => "stone",
                    _ => "deepslate",
                };
                format!("minecraft:{name}")
            })
        }
    }
    impl World for Flat {
        fn look(&mut self, at: Pos) -> (Old, &'static str) {
            let name = self.name(at);
            (old(&name), light::host(&name))
        }
        fn height(&mut self, _: i32, _: i32) -> Option<i32> {
            Some(GROUND)
        }
        fn land(&mut self, at: Pos) -> Land {
            if at[0] > -120 { Land::Desert } else { Land::Other }
        }
        fn put(&mut self, at: Pos, name: &str, properties: &[(&str, &str)]) -> bool {
            assert_eq!([at[0] >> 4, at[2] >> 4], self.1, "a chunk changed another one");
            let all: Vec<_> = properties.iter().map(|(key, value)| format!("{key}={value}")).collect();
            self.0.insert(at, if all.is_empty() { name.to_owned() } else { format!("{name}[{}]", all.join(",")) });
            true
        }
    }
    fn chunks() -> Vec<[i32; 2]> {
        (-10..4).flat_map(|x| (-4..5).map(move |z| [x, z])).collect()
    }
    fn carved(order: impl IntoIterator<Item = [i32; 2]>) -> Flat {
        let mut world = Flat::default();
        for chunk in order {
            world.1 = chunk;
            carve(&mut world, SEED, chunk);
        }
        world
    }

    #[test]
    fn caves_fit_into_the_world() {
        let world = carved(chunks());
        let blocks = world.0.clone();
        let mut glass = 0;
        for (at, name) in &blocks {
            let near = |by: Pos| world.name(beside(*at, by));
            if name == AIR {
                assert!(SIDES.iter().all(|(_, by)| near(*by) != "minecraft:water"), "water runs into the cave at {at:?}");
                assert!(!matches!(near([0, 1, 0]).as_str(), "minecraft:sand" | "minecraft:red_sand"), "sand falls down at {at:?}");
            }
            if name.starts_with(TUBE) && at[1] >= GROUND {
                glass += 1;
                assert!(near([0, -1, 0]).contains("up=true"), "{at:?} stands on nothing");
            }
        }
        assert!(glass > 4, "{glass}");
        let air = blocks.values().filter(|name| *name == AIR).count();
        assert!(air > 3_000, "{air}");
        // Most of the glass is joined to the sky.
        let is_glass = |name: &str| name.starts_with("deepwild:fulgurite") && !name.starts_with(SHARD);
        let all: HashMap<Pos, &String> = blocks.iter().filter(|(_, name)| is_glass(name)).map(|(at, name)| (*at, name)).collect();
        let mut queue: Vec<Pos> = all.keys().filter(|at| at[1] == GROUND).copied().collect();
        let mut seen: HashSet<Pos> = queue.iter().copied().collect();
        while let Some(at) = queue.pop() {
            for (way, by) in SIDES {
                let next = beside(at, by);
                if all[&at].contains(&format!("{way}=true")) && all.contains_key(&next) && seen.insert(next) {
                    queue.push(next);
                }
            }
        }
        assert!(seen.len() * 10 > all.len() * 8, "{} of {} blocks of glass have light", seen.len(), all.len());
        // Nothing is carved where the desert has ended.
        assert!(blocks.iter().all(|(at, _)| at[0] > -140), "caves outside of the desert");
    }

    #[test]
    fn chunks_come_in_any_order() {
        let forward = carved(chunks());
        let back = carved(chunks().into_iter().rev());
        let differ = forward.0.iter().filter(|(at, name)| back.0.get(*at) != Some(name)).count();
        // Only the last look at a neighbour may depend on the order: what hangs at a border.
        assert!(differ * 300 < forward.0.len(), "{differ} of {}", forward.0.len());
        let open = |world: &Flat| world.0.iter().filter(|(_, name)| *name == AIR).map(|(at, _)| *at).collect::<HashSet<_>>();
        assert!(open(&forward).symmetric_difference(&open(&back)).count() * 300 < open(&forward).len());
    }
}
