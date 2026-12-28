use std::sync::{Mutex, PoisonError};

use crate::MOD_ID;
use mod_api::{ClientHost, Identifier, ModelRef, StandaloneModelsEvent};

macro_rules! parts {
    ($($part:ident $name:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Part { $($part),* }

        const PARTS: &[(Part, &str)] = &[$((Part::$part, $name)),*];
    };
}

parts! {
    RopeLight "rope_light",
    RopeDark "rope_dark",
    ChainLink "chain_link",
    Hook "hook",
    ChainHook "chain_hook",
    HookBody "hook_body",
    HookDrum "hook_drum",
    ChainHookDrum "chain_hook_drum",
    HookCrank "hook_crank",
    MusketBody "musket_body",
    MusketHammer "musket_hammer",
    MusketTrigger "musket_trigger",
    MusketRamrod "musket_ramrod",
    PowderHorn "powder_horn",
    MusketBall "musket_ball",
    SnowBody "snow_body",
    SnowPump "snow_pump",
    SnowBall "snow_ball",
    Flash "flash",
    SonarBody "sonar_body",
    SonarDish "sonar_dish",
    SonarSweep "sonar_sweep",
    SonarBlip "sonar_blip",
    SonarLamp "sonar_lamp",
    GliderRoll "glider_roll",
    GliderWing "glider_wing",
    GliderRidge "glider_ridge",
    GliderBeam "glider_beam",
    GliderCord "glider_cord",
    GliderJoint "glider_joint",
    GliderHandle "glider_handle",
    Skate "skate",
    SlimeBoot "slime_boot",
}

static MODELS: Mutex<[Option<ModelRef>; PARTS.len()]> = Mutex::new([None; PARTS.len()]);

/// Belongs to `standalone_models`.
pub fn declare(event: &mut StandaloneModelsEvent<'_>) {
    event.models.extend(
        PARTS
            .iter()
            .map(|(_, name)| format!("{MOD_ID}:gear/{name}")),
    );
}

/// Belongs to `client_setup` and `client_resources_reloaded`.
pub fn load(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let found = std::array::from_fn(|i| {
        let id = Identifier::parse(&format!("{MOD_ID}:gear/{}", PARTS[i].1)).ok()?;
        assets
            .model(&id)
            .map_err(|why| eprintln!("{MOD_ID}: no model {id}: {why:?}"))
            .ok()
    });
    *MODELS.lock().unwrap_or_else(PoisonError::into_inner) = found;
}

pub fn model(part: Part) -> Option<ModelRef> {
    MODELS.lock().unwrap_or_else(PoisonError::into_inner)[part as usize]
}
