mod air;
mod lod;
mod pack;
mod weather;

use mod_api::{
    BiomePrecipitation, ClientHost, ClientPlayerLoggingOutEvent, ClientSetupEvent,
    ClientTickPostEvent, FogType, Hooks, Identifier, PackType, Registrar, RegistrationContext,
    RenderFogEvent, SettingSpec, ShaderParamsEvent,
};
use std::sync::{LazyLock, Mutex, MutexGuard};
use weather::{Climate, Weather};

#[derive(Default)]
struct Skyreach;

#[derive(Default)]
struct View {
    weather: Option<Weather>,
    sight: lod::Sight,
    air: Option<air::Air>,
}

fn view() -> MutexGuard<'static, View> {
    static VIEW: LazyLock<Mutex<View>> = LazyLock::new(Default::default);
    VIEW.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn distance(slider: u32, offer: Option<u32>) -> u32 {
    view().sight.distance(slider, offer)
}

fn outside(host: &dyn ClientHost) -> Option<(Weather, [i32; 2])> {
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
        [eye[0], eye[2]],
    ))
}

#[mod_api::horizon_mod]
impl Hooks for Skyreach {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for key in ["distant_land", "weather"] {
            let _ = registrar.register_setting(SettingSpec::toggle(
                key,
                format!("setting.skyreach.{key}"),
                true,
            ));
        }
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        let read = |name: &str| {
            let id = Identifier::parse(&format!("skyreach:{name}")).ok()?;
            host.resource(PackType::ClientResources, &id)
        };
        let rays = std::env::var_os("HORIZON_RAY_TRACING");
        if let Err(e) = std::env::current_dir().and_then(|game| {
            pack::install_pack(&game, pack::wants_rays(&game, rays.as_deref()), read)
        }) {
            eprintln!("skyreach: cannot install shaders: {e}");
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let sample = outside(host);
        let local = host.setting_bool("weather").unwrap_or(true);
        let adaptive = host.setting_bool("distant_land").unwrap_or(true);
        let mut state = view();
        state.weather = sample.filter(|_| local).map(|(weather, pos)| {
            state
                .air
                .get_or_insert_with(Default::default)
                .tick(pos, weather.rain + weather.snow);
            weather
        });
        if state.weather.is_none() {
            state.air = None;
        }
        if let Some((weather, _)) = sample.filter(|_| adaptive) {
            state.sight.step(if local {
                weather.visibility()
            } else {
                Weather::default().visibility()
            });
        } else {
            state.sight = lod::Sight::default();
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        *view() = View::default();
    }

    fn shader_params(&self, _: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        let mut state = view();
        if let Some(weather) = state.weather {
            if let Some(air) = state.air.as_mut() {
                air.send(event.params);
            }
            event.params[6] = weather.row();
            event.params[7] = [weather.storm, 0., 0., 1.];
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
