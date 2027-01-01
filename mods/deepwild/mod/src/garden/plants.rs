//! Plants that need more than soil: river ferns of several blocks, strands that hang, young fronds and ferns on rock.
use super::tree_fern;
use crate::{crystal::saplings::roll, mobs};
use mod_api::*;

const FERN: &str = "deepwild:river_fern";
const VINES: &str = "deepwild:glowing_vines";
const FRONDS: &str = "deepwild:willow_fronds";
pub const FIDDLEHEADS: &str = "deepwild:fiddleheads";
pub const ROCK_FERN: &str = "deepwild:rock_fern";
/// The leaves of a tree fern, and the ends of its fronds that hang from them.
pub const CROWN: &str = "deepwild:tree_fern_leaves";
pub const TREE_FRONDS: &str = "deepwild:tree_fern_fronds";
pub const TURNS: [&str; 4] = ["0", "1", "2", "3"];
const SHORT: [&str; 2] = ["short_bottom", "short_top"];
const TALL: [&str; 3] = ["tall_bottom", "tall_middle", "tall_top"];
/// Young shoots on a short and on a tall fern.
const SHOOTS: [u32; 2] = [1, 2];
/// One random tick in so many brings the shoots back, which takes about nine minutes.
const REGROWS: i32 = 8;

pub fn register(r: &mut dyn Registrar) {
    let fern = r.block_key(FERN);
    r.block_part(fern, Fern);
    let young = r.block_key(FIDDLEHEADS);
    r.block_part(young, Fiddleheads);
    let rock = r.block_key(ROCK_FERN);
    r.block_part(rock, RockFern);
    for name in [VINES, FRONDS, TREE_FRONDS] {
        let key = r.block_key(name);
        r.block_part(key, Strand(name));
    }
}

fn name(level: &dyn LevelHost, pos: [i32; 3]) -> Option<&str> {
    level.state_block(level.block_state(pos)?)
}
fn part(level: &dyn LevelHost, pos: [i32; 3]) -> Option<&str> {
    if name(level, pos)? != FERN {
        return None;
    }
    level.state_property(level.block_state(pos)?, "part")
}

/// The parts that belong below and above a part of a fern.
fn neighbours(part: &str) -> [Option<&'static str>; 2] {
    let parts: &[_] = if part.starts_with("short") {
        &SHORT
    } else {
        &TALL
    };
    let at = parts.iter().position(|p| *p == part).unwrap_or_default();
    [
        at.checked_sub(1).map(|i| parts[i]),
        parts.get(at + 1).copied(),
    ]
}

struct Fern;

/// Gives the bottom of a fern its shoots back.
fn sprout(level: &mut dyn LevelWriteHost, BlockPos { x, y, z }: BlockPos, state: BlockState) {
    if level.state_property(state, "shoots") == Some("cut")
        && let Some(grown) = level.state_with_property(state, "shoots", "grown")
    {
        level.set_block([x, y, z], grown, BlockUpdateFlags::CLIENTS);
    }
}

/// Whether a part has soil or another part under it.
fn stands(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, own: &str) -> Option<bool> {
    let below = [x, y - 1, z];
    Some(match neighbours(own)[0] {
        Some(other) => part(level, below) == Some(other),
        None => soil(level, below)? || name(level, below)? == "minecraft:clay",
    })
}
fn soil(level: &dyn LevelHost, pos: [i32; 3]) -> Option<bool> {
    level.block_in_tag(level.block_state(pos)?.block(), "minecraft:supports_vegetation")
}
/// Every place has its own number, so a plant that is put back looks the same.
fn mixed(x: i32, y: i32, z: i32) -> u32 {
    (x.wrapping_mul(7919) ^ z.wrapping_mul(104729) ^ y.wrapping_mul(31)) as u32
}

