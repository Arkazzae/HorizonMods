mod achievements;
mod animals;
mod companions;
mod mob_models;
pub mod mob_rates;
mod models;
mod nbt;
mod physics;
mod raw_fish;
mod rng;
pub mod server_activity;
mod transport;

use mod_api::*;
const MOD_ID: &str = "snowbound";

#[derive(Default)]
struct Snowbound;

#[mod_api::horizon_mod]
impl Hooks for Snowbound {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(registrar, cx, "snowbound");
        transport::register(registrar);
        animals::register(registrar);
    }
    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        transport::tough(event);
        Flow::Continue
    }
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            transport::tick(host, event.level);
            animals::tick(host, event.level);
        }
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        transport::closed();
        animals::clear();
    }
    fn right_click_item(&self, host: HostSide<'_>, event: &mut RightClickItemEvent<'_>) -> Flow {
        match host {
            HostSide::Server(host) => {
                if let Some(result) = transport::set_down(host, event) {
                    *event.cancellation_result = result;
                    return Flow::Cancel;
                }
                transport::whistle(host, event);
            }
            HostSide::Client(host) => transport::loosen(host, event),
        }
        Flow::Continue
    }
    fn entity_interact(
        &self,
        host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => {
                transport::interact(host, event).or_else(|| animals::interact(host, event))
            }
            HostSide::Client(host) => transport::clicks(host, event),
        }
    }
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        transport::joined(host, event.player);
    }
    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        transport::get_off(host, event.player);
    }
    fn entity_join_level(
        &self,
        _: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        transport::sled_joins(event.entity, event.kind);
        animals::join(event.entity, event.kind);
        Flow::Continue
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        transport::sled_leaves(event.entity);
        animals::leave(event.entity);
    }
    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        transport::spill(host, event);
        Flow::Continue
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, "snowbound");
        mob_models::load_clips(host);
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        mob_models::load_clips(host);
    }
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        mob_models::register(event);
    }
    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityLayersEvent<'_>,
    ) {
        transport::layers(event);
    }
    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        if let HostSide::Client(host) = host {
            transport::drive(host, event.player);
        }
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        transport::client_tick(host);
        mob_models::client_tick(host);
        companions::tick(host, "snowbound");
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        transport::frame(host, event);
    }
    fn player_move(&self, host: &mut dyn ServerHost, event: &mut PlayerMoveEvent) -> Flow {
        transport::moved(host, event)
    }
    fn player_move_check(&self, _: &dyn LoopContext, event: &mut PlayerMoveCheckEvent<'_>) -> Flow {
        transport::vouched(event)
    }
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        transport::hit_sled(host, event)
    }
    fn entity_size(&self, host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
        transport::size(host, event);
    }
    fn player_teleported(&self, _: &mut dyn ServerHost, event: &mut PlayerTeleportedEvent<'_>) {
        transport::teleported(event.player, event.to);
    }
    fn living_fall(&self, _: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        transport::fall(event);
        Flow::Continue
    }
    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        transport::shapes(host, event);
    }
    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        transport::input(event);
    }
    fn render_living_pre(&self, _: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) -> Flow {
        transport::hide(event);
        Flow::Continue
    }
    fn living_model_posed(&self, _: &dyn LoopContext, event: &mut LivingModelPosedEvent<'_>) {
        transport::pose(event);
    }
    fn camera_pose(&self, _: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        transport::camera(event);
    }
    fn camera_shake(&self, _: &dyn ClientHost, event: &mut CameraShakeEvent<'_>) {
        transport::shake(event);
    }
    fn compute_fov_modifier(&self, _: &dyn ClientHost, event: &mut ComputeFovModifierEvent<'_>) {
        transport::widen(event);
    }
    fn entity_footstep(&self, _: &dyn ClientHost, event: &mut EntityFootstepEvent<'_>) -> Flow {
        transport::footstep(event)
    }
    fn render_first_person_body(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderFirstPersonBodyEvent<'_>,
    ) {
        transport::first_person(event);
    }
    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        transport::hud_layers(event.layers);
    }
    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        transport::hud(host, event.layer, event.draw);
    }
}
