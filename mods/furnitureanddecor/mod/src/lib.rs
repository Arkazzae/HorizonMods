mod achievements;
mod advent;
mod bag;
mod carpentry;
mod clocks;
mod companions;
mod exhibits;
mod footprint;
mod furniture;
mod garland;
mod gramophone;
mod hearth;
mod hooks;
mod household;
mod interactive;
mod larders;
mod lights;
mod ornaments;
mod pantry;
mod pantry_parts;
mod presents;
mod rope;
mod seats;
mod serving;
mod sink;
mod slots;
mod standing;
mod stores;
mod swing;
mod trophy;
mod workbench;

use interactive::PARTS;
use mod_api::*;

/// Finds what the renderers need, again after each change of resources.
fn load(host: &mut dyn ClientHost) {
    lights::load(host);
    clocks::load(host);
    gramophone::load(host);
    household::load(host, &[PARTS, pantry_parts::PARTS].concat());
    standing::load(host);
}

#[derive(Default)]
struct FurnitureAndDecor;

#[mod_api::horizon_mod]
impl Hooks for FurnitureAndDecor {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        companions::tick(host, "furnitureanddecor");
        hooks::client_tick();
    }
    fn standalone_models(&self, _: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        lights::declare(event);
        clocks::declare(event);
        gramophone::declare(event);
        let parts = PARTS.iter().chain(pantry_parts::PARTS);
        event.models.extend(parts.map(|part| part.to_string()));
    }
    fn client_level_load(&self, _host: &mut dyn ClientHost, _event: &mut ClientLevelLoadEvent<'_>) {
        hooks::reset_preview();
    }
    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        household::reset();
        hooks::reset_preview();
        lights::reset();
        swing::reset();
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, "furnitureanddecor");
        load(host);
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        load(host);
    }
    fn add_section_geometry(
        &self,
        _: &RegistrationContext,
        event: &mut AddSectionGeometryEvent<'_>,
    ) {
        event
            .renderers
            .register(std::sync::Arc::new(lights::Locate));
    }
    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        lights::draw(host, event);
    }
    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        seats::pose(host, event);
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        hearth::animate(host, event);
        ornaments::animate(host, event);
    }
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            footprint::tick(host, event.level);
            hooks::expire(host, event.level);
            seats::tick(host, event.level);
            gramophone::tick(host, event.level);
            pantry::tick(host, event.level);
            stores::tick(host, event.level);
        }
    }
    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        seats::joins(host, event);
        Flow::Continue
    }
    fn server_tick(&self, _: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            trophy::clear();
        }
    }
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        trophy::broken(level, event);
        Flow::Continue
    }
    // Deepwild replaces the entire loot list at normal priority.
    #[listener(priority = -100)]
    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        trophy::drops(host, event);
        Flow::Continue
    }
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        match host {
            HostSide::Client(host) => {
                for predict in [
                    hooks::predict,
                    seats::predict,
                    serving::predict,
                    exhibits::predict,
                    gramophone::predict,
                    sink::predict,
                    stores::predict,
                ] {
                    if predict(host, event) == Flow::Cancel {
                        return Flow::Cancel;
                    }
                }
                Flow::Continue
            }
            HostSide::Server(_) => Flow::Continue,
        }
    }
    fn break_block(&self, host: &mut dyn ServerHost, e: &mut BreakBlockEvent<'_>) -> Flow {
        stores::breaks(host, e).unwrap_or(Flow::Continue)
    }
    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        e: &mut PlayerContainerOpenEvent<'_>,
    ) {
        if let Some(pos) = e.pos {
            furniture::lid(host, e.dimension, pos, e.player, true);
            pantry::lid(host, e.dimension, pos, e.player, true);
        }
    }
    fn player_container_close(
        &self,
        host: &mut dyn ServerHost,
        e: &mut PlayerContainerCloseEvent<'_>,
    ) {
        if let Some(pos) = e.pos {
            furniture::lid(host, e.dimension, pos, e.player, false);
            pantry::lid(host, e.dimension, pos, e.player, false);
        }
    }
    /// The water in the sink has the colour of its biome.
    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        let sink = "furnitureanddecor:kitchen_sink".into();
        event
            .sources
            .register(vec![VanillaTint::Water.into()], vec![sink]);
    }
    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        hearth::placed(host, event);
        Flow::Continue
    }
    fn chunk_load(&self, host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
        footprint::loaded(host, event);
        presents::generate(host, event);
    }
    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        furniture::load(host);
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        hooks::leave(e.player);
    }
    fn player_changed_dimension(
        &self,
        _: &mut dyn ServerHost,
        e: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        hooks::leave(e.player);
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        seats::close();
        gramophone::close();
        hooks::close();
        footprint::close();
        pantry::close();
        stores::close();
        trophy::clear();
    }
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(registrar, cx, "furnitureanddecor");
        footprint::register(registrar);
        hearth::register(registrar);
        hooks::register(registrar);
        seats::register(registrar);
        furniture::register(registrar);
        serving::register(registrar);
        exhibits::register(registrar);
        gramophone::register(registrar);
        garland::register(registrar);
        advent::register(registrar);
        ornaments::register(registrar);
        clocks::register(registrar);
        carpentry::register(registrar);
        sink::register(registrar);
        pantry::register(registrar);
        stores::register(registrar);
        for id in interactive::TOGGLES {
            let key = registrar.block_key(&format!("furnitureanddecor:{id}"));
            registrar.block_part(key, Switch);
        }
        for &(id, pitch) in interactive::BELLS {
            let key = registrar.block_key(id);
            registrar.block_part(key, Chime(pitch));
        }
    }
}

fn toggle(state: &str) -> Option<String> {
    if state.contains("alternate=true") {
        Some(state.replace("alternate=true", "alternate=false"))
    } else if state.contains("alternate=false") {
        Some(state.replace("alternate=false", "alternate=true"))
    } else {
        None
    }
}

struct Switch;

#[mod_api::horizon_part]
impl BlockPart for Switch {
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
        let next = host.block_state_id(&toggle(&current)?)?;
        let level = host.player(click.player)?.entity().level(host)?;
        level
            .set_block(
                host,
                click.pos,
                next,
                BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
            )
            .ok()?;
        if current.contains("alternate=false") {
            hearth::snuff(host, level, click.pos, &current);
        }
        Some(InteractionResult::SuccessServer)
    }
}

struct Chime(f32);

#[mod_api::horizon_part]
impl BlockPart for Chime {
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
        let at = click.pos.map(|x| f64::from(x) + 0.5);
        level.play_sound(
            host,
            "minecraft:block.bell.use",
            at,
            SoundSource::Blocks,
            0.65,
            self.0,
        );
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_the_model_preserves_direction() {
        for id in interactive::TOGGLES {
            for dir in ["south", "west", "north", "east"] {
                let base = format!("furnitureanddecor:{id}[alternate=false,facing={dir}]");
                let changed = toggle(&base).unwrap();
                assert_eq!(
                    changed,
                    format!("furnitureanddecor:{id}[alternate=true,facing={dir}]")
                );
                assert_eq!(toggle(&changed), Some(base));
            }
        }
        assert_eq!(toggle("minecraft:stone"), None);
    }
}
