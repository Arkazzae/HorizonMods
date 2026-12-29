mod client_config;
mod companions;
mod drifts;
mod lod;
mod pack;
mod shape;
mod snow;

pub use shape::{Silhouette, shape_word};
pub use snow::take_bank_updates;

use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientSetupEvent, ClientTickPostEvent, Hooks,
    Identifier, PackType, Registrar, RegistrationContext, SettingSpec, ShaderParamsEvent,
};
use std::sync::{LazyLock, Mutex, MutexGuard};

#[derive(Default)]
struct Skyreach;

fn sight() -> MutexGuard<'static, lod::Sight> {
    static SIGHT: LazyLock<Mutex<lod::Sight>> = LazyLock::new(Default::default);
    SIGHT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn distance(slider: u32, offer: Option<u32>) -> u32 {
    sight().distance(slider, offer)
}

fn settings() -> Vec<SettingSpec> {
    vec![SettingSpec::toggle(
        "distant_land",
        "setting.skyreach.distant_land",
        true,
    )]
}

#[mod_api::horizon_mod]
impl Hooks for Skyreach {
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        for spec in settings() {
            let _ = registrar.register_setting(spec);
        }
        companions::register(registrar, cx, "skyreach");
    }

    fn setting_changed(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::SettingChangedEvent<'_>,
    ) {
        client_config::sync(host, event.mod_id, settings(), Some(event.key));
    }

    fn add_section_geometry(
        &self,
        _: &RegistrationContext,
        event: &mut mod_api::AddSectionGeometryEvent<'_>,
    ) {
        event.renderers.register(std::sync::Arc::new(snow::Banks));
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        snow::setup(host);
        companions::setup(host, "skyreach");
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

    fn client_block_changed(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ClientBlockChangedEvent<'_>,
    ) {
        snow::changed(host, event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client_config::init(host, "skyreach", settings);
        companions::tick(host, "skyreach");
        let session = host.client_session();
        if host.setting_bool("distant_land").unwrap_or(true)
            && let Some(level) = session.client_level()
            && let Some(id) = level.dimension().id(host)
        {
            let weather = level.weather(host).filter(|_| {
                id == "minecraft:overworld"
                    || level.dimension_type(host).is_none_or(|ty| {
                        ty.skybox == "overworld" && ty.has_skylight && !ty.has_ceiling
                    })
            });
            sight().step(&id, weather);
        } else {
            *sight() = lod::Sight::default();
        }
    }

    fn shader_params(&self, host: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        let session = host.client_session();
        let Some(level) = session.client_level() else {
            return;
        };
        let Some(id) = level.dimension().id(host) else {
            return;
        };
        // Horizon groups all extra dimensions under one shader ID. The End
        // has skylight too, so it takes the skybox to tell them apart.
        if matches!(
            id.as_str(),
            "minecraft:overworld" | "minecraft:the_nether" | "minecraft:the_end"
        ) {
            return;
        }
        if let Some(ty) = level.dimension_type(host) {
            let sky = match ty.skybox.as_str() {
                "overworld" => 1.,
                "end" => 2.,
                _ => 0.,
            };
            let hidden = u8::from(ty.hide_sun)
                | (u8::from(ty.hide_moon) << 1)
                | (u8::from(ty.hide_sunrise) << 2);
            event.params[7] = [sky, ty.ambient_light, f32::from(hidden), 64011.];
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        *sight() = lod::Sight::default();
    }
}
