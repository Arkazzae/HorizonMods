mod achievements;
mod air;
mod client_config;
mod companions;
mod exposure;
mod server;
pub mod server_activity;
mod snow;
mod weather;
pub use snow::changed_sections;

use mod_api::{
    BiomePrecipitation, ClientHost, ClientPlayerLoggingOutEvent, ClientSetupEvent,
    ClientTickPostEvent, DataPackFilesEvent, FogType, Hooks, ItemTooltipEvent, Registrar,
    RegistrationContext, RenderFogEvent, ServerHost, SettingSpec, ShaderParamsEvent,
};
use std::sync::{LazyLock, Mutex, MutexGuard};
use weather::{Climate, Weather};

#[derive(Default)]
struct Weatherfront;

#[derive(Default)]
struct View {
    weather: Option<Weather>,
    snow: snow::Snow,
    exposure: Option<exposure::body::Body>,
    air: Option<air::Air>,
}

fn view() -> MutexGuard<'static, View> {
    static VIEW: LazyLock<Mutex<View>> = LazyLock::new(Default::default);
    VIEW.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn outside(host: &dyn ClientHost) -> Option<(Weather, [i32; 3])> {
    let level = host.client_session().client_level()?;
    if level.dimension().id(host)? != "minecraft:overworld" {
        return None;
    }
    let eye = host
        .local_player()?
        .entity()
        .eye_position(host)?
        .map(|x| x.floor() as i32);
    let (weather, _) = conditions(host, level, eye, host.clock()?.day_time)?;
    Some((weather, eye))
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
    for key in ["physical_snow", "cold_damage"] {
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
        for spec in settings() {
            let _ = registrar.register_setting(spec);
        }
        companions::register(registrar, cx, "weatherfront");
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, "weatherfront");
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
        let mut state = view();
        let Some((weather, eye)) = outside(host) else {
            state.snow.clear();
            state.exposure = None;
            state.air = None;
            state.weather = None;
            return;
        };
        state.exposure = report
            .filter(|_| host.setting_bool("warmth").unwrap_or(true))
            .map(|r| r.body);
        if !host.setting_bool("weather").unwrap_or(true) {
            state.snow.clear();
            state.air = None;
            state.weather = None;
            return;
        }
        state.weather = Some(weather);
        let pos = [eye[0], eye[2]];
        let View { air, snow, .. } = &mut *state;
        let air = air.get_or_insert_with(Default::default);
        air.tick(pos, weather.rain + weather.snow);
        if host.setting_bool("snow_cover").unwrap_or(true) {
            snow.tick(host, pos, air, report.is_some_and(|r| r.physical_snow));
        } else {
            snow.clear();
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        let mut state = view();
        state.snow.clear();
        *state = View::default();
    }

    fn shader_params(&self, _: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        let mut state = view();
        if let Some(weather) = state.weather {
            if let Some(air) = state.air.as_mut() {
                air.send(event.params);
            }
            event.params[6] = weather.row();
            // Weatherfront v1 identifies its layout in Horizon’s shared shader rows.
            event.params[7] = [weather.storm, 0., 0., 64010.];
        }
    }

    fn render_fog(&self, _: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        if event.fog_type == FogType::Atmospheric {
            if let Some(weather) = view().weather {
                let reach = weather.visibility();
                event.fog.environmental_end = event.fog.environmental_end.min(reach);
                event.fog.environmental_start = event.fog.environmental_start.min(reach * 0.6);
            }
        }
    }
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
