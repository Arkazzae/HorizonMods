mod achievements;
mod air;
mod client_config;
mod companions;
mod exposure;
mod fronts;
mod outdoors;
mod plain;
mod server;
pub mod server_activity;
mod sips;
mod snow;
mod storms;
mod warm;
mod weather;
pub use fronts::{FIRST_ROW, ROWS, rows};
pub use snow::changed_sections;

use mod_api::{
    BiomePrecipitation, ClientHost, ClientPlayerLoggingOutEvent, ClientResourcesReloadedEvent, ClientSetupEvent,
    ClientTickPostEvent, ComputeCloudColorEvent, ComputeFogColorEvent, DataPackFilesEvent, Flow, FogType, Hooks,
    ItemTooltipEvent, Registrar, RegisterCommandsEvent, RegisterRenderPipelinesEvent, RegistrationContext, RenderFogEvent,
    RenderLevelStageEvent, RunModCommandEvent, ServerHost, SettingSpec, ShaderParamsEvent,
};
use std::sync::{LazyLock, Mutex, MutexGuard};
use warm::{Moment, front::Kind};
use weather::{Climate, Weather};

#[derive(Default)]
struct Weatherfront;

#[derive(Default)]
struct View {
    weather: Option<Weather>,
    snow: snow::Snow,
    exposure: Option<exposure::body::Body>,
    air: Option<air::Air>,
    outdoors: outdoors::Outdoors,
    seen: plain::Seen,
    /// Rain of the level without that of a front.
    rain: f32,
}

fn view() -> MutexGuard<'static, View> {
    static VIEW: LazyLock<Mutex<View>> = LazyLock::new(Default::default);
    VIEW.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn outside(host: &dyn ClientHost) -> Option<(Weather, Climate, [i32; 3])> {
    let level = host.client_session().client_level()?;
    if level.dimension().id(host)? != "minecraft:overworld" {
        return None;
    }
    let eye = host
        .local_player()?
        .entity()
        .eye_position(host)?
        .map(|x| x.floor() as i32);
    let (weather, climate) = conditions(host, level, eye, host.clock()?.day_time)?;
    Some((weather, climate, eye))
}

fn conditions(
    host: &dyn mod_api::Host,
    level: mod_api::LevelRef,
    eye: [i32; 3],
    time: i64,
) -> Option<(Weather, Climate)> {
    let kind = match level.precipitation_at(host, eye)? {
        BiomePrecipitation::Rain => Climate::Mild,
        BiomePrecipitation::Snow => Climate::Cold,
        BiomePrecipitation::None => Climate::Dry,
        _ => return None,
    };
    let (rain, storm) = level.weather(host)?;
    Some((Weather::at(kind, rain, storm, time), kind))
}

fn settings() -> Vec<SettingSpec> {
    let mut settings = Vec::new();

    for key in ["weather", "snow_cover", "warmth"] {
        settings.push(SettingSpec::toggle(
            key,
            format!("setting.weatherfront.{key}"),
            true,
        ));
    }
    settings.push(SettingSpec::choice(
        "gauge",
        "setting.weatherfront.gauge",
        ["bar", "thermometer", "bars"].map(|v| format!("setting.weatherfront.gauge.{v}")),
        0,
    ));
    for key in ["physical_snow", "cold_damage", "heat_damage"] {
        let label = format!("setting.weatherfront.{key}");
        settings.push(SettingSpec::toggle(key, &label, true).tooltip(format!("{label}.tip")));
    }
    settings
}

