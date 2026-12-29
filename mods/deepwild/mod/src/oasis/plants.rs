//! What grows in the oasis: papyrus at the water, prickly pears on the dunes, and a cactus that blooms at night. And the
//! sand that runs from its ceilings.
use crate::{Pos, mobs};
use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering};

const STALK: &str = "deepwild:papyrus_stalk";
const TOP: &str = "deepwild:papyrus";
const PEAR: &str = "deepwild:prickly_pear";
const QUEEN: &str = "deepwild:night_queen";
const FALL: &str = "deepwild:sandfall";
/// Papyrus grows to this height.
const TALLEST: i32 = 4;
/// One in so many random ticks brings new papyrus or new fruit.
const GROWS: i32 = 6;
const RIPENS: i32 = 5;
/// The flower is open between these times of the day.
const NIGHT: std::ops::Range<i64> = 13000..23000;
/// A block that ticks can't ask for the time.
static IS_NIGHT: AtomicBool = AtomicBool::new(false);

pub fn register(r: &mut dyn Registrar) {
    for name in [STALK, TOP] {
        let key = r.block_key(name);
        r.block_part(key, Papyrus);
    }
    let key = r.block_key(PEAR);
    r.block_part(key, Pear);
    let key = r.block_key(QUEEN);
    r.block_part(key, Queen);
    let key = r.block_key(FALL);
    r.block_part(key, Fall);
}

pub fn tick(h: &dyn ServerHost, l: LevelRef) {
    if let Some(time) = l.day_time(h) {
        IS_NIGHT.store(NIGHT.contains(&time.rem_euclid(24000)), Ordering::Relaxed);
    }
}

pub fn is_night() -> bool {
    IS_NIGHT.load(Ordering::Relaxed)
}

fn at(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, up: i32) -> Option<&str> {
    level.block_state([x, y + up, z]).and_then(|state| level.state_block(state))
}
fn lucky(level: &mut dyn LevelWriteHost, chance: i32) -> bool {
    let Some(mut random) = level.random() else { return false };
    let lucky = random.next_int_bound(chance) == Ok(0);
    level.set_random(random);
    lucky
}
fn stands_or_falls(level: &dyn LevelHost, stands: bool) -> Option<BlockState> {
    if stands { None } else { level.block_state_id("minecraft:air") }
}

/// Stalks on wet ground with a head on top.
struct Papyrus;
impl Papyrus {
    fn stands(level: &dyn LevelHost, pos: BlockPos) -> bool {
        match at(level, pos, -1) {
            Some(STALK | "deepwild:wet_sand" | "deepwild:sprouting_sand" | "minecraft:mud") => true,
            // Like sugar cane, on other ground only right at the water.
            Some("minecraft:sand" | "minecraft:red_sand" | "minecraft:grass_block" | "minecraft:dirt") => {
                let BlockPos { x, y, z } = pos;
                [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|[a, c]| {
                    let beside = level.block_state([x + a, y - 1, z + c]).and_then(|state| level.state_block(state));
                    beside == Some("minecraft:water")
                })
            }
            _ => false,
        }
    }
    fn fitting(level: &dyn LevelHost, pos: BlockPos) -> Option<BlockState> {
        level.block_state_id(if matches!(at(level, pos, 1), Some(STALK | TOP)) { STALK } else { TOP })
    }
    fn grow(level: &mut dyn LevelWriteHost, pos: BlockPos) {
        let high = (1..=TALLEST).take_while(|down| at(level, pos, -down) == Some(STALK)).count() as i32 + 1;
        if high < TALLEST
            && matches!(at(level, pos, 1), Some("minecraft:air" | "minecraft:cave_air"))
            && let (Some(top), Some(stalk)) = (level.block_state_id(TOP), level.block_state_id(STALK))
        {
            let BlockPos { x, y, z } = pos;
            let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
            level.set_block([x, y + 1, z], top, flags);
            level.set_block([x, y, z], stalk, flags);
        }
    }
}
#[mod_api::horizon_part]
impl BlockPart for Papyrus {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        Some(Self::stands(level, e.pos))
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if !Self::stands(level, e.pos) {
            return level.block_state_id("minecraft:air");
        }
        Self::fitting(level, e.pos).filter(|state| *state != e.state)
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        if level.state_block(e.state) == Some(TOP) && lucky(level, GROWS) {
            Self::grow(level, e.pos);
        }
        Flow::Cancel
    }
    fn is_valid_bonemeal_target(&self, level: LevelSide, e: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        let (LevelSide::Server(level) | LevelSide::Client(level)) = level;
        Some(level.state_block(e.state) == Some(TOP))
    }
    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = true;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        Self::grow(level, e.pos);
    }
}

