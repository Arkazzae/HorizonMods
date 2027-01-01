mod client_config;
mod companions;
pub mod sea;

use mod_api::{
    Flow, ClientHost, ClientPlayerLoggingOutEvent, ClientSetupEvent, ClientTickPostEvent, Hooks, HostSide, LevelRef,
    LevelTickPostEvent, Registrar, RegistrationContext, RenderNonLivingPostEvent, RenderNonLivingPreEvent, ServerHost, ServerStoppedEvent, SettingChangedEvent, SettingSpec,
    ShaderParamsEvent,
};
use sea::{Side, State};
use std::cell::Cell;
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

thread_local! {
    /// Where the player was before its tick, while that runs as if the sea were flat.
    static SWIMMER: Cell<Option<f64>> = const { Cell::new(None) };
    static NOW: Cell<f64> = const { Cell::new(0.) };
    /// The first corner of the boat that is being drawn.
    static HULL: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The time the waves are taken at in this tick.
pub fn swim_clock(now: i64) {
    NOW.set(now as f64);
    SWIMMER.set(None);
}

/// Puts a swimmer where it would be on a flat sea.
pub fn swim_down([x, y, z]: [f64; 3], swims: bool) -> f64 {
    let wave = (swims && (40.0..90.).contains(&y)).then(|| sea::side(true).wave(x, z, NOW.get())).flatten();
    SWIMMER.set(wave.map(|_| y));
    wave.map_or(y, |wave| sea::afloat::lower(y, wave))
}

/// Gives the wave back after the tick: the height before it and the one now.
pub fn swim_up([x, flat, z]: [f64; 3]) -> Option<(f64, f64)> {
    let was = SWIMMER.take()?;
    let wave = sea::side(true).wave(x, z, NOW.get() + 1.).unwrap_or(0.);
    Some((was, sea::afloat::lift(flat, wave)))
}

pub fn tilt_begin(kind: &str, corners: usize) {
    HULL.set((kind.ends_with("_boat") || kind.ends_with("_raft")).then_some(corners));
}

pub fn tilt_end() -> Option<usize> {
    HULL.take()
}

fn settings() -> Vec<SettingSpec> {
    vec![SettingSpec::toggle("sea_waves", "setting.hydroflow.sea_waves", true).tooltip("setting.hydroflow.sea_waves.tip")]
}

/// One tick of the sea on one side. A player who joins in a storm finds the waves already high.
fn blow(client: bool, weather: Option<(f32, f32)>) {
    let mut side = sea::side(client);
    let Some((rain, thunder)) = weather else {
        side.awake = false;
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

    // The engine only reports where a boat's picture begins and ends while somebody listens, see `native/tilt_end.rs`.
    fn render_non_living_pre(&self, _: &dyn ClientHost, _: &mut RenderNonLivingPreEvent<'_>) -> Flow {
        Flow::Continue
    }

    fn render_non_living_post(&self, _: &dyn ClientHost, _: &mut RenderNonLivingPostEvent<'_>) {}

    fn client_player_logging_out(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerLoggingOutEvent) {
        *sea::side(true) = Side::default();
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        *sea::side(false) = Side::default();
    }
}