#[mod_api::horizon_mod]
impl Hooks for Weatherfront {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        let snow = registrar.block_key("minecraft:snow");
        registrar.block_part(snow, PlacedSnow);
        outdoors::register(registrar);
        for spec in settings() {
            let _ = registrar.register_setting(spec);
        }
        companions::register(registrar, cx, "weatherfront");
    }

    fn register_commands(&self, _: &mut dyn ServerHost, e: &mut RegisterCommandsEvent<'_>) {
        server::sky::commands(e);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, e: &mut RunModCommandEvent<'_>) -> Flow {
        server::sky::run(host, e)
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, "weatherfront");
        plain::resolve(host);
    }

    fn client_resources_reloaded(&self, host: &mut dyn ClientHost, _: &mut ClientResourcesReloadedEvent) {
        plain::resolve(host);
    }

    fn register_render_pipelines(&self, _: &RegistrationContext, event: &mut RegisterRenderPipelinesEvent<'_>) {
        plain::register(event);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        plain::draw(host, event);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        server::clothing_tooltip(host, event);
    }

    fn setting_changed(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::SettingChangedEvent<'_>,
    ) {
        client_config::sync(host, event.mod_id, settings(), Some(event.key));
    }

    fn register_gui_layers(
        &self,
        _: &RegistrationContext,
        event: &mut mod_api::RegisterGuiLayersEvent<'_>,
    ) {
        event.layers.push(mod_api::GuiLayer {
            id: exposure::LAYER.into(),
            placement: mod_api::GuiLayerPlacement::Above("minecraft:hotbar".into()),
        });
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerDrawEvent<'_>) {
        if event.layer == exposure::LAYER
            && let Some(exposure) = view().exposure.as_ref()
        {
            exposure::draw(*exposure, host, event.draw);
        }
    }

    fn living_entity_use_item_finish(
        &self,
        host: mod_api::HostSide<'_>,
        e: &mut mod_api::LivingEntityUseItemFinishEvent<'_>,
    ) {
        if let mod_api::HostSide::Server(h) = host {
            server::meals::finish(h, e);
        }
    }
    fn level_tick_post(
        &self,
        host: mod_api::HostSide<'_>,
        event: &mut mod_api::LevelTickPostEvent,
    ) {
        if let mod_api::HostSide::Server(host) = host {
            server::tick(host, event.level);
        }
    }

    fn player_logged_out(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::PlayerLoggedOutEvent<'_>,
    ) {
        server::left(event.player);
    }

    fn server_stopped(&self, _: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        server::stop();
    }

    fn add_section_geometry(
        &self,
        _: &RegistrationContext,
        event: &mut mod_api::AddSectionGeometryEvent<'_>,
    ) {
        event.renderers.register(std::sync::Arc::new(snow::Cover));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client_config::init(host, "weatherfront", settings);
        companions::tick(host, "weatherfront");
        server::local_settings(host);
        let report = server::report(host);
        let told = server::sky::told(host);
        let mut state = view();
        let Some((weather, climate, eye)) = outside(host) else {
            state.snow.clear();
            state.outdoors.hush(host);
            *state = View { snow: std::mem::take(&mut state.snow), ..View::default() };
            fronts::set([[0.; 4]; ROWS]);
            return;
        };
        state.exposure = report
            .filter(|_| host.setting_bool("warmth").unwrap_or(true))
            .map(|r| r.body);
        if !host.setting_bool("weather").unwrap_or(true) {
            state.snow.clear();
            state.outdoors.hush(host);
            state.air = None;
            state.weather = None;
            fronts::set([[0.; 4]; ROWS]);
            return;
        }
        let (Some(clock), Some(level)) = (host.clock(), host.client_session().client_level()) else { return };
        let pos = [eye[0], eye[2]];
        let View { air, snow, outdoors, seen, .. } = &mut *state;
        outdoors.hear(told.unwrap_or_default());
        seen.tick(host, eye.map(|v| f64::from(v) + 0.5), outdoors.sky().lands.tropic);
        let now = Moment { game: clock.game_time as f64, sun: clock.day_time };
        // The host lets this player see the rain of a front. It is no rain of the level.
        let sky = outdoors.sky();
        let flat = pos.map(|v| f64::from(v) + 0.5);
        let local = sky.at(flat, now, 0.).rain > 0.01;
        let rain = if local { 0. } else { weather.rain };
        let warm = sky.at(flat, now, rain);
        let weather = weather.with(climate, warm);
        outdoors.tick(host, level, warm, now, rain);
        let air = air.get_or_insert_with(Default::default);
        air.carry_front(sky.front.filter(|_| sky.lands.tropic > 0.3), now.game);
        air.tick(pos, rain + weather.snow);
        if host.setting_bool("snow_cover").unwrap_or(true) {
            snow.tick(host, pos, air, report.is_some_and(|r| r.physical_snow));
        } else {
            snow.clear();
        }
        state.rain = rain;
        state.weather = Some(weather);
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        let mut state = view();
        state.snow.clear();
        *state = View::default();
        fronts::set([[0.; 4]; ROWS]);
    }

    fn shader_params(&self, host: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        let mut state = view();
        if let Some(weather) = state.weather {
            draw_fronts(host, &state, event.partial);
            if let Some(air) = state.air.as_mut() {
                air.send(event.params);
            }
            event.params[6] = weather.row();
            // Weatherfront v1 identifies its layout in Horizon’s shared shader rows.
            event.params[7] = [weather.storm, 0., 0., 64010.];
        }
    }

    fn compute_fog_color(&self, host: &dyn ClientHost, event: &mut ComputeFogColorEvent<'_>) {
        let mut state = view();
        state.seen.clear = event.fog_type == FogType::Atmospheric;
        if !state.seen.clear {
            return;
        }
        let plain = plain::draws(host);
        let (Some(weather), Some(clock)) = (state.weather, host.clock()) else { return };
        let weather = weather.behind(state.seen.open());
        let day = 0.12 + 0.88 * warm::sun(clock.day_time).sqrt();
        let [pale, red] = [[0.80, 0.66, 0.43], [0.74, 0.50, 0.31]];
        let warm = weather.warm;
        for v in event.rgb.iter_mut() {
            // A heat wave bleaches the sky.
            *v += (0.86 * day - *v) * if plain { 0.5 } else { 0.25 } * warm.wave;
        }
        if plain {
            // Thunder turns the game's fog nearly black, but this rain falls by day.
            for (v, grey) in event.rgb.iter_mut().zip([0.47, 0.53, 0.57]) {
                *v += (grey * day - *v) * 0.75 * warm.rain;
            }
        }
        state.seen.horizon = event.rgb.map(|v| v.max(0.).powf(2.2));
        // The air turns yellow before the wall is there.
        let share = weather.dust.max(0.55 * state.seen.open() * warm::smooth(260., 0., warm.ahead) * warm.dry * f32::from(warm.ahead > 0.));
        for (i, v) in event.rgb.iter_mut().enumerate() {
            let sand = (pale[i] + (red[i] - pale[i]) * state.outdoors.red) * day;
            *v += (sand - *v) * share;
        }
    }

    fn compute_cloud_color(&self, host: &dyn ClientHost, event: &mut ComputeCloudColorEvent<'_>) {
        let state = view();
        if let Some(weather) = state.weather.filter(|_| plain::draws(host)) {
            // Single clouds would show through the sand and the rain, and hot air bleaches them.
            let warm = weather.warm;
            // They are gone before a front reaches them, or its soft edge would cut them off.
            let near = match state.outdoors.sky().front.map(|f| f.kind) {
                Some(Kind::Sand) => warm::smooth(420., 190., warm.ahead) * warm.dry,
                Some(_) => warm::smooth(400., 210., warm.ahead),
                None => 0.,
            };
            event.color[3] *= (1. - warm.sand.max(warm.rain).max(near).min(1.)) * (1. - 0.5 * warm.wave);
        }
    }

    fn render_fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        if event.fog_type == FogType::Atmospheric {
            let mut state = view();
            if let Some(weather) = state.weather {
                let mut weather = weather.behind(state.seen.open());
                if plain::draws(host) {
                    // The pass draws most of these with a surface, and the crowns of the trees stand out of it.
                    weather.mist *= 1. - 0.7 * weather.warm.canopy;
                    weather.warm.canopy *= 0.3;
                    weather.warm.steam *= 0.4;
                }
                let reach = weather.visibility();
                // Dust fills the whole view, not only its end.
                let from = if weather.dust > 0.1 { 0.05 } else { 0.6 };
                event.fog.environmental_end = event.fog.environmental_end.min(reach);
                event.fog.environmental_start = event.fog.environmental_start.min(reach * from);
                state.seen.reach = event.fog.environmental_end.min(event.fog.render_distance_end);
            }
        }
    }
}

/// Everything that moves is worked out again for each frame, or a wall of sand would come in steps.
fn draw_fronts(host: &dyn ClientHost, state: &View, partial: f32) {
    let read = || {
        let clock = host.clock()?;
        let at = host.local_player()?.entity().eye_position(host)?;
        let now = Moment { game: clock.game_time as f64 + f64::from(partial), sun: clock.day_time };
        let sky = state.outdoors.sky();
        let warm = sky.at([at[0], at[2]], now, state.rain);
        let whirls = state.outdoors.whirls(at, now.game, warm, state.rain, partial);
        Some(fronts::pack(sky.front, warm, now.game, state.outdoors.red, &whirls))
    };
    fronts::set(read().unwrap_or([[0.; 4]; ROWS]));
}

struct PlacedSnow;

#[mod_api::horizon_part]
impl mod_api::BlockPart for PlacedSnow {
    fn set_placed_by(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::SetPlacedByEvent<'_>,
    ) {
        server::placed(host, event.level, event.pos);
    }
}
