use super::{ID, generated::PALM};
use mod_api::*;
use std::{collections::hash_map::RandomState, hash::BuildHasher, sync::OnceLock};

const SEEDS: &str = "christmasfestivities:sunflower_seeds";
const HEAD: &str = "christmasfestivities:sunflower_head";
const SAPLING: &str = "christmasfestivities:palm_sapling";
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
        Some("christmasfestivities:pineapple") => age(level, state) < 3,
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
struct Plant;
#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = e.pos;
        let below = at(level, [x, y - 1, z]);
        Some(match level.state_block(e.state)? {
            SAPLING => matches!(below, Some("minecraft:sand" | "minecraft:red_sand")),
            HEAD => below == Some(SEEDS),
            "christmasfestivities:cluster" => {
                at(level, [x, y + 1, z]) == Some("christmasfestivities:leaves")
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
            "christmasfestivities:cluster" => {
                at(level, [x, y + 1, z]) != Some("christmasfestivities:leaves")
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
        if level.raw_brightness([p.x, p.y, p.z], 0) >= 9 {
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
