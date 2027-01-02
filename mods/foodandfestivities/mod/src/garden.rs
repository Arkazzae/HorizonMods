use super::{ID, generated::PALM};
use mod_api::*;
use std::{collections::hash_map::RandomState, hash::BuildHasher, sync::OnceLock};

const SEEDS: &str = "foodandfestivities:sunflower_seeds";
const HEAD: &str = "foodandfestivities:sunflower_head";
const SAPLING: &str = "foodandfestivities:palm_sapling";
static SOURCES: OnceLock<[ItemKey; 5]> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    for name in [
        "pineapple",
        "sunflower_seeds",
        "sunflower_head",
        "palm_sapling",
        "cluster",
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
fn ready(level: &dyn LevelHost, pos: BlockPos, state: BlockState) -> bool {
    let BlockPos { x, y, z } = pos;
    match level.state_block(state) {
        Some(SAPLING) => true,
        Some(SEEDS) => {
            age(level, state) < 3
                && (age(level, state) == 0
                    || matches!(at(level, [x, y + 1, z]), Some("minecraft:air" | HEAD)))
        }
        Some("foodandfestivities:pineapple") => age(level, state) < 3,
        _ => false,
    }
}
fn palm(level: &mut dyn LevelWriteHost, [x, y, z]: [i32; 3]) {
    let mut parts = Vec::new();
    for &(id, dx, dy, dz) in PALM {
        let p = [x + dx, y + dy, z + dz];
        if p != [x, y, z] && at(level, p) != Some("minecraft:air") {
            return;
        }
        let Some(s) = level.block_state_id(id) else {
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
fn grow(level: &mut dyn LevelWriteHost, pos: BlockPos, state: BlockState) {
    if !ready(level, pos, state) {
        return;
    }
    let BlockPos { x, y, z } = pos;
    if level.state_block(state) == Some(SAPLING) {
        palm(level, [x, y, z]);
        return;
    }
    let next = age(level, state) + 1;
    let Some(lower) = level.state_with_property(state, "age", &next.to_string()) else {
        return;
    };
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    if level.state_block(state) == Some(SEEDS) && next >= 2 {
        let bloom = if next == 2 { "bud" } else { "open" };
        let Some(top) = level.block_state_id(&format!("{HEAD}[bloom={bloom}]")) else {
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
    let (odds, of) = if level.state_block(state) == Some(SAPLING) {
        (1, SAPLING_ODDS)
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
        let same = patch(|dx, dz| at(level, [x + dx, y, z + dz]) == level.state_block(state));
        (STEPS, wait(speed(soil, same)) * WHEAT_STEPS)
    };
    let Some(mut random) = level.random() else {
        return false;
    };
    let lucky = random.next_int_bound(of).is_ok_and(|n| n < odds);
    level.set_random(random);
    lucky
}
struct Plant;
#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = e.pos;
        let below = at(level, [x, y - 1, z]);
        Some(match level.state_block(e.state)? {
            SAPLING => matches!(below, Some("minecraft:sand" | "minecraft:red_sand")),
            HEAD => below == Some(SEEDS),
            "foodandfestivities:cluster" => {
                at(level, [x, y + 1, z]) == Some("foodandfestivities:leaves")
            }
            _ => below == Some("minecraft:farmland"),
        })
    }
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        e: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = e.pos;
        let broken = match level.state_block(e.state)? {
            HEAD => at(level, [x, y - 1, z]) != Some(SEEDS),
            SEEDS => age(level, e.state) >= 2 && at(level, [x, y + 1, z]) != Some(HEAD),
            "foodandfestivities:cluster" => {
                at(level, [x, y + 1, z]) != Some("foodandfestivities:leaves")
            }
            _ => false,
        };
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
        }
        Flow::Cancel
    }
    fn is_valid_bonemeal_target(
        &self,
        level: LevelSide,
        e: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        Some(ready(l, e.pos, e.state))
    }
    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = true;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        grow(level, e.pos, e.state);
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
        // A random tick comes every 68 seconds on average, so the best field needs about 24 minutes.
        let minutes = ticks(STEPS, STEPS, 3 * WHEAT_STEPS) * (4096. / 3. / 20.) / 60.;
        assert!((23. ..25.).contains(&minutes), "{minutes}");
    }
}
