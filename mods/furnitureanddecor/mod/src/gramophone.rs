//! Plays the music discs of the game. The disc turns while its song lasts.
use crate::interactive::PLATTER;
use crate::{household, slots};
use mod_api::*;
use std::sync::{Mutex, OnceLock, RwLock};

const BLOCK: &str = "furnitureanddecor:gramophone";
const RECORD: &str = "furnitureanddecor:hanging/record";
/// The game time at which the song ends.
const ENDS: &str = "ends";
/// The level events of a jukebox.
const START: i32 = 1010;
const STOP: i32 = 1011;
const BEAT: i32 = 20;
/// A record turns 33 times a minute.
const DEGREES_PER_TICK: f32 = -10.;
/// The labels of the game's discs. Discs of other mods take one of these colours too.
const LABELS: [(&str, u32); 21] = [
    ("13", 0xf2c84b),
    ("cat", 0x6fd44b),
    ("blocks", 0xe8703a),
    ("chirp", 0xc9352e),
    ("far", 0xb7dd4a),
    ("mall", 0x8f6bd8),
    ("mellohi", 0xe57fd0),
    ("stal", 0x6f6f78),
    ("strad", 0xf4f1e6),
    ("ward", 0x3f8f5a),
    ("11", 0x8a8a92),
    ("wait", 0x5aa9e0),
    ("otherside", 0x4fc7a4),
    ("5", 0x2f8f9a),
    ("pigstep", 0xe0a02c),
    ("relic", 0x5bc4d6),
    ("creator", 0xd98a4e),
    ("creator_music_box", 0xb56a3c),
    ("precipice", 0x7fb59a),
    ("tears", 0xcfd9e6),
    ("lava_chicken", 0xf08a24),
];

static MODEL: RwLock<Option<ModelRef>> = RwLock::new(None);
static NOTE: OnceLock<ParticleKey> = OnceLock::new();
/// Gramophones that were taken away while they played.
static SILENCED: Mutex<Vec<(&'static str, [i32; 3])>> = Mutex::new(Vec::new());

pub fn declare(event: &mut StandaloneModelsEvent<'_>) {
    event.models.extend([RECORD.to_owned()]);
}

pub fn load(host: &dyn ClientHost) {
    let model = Identifier::parse(RECORD).ok().and_then(|id| {
        let found = host.render_assets().model(&id);
        found.map_err(|why| eprintln!("{RECORD}: {why:?}")).ok()
    });
    *MODEL.write().unwrap() = model;
}

pub fn register(r: &mut dyn Registrar) {
    let _ = NOTE.set(r.particle_key("minecraft:note"));
    let block = r.block_key(BLOCK);
    let kind = r.block_entity_type("gramophone").blocks(&[BLOCK]).build();
    r.block_entity_part(&kind, Gramophone)
        .expect("registered gramophone");
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            faces: Default::default(),
            inputs: vec![],
            outputs: vec![],
            menu: None,
        },
    );
}

/// The colour of a disc's label.
fn label(id: &str) -> u32 {
    let name = id.rsplit([':', '/']).next().unwrap_or_default();
    let name = name.strip_prefix("music_disc_").unwrap_or(name);
    let known = LABELS.iter().find(|(disc, _)| *disc == name);
    known.map_or_else(
        || LABELS[name.bytes().map(usize::from).sum::<usize>() % LABELS.len()].1,
        |&(_, colour)| colour,
    )
}

enum Aim {
    Play(JukeboxSongInfo),
    Take,
}

fn aim(host: &dyn Host, click: &BlockClick<'_>) -> Option<Aim> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let state = level.block_state(host, click.pos)?;
    if Some(state.block()) != host.block_key(BLOCK)
        || !slots::may_touch(host, player)
        || click.hand != Hand::Main
    {
        return None;
    }
    let song = click.stack.map(|stack| host.jukebox_song(stack));
    match (song, slots::is_taken(host, level, click.pos, 0)) {
        (Some(Some(song)), false) => Some(Aim::Play(song)),
        (None | Some(Some(_)), true) => Some(Aim::Take),
        _ => None,
    }
}

/// The block acts on the server alone. End the click here on the client.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if event.phase != UsePhase::Block || aim(host, event.click).is_none() {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Consume;
    Flow::Cancel
}

fn set_playing(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    playing: bool,
) -> Option<()> {
    let state = level.block_state(host, pos)?;
    let value = if playing { "true" } else { "false" };
    let next = state.with(&host.block_states(), "playing", value).ok()?;
    if next != state {
        level
            .set_block(host, pos, next, BlockUpdateFlags::CLIENTS)
            .ok()?;
    }
    Some(())
}

