pub mod canopy;
pub mod lamps;
mod client_config;
mod companions;
mod drifts;
mod lod;
mod pack;
mod prism;
pub mod relief;
mod shape;
mod smoke;
mod snow;
pub mod strike;
pub mod surface;

pub use shape::{Silhouette, shape_word};
pub use snow::{take_bank_rebuild, take_bank_updates};

use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientSetupEvent, ClientTickPostEvent, Hooks,
    Identifier, LevelRef, LightLayer, PackType, Registrar, RegistrationContext, SettingSpec,
    ShaderParamsEvent,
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

pub fn approach([x, _, z]: [f64; 3], chunks: u32, near: u32, reduced: bool) -> Option<f32> {
    sight().approach([x, z], chunks, near, reduced)
}

/// Where a sun prism stands that the noon sun can reach.
fn rainbow(host: &dyn ClientHost, level: LevelRef) -> f32 {
    let Some(eye) = host
        .local_player()
        .and_then(|player| player.entity().eye_position(host))
    else {
        return 0.;
    };
    prism::word(eye, |[x, y, z]| {
        level
            .block_state(host, [x, y, z])
            .is_some_and(snow::is_prism)
            && level
                .brightness(host, LightLayer::Sky, [x, y + 1, z])
                // Light that comes in from the side has lost a level.
                == Some(15)
    })
}

fn settings() -> Vec<SettingSpec> {
    vec![
        SettingSpec::toggle("distant_land", "setting.skyreach.distant_land", true),
        // Earlier builds wrote travel_detail=true to every client.toml.
        // Only an explicit opt-in should enable the moving refinement cone.
        SettingSpec::toggle(
            "experimental_travel_detail",
            "setting.skyreach.travel_detail",
            false,
        )
        .tooltip("setting.skyreach.travel_detail.tip"),
        SettingSpec::toggle("smooth_snow", "setting.skyreach.smooth_snow", false)
            .tooltip("setting.skyreach.smooth_snow.tip"),
    ]
}

#[mod_api::horizon_mod]
impl Hooks for Skyreach {
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        smoke::register(registrar);
        for spec in settings() {
            let _ = registrar.register_setting(spec);
        }
        let _ = registrar.categorize_setting("smooth_snow", "setting.skyreach.experimental");
        let _ = registrar.categorize_setting(
            "experimental_travel_detail",
            "setting.skyreach.experimental",
        );
        companions::register(registrar, cx, "skyreach");
    }

    fn register_particle_providers(
        &self,
        _: &RegistrationContext,
        event: &mut mod_api::RegisterParticleProvidersEvent<'_>,
    ) {
        smoke::providers(event.providers);
    }

    fn client_particle_added(
        &self,
        _: &dyn mod_api::LoopContext,
        event: &mut mod_api::ClientParticleAddedEvent<'_>,
    ) -> mod_api::Flow {
        smoke::trail(event)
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
        smoke::tick(host);
        client_config::init(host, "skyreach", settings);
        snow::set_smooth(host.setting_bool("smooth_snow").unwrap_or(false));
        companions::tick(host, "skyreach");
        let session = host.client_session();
        if let Some(level) = session.client_level()
            && let Some(id) = level.dimension().id(host)
        {
            let adaptive = host.setting_bool("distant_land").unwrap_or(true);
            let weather = level.weather(host).filter(|_| {
                id == "minecraft:overworld"
                    || level.dimension_type(host).is_none_or(|ty| {
                        ty.skybox == "overworld" && ty.has_skylight && !ty.has_ceiling
                    })
            });
            let travel = host
                .setting_bool("experimental_travel_detail")
                .unwrap_or(false);
            sight().update(&id, weather, adaptive, travel);
        } else {
            *sight() = lod::Sight::default();
        }
    }

    // Weatherfront writes the whole of row 7, so the place of the prism goes in after it.
    #[listener(priority = -100)]
    fn shader_params(&self, host: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        let session = host.client_session();
        let Some(level) = session.client_level() else {
            return;
        };
        let Some(id) = level.dimension().id(host) else {
            return;
        };
        if id == "minecraft:overworld" {
            event.params[7][1] = rainbow(host, level);
            strike::send(event.params);
            sight().send_radius(&mut event.params[7][2]);
            return;
        }
        strike::forget();
        // Horizon groups all extra dimensions under one shader ID. The End
        // has skylight too, so it takes the skybox to tell them apart.
        if matches!(id.as_str(), "minecraft:the_nether" | "minecraft:the_end") {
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
        smoke::forget();
        strike::forget();
        prism::forget();
    }
}
