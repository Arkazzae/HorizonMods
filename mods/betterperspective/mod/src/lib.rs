use mod_api::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
mod actor;
mod arm_pose;
mod body;
mod camera;
mod client_config;
mod clips;
mod companions;
mod hands;
mod kind;
mod math;
mod meals;
mod offer;
mod outline;
const ID: &str = "betterperspective";
fn settings() -> Vec<SettingSpec> {
    vec![
        SettingSpec::toggle("free", "setting.betterperspective.free", true),
        SettingSpec::toggle("crosshair", "setting.betterperspective.crosshair", true),
        SettingSpec::range(
            "shoulder",
            "setting.betterperspective.shoulder",
            -100.,
            100.,
            10.,
            0.,
        ),
        SettingSpec::range("sway", "setting.betterperspective.sway", 0., 100., 5., 35.),
        SettingSpec::toggle("hands", "setting.betterperspective.hands", true),
        SettingSpec::toggle("body", "setting.betterperspective.body", true),
        SettingSpec::range(
            "physics",
            "setting.betterperspective.physics",
            0.,
            200.,
            10.,
            100.,
        ),
        SettingSpec::range("kick", "setting.betterperspective.kick", 0., 100., 5., 60.),
        SettingSpec::toggle("meals", "setting.betterperspective.meals", true),
    ]
}
// The camera and animations share a clock that stops while paused.
static TICKS: AtomicU64 = AtomicU64::new(0);
fn now(partial: f32) -> f64 {
    TICKS.load(Relaxed) as f64 + f64::from(partial)
}

/// Whether attack was held when the game last read the mouse.
static ATTACKING: AtomicBool = AtomicBool::new(false);
static ANIMATED: AtomicBool = AtomicBool::new(false);

fn animated() -> bool {
    ANIMATED.load(Relaxed)
}

fn reload(host: &dyn ClientHost) {
    ANIMATED.store(false, Relaxed);
    ATTACKING.store(false, Relaxed);
    actor::clear();
    hands::clear();
    kind::forget();
    let read = |file: &str| {
        let id = Identifier::parse(&format!("{ID}:animations/{file}.json")).ok()?;
        host.resource(PackType::ClientResources, &id)
    };
    let enabled = clips::reload(read("clips").as_deref());
    let meals = if enabled { read("meals") } else { None };
    meals::reload(host, meals.as_deref());
    ANIMATED.store(enabled, Relaxed);
}

// Free look while consuming an item also works with no animation pack.
fn eating(host: &dyn ClientHost) -> bool {
    host.local_item_in_use()
        .or_else(|| host.local_held_stack(Hand::Main))
        .is_some_and(|s| {
            matches!(
                s.use_animation(host),
                UseAnimation::Eat | UseAnimation::Drink
            )
        })
}

#[cfg(test)]
fn test_animation(name: &str) -> Vec<u8> {
    let dir = "../../../target/resourcepacks/dynamics/assets/betterperspective/animations";
    std::fs::read(format!("{dir}/{name}.json")).unwrap()
}

