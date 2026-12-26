//! Campfire placement, extinguishing and indoor smoke.
use std::sync::OnceLock;

use mod_api::{
    BlockAnimateTickEvent, BlockPart, BlockState, BlockUpdateFlags, ClientHost, EquipmentSlot,
    Hand, Identifier, InteractionResult, ItemStack, LevelHost, LivingRef, ParticleKey,
    ParticleOptions, PlacementSource, RandomSource, Registrar, ServerHost, SoundPlay, SoundSource,
    StateForPlacementEvent, UseItemOnEvent, UseWithoutItemEvent,
};

const BLOCKS: [&str; 2] = ["brick_fireplace", "brick_hearth"];
/// The four sides in the order of a player's yaw, a quarter turn each.
const SIDES: [&str; 4] = ["south", "west", "north", "east"];
const LIT: &str = "lit=true";
/// The game's hiss of a fire going out.
const HISS: i32 = 1009;

struct Particles {
    spark: ParticleKey,
    smoke: ParticleKey,
}

static PARTICLES: OnceLock<Particles> = OnceLock::new();
/// The states with a fire in them. Asked over a thousand times a tick, so they are looked up once.
static BURNING: OnceLock<Vec<(BlockState, f64)>> = OnceLock::new();

pub fn register(registrar: &mut dyn Registrar) {
    let _ = PARTICLES.set(Particles {
        spark: registrar.particle_key("minecraft:lava"),
        smoke: registrar.particle_key("minecraft:smoke"),
    });
    for block in BLOCKS {
        let key = registrar.block_key(&format!("christmasdecor:{block}"));
        registrar.block_part(key, Hearth);
    }
}

struct Hearth;

#[mod_api::horizon_part]
impl BlockPart for Hearth {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let current = host.block_state_string(event.state)?;
        if current.contains("waterlogged=true") {
            return None;
        }
        let next = if current.contains(LIT) {
            current.replace(LIT, "lit=false")
        } else {
            current.replace("lit=false", LIT)
        };
        let next = host.block_state_id(&next)?;
        let level = host.player(click.player)?.entity().level(host)?;
        level
            .set_block(
                host,
                click.pos,
                next,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .ok()?;
        Some(InteractionResult::SuccessServer)
    }

    /// A campfire turns the way the player looks. A fireplace has a front, which turns to the player.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let PlacementSource::Player { yaw, .. } = event.context.source else {
            return None;
        };
        let state = level.state_with_property(event.state, "facing", opposite(yaw))?;
        let at = event.context.pos;
        let replaced = level
            .block_state([at.x, at.y, at.z])
            .and_then(|state| level.state_block(state));
        let in_water = event.fluid.is_source() && replaced != Some("minecraft:lava");
        if !in_water {
            return Some(Some(state));
        }
        let state = level.state_with_property(state, "lit", "false")?;
        Some(level.state_with_property(state, "waterlogged", "true"))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if !click.stack.is_some_and(|stack| is_shovel(host, stack)) {
            return None;
        }
        let state = host.block_state_string(event.state)?;
        if !state.contains(LIT) {
            return None;
        }
        let cold = host.block_state_id(&state.replace(LIT, "lit=false"))?;
        let entity = host.player(click.player)?.entity();
        let level = entity.level(host)?;
        level
            .set_block(
                host,
                click.pos,
                cold,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .ok()?;
        level.level_event(host, HISS, click.pos, 0);
        if let Some(particles) = PARTICLES.get() {
            let [x, y, z] = click.pos.map(f64::from);
            let smoke = ParticleOptions::simple(particles.smoke);
            level.send_particles(
                host,
                &smoke,
                None,
                [x + 0.5, y + 0.6, z + 0.5],
                [0.2; 3],
                0.01,
                16,
            );
        }
        let slot = if click.hand == Hand::Main {
            EquipmentSlot::MainHand
        } else {
            EquipmentSlot::OffHand
        };
        LivingRef::new(entity).hurt_and_break(host, slot, 1);
        Some(InteractionResult::SuccessServer)
    }
}

/// The side that looks at somebody who looks along `yaw`.
pub fn opposite(yaw: f32) -> &'static str {
    let quarter = (yaw / 90.0).round() as i32;
    SIDES[(quarter + 2).rem_euclid(4) as usize]
}

fn is_shovel(host: &dyn ServerHost, stack: &ItemStack) -> bool {
    let tag = Identifier::parse("minecraft:douses_campfires")
        .ok()
        .and_then(|id| host.tags().key(&id));
    tag.and_then(|tag| host.tags().is_in_tag(stack.item(), tag)) == Some(true)
}

/// What a burning campfire does around it, with the game's own odds.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let burning = BURNING.get_or_init(|| {
        // `signal_fire` follows the block below, as under any campfire.
        let mut states=Vec::new();
        for (i,block) in BLOCKS.iter().enumerate(){
            for facing in SIDES{
                for hay in [false,true]{
                    let key=format!("christmasdecor:{block}[facing={facing},lit=true,signal_fire={hay},waterlogged=false]");
                    if let Some(state)=host.block_state_id(&key){states.push((state,i as f64));}
                }
            }
        }
        states
    });
    let Some((_, offset)) = burning.iter().find(|(state, _)| *state == event.state) else {
        return;
    };
    let Some(particles) = PARTICLES.get() else {
        return;
    };
    let ([x, y, z], random) = (event.pos.map(f64::from), &mut *event.random);
    let y = y - offset;
    let fire = [x + 0.5, y + 0.5, z + 0.5];
    if random.next_float() < 0.1 {
        let crackle = SoundPlay::at(
            "minecraft:block.campfire.crackle",
            SoundSource::Blocks,
            fire,
        )
        .with_volume(0.5 + random.next_float())
        .with_pitch(0.6 + 0.7 * random.next_float());
        host.play_local_sound(&crackle, 0);
    }
    if random.next_float() < 0.2 {
        let mut aside = || f64::from(random.next_float()) / 2.0;
        host.add_particle(
            &ParticleOptions::simple(particles.spark),
            fire,
            [aside(), 5.0e-5, aside()],
        );
    }
    let mut spread = || (random.next_double() - 0.5) * 0.5;
    let above = [fire[0] + spread(), y + 0.95, fire[2] + spread()];
    host.add_particle(
        &ParticleOptions::simple(particles.smoke),
        above,
        [0.0, 0.01, 0.0],
    );
}
