pub mod canopy;
pub mod lamps;
mod client_config;
mod companions;
mod drifts;
mod lod;
mod pack;
pub mod relief;
mod shape;
mod smoke;
mod snow;
pub mod strike;
pub mod surface;

pub use shape::{Silhouette, partial_word, shape_word};
pub use snow::{take_bank_rebuild, take_bank_updates};

use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientSetupEvent, ClientTickPostEvent, Dist, Hooks,
    Identifier, LevelRef, LightLayer, PackType, Registrar, RegistrationContext, SettingSpec,
    ShaderParamsEvent,
};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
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

/// Whether the player asked for ray tracing, in the settings or from outside.
fn wants_rays(game: &std::path::Path) -> bool {
    pack::wants_rays(game, std::env::var_os("HORIZON_RAY_TRACING").as_deref())
}

/// Whether the installed pack is the one for experimental lava.
static CUTS_LAVA: AtomicBool = AtomicBool::new(false);

fn install_pack(host: &dyn ClientHost, game: &std::path::Path, lava: bool) {
    let read = |name: &str| {
        let id = Identifier::parse(&format!("skyreach:{name}")).ok()?;
        host.resource(PackType::ClientResources, &id)
    };
    if let Err(e) = pack::install_pack(game, wants_rays(game), lava, read) {
        eprintln!("skyreach: cannot install shaders: {e}");
    }
}

/// The game saves the options of a pack as soon as they change, and reloads a pack whose files change. Called every tick.
fn follow_lava_option(host: &dyn ClientHost) {
    static TICKS: AtomicU32 = AtomicU32::new(0);
    if TICKS.fetch_add(1, Relaxed) % 20 != 0 {
        return;
    }
    let Ok(game) = std::env::current_dir() else {
        return;
    };
    let lava = pack::wants_lava(&game);
    if CUTS_LAVA.swap(lava, Relaxed) != lava {
        install_pack(host, &game, lava);
    }
}

/// Horizon has no setting for the reach of rays, only a variable that it reads as it opens the graphics card.
fn shorten_rays() {
    const REACH: &str = "HORIZON_RT_CHUNKS";
    let rays = std::env::current_dir().is_ok_and(|game| wants_rays(&game));
    if let Some(chunks) = pack::ray_chunks(rays, std::env::var_os(REACH).as_deref()) {
        // SAFETY: mods register on the main thread, before the game opens its window, the graphics driver and the
        // sound. What runs beside it by then is Rust, which reads variables under the same lock as this.
        unsafe { std::env::set_var(REACH, chunks) };
    }
}

#[mod_api::horizon_mod]
impl Hooks for Skyreach {
    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        if cx.dist() == Dist::Client {
            shorten_rays();
        }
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
        if let Ok(game) = std::env::current_dir() {
            let lava = pack::wants_lava(&game);
            CUTS_LAVA.store(lava, Relaxed);
            install_pack(host, &game, lava);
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
        follow_lava_option(host);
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

    // Weatherfront writes the whole of row 7, so what belongs in there goes in after it.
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
    }
}