#[derive(Default)]
struct Perspective;
#[mod_api::horizon_mod]
impl Hooks for Perspective {
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        camera::register(r);
        r.register_key_mapping(
            KeyRegistration::new("inspect", "key.keyboard.i")
                .label("key.betterperspective.inspect")
                .category("key.betterperspective.category"),
        );
        for spec in settings() {
            let _ = r.register_setting(spec);
        }
        companions::register(r, cx, ID);
    }
    fn setting_changed(&self, host: &mut dyn ClientHost, e: &mut SettingChangedEvent<'_>) {
        client_config::sync(host, e.mod_id, settings(), Some(e.key))
    }
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        client_config::init(host, ID, settings);
        if !host.is_paused() {
            TICKS.fetch_add(1, Relaxed);
            // Discard presses while disabled so enabling the pack starts at rest.
            let inspect = host.consume_click(ID, "inspect");
            if animated() {
                actor::tick(host, ATTACKING.swap(false, Relaxed));
                if inspect {
                    actor::with(actor::SELF, |a| a.inspect(now(0.)));
                }
            }
        }
        camera::tick(host);
        companions::tick(host, ID);
    }
    fn movement_input(&self, host: &dyn ClientHost, e: &mut MovementInputEvent) {
        camera::movement(host, e)
    }
    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        e: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        let c = e.vanilla;
        ATTACKING.store(animated() && c.attack_down, Relaxed);
        let offering = c.use_clicks > 0 && offer::interact(host, animated());
        if c.attack_clicks > 0
            || c.attack_down
            || offering
            || ((c.use_clicks > 0 || c.use_down) && !eating(host))
        {
            camera::aim(host)
        }
        None
    }
    /// The game picks its target before `client_click_input`, so whoever clicks
    /// has to turn here.
    fn key_mapping_pre(&self, host: &mut dyn ClientHost, e: &mut KeyMappingPreEvent<'_>) -> Flow {
        let acts = match e.mapping {
            "key.attack" | "key.pickItem" => true,
            "key.use" => !eating(host),
            _ => false,
        };
        if e.pressed && acts {
            camera::aim(host)
        }
        Flow::Continue
    }
    #[listener(priority = -100)]
    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        e: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if !animated() {
            return Flow::Continue;
        }
        if e.key == InteractionKey::Attack && e.attempt == InteractionAttempt::Press {
            actor::strike(host);
        }
        if e.key == InteractionKey::Use && e.attempt == InteractionAttempt::Press {
            actor::with(actor::SELF, |a| a.uses(now(0.)));
        }
        Flow::Continue
    }
    #[listener(priority = -100)]
    fn client_attack_target(
        &self,
        _: &mut dyn ClientHost,
        e: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        if animated() && !e.targets.is_empty() {
            actor::with(actor::SELF, |a| a.connect(now(0.)));
        }
        Flow::Continue
    }
    fn client_living_hurt(&self, host: &mut dyn ClientHost, e: &mut ClientLivingHurtEvent) {
        if animated() {
            actor::hit(host, e)
        }
    }
    fn play_sound(&self, _: &dyn LoopContext, e: &mut PlaySoundEvent<'_>) {
        if animated() && e.starting {
            actor::heard(e.original)
        }
    }
    fn right_click_block(&self, host: HostSide<'_>, e: &mut RightClickBlockEvent<'_>) -> Flow {
        if animated()
            && let HostSide::Client(host) = host
        {
            offer::place(host, e);
        }
        Flow::Continue
    }
    fn right_click_item(&self, host: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
        if animated()
            && let HostSide::Client(host) = host
        {
            offer::item(host, e);
        }
        Flow::Continue
    }
    fn camera_roll(&self, host: &dyn ClientHost, e: &mut CameraRollEvent) {
        camera::roll(host, e)
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, ID);
        reload(host)
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        reload(host)
    }
    // Last, so that hands which another mod draws itself stay untouched.
    #[listener(priority = -100)]
    fn render_hand(&self, host: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
        if !animated() || !host.setting_bool("hands").unwrap_or(true) {
            return Flow::Continue;
        }
        let frame = hands::frame(host, e.render);
        if meals::hand(host, e, &frame) == Flow::Cancel {
            return Flow::Cancel;
        }
        hands::draw(host, e, &frame)
    }
    #[listener(priority = -100)]
    fn set_player_pose(&self, host: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
        if animated() && host.setting_bool("body").unwrap_or(true) {
            body::pose(host, e);
            meals::body(host, e)
        }
    }
    fn get_arm_pose(&self, host: &dyn ClientHost, e: &mut GetArmPoseEvent<'_>) -> Option<ArmPose> {
        if animated() && host.setting_bool("body").unwrap_or(true) {
            body::told(host, e);
        }
        None
    }
    fn render_player_post(&self, host: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
        if animated() && host.setting_bool("body").unwrap_or(true) {
            meals::portion(host, e)
        }
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        camera::update(host)
    }
    fn player_turn(&self, host: &dyn ClientHost, e: &mut PlayerTurnEvent) -> Flow {
        camera::turn(host, e)
    }
    fn mouse_scrolling(&self, host: &mut dyn ClientHost, e: &mut MouseScrollingEvent) -> Flow {
        camera::scroll(host, e)
    }
    fn camera_type_cycle(&self, _: &mut dyn ClientHost, _: &mut CameraTypeCycleEvent<'_>) {
        camera::cycle()
    }
    fn camera_distance(&self, _: &dyn ClientHost, e: &mut CameraDistanceEvent<'_>) {
        camera::distance(e)
    }
    fn camera_pose(&self, host: &dyn ClientHost, e: &mut CameraPoseEvent<'_>) {
        camera::camera(host, e)
    }
    fn gui_layer_pre(&self, host: &dyn ClientHost, e: &mut GuiLayerPreEvent<'_>) -> Flow {
        camera::crosshair(host, e);
        Flow::Continue
    }
    fn block_highlight(&self, _: &dyn ClientHost, _: &mut BlockHighlightEvent) -> Flow {
        camera::highlight()
    }
    fn render_level_stage(&self, host: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
        camera::outline(host, e)
    }
    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        actor::clear();
        hands::clear();
        camera::stop(host)
    }
}