fn dune(level: &dyn LevelHost, pos: BlockPos) -> bool {
    let ground = ["minecraft:sand", "minecraft:red_sand", "deepwild:wet_sand", "deepwild:sprouting_sand", "deepwild:loose_sand"];
    let below = at(level, pos, -1);
    below.is_some_and(|block| ground.contains(&block) || block.ends_with("terracotta") || block.ends_with("sandstone"))
}

/// Bears fruit that can be picked, and grows it again.
struct Pear;
#[mod_api::horizon_part]
impl BlockPart for Pear {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        Some(dune(level, e.pos))
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        stands_or_falls(level, dune(level, e.pos))
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        if level.state_property(e.state, "ripe") == Some("false") && lucky(level, RIPENS) {
            ripen(level, e.pos);
        }
        Flow::Cancel
    }
    fn is_valid_bonemeal_target(&self, level: LevelSide, e: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        let (LevelSide::Server(level) | LevelSide::Client(level)) = level;
        Some(level.state_property(e.state, "ripe")? == "false")
    }
    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = true;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        ripen(level, e.pos);
    }
    /// A bare hand can pick the fruit too.
    fn use_without_item(&self, h: &mut dyn ServerHost, e: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let click = &e.click;
        let who = h.player(click.player)?;
        if who.is_spectator(h)? || !who.may_build(h)? || !who.may_interact(h, click.pos)? {
            return None;
        }
        let level = who.entity().level(h)?;
        if level.block_property(h, click.pos, "ripe")? != "true" {
            return None;
        }
        let bare = h.block_state_id(&format!("{PEAR}[ripe=false]"))?;
        level.set_block(h, click.pos, bare, BlockUpdateFlags::CLIENTS).ok()?;
        let [x, y, z] = click.pos.map(f64::from);
        let fruit = mobs::stack(h, "deepwild:prickly_pear_fruit", 1 + (level.game_time(h)? % 3).min(1) as u32)?;
        let _ = level.spawn_item(h, x + 0.5, y + 0.9, z + 0.5, fruit, 5);
        level.play_sound(h, "minecraft:block.sweet_berry_bush.pick_berries", [x + 0.5, y + 0.5, z + 0.5], SoundSource::Blocks, 1., 0.9);
        Some(InteractionResult::SuccessServer)
    }
}
fn ripen(level: &mut dyn LevelWriteHost, BlockPos { x, y, z }: BlockPos) {
    if let Some(state) = level.block_state_id(&format!("{PEAR}[ripe=true]")) {
        level.set_block([x, y, z], state, BlockUpdateFlags::CLIENTS);
    }
}

/// The queen of the night opens after dark. In a cave it still knows the hour.
struct Queen;
#[mod_api::horizon_part]
impl BlockPart for Queen {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        Some(dune(level, e.pos))
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        stands_or_falls(level, dune(level, e.pos))
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let open = is_night();
        if let Some(next) = level.block_state_id(&format!("{QUEEN}[open={open}]"))
            && next != e.state
        {
            let BlockPos { x, y, z } = e.pos;
            level.set_block([x, y, z], next, BlockUpdateFlags::CLIENTS);
        }
        Flow::Cancel
    }
}

/// Sand that runs down from a ceiling. It stops where somebody closes the hole above it.
struct Fall;
#[mod_api::horizon_part]
impl BlockPart for Fall {
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        let BlockPos { x, y, z } = e.pos;
        let above: Pos = [x, y + 1, z];
        let source = at(level, e.pos, 1) == Some(FALL)
            || level.face_sturdy(above, BlockFace::Down, SupportType::Center).unwrap_or(true);
        if !source {
            return level.block_state_id("minecraft:air");
        }
        let part = if at(level, e.pos, -1) == Some(FALL) { "body" } else { "foot" };
        level.block_state_id(&format!("{FALL}[part={part}]")).filter(|state| *state != e.state)
    }
}
