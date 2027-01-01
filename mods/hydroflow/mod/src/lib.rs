mod client_config;
mod companions;
pub mod sea;

use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientSetupEvent, ClientTickPostEvent, Hooks, HostSide, LevelRef,
    LevelTickPostEvent, Registrar, RegistrationContext, ServerHost, ServerStoppedEvent, SettingChangedEvent, SettingSpec,
    ShaderParamsEvent,
};
use sea::{Side, State};
use std::sync::Mutex;
use std::time::Instant;

const ID: &str = "hydroflow";

#[derive(Default)]
struct Hydroflow;

static TICKED: Mutex<Option<Instant>> = Mutex::new(None);

/// How much of the client's tick has passed, for what is drawn between two ticks.
pub fn partial_tick() -> f64 {
    let last = TICKED.lock().ok().and_then(|ticked| *ticked);
    last.map_or(0., |last| (last.elapsed().as_secs_f64() * 20.).min(1.))
}

fn settings() -> Vec<SettingSpec> {
    vec![SettingSpec::toggle("sea_waves", "setting.hydroflow.sea_waves", true).tooltip("setting.hydroflow.sea_waves.tip")]
}

/// One tick of the sea on one side. A player who joins in a storm finds the waves already high.
fn blow(client: bool, weather: Option<(f32, f32)>) {
    let mut side = sea::side(client);
    let Some((rain, thunder)) = weather else {
        *side = Side::default();
        return;
    };
    let goal = State::of(rain, thunder);
    if side.awake {
        side.state.follow(goal);
    } else {
        side.awake = true;
        side.state = goal;
    }
}

fn overworld(host: &dyn mod_api::Host, level: LevelRef) -> bool {
    level.dimension().id(host).is_some_and(|id| id == "minecraft:overworld")
}

#[mod_api::horizon_mod]
impl Hooks for Hydroflow {
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        for spec in settings() {
            let _ = registrar.register_setting(spec);
        }
        companions::register(registrar, cx, ID);
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, ID);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        client_config::sync(host, event.mod_id, settings(), Some(event.key));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client_config::init(host, ID, settings);
        companions::tick(host, ID);
        *TICKED.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Instant::now());
        let on = host.setting_bool("sea_waves").unwrap_or(true);
        let level = host.client_session().client_level().filter(|level| on && overworld(host, *level));
        blow(true, level.and_then(|level| level.weather(host)));
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host
            && overworld(host, event.level)
        {
            blow(false, event.level.weather(host));
        }
    }

    // Weatherfront writes the whole of row 7, so what belongs in there goes in after it.
    #[listener(priority = -100)]
    fn shader_params(&self, _: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        let side = sea::side(true);
        if side.awake {
            event.params[7][1] = 1. + side.state.0;
        }
    }

    fn client_player_logging_out(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerLoggingOutEvent) {
        *sea::side(true) = Side::default();
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        *sea::side(false) = Side::default();
    }
}
