mod achievements;
mod avatar;
pub mod back_slot;
mod body;
mod client;
mod client_config;
mod compass;
mod config;
mod decay;
mod downed;
mod hud;
mod nbt;
mod pose;
mod render;
mod rescue;
pub mod server_activity;
mod wire;

use mod_api::*;
use std::sync::{Arc, Mutex, MutexGuard};

const MOD_ID: &str = "lifeline";
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
fn message(key: &str, args: Vec<Text>) -> Text {
    Text::translate(format!("message.{MOD_ID}.{key}"), args)
}
fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

#[derive(Default)]
struct Lifeline;

#[mod_api::horizon_mod]
impl Hooks for Lifeline {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        body::register(r);
        wire::register(r);
        for spec in config::settings() {
            let _ = r.register_setting(spec);
        }
        // K also switches Horizon's shader pack.
        r.register_key_mapping(
            KeyRegistration::new("give_up", "key.keyboard.u")
                .label("key.lifeline.give_up")
                .context(KeyConflictContext::InGame),
        );
    }
    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        config::load(host);
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        body::closed();
        downed::closed();
    }
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            let level = event.level;
            let Some(now) = level.game_time(host) else {
                return;
            };
            let here: Vec<_> = host
                .players()
                .server_players()
                .into_iter()
                .filter(|p| p.entity().level(host) == Some(level))
                .collect();
            downed::tick(host, level, now, &here);
            body::tick(host, level, now, &here);
        }
    }
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        downed::joined(host, event.player);
    }
    fn player_leaving(&self, host: &mut dyn ServerHost, event: &mut PlayerLeavingEvent<'_>) {
        downed::leaving(host, event.player);
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        downed::left(event.player);
        body::left(event.player);
    }
    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        if event.kind == body::BODY {
            body::joins(host, event.entity);
        }
        Flow::Continue
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        if event.kind == body::BODY {
            body::leaves(event.entity, event.reason);
        }
    }
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        downed::dies(host, event)
    }
    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        downed::incoming_damage(event)
    }
    fn living_damage_post(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        downed::hurt(event);
    }
    fn living_visibility(&self, _: &dyn Host, event: &mut LivingVisibilityEvent) {
        downed::visibility(event);
    }
    fn armor_hurt(&self, _: &mut dyn ServerHost, event: &mut ArmorHurtEvent<'_>) -> Flow {
        downed::armor_hurt(event)
    }
    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        back_slot::drop_equipped(host, event);
        body::drops(host, event);
        Flow::Continue
    }
    fn entity_size(&self, host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
        downed::size(host, event);
    }
    fn can_swim_in_fluid(&self, context: &dyn LoopContext, event: &mut CanSwimInFluidEvent<'_>) {
        // A swim tips the entire model before the rescue pose is applied.
        if event.can_swim
            && match context.side() {
                LoopSide::Server => downed::lying(event.entity),
                LoopSide::Client => client::down(event.entity),
                _ => false,
            }
        {
            event.can_swim = false;
        }
    }
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if event.kind == body::BODY || blocked(host) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn break_block(&self, host: &mut dyn ServerHost, _: &mut BreakBlockEvent<'_>) -> Flow {
        if blocked(host) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if matches!(host, HostSide::Server(_)) && downed::lies(event.click.player) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn right_click_item(&self, host: HostSide<'_>, event: &mut RightClickItemEvent<'_>) -> Flow {
        if matches!(host, HostSide::Server(_)) && downed::lies(event.click.player) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn entity_interact(
        &self,
        host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let id = event.entity as u32;
        match host {
            HostSide::Server(host) => {
                let player = host.players().acting_player()?;
                if downed::lies(player.uuid()) || downed::lying(id) {
                    return Some(InteractionResult::Consume);
                }
                if event.kind != body::BODY {
                    return None;
                }
                if event.hand == Hand::Main {
                    body::use_body(host, player, id);
                }
                Some(InteractionResult::SuccessServer)
            }
            HostSide::Client(_) => {
                if client::down(id) {
                    Some(InteractionResult::Consume)
                } else if event.kind == body::BODY {
                    Some(InteractionResult::Success)
                } else {
                    None
                }
            }
        }
    }
    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        client_config::sync(host, event.mod_id, config::settings(), Some(event.key));
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        render::load(host);
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        render::load(host);
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client_config::init(host, MOD_ID, config::settings);
        client::tick(host);
        render::tick(host);
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        client::clear();
        render::clear();
    }
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        event
            .renderers
            .register(body::BODY.into(), Arc::new(render::Body));
    }
    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityLayersEvent<'_>,
    ) {
        for model in [PlayerModel::Wide, PlayerModel::Slim] {
            let _ = event
                .layers
                .add(LayerTarget::Player(model), Arc::new(client::Marker));
        }
    }
    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.push(GuiLayer {
            id: client::LAYER.into(),
            placement: GuiLayerPlacement::Above("minecraft:contextual_info_bar".into()),
        });
    }
    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer == client::LAYER {
            client::draw(host, event.draw);
        }
    }
    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        avatar::pose(host, event);
    }
    fn client_level_load(&self, _: &mut dyn ClientHost, _: &mut ClientLevelLoadEvent<'_>) {
        client::clear();
    }
    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        if client::waiting() {
            event.jump = false;
            event.sprint = false;
            event.sneak = false;
        }
    }
    fn render_name_tag(&self, _: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
        if event.kind == "minecraft:player" && client::down(event.entity_id) {
            event.visible = false;
        }
    }
    fn entity_outline(&self, h: &dyn ClientHost, event: &mut EntityOutlineEvent<'_>) {
        client::outline(h.camera_type(), event);
    }
    fn interaction_key_mapping_triggered(
        &self,
        _: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if matches!(event.key, InteractionKey::Attack | InteractionKey::Use) && client::waiting() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}
fn blocked(host: &dyn ServerHost) -> bool {
    host.players()
        .acting_player()
        .is_some_and(|p| downed::lies(p.uuid()))
}
