mod client_config;
mod companions;
mod foam;
mod post;
pub mod rivers;
pub mod sea;
pub mod spray;
mod storms;
mod streambed;
pub mod valleys;

use mod_api::{
    ClientHost, ClientParticleAddedEvent, ClientPlayerLoggingOutEvent, ClientSetupEvent, ClientTickPostEvent, Flow, FluidFlowEvent, FluidTickEvent,
    Holder, Hooks, HostSide, LevelDimension, LevelHost, LevelRef, LevelTickPostEvent, LoopContext, ModelBakingCompletedEvent,
    RegisterParticleGroupsEvent, RegisterParticleProvidersEvent, Registrar, RegistrationContext, RenderNonLivingPostEvent, RenderNonLivingPreEvent,
    ServerHost, ServerStoppedEvent, SettingChangedEvent, SettingSpec, ShaderParamsEvent, StandaloneModelsEvent,
    SubmitCustomGeometryEvent,
};
use sea::{Side, State};
use storms::{CYCLONE, Cyclone, GIVEN};
use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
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
    /// What is being drawn, if it rides the waves.
    static RIDES: Cell<Option<Rides>> = const { Cell::new(None) };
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

/// Something on the water, with the first of its corners.
#[derive(Clone, Copy)]
pub enum Rides {
    /// A boat stands on the wave already and only leans with it.
    Hull(usize),
    /// The game keeps this one at the height of a flat sea.
    Adrift(usize),
}

pub fn tilt_begin(kind: &str, corners: usize) {
    RIDES.set(match kind {
        "minecraft:item" | "minecraft:experience_orb" => Some(Rides::Adrift(corners)),
        _ if kind.ends_with("_boat") || kind.ends_with("_raft") => Some(Rides::Hull(corners)),
        _ => None,
    });
}

pub fn tilt_end() -> Option<Rides> {
    RIDES.take()
}

fn settings() -> Vec<SettingSpec> {
    vec![
        SettingSpec::toggle("sea_waves", "setting.hydroflow.sea_waves", true).tooltip("setting.hydroflow.sea_waves.tip"),
        SettingSpec::toggle("splashes", "setting.hydroflow.splashes", true).tooltip("setting.hydroflow.splashes.tip"),
        SettingSpec::toggle("water_sounds", "setting.hydroflow.water_sounds", true)
            .tooltip("setting.hydroflow.water_sounds.tip"),
        SettingSpec::toggle("rivers", "setting.hydroflow.rivers", true).tooltip("setting.hydroflow.rivers.tip"),
    ]
}

/// Whether the shaders draw the waves. A computer without a screen takes them for drawn, since others may see them.
static DRAWN: AtomicBool = AtomicBool::new(true);

pub fn drawn(by_shaders: bool) {
    DRAWN.store(by_shaders, Ordering::Relaxed);
}

/// One tick of the sea on one side. A player who joins in a storm finds the waves already high. Boats stay level on a sea
/// that looks level.
fn blow(client: bool, goal: Option<State>) {
    let mut side = sea::side(client);
    let Some(goal) = goal.filter(|_| DRAWN.load(Ordering::Relaxed)) else {
        side.awake = false;
        return;
    };
    if side.awake {
        side.state.follow(goal);
    } else {
        side.awake = true;
        side.state = goal;
    }
}

/// What the cyclone that Weatherfront sent makes of the sea at a place.
fn under_cyclone(track: &[i64], at: [f64; 2], now: i64) -> State {
    Cyclone::unpack(track).map_or(State::default(), |cyclone| State::under_cyclone(cyclone.away(at, now as f64)))
}

/// What the sea around the player of this computer comes to. The game already gives them the rain of their own place.
fn seen(host: &mut dyn ClientHost, level: LevelRef) -> Option<State> {
    let (rain, thunder) = level.weather(host)?;
    let track = host.local_player().and_then(|player| CYCLONE.get_existing(host, player.uuid()).ok().flatten());
    let place = host.local_player().and_then(|player| player.entity().position(host));
    let storm = match (track, place, level.game_time(host)) {
        (Some(track), Some([x, _, z]), Some(now)) => under_cyclone(&track, [x, z], now),
        _ => State::default(),
    };
    Some(State::of(rain, thunder).max(storm))
}

