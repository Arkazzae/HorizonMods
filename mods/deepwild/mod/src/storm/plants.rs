//! What grows in the Storm Caves. Both plants know the weather over the desert, however deep they stand: the Storm Flower
//! opens in rain, and a comparator reads it. Living Stones look like pebbles until rain makes them bloom.
use crate::{Pos, place::mix};
use mod_api::*;
use std::sync::atomic::{AtomicU8, Ordering};

pub const FLOWER: &str = "deepwild:storm_flower";
pub const STONES: &str = "deepwild:living_stones";
const SKIES: [&str; 3] = ["clear", "rain", "storm"];
/// What a comparator reads for each of them.
const SIGNALS: [i32; 3] = [0, 7, 15];
/// Ticks between two looks of a Storm Flower at the sky. Every flower has a pace of its own.
const LOOKS: [u32; 2] = [40, 60];
/// One look in so many opens Living Stones in rain, closes them afterwards, and lets them spread while they bloom.
const OPENS: i32 = 2;
const CLOSES: i32 = 5;
const SPREADS: i32 = 14;
/// So many of them stand in one place at most.
const CROWD: usize = 4;

/// The weather of the world, as one of `SKIES`. A block can only ask whether it rains on itself.
static SKY: AtomicU8 = AtomicU8::new(0);
pub fn weather(rain: f32, thunder: f32) {
    SKY.store(sky(rain, thunder), Ordering::Relaxed);
}
fn sky(rain: f32, thunder: f32) -> u8 {
    u8::from(rain > 0.5) + u8::from(rain > 0.5 && thunder > 0.5)
}
fn now() -> usize {
    SKY.load(Ordering::Relaxed).into()
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key(FLOWER);
    r.block_part(key, StormFlower);
    let key = r.block_key(STONES);
    r.block_part(key, LivingStones);
}

fn spot(BlockPos { x, y, z }: BlockPos) -> Pos {
    [x, y, z]
}
fn roll(level: &mut dyn LevelRandomHost, n: i32) -> i32 {
    let Some(mut random) = level.random() else { return 0 };
    let rolled = random.next_int_bound(n).unwrap_or_default();
    level.set_random(random);
    rolled
}
fn is_soil(block: &str) -> bool {
    let Some(name) = block.strip_prefix("minecraft:") else { return block.starts_with("deepwild:fulgurite_") && block != "deepwild:fulgurite_shard" };
    let earth = ["sand", "red_sand", "gravel", "dirt", "coarse_dirt", "rooted_dirt", "grass_block", "podzol"];
    earth.contains(&name) || (name.contains("sandstone") || name.ends_with("terracotta")) && !["_slab", "_stairs", "_wall"].iter().any(|end| name.ends_with(end))
}
fn stands(level: &dyn LevelHost, [x, y, z]: Pos) -> Option<bool> {
    Some(is_soil(level.state_block(level.block_state([x, y - 1, z])?)?))
}
fn is_free(level: &dyn LevelHost, at: Pos) -> bool {
    matches!(level.block_state(at).and_then(|state| level.state_block(state)), Some("minecraft:air" | "minecraft:cave_air"))
}
/// A free place on soil beside a plant.
fn room(level: &mut dyn LevelWriteHost, [x, y, z]: Pos, reach: i32) -> Option<Pos> {
    (0..8).find_map(|_| {
        let [a, b] = [0; 2].map(|_| roll(level, 2 * reach + 1) - reach);
        let at = [1, 0, -1].map(|up| [x + a, y + up, z + b]);
        at.into_iter().find(|at| is_free(level, *at) && stands(level, *at) == Some(true))
    })
}
/// Comparators and whatever stands beside it hear of the change.
fn told() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS
}

