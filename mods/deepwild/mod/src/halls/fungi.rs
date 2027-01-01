//! The mushrooms of the halls: how they hold on, and how the small ones spread.
use mod_api::*;

pub const CHANTERELLE: &str = "deepwild:chanterelle";
pub const INKCAP: &str = "deepwild:inkcap";
pub const CORAL: &str = "deepwild:coral_fungus";
pub const MANE: &str = "deepwild:lions_mane";
pub const OYSTER: &str = "deepwild:oyster_mushroom";
pub const HYPHAE: &str = "deepwild:hanging_hyphae";
/// One random tick in so many spreads a mushroom, up to so many of a kind around it. The game's own do the same.
const SPREADS: i32 = 25;
const CROWD: usize = 5;
/// Mushrooms spread only where it is darker than this.
const BRIGHT: i32 = 13;

pub fn register(r: &mut dyn Registrar) {
    for name in [CHANTERELLE, INKCAP, CORAL] {
        let key = r.block_key(name);
        r.block_part(key, Ground(name));
    }
    for name in [MANE, OYSTER] {
        let key = r.block_key(name);
        r.block_part(key, OnWall);
    }
    let hyphae = r.block_key(HYPHAE);
    r.block_part(hyphae, Hanging);
}

pub(super) fn name(level: &dyn LevelHost, pos: [i32; 3]) -> Option<&str> {
    level.state_block(level.block_state(pos)?)
}
pub(super) fn open(level: &dyn LevelHost, pos: [i32; 3]) -> bool {
    matches!(name(level, pos), Some("minecraft:air" | "minecraft:cave_air"))
}
/// A few numbers below `bound`, or nothing when the level has no dice.
pub(super) fn roll<const N: usize>(level: &mut dyn LevelWriteHost, bound: i32) -> Option<[i32; N]> {
    let mut random = level.random()?;
    let rolls = std::array::from_fn(|_| random.next_int_bound(bound).unwrap_or_default());
    level.set_random(random);
    Some(rolls)
}

/// Stands on soil, which its template looks after.
struct Ground(&'static str);

impl Ground {
    fn spread(&self, level: &mut dyn LevelWriteHost, BlockPos { x, y, z }: BlockPos, state: BlockState) -> Option<()> {
        let [luck] = roll(level, SPREADS)?;
        if luck != 0 {
            return None;
        }
        let around = (-4..=4).flat_map(|a| (-1..=1).flat_map(move |b| (-4..=4).map(move |c| [x + a, y + b, z + c])));
        if around.filter(|at| name(level, *at) == Some(self.0)).count() >= CROWD {
            return None;
        }
        let [a, b, c, d] = roll(level, 3)?;
        let to = [x + a - 1, y + b - 1, z + c - 1 + (d - 1)];
        let soil = level.block_state([to[0], to[1] - 1, to[2]])?.block();
        let fits = open(level, to)
            && level.raw_brightness(to, 0) < BRIGHT
            && level.block_in_tag(soil, "minecraft:supports_vegetation") == Some(true);
        if fits {
            level.set_block(to, state, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS);
        }
        Some(())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Ground {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        self.spread(level, e.pos, e.state);
        Flow::Cancel
    }
}

/// Grows on the side of a block. `facing` is where it looks, like the shelf mushrooms of the game.
pub struct OnWall;

fn held(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, state: BlockState) -> Option<bool> {
    let (wall, face) = match level.state_property(state, "facing")? {
        "north" => ([x, y, z + 1], BlockFace::North),
        "south" => ([x, y, z - 1], BlockFace::South),
        "west" => ([x + 1, y, z], BlockFace::West),
        _ => ([x - 1, y, z], BlockFace::East),
    };
    level.face_sturdy(wall, face, SupportType::Center)
}
fn gone(level: &dyn LevelHost, stays: Option<bool>) -> Option<BlockState> {
    if stays? { None } else { level.block_state_id("minecraft:air") }
}

#[mod_api::horizon_part]
impl BlockPart for OnWall {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        e: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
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
        held(level, e.pos, e.state)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        gone(level, held(level, e.pos, e.state))
    }
}

/// Threads under a ceiling.
struct Hanging;

fn hangs(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
    level.face_sturdy([x, y + 1, z], BlockFace::Down, SupportType::Center)
}

#[mod_api::horizon_part]
impl BlockPart for Hanging {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        hangs(level, e.pos)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        gone(level, hangs(level, e.pos))
    }
}
