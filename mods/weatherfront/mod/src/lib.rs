mod air;
mod client_config;
mod exposure;
mod snow;
mod weather;
pub use snow::changed_sections;

use mod_api::{
    BiomePrecipitation, ClientHost, ClientPlayerLoggingOutEvent, ClientTickPostEvent, FogType,
    Hooks, Registrar, RegistrationContext, RenderFogEvent, SettingSpec, ShaderParamsEvent,
};
use std::sync::{LazyLock, Mutex, MutexGuard};
use weather::{Climate, Weather};

#[derive(Default)]
struct Weatherfront;

#[derive(Default)]
struct View {
    weather: Option<Weather>,
    snow: snow::Snow,
    exposure: Option<exposure::Exposure>,
    air: Option<air::Air>,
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
    let kind = match level.precipitation_at(host, eye)? {
        BiomePrecipitation::Rain => Climate::Mild,
        BiomePrecipitation::Snow => Climate::Cold,
        BiomePrecipitation::None => Climate::Dry,
        _ => return None,
    };
    let (rain, storm) = level.weather(host)?;
    Some((
        Weather::at(kind, rain, storm, host.clock()?.day_time),
        kind,
        eye,
    ))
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
    settings
}

#[mod_api::horizon_mod]
impl Hooks for Weatherfront {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in settings() {
            let _ = registrar.register_setting(spec);
        }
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
            exposure.draw(host, event.draw);
        }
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
        let mut state = view();
        let Some((weather, climate, eye)) =
            outside(host).filter(|_| host.setting_bool("weather").unwrap_or(true))
        else {
            state.snow.clear();
            state.exposure = None;
            state.air = None;
            state.weather = None;
            return;
        };
        state.weather = Some(weather);
        let pos = [eye[0], eye[2]];
        if host.setting_bool("warmth").unwrap_or(true) {
            state
                .exposure
                .get_or_insert_with(Default::default)
                .tick(host, climate, weather, eye);
        } else {
            state.exposure = None;
        }

        let View { air, snow, .. } = &mut *state;
        let air = air.get_or_insert_with(Default::default);
        air.tick(pos, weather.rain + weather.snow);
        if host.setting_bool("snow_cover").unwrap_or(true) {
            snow.tick(host, pos, air);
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
