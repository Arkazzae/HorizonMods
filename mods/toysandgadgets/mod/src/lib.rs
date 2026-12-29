mod achievements;
mod arm_pose;
mod carry;
use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering};
mod client;
mod common;
mod companions;
mod feel;
mod gear;
mod gear_models;
mod glider;
mod grapple;
mod hands;
mod hook;
mod in_hand;
mod maths;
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
        server::fx(r);
        let mut handlers = r.payload_handlers();
        let mut view = handlers.registrar("1");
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
        PERSPECTIVE.store(h.is_loaded("betterperspective"), Ordering::Relaxed);
        gear_models::load(h)
    }
    fn client_resources_reloaded(
        &self,
        h: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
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
            hook::carry(h, e.player);
            gear::carry(h, e.player);
            client::tick(h);
        }
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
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
        gear::reset();
        hands::reset();
        client::reset()
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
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
