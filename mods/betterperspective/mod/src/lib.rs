use mod_api::*;
mod client_config;
mod meals;
mod offer;
mod orbit;
const ID: &str = "betterperspective";
fn settings() -> Vec<SettingSpec> {
    vec![
        SettingSpec::toggle("free", "setting.betterperspective.free", true),
        SettingSpec::range("sway", "setting.betterperspective.sway", 0., 100., 5., 35.),
        SettingSpec::toggle("meals", "setting.betterperspective.meals", true),
    ]
}
#[derive(Default)]
struct Perspective;
#[mod_api::horizon_mod]
impl Hooks for Perspective {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        orbit::register(r);
        for spec in settings() {
            let _ = r.register_setting(spec);
        }
    }
    fn setting_changed(&self, host: &mut dyn ClientHost, e: &mut SettingChangedEvent<'_>) {
        client_config::sync(host, e.mod_id, settings(), Some(e.key))
    }
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        client_config::init(host, ID, settings);
        offer::tick();
        orbit::tick(host);
    }
    fn movement_input(&self, host: &dyn ClientHost, e: &mut MovementInputEvent) {
        orbit::movement(host, e)
    }
    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        e: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        let c = e.vanilla;
        let offering = c.use_clicks > 0 && offer::interact(host);
        if c.attack_clicks > 0
            || c.attack_down
            || offering
            || ((c.use_clicks > 0 || c.use_down) && !meals::eating(host))
        {
            orbit::aim(host)
        }
        None
    }
    fn right_click_block(&self, host: HostSide<'_>, e: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Client(host) = host {
            offer::place(host, e);
        }
        Flow::Continue
    }
    fn right_click_item(&self, host: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Client(host) = host {
            offer::item(host, e);
        }
        Flow::Continue
    }
    fn camera_roll(&self, host: &dyn ClientHost, e: &mut CameraRollEvent) {
        orbit::roll(host, e)
    }
    fn standalone_models(&self, _: &RegistrationContext, e: &mut StandaloneModelsEvent<'_>) {
        meals::declare(e)
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        meals::reload(host)
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        meals::reload(host)
    }
    fn render_hand(&self, host: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
        meals::hand(host, e)
    }
    fn set_player_pose(&self, host: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
        meals::body(host, e)
    }
    fn render_player_post(&self, host: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
        meals::portion(host, e)
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        orbit::update(host)
    }
    fn player_turn(&self, host: &dyn ClientHost, e: &mut PlayerTurnEvent) -> Flow {
        orbit::turn(host, e)
    }
    fn mouse_scrolling(&self, host: &mut dyn ClientHost, e: &mut MouseScrollingEvent) -> Flow {
        orbit::scroll(host, e)
    }
    fn camera_type_cycle(&self, _: &mut dyn ClientHost, _: &mut CameraTypeCycleEvent<'_>) {
        orbit::cycle()
    }
    fn camera_distance(&self, _: &dyn ClientHost, e: &mut CameraDistanceEvent<'_>) {
        orbit::distance(e)
    }
    fn camera_pose(&self, host: &dyn ClientHost, e: &mut CameraPoseEvent<'_>) {
        orbit::camera(host, e)
    }
    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        offer::clear();
        orbit::stop(host)
    }
}