/// The same for every player, as the host knows it.
fn seen_by_all(host: &mut dyn ServerHost, level: LevelRef, weather: (f32, f32), now: i64) -> Vec<(u128, [f64; 2], State)> {
    let players = level.online_players(host).unwrap_or_default();
    let of = |player: mod_api::PlayerRef| {
        let id = player.uuid();
        let [x, _, z] = player.entity().position(host)?;
        let [rain, thunder] = GIVEN.get_existing(host, Holder::Player(id)).ok().flatten().unwrap_or(weather.into());
        let track = CYCLONE.get_existing(host, id).ok().flatten().unwrap_or_default();
        Some((id, [x, z], State::of(rain, thunder).max(under_cyclone(&track, [x, z], now))))
    };
    players.into_iter().filter_map(of).collect()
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
        post::register(registrar);
        spray::register(registrar);
        registrar.register_density_function_type("rivers", valleys::RiverType);
        let stream = streambed::Stream::new(registrar);
        registrar.register_feature_type("stream", vec![], stream);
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
        rivers::want(host.setting_bool("rivers").unwrap_or(true));
        let on = host.setting_bool("sea_waves").unwrap_or(true);
        let level = host.client_session().client_level().filter(|level| on && overworld(host, *level));
        let goal = level.and_then(|level| seen(host, level));
        blow(true, goal);
        let [splashes, sounds] = ["splashes", "water_sounds"].map(|key| host.setting_bool(key).unwrap_or(true));
        spray::tick(host, splashes, sounds);
    }

    fn register_particle_providers(&self, _: &RegistrationContext, event: &mut RegisterParticleProvidersEvent<'_>) {
        spray::providers(event.providers);
    }

    fn register_particle_groups(&self, _: &RegistrationContext, event: &mut RegisterParticleGroupsEvent<'_>) {
        spray::groups(event.groups);
    }

    fn client_particle_added(&self, _: &dyn LoopContext, event: &mut ClientParticleAddedEvent<'_>) -> Flow {
        spray::replace(event)
    }

    fn standalone_models(&self, _: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        spray::declare(event);
    }

    fn model_baking_completed(&self, host: &mut dyn ClientHost, _: &mut ModelBakingCompletedEvent) {
        spray::load(host);
    }

    fn submit_custom_geometry(&self, _: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
        spray::draw(event);
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host
            && overworld(host, event.level)
        {
            if let Some(seed) = event.level.seed(host) {
                rivers::know(seed);
            }
            if event.level.game_time(host).is_some_and(|now| now % post::PAUSE == 0) {
                post::tell(host, event.level);
            }
            let weather = event.level.weather(host);
            if let (Some(weather), Some(now)) = (weather, event.level.game_time(host)) {
                let all = seen_by_all(host, event.level, weather, now);
                sea::side(false).sail(&all);
            }
            blow(false, weather.map(|(rain, thunder)| State::of(rain, thunder)));
        }
    }

    fn fluid_tick(&self, host: &dyn LevelHost, event: &mut FluidTickEvent<'_>) -> Flow {
        let [x, y, z] = [event.pos.x, event.pos.y, event.pos.z];
        // A stream also runs on from under its ice.
        let ice = |at| host.block_state(at).and_then(|state| host.state_block(state)).is_some_and(|name| name == "minecraft:ice");
        let water = |at| match host.fluid_state(at).filter(|fluid| fluid.amount > 0) {
            Some(fluid) => Some((fluid.amount, fluid.source)),
            None => ice(at).then_some((8, true)),
        };
        let ours = event.dimension == LevelDimension::Overworld
            && event.fluid.ends_with("water")
            && rivers::swift(x, y, z)
            && rivers::fed(water, [x, y, z]);
        if ours { Flow::Cancel } else { Flow::Continue }
    }

    fn fluid_flow(&self, _: &dyn LoopContext, event: &mut FluidFlowEvent<'_>) {
        // The engine scales what it gets here, so this only turns the push and sets its share of the strongest one.
        if event.fluid.ends_with("water")
            && let Some([x, z]) = rivers::flow(event.pos.x, event.pos.y, event.pos.z)
        {
            event.flow[0] += f64::from(x);
            event.flow[2] += f64::from(z);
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

    fn client_player_logging_out(&self, host: &mut dyn ClientHost, _: &mut ClientPlayerLoggingOutEvent) {
        spray::forget(host);
        *sea::side(true) = Side::default();
        rivers::guests::forget();
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        *sea::side(false) = Side::default();
        rivers::close();
        post::close();
    }
}