fn act(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let entity = host.block_entity(level, click.pos)?;
    match aim(host, click)? {
        Aim::Play(song) => {
            let ends = level.game_time(host)? + i64::from(song.length_ticks);
            let ends = Compound::from([(ENDS.into(), Tag::Long(ends))]);
            slots::put(host, click, entity, 0, ends)?;
            let songs = Identifier::parse("minecraft:jukebox_song").ok()?;
            let song = host.registry_protocol_id(&songs, &song.id)?;
            set_playing(host, level, click.pos, true)?;
            level.level_event(host, START, click.pos, song);
        }
        Aim::Take => {
            slots::take(host, player, entity, 0)?;
            set_playing(host, level, click.pos, false)?;
            level.level_event(host, STOP, click.pos, 0);
        }
    }
    Some(InteractionResult::SuccessServer)
}

/// Ends the songs of the gramophones that are gone.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Ok(mut silenced) = SILENCED.lock() else {
        return;
    };
    let gone: Vec<_> = silenced
        .extract_if(.., |(dimension, _)| *dimension == level.dimension_id())
        .collect();
    drop(silenced);
    for (_, pos) in gone {
        level.level_event(host, STOP, pos, 0);
    }
}

pub fn close() {
    if let Ok(mut silenced) = SILENCED.lock() {
        silenced.clear();
    }
}

struct Gramophone;

#[mod_api::horizon_part]
impl BlockPart for Gramophone {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        act(host, event.click)
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some() {
            return None;
        }
        act(host, event.click)
    }

    // A beat goes on for as long as the state says so, also after a restart.
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        if level.state_property(e.state, "playing") == Some("true") {
            let pos = [e.pos.x, e.pos.y, e.pos.z];
            level.schedule_block_tick(pos, e.state.block(), BEAT);
        }
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        if level.state_property(e.state, "playing") != Some("true") {
            return Flow::Continue;
        }
        let pos = [e.pos.x, e.pos.y, e.pos.z];
        let data = level.block_entity_data_at(pos);
        let ends = match data.as_ref().and_then(|data| data.get(&ENDS.into())) {
            Some(Tag::Long(ends)) => *ends,
            _ => 0,
        };
        if level.game_time().is_some_and(|now| now < ends) {
            if let Some(&note) = NOTE.get() {
                let colour = level.with_random(|random| random.next_int_bound(4));
                let colour = colour.and_then(Result::ok).unwrap_or(0);
                let [x, y, z] = pos.map(f64::from);
                let at = [x + 0.5, y + 1.1, z + 0.5];
                let shift = [f64::from(colour) / 24., 0., 0.];
                level.send_particles(&ParticleOptions::simple(note), None, at, shift, 1., 0);
            }
            level.schedule_block_tick(pos, e.state.block(), BEAT);
        } else if let Some(state) = level.state_with_property(e.state, "playing", "false") {
            level.set_block(pos, state, BlockUpdateFlags::CLIENTS);
            level.level_event(STOP, pos, 0);
        }
        Flow::Continue
    }

    fn affect_neighbors_after_removal(
        &self,
        level: &dyn LevelHost,
        e: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        if level.state_property(e.state, "playing") == Some("true")
            && let Ok(mut silenced) = SILENCED.lock()
        {
            silenced.push((e.dimension.key().id(), [e.pos.x, e.pos.y, e.pos.z]));
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Gramophone {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(slots::tag(&event.entity.items))
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(disc) = slots::shown(host, &event.entity.nbt, 0) else {
            return;
        };
        let Some(model) = MODEL.read().ok().and_then(|model| *model) else {
            return;
        };
        let states = host.block_states();
        let property = |name| event.state.property(&states, name).ok().flatten();
        let turned = household::angle(property("facing").unwrap_or_default());
        let draw = &mut event.draw;
        draw.push();
        draw.rotate_about([0., 1., 0.], turned, [0.5, 0., 0.5]);
        draw.translate(PLATTER);
        if property("playing") == Some("true") {
            let angle = draw.animation_time() * f64::from(DEGREES_PER_TICK) % 360.;
            draw.rotate_about([0., 1., 0.], angle as f32, [0.; 3]);
        }
        let mut options = TerrainModelOptions::default();
        options.tint = label(&disc.item().id(host));
        let _ = draw.terrain_model(model, options);
        draw.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_disc_has_a_label() {
        assert_eq!(label("minecraft:music_disc_cat"), 0x6fd44b);
        assert_ne!(
            label("minecraft:music_disc_creator"),
            label("minecraft:music_disc_creator_music_box")
        );
        let own = label("mymod:records/winter");
        assert!(LABELS.iter().any(|&(_, colour)| colour == own));
        assert_eq!(own, label("mymod:records/winter"));
    }
}
