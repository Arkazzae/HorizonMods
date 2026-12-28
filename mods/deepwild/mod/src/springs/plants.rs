//! What lives in the springs: plants on warm stone, films and lilies in the water, and the steam above them.
use super::steam;
use mod_api::*;
use std::sync::OnceLock;

pub const HORSETAIL: &str = "deepwild:whistling_horsetail";
const EMBERCUP: &str = "deepwild:embercup";
const FLOATING: [&str; 5] = [
    "deepwild:azure_film",
    "deepwild:algae_film",
    "deepwild:ochre_film",
    "deepwild:rust_film",
    "deepwild:snowmelt_lily",
];
/// How often each of the floating blocks steams. The hottest water steams most.
const STEAM: [f32; 5] = [0.3, 0.2, 0.12, 0.05, 0.08];

struct Air {
    floating: [BlockKey; 5],
    flake: ParticleKey,
}
static AIR: OnceLock<Air> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let [horsetail, embercup] = [HORSETAIL, EMBERCUP].map(|name| r.block_key(name));
    r.block_part(horsetail, Horsetail);
    r.block_part(embercup, Embercup);
    let floating = FLOATING.map(|name| r.block_key(name));
    for key in floating {
        r.block_part(key, Floating);
    }
    let _ = AIR.set(Air { floating, flake: r.particle_key("minecraft:snowflake") });
}

/// Steam over the pools, and snow that falls through the chimney onto the hottest water.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(air) = AIR.get() else { return };
    let Some(kind) = air.floating.iter().position(|key| *key == event.state.block()) else {
        return;
    };
    let mut roll = || event.random.next_float();
    let (chance, x, z, up) = (roll(), roll(), roll(), roll());
    let at = |y: f64| {
        [f64::from(event.pos[0]) + f64::from(x), f64::from(event.pos[1]) + y, f64::from(event.pos[2]) + f64::from(z)]
    };
    if chance < STEAM[kind]
        && let Some(puff) = steam::puff()
    {
        host.add_particle(&puff, at(1.), [0., 0.025 + 0.03 * f64::from(up), 0.]);
    }
    if kind == 0 && chance > 0.5 {
        let fall = [0.02 * f64::from(x - 0.5), -0.06, 0.02 * f64::from(z - 0.5)];
        host.add_particle(&ParticleOptions::simple(air.flake), at(5. + 12. * f64::from(up)), fall);
    }
}

fn firm(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
    level.face_sturdy([x, y - 1, z], BlockFace::Up, SupportType::Center)
}
fn stands(level: &dyn LevelHost, pos: BlockPos) -> Option<BlockState> {
    if firm(level, pos)? { None } else { level.block_state_id("minecraft:air") }
}

/// Grows on anything firm, and on its own kind.
struct Horsetail;

impl Horsetail {
    fn at(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, up: i32) -> bool {
        level.block_state([x, y + up, z]).and_then(|state| level.state_block(state)) == Some(HORSETAIL)
    }
    /// The state that fits what is above and below.
    fn fitting(level: &dyn LevelHost, pos: BlockPos) -> Option<BlockState> {
        let [above, below] = [1, -1].map(|up| Self::at(level, pos, up));
        level.block_state_id(&format!("{HORSETAIL}[above={above},below={below}]"))
    }
}

#[mod_api::horizon_part]
impl BlockPart for Horsetail {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        if Self::at(level, e.pos, -1) { Some(true) } else { firm(level, e.pos) }
    }
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        e: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let pos = e.context.pos;
        let grows = Self::at(level, pos, -1) || firm(level, pos)?;
        Some(if grows { Self::fitting(level, pos) } else { None })
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if !Self::at(level, e.pos, -1) && !firm(level, e.pos)? {
            return level.block_state_id("minecraft:air");
        }
        Self::fitting(level, e.pos).filter(|state| *state != e.state)
    }
}

/// Grows like the others, and its heat thaws what lies around it.
struct Embercup;

/// What a frozen block turns into.
fn thawed(block: &str) -> Option<&'static str> {
    Some(match block {
        "minecraft:snow" | "minecraft:snow_block" | "minecraft:powder_snow" | "minecraft:icicle" => "minecraft:air",
        "minecraft:ice" | "minecraft:frosted_ice" => "minecraft:water",
        _ => return None,
    })
}

#[mod_api::horizon_part]
impl BlockPart for Embercup {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        firm(level, e.pos)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        stands(level, e.pos)
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let mut near: Vec<_> = (-3..=3)
            .flat_map(|x| (-1..=2).flat_map(move |y| (-3..=3).map(move |z| [x, y, z])))
            .collect();
        near.sort_by_key(|at| at.iter().map(|n| n * n).sum::<i32>());
        // The closest few at a time.
        let mut left = 6;
        for [x, y, z] in near {
            let pos = [e.pos.x + x, e.pos.y + y, e.pos.z + z];
            let next = level.block_state(pos).and_then(|state| thawed(level.state_block(state)?));
            // The plant doesn't melt its own ground away.
            let ground = [x, y, z] == [0, -1, 0];
            if let Some(next) = next.filter(|_| !ground)
                && let Some(state) = level.block_state_id(next)
                && level.set_block(pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
            {
                left -= 1;
                if left == 0 {
                    break;
                }
            }
        }
        Flow::Continue
    }
}

/// Lies on the water that shares its block, and goes with it.
struct Floating;

#[mod_api::horizon_part]
impl BlockPart for Floating {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        Some(level.state_property(e.state, "waterlogged") == Some("true"))
    }
}