#[mod_api::horizon_part]
impl BlockPart for Fern {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = e.pos;
        let own = level.state_property(e.state, "part")?;
        let above = [x, y + 1, z];
        // A new fern needs room for its top.
        let room = neighbours(own)[1].is_none_or(|other| {
            part(level, above) == Some(other)
                || matches!(
                    name(level, above),
                    Some("minecraft:air" | "minecraft:cave_air")
                )
        });
        Some(room && stands(level, e.pos, own)?)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        e: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = e.pos;
        let own = level.state_property(e.state, "part")?;
        let whole =
            neighbours(own)[1].is_none_or(|other| part(level, [x, y + 1, z]) == Some(other));
        if whole && stands(level, e.pos, own)? {
            None
        } else {
            level.block_state_id("minecraft:air")
        }
    }

    fn set_placed_by(&self, h: &mut dyn ServerHost, e: &mut SetPlacedByEvent<'_>) {
        let [x, y, z] = e.pos;
        let mix = mixed(x, y, z);
        let free = matches!(
            e.level
                .block(h, [x, y + 2, z])
                .map(|b| b.id(h).to_string())
                .as_deref(),
            Some("minecraft:air" | "minecraft:cave_air")
        );
        let parts: &[_] = if free && mix % 5 < 2 { &TALL } else { &SHORT };
        let turn = mix / 5 % 4;
        // From the top, because a part that has nothing above it falls apart.
        for (up, part) in parts.iter().enumerate().rev() {
            // A planted fern has no shoots yet, or planting it again and again would make more.
            let state = format!("{FERN}[part={part},shoots=cut,turn={turn}]");
            if let Some(state) = h.block_state_id(&state) {
                let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
                let _ = e.level.set_block(h, [x, y + up as i32, z], state, flags);
            }
        }
    }

    /// Shears take the shoots and leave the fern.
    fn use_item_on(
        &self,
        h: &mut dyn ServerHost,
        e: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = e.click;
        if !click
            .stack
            .is_some_and(|s| s.item().id(h) == "minecraft:shears")
        {
            return None;
        }
        let who = h.player(click.player)?;
        let level = who.entity().level(h)?;
        let clicked = h.block_state_string(e.state)?;
        let is = |part: &&str| clicked.contains(*part);
        let up = SHORT.iter().position(is).or(TALL.iter().position(is))?;
        let [x, y, z] = click.pos;
        let y = y - up as i32;
        let bottom = level.block_state(h, [x, y, z])?;
        let bottom = h.block_state_string(bottom)?;
        if !bottom.starts_with(FERN) || !bottom.contains("shoots=grown") {
            return None;
        }
        let tall = bottom.contains(TALL[0]);
        let cut = h.block_state_id(&bottom.replace("shoots=grown", "shoots=cut"))?;
        level
            .set_block(h, [x, y, z], cut, BlockUpdateFlags::CLIENTS)
            .ok()?;
        let at = [f64::from(x) + 0.5, f64::from(y) + 0.6, f64::from(z) + 0.5];
        let shoots = mobs::stack(h, "deepwild:fern_shoot", SHOOTS[usize::from(tall)])?;
        let _ = level.spawn_item(h, at[0], at[1], at[2], shoots, 5);
        who.entity()
            .play_sound(h, "minecraft:entity.sheep.shear", 0.8, 1.2);
        mobs::wear(h, who, click.hand);
        Some(InteractionResult::Success)
    }

    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        if let Some(mut random) = level.random() {
            let lucky = random.next_int_bound(REGROWS) == Ok(0);
            level.set_random(random);
            if lucky {
                sprout(level, e.pos, e.state);
            }
        }
        Flow::Cancel
    }
    fn is_valid_bonemeal_target(
        &self,
        level: LevelSide,
        e: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        let (LevelSide::Server(level) | LevelSide::Client(level)) = level;
        let bottom = neighbours(level.state_property(e.state, "part")?)[0].is_none();
        Some(bottom && level.state_property(e.state, "shoots")? == "cut")
    }
    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = true;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        sprout(level, e.pos, e.state);
    }
}

/// Young fronds that are still rolled up. They stand on soil or on top of a tree fern. Bone meal makes those on soil grow
/// into one. They don't grow on their own, or the gardens would close up.
struct Fiddleheads;

impl Fiddleheads {
    fn stands(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
        let below = [x, y - 1, z];
        Some(soil(level, below)? || name(level, below)? == CROWN)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Fiddleheads {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = e.context.pos;
        Some(level.state_with_property(e.state, "turn", TURNS[mixed(x, y, z) as usize / 5 % 4]))
    }
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        Self::stands(level, e.pos)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if Self::stands(level, e.pos)? { None } else { level.block_state_id("minecraft:air") }
    }
    fn is_valid_bonemeal_target(&self, level: LevelSide, e: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        let (LevelSide::Server(level) | LevelSide::Client(level)) = level;
        let BlockPos { x, y, z } = e.pos;
        soil(level, [x, y - 1, z])
    }
    fn is_bonemeal_success(&self, level: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = roll(level, 9) < 4;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        tree_fern::grow(level, e.pos);
    }
}

/// Grows out of the side of a block and looks away from it.
struct RockFern;

impl RockFern {
    fn holds(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, state: BlockState) -> Option<bool> {
        let (wall, side) = match level.state_property(state, "facing")? {
            "north" => ([x, y, z + 1], BlockFace::North),
            "south" => ([x, y, z - 1], BlockFace::South),
            "west" => ([x + 1, y, z], BlockFace::West),
            _ => ([x - 1, y, z], BlockFace::East),
        };
        level.face_sturdy(wall, side, SupportType::Full)
    }
}

#[mod_api::horizon_part]
impl BlockPart for RockFern {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let facing = match e.context.face {
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
            _ => return Some(None),
        };
        Some(level.state_with_property(e.state, "facing", facing))
    }
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        Self::holds(level, e.pos, e.state)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if Self::holds(level, e.pos, e.state)? { None } else { level.block_state_id("minecraft:air") }
    }
}

/// Hangs in strands. The lowest block is a tip. The fronds of a tree fern look the same everywhere.
struct Strand(&'static str);

impl Strand {
    fn holds(&self, level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
        let above = [x, y + 1, z];
        let name = name(level, above)?;
        Some(
            name == self.0
                || name.ends_with("_leaves")
                || self.0 == VINES
                    && level.face_sturdy(above, BlockFace::Down, SupportType::Center)?,
        )
    }
    fn shape(&self, level: &dyn LevelHost, state: BlockState, pos: BlockPos) -> Option<BlockState> {
        let more = name(level, [pos.x, pos.y - 1, pos.z]) == Some(self.0);
        level.state_with_property(state, "part", if more { "body" } else { "tip" })
    }
}

#[mod_api::horizon_part]
impl BlockPart for Strand {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        self.holds(level, e.pos)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        e: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if !self.holds(level, e.pos)? {
            return level.block_state_id("minecraft:air");
        }
        self.shape(level, e.state, e.pos)
            .filter(|state| *state != e.state)
    }
}

#[test]
fn a_fern_knows_its_neighbours() {
    assert_eq!(neighbours("short_bottom"), [None, Some("short_top")]);
    assert_eq!(neighbours("short_top"), [Some("short_bottom"), None]);
    assert_eq!(
        neighbours("tall_middle"),
        [Some("tall_bottom"), Some("tall_top")]
    );
    assert_eq!(neighbours("tall_top"), [Some("tall_middle"), None]);
}
