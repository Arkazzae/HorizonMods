mod achievements;
mod arm_pose;
pub mod back_slot;
mod carry;
use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering};
mod client;
mod common;
mod companions;
mod feel;
mod footwear;
mod gear;
mod gear_models;
mod glider;
mod grapple;
mod hands;
mod hook;
mod in_hand;
mod maths;
mod outfit;
mod pace;
mod ropes;
mod server;
pub mod server_activity;
mod trips;
mod tuning;
mod wear;
mod wing;
use common::*;
use grapple::*;
use pace::*;
const TICK: f64 = 0.05;
const MOD_ID: &str = "toysandgadgets";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gun {
    Musket,
    SnowLauncher,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Powder,
    Ball,
    Ram,
    Cock,
    Pump,
}
static PERSPECTIVE: AtomicBool = AtomicBool::new(false);
fn perspective() -> bool {
    PERSPECTIVE.load(Ordering::Relaxed)
}

#[derive(Default)]
struct Gadgets;
#[mod_api::horizon_mod]
impl Hooks for Gadgets {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(r, cx, "toysandgadgets");
        outfit::register(r, cx);
        server::fx(r);
        let mut handlers = r.payload_handlers();
        // Version 2 adds the cast number and the source of a pull.
        let mut view = handlers.registrar("2");
        hook::register(&mut view);
        server::register(&mut view);
    }
    fn register_item_models(&self, _: &RegistrationContext, e: &mut RegisterItemModelsEvent<'_>) {
        e.models.push("toysandgadgets:folded".into());
        e.models.push("toysandgadgets:held".into());
    }
    fn item_model_update(&self, h: &dyn ClientHost, e: &mut ItemModelUpdateEvent<'_>) {
        if e.kind == "toysandgadgets:held" {
            if !wear::replacing(h, e) {
                e.models.push("tool".into());
            }
            return;
        }
        if e.kind != "toysandgadgets:folded" {
            return;
        }
        let third = matches!(
            e.display,
            ItemDisplayContext::ThirdPersonRightHand | ItemDisplayContext::ThirdPersonLeftHand
        );
        if !third || !e.owner.is_some_and(|o| gear::deployed(h, o)) {
            e.models.push("folded".into());
        }
    }
    fn standalone_models(&self, _: &RegistrationContext, e: &mut StandaloneModelsEvent<'_>) {
        gear_models::declare(e)
    }
    fn client_setup(&self, h: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(h, "toysandgadgets");
        PERSPECTIVE.store(crate::carry::perspective_active(h), Ordering::Relaxed);
        gear_models::load(h)
    }
    fn client_resources_reloaded(
        &self,
        h: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        PERSPECTIVE.store(crate::carry::perspective_active(h), Ordering::Relaxed);
        in_hand::forget_arms();
        gear_models::load(h)
    }
    fn render_hand(&self, h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
        hands::render(h, e)
    }
    fn camera_roll(&self, h: &dyn ClientHost, e: &mut CameraRollEvent) {
        // The horizon leans a little with the glider.
        if h.camera_type().is_first_person() {
            let flight = gear::view(e.partial);
            e.roll -= 2.5 * flight.bank * flight.open;
        }
    }
    fn set_player_pose(&self, h: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
        wear::pose(h, e)
    }
    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterEntityLayersEvent<'_>,
    ) {
        wear::layers(e);
    }
    fn render_player_post(&self, h: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
        wear::draw(h, e)
    }
    fn entity_outline(&self, h: &dyn ClientHost, e: &mut EntityOutlineEvent<'_>) {
        client::outline(h, e)
    }
    fn client_click_input(
        &self,
        h: &mut dyn ClientHost,
        e: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        // Lifeline stops the keys after this. The tools must not act before it.
        let me = h.local_player()?.uuid();
        if server_activity::fallen(h, me) {
            return None;
        }
        client::click(h, e.vanilla)
    }
    fn player_tick_pre(&self, h: HostSide<'_>, e: &mut PlayerTickPreEvent) {
        if let HostSide::Client(h) = h
            && h.local_player() == Some(e.player)
        {
            let hooked = hook::launcher().holds;
            hook::carry(h, e.player);
            gear::carry(h, e.player, hooked || hook::launcher().holds);
            footwear::tick(h, e.player);
            client::tick(h);
        }
    }
    fn movement_input(&self, _: &dyn ClientHost, e: &mut MovementInputEvent) {
        if hook::carrying() || gear::flying() {
            // The rope or glider already integrated these keys.
            e.forward = 0.;
            e.strafe = 0.;
            e.jump = false;
        } else if footwear::skating() {
            e.forward = 0.;
            e.strafe = 0.;
        }
    }
    fn entity_footstep(&self, h: &dyn ClientHost, e: &mut EntityFootstepEvent<'_>) -> Flow {
        if footwear::skating()
            && h.local_player()
                .is_some_and(|p| p.entity().id() == e.entity)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn local_player_moved(&self, h: &mut dyn ClientHost, e: &mut LocalPlayerMovedEvent) {
        hook::moved(h, e.player);
        gear::moved(h, e.player);
        footwear::moved(h, e.player);
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        outfit::client(h);
        hook::client_tick(h);
        companions::tick(h, "toysandgadgets")
    }
    fn level_tick_post(&self, h: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = h {
            hook::tick(h, e.level);
            server::tick(h, e.level)
        }
    }
    fn hears_projectile_impacts(&self, _: &dyn Host, e: &mut HearsProjectileImpactsEvent) {
        e.hears = true;
    }
    fn projectile_impact(&self, h: &mut dyn ServerHost, e: &mut ProjectileImpactEvent<'_>) -> Flow {
        server::impact(h, e);
        Flow::Continue
    }
    fn submit_custom_geometry(&self, h: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
        hook::draw(h, e)
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        hook::reset();
        outfit::reset();
        footwear::reset();
        gear::reset();
        hands::reset();
        client::reset()
    }
    fn client_player_clone(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerCloneEvent) {
        hook::reset();
        outfit::reset();
        footwear::reset();
        gear::reset();
        hands::reset();
    }
    fn player_teleported(&self, h: &mut dyn ServerHost, e: &mut PlayerTeleportedEvent<'_>) {
        hook::teleported(h, e.player);
    }
    fn player_teleport_cause(&self, h: &mut dyn ServerHost, e: &mut PlayerTeleportCauseEvent<'_>) {
        hook::teleported(h, e.player);
    }
    fn player_changed_dimension(
        &self,
        h: &mut dyn ServerHost,
        e: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        hook::teleported(h, e.player);
    }
    fn entity_teleport(&self, h: &mut dyn ServerHost, e: &mut EntityTeleportEvent<'_>) {
        hook::relocated(h, e.entity);
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) -> Flow {
        back_slot::drop_equipped(h, e);
        Flow::Continue
    }
    fn player_logged_in(&self, h: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        if let Some(p) = h.player(e.player) {
            outfit::migrate(h, p);
        }
    }
    fn player_logged_out(&self, h: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        hook::teleported(h, e.player);
        server::leave(e.player);
        trips::leave(e.player);
        hook::leave(e.player)
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        hook::closed();
        trips::reset();
        server::reset()
    }
}
