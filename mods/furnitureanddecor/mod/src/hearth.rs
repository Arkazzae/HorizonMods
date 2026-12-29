//! Campfires, candle flames and indoor smoke.
use std::sync::OnceLock;

use crate::achievements::earn;
use crate::interactive::WICKS;
use mod_api::{
    BlockAnimateTickEvent, BlockPart, BlockState, BlockUpdateFlags, ClientHost, EntityPlaceEvent,
    EquipmentSlot, Hand, HostBlockStates, Identifier, InteractionResult, ItemStack, LevelHost,
    LevelRef, LivingRef, ParticleKey, ParticleOptions, PlacementSource, RandomSource, Registrar,
    ServerHost, SoundPlay, SoundSource, StateForPlacementEvent, UseItemOnEvent,
    UseWithoutItemEvent,
};

const BLOCKS: [&str; 2] = ["brick_fireplace", "brick_hearth"];
/// The four sides in the order of a player's yaw, a quarter turn each.
const SIDES: [&str; 4] = ["south", "west", "north", "east"];
const LIT: &str = "lit=true";
/// The game's hiss of a fire going out.
const HISS: i32 = 1009;

struct Particles {
    candle: ParticleKey,
    spark: ParticleKey,
    smoke: ParticleKey,
    plume: ParticleKey,
}

static PARTICLES: OnceLock<Particles> = OnceLock::new();
/// The states with a fire in them. Asked over a thousand times a tick, so they are looked up once.
static BURNING: OnceLock<Vec<(BlockState, f64)>> = OnceLock::new();

