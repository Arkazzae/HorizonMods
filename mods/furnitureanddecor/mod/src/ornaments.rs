//! Wall pieces turn their back to the wall you click, a snow globe can be shaken
//! and two people under the mistletoe bring out the hearts.
use crate::interactive::{WALL_PIECES, WIDE};
use mod_api::*;
use std::sync::OnceLock;

static FLAKE: OnceLock<ParticleKey> = OnceLock::new();
static HEART: OnceLock<ParticleKey> = OnceLock::new();
static MISTLETOE: OnceLock<BlockKey> = OnceLock::new();
/// Those who may meet under a mistletoe.
const PEOPLE: [&str; 3] = [
    "minecraft:player",
    "minecraft:villager",
    "minecraft:wandering_trader",
];

pub fn register(r: &mut dyn Registrar) {
    let _ = FLAKE.set(r.particle_key("minecraft:snowflake"));
    // The larger paintings settle their direction together with the cells they need.
    for id in WALL_PIECES
        .iter()
        .filter(|id| !WIDE.iter().any(|w| w.0 == **id))
    {
        let block = r.block_key(id);
        r.block_part(block, Mounted);
    }
    let _ = HEART.set(r.particle_key("minecraft:heart"));
    let _ = MISTLETOE.set(r.block_key("furnitureanddecor:mistletoe"));
    let sill = r.block_key("furnitureanddecor:flower_box");
    r.block_part(sill, Sill);
    let globe = r.block_key("furnitureanddecor:snow_globe");
    r.block_part(globe, SnowGlobe);
}

/// The side a wall piece looks to. On a floor or ceiling it looks at the player.
pub fn front(context: &PlacementContext) -> Option<&'static str> {
    match (context.face, context.source) {
        (Direction::North, _) => Some("north"),
        (Direction::South, _) => Some("south"),
        (Direction::West, _) => Some("west"),
        (Direction::East, _) => Some("east"),
        (_, PlacementSource::Player { yaw, .. }) => Some(crate::hearth::opposite(yaw)),
        _ => None,
    }
}

struct Mounted;

#[mod_api::horizon_part]
impl BlockPart for Mounted {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = front(&event.context)?;
        Some(level.state_with_property(event.state, "facing", facing))
    }
}

/// A flower box stands on a sill or hangs under it.
struct Sill;

#[mod_api::horizon_part]
impl BlockPart for Sill {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let mount = match event.context.face {
            Direction::Up | Direction::Down => "floor",
            _ => "wall",
        };
        let facing = front(&event.context)?;
        let state = level.state_with_property(event.state, "mount", mount)?;
        Some(level.state_with_property(state, "facing", facing))
    }
}

/// Hearts for two people under the mistletoe. The game picks a block near the
/// player for this every few seconds.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    if Some(&event.state.block()) != MISTLETOE.get() {
        return;
    }
    let (Some(level), Some(&heart)) = (host.client_session().client_level(), HEART.get()) else {
        return;
    };
    let [x, y, z] = event.pos.map(f64::from);
    let below = level.entities_in(host, [x - 0.6, y - 3., z - 0.6], [x + 1.6, y, z + 1.6]);
    let people: Vec<_> = below
        .unwrap_or_default()
        .into_iter()
        .filter(|entity| {
            let kind = entity.kind(host).map(|kind| kind.id(host));
            kind.is_some_and(|kind| PEOPLE.contains(&kind.as_str()))
        })
        .filter_map(|entity| entity.position(host))
        .collect();
    if people.len() < 2 {
        return;
    }
    let mut near = |spread: f64| (event.random.next_double() - 0.5) * spread;
    for [px, py, pz] in people {
        let at = [px + near(0.7), py + 2. + near(0.4), pz + near(0.7)];
        host.add_particle(&ParticleOptions::simple(heart), at, [0.; 3]);
    }
}

struct SnowGlobe;

#[mod_api::horizon_part]
impl BlockPart for SnowGlobe {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let level = host.player(click.player)?.entity().level(host)?;
        let [x, y, z] = click.pos.map(f64::from);
        let at = [x + 0.5, y + 0.5, z + 0.5];
        let flakes = ParticleOptions::simple(*FLAKE.get()?);
        level.send_particles(host, &flakes, None, at, [0.09; 3], 0.005, 12);
        let sound = "minecraft:block.amethyst_block.chime";
        level.play_sound(host, sound, at, SoundSource::Blocks, 0.8, 1.4);
        Some(InteractionResult::SuccessServer)
    }
}