struct StormFlower;
impl StormFlower {
    fn state(level: &dyn LevelHost) -> Option<BlockState> {
        level.block_state_id(&format!("{FLOWER}[weather={}]", SKIES[now()]))
    }
    fn wait(level: &mut dyn LevelWriteHost, at: Pos, state: BlockState) {
        let [least, most] = LOOKS;
        level.schedule_block_tick(at, state.block(), (least + mix(at) % (most - least)) as i32);
    }
}
#[mod_api::horizon_part]
impl BlockPart for StormFlower {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        stands(level, spot(e.pos))
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if stands(level, spot(e.pos))? { None } else { level.block_state_id("minecraft:air") }
    }
    fn state_for_placement(&self, level: &dyn LevelHost, _: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        Some(Self::state(level))
    }
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        Self::wait(level, spot(e.pos), e.state);
        Flow::Continue
    }
    /// A flower that grew with the cave was never placed. It starts to look at the sky here.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        Self::wait(level, spot(e.pos), e.state);
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        let at = spot(e.pos);
        Self::wait(level, at, e.state);
        if let Some(state) = Self::state(level).filter(|state| *state != e.state) {
            level.set_block(at, state, told() | BlockUpdateFlags::SKIP_ON_PLACE);
        }
        Flow::Continue
    }
    fn has_analog_output(&self, _: &dyn LevelHost, e: &mut HasAnalogOutputEvent) {
        e.output = true;
    }
    fn analog_output(&self, level: &dyn LevelHost, e: &mut AnalogOutputEvent) {
        let weather = level.state_property(e.state, "weather");
        e.output = SKIES.iter().position(|sky| Some(*sky) == weather).map_or(0, |i| SIGNALS[i]);
    }
    fn is_valid_bonemeal_target(&self, _: LevelSide, _: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        Some(true)
    }
    fn is_bonemeal_success(&self, level: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        // It grows while it rains.
        e.success = now() > 0 && roll(level, 3) > 0;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        if let (Some(at), Some(state)) = (room(level, spot(e.pos), 2), Self::state(level)) {
            level.set_block(at, state, told());
        }
    }
}

struct LivingStones;
impl LivingStones {
    fn state(level: &dyn LevelHost, blooming: bool) -> Option<BlockState> {
        level.block_state_id(&format!("{STONES}[blooming={blooming}]"))
    }
    fn spread(level: &mut dyn LevelWriteHost, at @ [x, y, z]: Pos) {
        let around = (-3..=3).flat_map(|a| (-1..=1).flat_map(move |b| (-3..=3).map(move |c| [x + a, y + b, z + c])));
        let many = around.filter(|at| level.block_state(*at).and_then(|state| level.state_block(state)) == Some(STONES)).count();
        if many < CROWD
            && let (Some(at), Some(state)) = (room(level, at, 3), Self::state(level, false))
        {
            level.set_block(at, state, told());
        }
    }
}
#[mod_api::horizon_part]
impl BlockPart for LivingStones {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        stands(level, spot(e.pos))
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if stands(level, spot(e.pos))? { None } else { level.block_state_id("minecraft:air") }
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let (at, rains) = (spot(e.pos), now() > 0);
        let blooms = level.state_property(e.state, "blooming") == Some("true");
        if blooms && roll(level, SPREADS) == 0 {
            Self::spread(level, at);
        }
        if blooms != rains
            && roll(level, if rains { OPENS } else { CLOSES }) == 0
            && let Some(state) = Self::state(level, rains)
        {
            level.set_block(at, state, told());
        }
        Flow::Continue
    }
    fn is_valid_bonemeal_target(&self, _: LevelSide, _: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        Some(true)
    }
    fn is_bonemeal_success(&self, level: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = roll(level, 3) > 0;
    }
    /// Bone meal is as good as rain: it makes them bloom, and then spread.
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        let at = spot(e.pos);
        if level.state_property(e.state, "blooming") == Some("true") {
            Self::spread(level, at);
        } else if let Some(state) = Self::state(level, true) {
            level.set_block(at, state, told());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flower_tells_rain_from_a_storm() {
        let read = |rain, thunder| SIGNALS[usize::from(sky(rain, thunder))];
        assert_eq!([read(0., 0.), read(0.2, 0.), read(1., 0.), read(1., 1.)], [0, 0, 7, 15]);
        // Thunder that fades out after the rain is no storm.
        assert_eq!(read(0.3, 1.), 0);
    }

    #[test]
    fn they_stand_on_sand_and_rock_of_the_desert() {
        for name in ["minecraft:sand", "minecraft:smooth_red_sandstone", "minecraft:white_terracotta", "deepwild:fulgurite_red_sand"] {
            assert!(is_soil(name), "{name}");
        }
        for name in ["minecraft:sandstone_slab", "minecraft:stone", "deepwild:fulgurite", "deepwild:fulgurite_shard", "minecraft:red_sandstone_wall"] {
            assert!(!is_soil(name), "{name}");
        }
    }
}
