//! Everything that grows: the crops of the field, rice in the water, the date palm and the lemon tree. A harvest is its
//! own seed. Some plants bear again after somebody has picked them.
use super::{
    ID, bag,
    generated::{LEMON_TREE, PALM},
    kitchen::stack,
};
use mod_api::*;
use std::{collections::hash_map::RandomState, hash::BuildHasher, sync::OnceLock};

const SEEDS: &str = "foodandfestivities:sunflower_seeds";
const HEAD: &str = "foodandfestivities:sunflower_head";
const PALM_SAPLING: &str = "foodandfestivities:palm_sapling";
const TOMATO: &str = "foodandfestivities:tomato";
const STRAWBERRY: &str = "foodandfestivities:strawberry";
const RICE: &str = "foodandfestivities:rice";
/// The sapling, which is the fruit itself.
const LEMON: &str = "foodandfestivities:lemon";
const LEAVES: &str = "foodandfestivities:lemon_leaves";
/// Crops of two blocks, with the one on top. It is there from the age of two.
const TALL: [(&str, &str); 4] = [
    (SEEDS, HEAD),
    (TOMATO, "foodandfestivities:tomato_top"),
    ("foodandfestivities:corn", "foodandfestivities:corn_top"),
    (RICE, "foodandfestivities:rice_top"),
];
const CROPS: [&str; 7] = [
    SEEDS,
    TOMATO,
    STRAWBERRY,
    RICE,
    "foodandfestivities:pineapple",
    "foodandfestivities:corn",
    "foodandfestivities:cabbage",
];
const RIPE: u8 = 3;
static SOURCES: OnceLock<[ItemKey; 5]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    for name in [
        "pineapple",
        "sunflower_seeds",
        "sunflower_head",
        "palm_sapling",
        "cluster",
        "tomato",
        "tomato_top",
        "corn",
        "corn_top",
        "cabbage",
        "strawberry",
        "rice",
        "rice_top",
        "lemon",
        "lemon_leaves",
    ] {
        let key = r.block_key(&format!("{ID}:{name}"));
        r.block_part(key, Plant);
    }
    let _ = SOURCES.set(
        [
            "pineapple",
            "sunflower_seeds",
            "mint",
            "barrel_cactus",
            "palm_sapling",
        ]
        .map(|id| r.item_key(&format!("{ID}:{id}"))),
    );
}

/// A throw of a die with so many sides.
fn die(sides: u64) -> u64 {
    RandomState::new().hash_one(sides) % sides
}

/// The crop that grows wild in a biome. Somebody finds the first one in its grass.
fn wild(biome: &str) -> Option<&'static str> {
    let name = biome.split_once(':').map_or(biome, |(_, name)| name);
    Some(match name {
        _ if name.contains("savanna") => TOMATO,
        _ if name.contains("taiga") => "foodandfestivities:cabbage",
        _ if name.contains("swamp") => RICE,
        _ if name.contains("forest") => STRAWBERRY,
        "plains" | "sunflower_plains" | "meadow" => "foodandfestivities:corn",
        _ => return None,
    })
}

/// One clump of grass in so many has a crop, and one block of leaves in so many has a lemon.
const IN_GRASS: u64 = 20;
const IN_LEAVES: u64 = 30;

/// What grass and acacia leaves give on top of their own drops.
pub fn forage(host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) -> Option<()> {
    let drop = event.context;
    let (pos, state) = drop.block?;
    drop.player?;
    // Shears take the plant as it is.
    if drop.used || drop.tool.is_some_and(|tool| tool.item().id(host) == "minecraft:shears") {
        return None;
    }
    let found = match host.block_states().name(state.block()).ok()? {
        "minecraft:short_grass" | "minecraft:tall_grass" | "minecraft:fern" | "minecraft:large_fern" => {
            let level = host.level(drop.dimension)?;
            wild(&level.biome_at(host, pos)?).filter(|_| die(IN_GRASS) == 0)?
        }
        "minecraft:acacia_leaves" if die(IN_LEAVES) == 0 => LEMON,
        _ => return None,
    };
    event.drops.push(stack(host, found)?);
    Some(())
}