pub fn register(registrar: &mut dyn Registrar) {
    let _ = PARTICLES.set(Particles {
        candle: registrar.particle_key("minecraft:small_flame"),
        spark: registrar.particle_key("minecraft:lava"),
        smoke: registrar.particle_key("minecraft:smoke"),
        plume: registrar.particle_key("minecraft:campfire_cosy_smoke"),
    });
    for block in BLOCKS {
        let key = registrar.block_key(&format!("furnitureanddecor:{block}"));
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
        let player = host.player(click.player)?;
        let level = player.entity().level(host)?;
        let center = crate::footprint::center(&host.block_state_string(event.state)?, click.pos)?;
        let current = host.block_state_string(level.block_state(host, center)?)?;
        if !current.starts_with("furnitureanddecor:brick_") || !current.contains("segment=center") {
            return None;
        }
        if current.contains("waterlogged=true") {
            return None;
        }
        let lit = current.contains(LIT);
        let next = if lit {
            current.replace(LIT, "lit=false")
        } else {
            current.replace("lit=false", LIT)
        };
        let next = host.block_state_id(&next)?;
        level
            .set_block(
                host,
                center,
                next,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .ok()?;
        if !lit {
            earn(host, player, "furnitureanddecor:fire");
        }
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
        let entity = host.player(click.player)?.entity();
        let level = entity.level(host)?;
        let center = crate::footprint::center(&host.block_state_string(event.state)?, click.pos)?;
        let state = host.block_state_string(level.block_state(host, center)?)?;
        if !state.starts_with("furnitureanddecor:brick_")
            || !state.contains("segment=center")
            || !state.contains(LIT)
        {
            return None;
        }
        let cold = host.block_state_id(&state.replace(LIT, "lit=false"))?;
        level
            .set_block(
                host,
                center,
                cold,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .ok()?;
        level.level_event(host, HISS, center, 0);
        if let Some(particles) = PARTICLES.get() {
            let [x, y, z] = center.map(f64::from);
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

/// A fireplace burns as soon as it is built, unless it stands in water.
pub fn placed(host: &mut dyn ServerHost, event: &EntityPlaceEvent) -> Option<()> {
    let state = host.block_state_string(event.state)?;
    if state.starts_with("furnitureanddecor:brick_") && state.contains(LIT) {
        let player = event.placer?.uuid(host)?;
        let player = host.player(player)?;
        earn(host, player, "furnitureanddecor:fire");
    }
    Some(())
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

/// The tips of the candles on a block, if it has any.
fn wicks(state: &str) -> Option<&'static [[f64; 3]]> {
    let (id, properties) = state.split_once('[')?;
    let (_, sides) = WICKS.iter().find(|(name, _)| *name == id)?;
    let facing = properties.split_once("facing=")?.1;
    let side = SIDES.iter().position(|dir| facing.starts_with(dir))?;
    Some(sides[side])
}

/// Play the extinguishing sound once for a group of candles, with one puff per wick.
pub fn snuff(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], state: &str) {
    let Some(wicks) = wicks(state) else { return };
    let [x, y, z] = pos.map(f64::from);
    level.play_sound(
        host,
        "minecraft:block.candle.extinguish",
        [x + 0.5, y + 0.5, z + 0.5],
        SoundSource::Blocks,
        1.0,
        1.0,
    );
    let Some(particles) = PARTICLES.get() else {
        return;
    };
    let smoke = ParticleOptions::simple(particles.smoke);
    for [dx, dy, dz] in wicks {
        level.send_particles(
            host,
            &smoke,
            None,
            [x + dx, y + dy, z + dz],
            [0.0; 3],
            0.0,
            1,
        );
    }
}

// As with fireplaces, only resolve block names once. Each orientation has
// its own wicks, at different heights around a wreath.
fn candles(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    static LIT_CANDLES: OnceLock<Vec<(BlockState, &[[f64; 3]])>> = OnceLock::new();
    let lit = LIT_CANDLES.get_or_init(|| {
        let mut lit = Vec::new();
        for (id, sides) in WICKS {
            for (side, wicks) in SIDES.iter().zip(sides) {
                let key = format!("{id}[alternate=false,facing={side}]");
                lit.extend(host.block_state_id(&key).map(|state| (state, *wicks)));
            }
        }
        lit
    });
    let Some(&(_, wicks)) = lit.iter().find(|(state, _)| *state == event.state) else {
        return;
    };
    let Some(particles) = PARTICLES.get() else {
        return;
    };
    let [x, y, z] = event.pos.map(f64::from);
    for [dx, dy, dz] in wicks {
        let tip = [x + dx, y + dy, z + dz];
        host.add_particle(&ParticleOptions::simple(particles.candle), tip, [0.0; 3]);
        let chance = event.random.next_float();
        if chance < 0.3 {
            host.add_particle(&ParticleOptions::simple(particles.smoke), tip, [0.0; 3]);
        }
        if chance < 0.02 {
            let sound = SoundPlay::at("minecraft:block.candle.ambient", SoundSource::Blocks, tip)
                .with_volume(0.5 + event.random.next_float() * 0.5)
                .with_pitch(0.3 + event.random.next_float() * 0.7);
            host.play_local_sound(&sound, 0);
        }
    }
}

/// What a burning campfire does around it, with the game's own odds.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let burning = BURNING.get_or_init(|| {
        // `signal_fire` follows the block below, as under any campfire.
        let mut states=Vec::new();
        for (i,block) in BLOCKS.iter().enumerate(){
            for facing in SIDES{
                for hay in [false,true]{
                    let key=format!("furnitureanddecor:{block}[facing={facing},lit=true,segment=center,signal_fire={hay},waterlogged=false]");
                    if let Some(state)=host.block_state_id(&key){states.push((state,i as f64));}
                }
            }
        }
        states
    });
    let Some((_, offset)) = burning.iter().find(|(state, _)| *state == event.state) else {
        return candles(host, event);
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
        let mut aside = || (random.next_double() - 0.5) * 0.065;
        host.add_particle(
            &ParticleOptions::simple(particles.spark),
            fire,
            [aside(), 0.06, aside()],
        );
    }
    // Let smoke escape through a continuous open stack. Search only on
    // display ticks of a lit hearth, never load a chunk to look for an outlet.
    if let Some(level) = host.client_session().client_level() {
        let [bx, by, bz] = event.pos;
        let mut mouth = by + 2;
        let roof = mouth - *offset as i32;
        for _ in 0..=24 {
            let Some(state) = level.block_state(host, [bx, mouth, bz]) else {
                return;
            };
            let Some(name) = host.block_state_string(state) else {
                return;
            };
            if name.starts_with("furnitureanddecor:brick_chimney[") {
                mouth += 1;
                continue;
            }
            if mouth > roof {
                if host.block_states().is_air(state) == Some(true) {
                    let drift = (random.next_double() - 0.5) * 0.018;
                    host.add_particle(
                        &ParticleOptions::simple(particles.plume),
                        [fire[0], mouth as f64 + 0.08, fire[2]],
                        [drift, 0.06 + random.next_double() * 0.03, 0.003],
                    );
                }
                return;
            }
            break;
        }
        if mouth > roof {
            return;
        }
    }
    let mut spread = || (random.next_double() - 0.5) * 0.35;
    let above = [fire[0] + spread(), y + 0.95, fire[2] + spread()];
    host.add_particle(
        &ParticleOptions::simple(particles.smoke),
        above,
        [0.0, 0.025, 0.0],
    );
}