pub fn drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    let Some(keys) = SOURCES.get() else { return };
    if event.breaker.is_none() {
        return;
    }
    let Some(block) = level.state_block(event.state) else {
        return;
    };
    let (index, chance) = match block {
        "minecraft:jungle_leaves" => (0, 24),
        "minecraft:sunflower" if level.state_property(event.state, "half") == Some("lower") => {
            (1, 1)
        }
        "minecraft:fern" => (2, 4),
        "minecraft:cactus" => (3, 4),
        "minecraft:dead_bush" => (4, 12),
        _ => return,
    };
    if chance > 1
        && !RandomState::new()
            .hash_one((event.pos.x, event.pos.y, event.pos.z))
            .is_multiple_of(chance)
    {
        return;
    }
    let BlockPos { x, y, z } = event.pos;
    event.drops.push(ItemDrop::new(
        ItemStack::of(keys[index]),
        [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5],
        [0., 0.15, 0.],
        10,
    ));
}
fn at(level: &dyn LevelHost, pos: [i32; 3]) -> Option<&str> {
    level
        .block_state(pos)
        .and_then(|state| level.state_block(state))
}
fn age(level: &dyn LevelHost, state: BlockState) -> u8 {
    level
        .state_property(state, "age")
        .and_then(|s| s.parse().ok())
        .unwrap_or_default()
}
/// The block that belongs on top of a grown crop.
fn top_of(low: &str) -> Option<&'static str> {
    TALL.iter().find(|(id, _)| *id == low).map(|(_, top)| *top)
}
/// The lower block of a tall crop, from either of the two.
fn root(level: &dyn LevelHost, pos: BlockPos, state: BlockState) -> Option<(BlockPos, BlockState)> {
    let name = level.state_block(state)?;
    let Some((low, _)) = TALL.iter().find(|(_, top)| *top == name) else {
        return Some((pos, state));
    };
    let below = BlockPos { y: pos.y - 1, ..pos };
    let state = level.block_state([below.x, below.y, below.z])?;
    (level.state_block(state)? == *low).then_some((below, state))
}
fn ready(level: &dyn LevelHost, pos: BlockPos, state: BlockState) -> bool {
    let BlockPos { x, y, z } = pos;
    match level.state_block(state) {
        Some(PALM_SAPLING | LEMON) => true,
        Some(LEAVES) => level.state_property(state, "fruit") == Some("blossom"),
        Some(crop) if CROPS.contains(&crop) => {
            let age = age(level, state);
            let room = || {
                let above = at(level, [x, y + 1, z]);
                top_of(crop).is_none_or(|top| above == Some("minecraft:air") || above == Some(top))
            };
            age < RIPE && (age == 0 || room())
        }
        _ => false,
    }
}
/// Puts a tree in the place of its sapling, if it has room. Leaves make way for what is already there.
fn tree(level: &mut dyn LevelWriteHost, [x, y, z]: [i32; 3], layout: &[(&str, i32, i32, i32)]) {
    let mut parts = Vec::new();
    for &(id, dx, dy, dz) in layout {
        let p = [x + dx, y + dy, z + dz];
        let leaves = id.starts_with(LEAVES);
        if p != [x, y, z] && at(level, p) != Some("minecraft:air") {
            if leaves {
                continue;
            }
            return;
        }
        // One in three of the leaves in the sun bears lemons.
        let bare = leaves && die(3) != 0;
        let id = if bare { id.replace("blossom", "none") } else { id.into() };
        let Some(s) = level.block_state_id(&id) else {
            return;
        };
        parts.push((p, s));
    }
    for (p, s) in parts {
        level.set_block(
            p,
            s,
            BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
        );
    }
}
/// How the upper block looks at the age of the lower one.
fn bloom(age: u8) -> &'static str {
    if age < RIPE { "bloom=bud" } else { "bloom=open" }
}
fn grow(level: &mut dyn LevelWriteHost, pos: BlockPos, state: BlockState) {
    if !ready(level, pos, state) {
        return;
    }
    let BlockPos { x, y, z } = pos;
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    match level.state_block(state) {
        Some(PALM_SAPLING) => return tree(level, [x, y, z], PALM),
        Some(LEMON) => return tree(level, [x, y, z], LEMON_TREE),
        Some(LEAVES) => {
            if let Some(ripe) = level.state_with_property(state, "fruit", "ripe") {
                level.set_block([x, y, z], ripe, BlockUpdateFlags::CLIENTS);
            }
            return;
        }
        _ => {}
    }
    let next = age(level, state) + 1;
    let Some(lower) = level.state_with_property(state, "age", &next.to_string()) else {
        return;
    };
    if next >= 2
        && let Some(top) = level.state_block(state).and_then(top_of)
    {
        let Some(top) = level.block_state_id(&format!("{top}[{}]", bloom(next))) else {
            return;
        };
        if !level.set_block([x, y + 1, z], top, flags)
            && level.block_state([x, y + 1, z]) != Some(top)
        {
            return;
        }
    }
    level.set_block([x, y, z], lower, flags);
}
/// Our crops have three steps to ripen and wheat has seven. They take as long together.
const STEPS: i32 = 3;
const WHEAT_STEPS: i32 = 7;
/// A sapling of the game passes two steps, each with one chance in seven.
const SAPLING_ODDS: i32 = 14;
/// Lemons ripen in one random tick out of this many, which takes as long as wheat on the best field.
const LEMON_ODDS: i32 = 21;
/// How likely each step is next to the others. A plant that bears again takes half of the time for its fruit.
fn odds(crop: &str, age: u8) -> i32 {
    match (crop, age) {
        (TOMATO | STRAWBERRY, 0 | 1) => 4,
        (TOMATO | STRAWBERRY, _) => 2,
        _ => STEPS,
    }
}
/// The ground and the neighbours of a crop, with the crop itself in the middle.
type Patch<T> = [[T; 3]; 3];
/// How well a crop grows, by the game's rule for wheat. Wet farmland helps. The same crop on all sides or at a corner halves it.
fn speed(soil: Patch<f32>, same: Patch<bool>) -> f32 {
    let around: f32 = soil.iter().flatten().sum::<f32>() - soil[1][1];
    let speed = 1. + soil[1][1] + around / 4.;
    let rows = same[0][1] || same[2][1];
    let columns = same[1][0] || same[1][2];
    let corners = same[0][0] || same[0][2] || same[2][0] || same[2][2];
    if rows && columns || corners { speed / 2. } else { speed }
}
/// Wheat takes a step in one random tick out of this many.
fn wait(speed: f32) -> i32 {
    (25. / speed) as i32 + 1
}
fn patch<T>(look: impl Fn(i32, i32) -> T) -> Patch<T> {
    [-1, 0, 1].map(|dx| [-1, 0, 1].map(|dz| look(dx, dz)))
}
/// Whether this random tick makes the plant grow.
fn due(level: &mut dyn LevelWriteHost, BlockPos { x, y, z }: BlockPos, state: BlockState) -> bool {
    let crop = level.state_block(state).unwrap_or_default();
    let (odds, of) = if matches!(crop, PALM_SAPLING | LEMON) {
        (1, SAPLING_ODDS)
    } else if crop == LEAVES {
        (1, LEMON_ODDS)
    } else if crop == RICE {
        // Mud under water is as good as the best field.
        (STEPS, wait(10.) * WHEAT_STEPS)
    } else {
        let soil = patch(|dx, dz| {
            let Some(ground) = level.block_state([x + dx, y - 1, z + dz]) else {
                return 0.;
            };
            match (level.state_block(ground), level.state_property(ground, "moisture")) {
                (Some("minecraft:farmland"), None | Some("0")) => 1.,
                (Some("minecraft:farmland"), _) => 3.,
                _ => 0.,
            }
        });
        let same = patch(|dx, dz| at(level, [x + dx, y, z + dz]) == Some(crop));
        (odds(crop, age(level, state)), wait(speed(soil, same)) * WHEAT_STEPS)
    };
    let Some(mut random) = level.random() else {
        return false;
    };
    let lucky = random.next_int_bound(of).is_ok_and(|n| n < odds);
    level.set_random(random);
    lucky
}
/// What somebody picks without harm to the plant.
struct Pick {
    block: &'static str,
    item: &'static str,
    count: [u32; 2],
    /// The state when it is ripe, and the one that it goes back to.
    state: [&'static str; 2],
}
const PICKS: [Pick; 3] = [
    Pick { block: TOMATO, item: TOMATO, count: [1, 3], state: ["age=3", "age=2"] },
    Pick { block: STRAWBERRY, item: STRAWBERRY, count: [2, 3], state: ["age=3", "age=1"] },
    Pick { block: LEAVES, item: LEMON, count: [1, 2], state: ["fruit=ripe", "fruit=blossom"] },
];

/// The ripe plant that a click picks. Both sides ask it.
fn aim(host: &dyn Host, click: &BlockClick<'_>) -> Option<(LevelRef, [i32; 3], String, &'static Pick)> {
    let level = host.player(click.player)?.entity().level(host)?;
    let look = |pos| host.block_state_string(level.block_state(host, pos)?).map(String::from);
    let [x, mut y, z] = click.pos;
    let mut state = look([x, y, z])?;
    if let Some((low, _)) = TALL.iter().find(|(_, top)| state.starts_with(top)) {
        y -= 1;
        state = look([x, y, z]).filter(|state| state.starts_with(low))?;
    }
    let (block, _) = state.split_once('[')?;
    let pick = PICKS.iter().find(|pick| pick.block == block && state.contains(pick.state[0]))?;
    Some((level, [x, y, z], state, pick))
}

/// The server picks. End the click here on the client, so nobody eats or plants what they hold.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let bends = || host.player(event.click.player)?.is_secondary_use_active(host);
    if event.phase != UsePhase::Block
        || event.click.hand != Hand::Main
        || event.click.stack.is_some() && bends() == Some(true)
        || aim(host, event.click).is_none()
    {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

fn pick(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let (level, [x, y, z], state, pick) = aim(host, click)?;
    let player = bag::worker(host, click.player, click.pos)?;
    if !player.may_interact(host, click.pos)? {
        return None;
    }
    let [ripe, rest] = pick.state;
    let rest = host.block_state_id(&state.replace(ripe, rest))?;
    let [least, most] = pick.count;
    let count = least + die(u64::from(most - least) + 1) as u32;
    let fruit = bag::of(&stack(host, pick.item)?, count)?;
    // The upper block goes first, because the lower one asks for it.
    if let Some(top) = top_of(pick.block) {
        let top = host.block_state_id(&format!("{top}[{}]", bloom(RIPE - 1)))?;
        level.set_block(host, [x, y + 1, z], top, BlockUpdateFlags::CLIENTS).ok()?;
    }
    level.set_block(host, [x, y, z], rest, BlockUpdateFlags::CLIENTS).ok()?;
    let _ = level.pop_resource(host, click.pos, fruit);
    let at = click.pos.map(|v| f64::from(v) + 0.5);
    let pitch = 0.8 + die(5) as f32 / 10.;
    level.play_sound(host, "minecraft:block.sweet_berry_bush.pick_berries", at, SoundSource::Blocks, 1., pitch);
    Some(InteractionResult::SuccessServer)
}

/// Whether rice has water around its foot and air above.
fn paddy(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, state: BlockState) -> bool {
    level.state_property(state, "waterlogged") == Some("true")
        && matches!(at(level, [x, y + 1, z]), Some("minecraft:air" | "foodandfestivities:rice_top"))
}
fn soil(level: &dyn LevelHost, pos: [i32; 3]) -> bool {
    let ground = level.block_state(pos).map(|state| state.block());
    ground.and_then(|block| level.block_in_tag(block, "minecraft:supports_vegetation")) == Some(true)
}

struct Plant;
#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = e.pos;
        let below = at(level, [x, y - 1, z]);
        Some(match level.state_block(e.state)? {
            PALM_SAPLING => matches!(below, Some("minecraft:sand" | "minecraft:red_sand")),
            LEMON => soil(level, [x, y - 1, z]),
            LEAVES => return None,
            RICE => soil(level, [x, y - 1, z]) && paddy(level, e.pos, e.state),
            "foodandfestivities:cluster" => {
                at(level, [x, y + 1, z]) == Some("foodandfestivities:leaves")
            }
            name => match TALL.iter().find(|(_, top)| *top == name) {
                Some((low, _)) => below == Some(low),
                None => below == Some("minecraft:farmland"),
            },
        })
    }
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        e: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = e.pos;
        let name = level.state_block(e.state)?;
        let (below, above) = (at(level, [x, y - 1, z]), at(level, [x, y + 1, z]));
        let broken = name == "foodandfestivities:cluster" && above != Some("foodandfestivities:leaves")
            || name == RICE && !paddy(level, e.pos, e.state)
            || TALL.iter().any(|(low, top)| {
                *top == name && below != Some(low)
                    || *low == name && age(level, e.state) >= 2 && above != Some(top)
            });
        if broken {
            level.block_state_id("minecraft:air")
        } else {
            None
        }
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let p = e.pos;
        if level.raw_brightness([p.x, p.y, p.z], 0) >= 9
            && ready(level, p, e.state)
            && due(level, p, e.state)
        {
            grow(level, p, e.state)
        } else if level.state_block(e.state) == Some(LEAVES) {
            // Leaves without a trunk fall, as all leaves do.
            return Flow::Continue;
        }
        Flow::Cancel
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        host.transaction(|host, _| pick(host, event.click).ok_or(())).ok()
    }
    fn is_valid_bonemeal_target(
        &self,
        level: LevelSide,
        e: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let (pos, state) = root(l, e.pos, e.state)?;
        // Lemons take their time.
        Some(l.state_block(state) != Some(LEAVES) && ready(l, pos, state))
    }
    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = true;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        if let Some((pos, state)) = root(level, e.pos, e.state) {
            grow(level, pos, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALONE: Patch<bool> = [[false, false, false], [false, true, false], [false; 3]];

    #[test]
    fn crops_grow_by_the_rule_for_wheat() {
        let wet = [[3.; 3]; 3];
        assert_eq!(wait(speed(wet, ALONE)), 3);
        // Dry ground is slower, and so is a lone wet tile. A lone dry one is the slowest.
        assert_eq!(wait(speed([[1.; 3]; 3], ALONE)), 7);
        assert_eq!(wait(speed([[0.; 3], [0., 3., 0.], [0.; 3]], ALONE)), 7);
        assert_eq!(wait(speed([[0.; 3], [0., 1., 0.], [0.; 3]], ALONE)), 13);
        // Rows of one crop are fine, a full field is not.
        let mut row = ALONE;
        row[0][1] = true;
        row[2][1] = true;
        assert_eq!(wait(speed(wet, row)), 3);
        assert_eq!(wait(speed(wet, [[true; 3]; 3])), 6);
        let mut corner = ALONE;
        corner[0][2] = true;
        assert_eq!(wait(speed(wet, corner)), 6);
    }

    #[test]
    fn three_steps_take_as_long_as_the_seven_of_wheat() {
        let ticks = |steps: i32, odds: i32, of: i32| f64::from(steps * of) / f64::from(odds);
        for pace in [3, 6, 7, 13] {
            let ours = ticks(STEPS, STEPS, pace * WHEAT_STEPS);
            assert!((ours - ticks(WHEAT_STEPS, 1, pace)).abs() < 1e-9);
        }
        // Plants that bear again ripen as fast from the seed, and need half of that for their next fruit.
        for crop in [TOMATO, STRAWBERRY] {
            let of = f64::from(3 * WHEAT_STEPS);
            let whole: f64 = [0, 1, 2].map(|age| of / f64::from(odds(crop, age))).iter().sum();
            assert!((whole - ticks(WHEAT_STEPS, 1, 3)).abs() < 1e-9);
            assert!((of / f64::from(odds(crop, 2)) - whole / 2.).abs() < 1e-9);
        }
        // Lemons and rice take as long as wheat on the best field.
        assert_eq!((LEMON_ODDS, wait(10.)), (3 * WHEAT_STEPS, 3));
        // A random tick comes every 68 seconds on average, so the best field needs about 24 minutes.
        let minutes = ticks(STEPS, STEPS, 3 * WHEAT_STEPS) * (4096. / 3. / 20.) / 60.;
        assert!((23. ..25.).contains(&minutes), "{minutes}");
    }

    #[test]
    fn each_crop_of_the_field_grows_wild_somewhere() {
        for (biome, crop) in [
            ("minecraft:windswept_savanna", TOMATO),
            ("minecraft:plains", "foodandfestivities:corn"),
            ("minecraft:old_growth_pine_taiga", "foodandfestivities:cabbage"),
            ("minecraft:birch_forest", STRAWBERRY),
            ("minecraft:mangrove_swamp", RICE),
        ] {
            assert_eq!(wild(biome), Some(crop));
            assert!(CROPS.contains(&crop));
        }
        assert_eq!(wild("minecraft:snowy_plains"), None);
        assert_eq!(wild("minecraft:desert"), None);
    }

    #[test]
    fn the_lemon_tree_stands_on_its_trunk_and_has_lemons_within_reach() {
        let trunk: Vec<_> = LEMON_TREE.iter().filter(|(id, ..)| id.contains("log")).collect();
        assert!(trunk.iter().enumerate().all(|(y, (_, x, at, z))| (*x, *at, *z) == (0, y as i32, 0)));
        let fruit = LEMON_TREE.iter().filter(|(id, ..)| id.contains("fruit=blossom"));
        assert!(fruit.clone().count() > 20 && fruit.clone().any(|(_, _, y, _)| *y == 2));
        // Leaves further away than six would fall.
        assert!(LEMON_TREE.iter().all(|(id, ..)| !id.contains("distance=7")));
        for pick in &PICKS {
            assert_ne!(pick.state[0], pick.state[1]);
            assert!(pick.count[0] > 0 && pick.count[0] <= pick.count[1]);
        }
    }
}
