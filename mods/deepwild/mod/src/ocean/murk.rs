//! How dark the water is. The game makes the colour of water brighter the longer somebody is in it, which would turn the
//! Underground Ocean into a bright blue room. Here it only gets brighter by light.
use super::{noise::ease, realm};
use mod_api::{
    client::fog::FogType,
    *,
};
use std::sync::{Mutex, OnceLock, PoisonError};

/// The colour of the water far down, on the shelf and in the caves, and what daylight adds to it.
const DEEP: [f32; 3] = [0.007, 0.013, 0.016];
const SHELF: [f32; 3] = [0.022, 0.041, 0.043];
const CAVE: [f32; 3] = [0.03, 0.052, 0.052];
const DAY: [f32; 3] = [0.06, 0.15, 0.18];
/// With Night Vision everything is so much brighter.
const NIGHT: f32 = 2.6;

static COLOUR: Mutex<Option<[f32; 3]>> = Mutex::new(None);
static VISION: OnceLock<EffectKey> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = VISION.set(r.effect_key("minecraft:night_vision"));
}
pub fn reset() {
    *COLOUR.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

fn colour(biome: &str, height: f64, block: i32, sky: i32) -> Option<[f32; 3]> {
    let base = match biome {
        realm::FLOODED => CAVE,
        realm::SEA => {
            let up = ease((height as f32 + 14.) / 44.);
            std::array::from_fn(|i| DEEP[i] + (SHELF[i] - DEEP[i]) * up)
        }
        _ => return None,
    };
    let [lamp, day] = [block, sky].map(|light| ease(light as f32 / 15.));
    Some(std::array::from_fn(|i| base[i] * (1. + 1.1 * lamp) + DAY[i] * day))
}
/// Belongs to `client_tick_post`. The colour changes slowly, as eyes get used to light.
pub fn client_tick(h: &dyn ClientHost) {
    let Some(me) = h.local_player().map(PlayerRef::entity) else { return };
    let (Some(level), Some([x, y, z])) = (me.level(h), me.eye_position(h)) else { return };
    let at = [x, y, z].map(|v| v.floor() as i32);
    let light = |layer| level.brightness(h, layer, at).unwrap_or_default();
    let goal = level.client_biome(h, at).and_then(|biome| colour(&biome, y, light(LightLayer::Block), light(LightLayer::Sky)));
    let goal = goal.map(|goal| {
        let sees = VISION.get().is_some_and(|key| LivingRef::new(me).effect(h, *key).is_some());
        goal.map(|v| if sees { v * NIGHT } else { v })
    });
    let mut now = COLOUR.lock().unwrap_or_else(PoisonError::into_inner);
    *now = goal.map(|goal| now.map_or(goal, |old| std::array::from_fn(|i| old[i] + (goal[i] - old[i]) * 0.07)));
}
/// Belongs to `render_fog`.
pub fn fog(e: &mut RenderFogEvent<'_>) {
    if e.fog_type == FogType::Water
        && let Some([r, g, b]) = *COLOUR.lock().unwrap_or_else(PoisonError::into_inner)
    {
        e.fog.color = [r, g, b, e.fog.color[3]];
    }
}

#[test]
fn the_deep_is_darker_than_the_shelf() {
    let sum = |v: Option<[f32; 3]>| v.unwrap().iter().sum::<f32>();
    let [deep, shelf] = [-50., 40.].map(|y| sum(colour(realm::SEA, y, 0, 0)));
    assert!(deep < shelf && shelf < sum(colour(realm::SEA, 40., 11, 0)) && shelf < 0.12);
    assert!(colour("minecraft:ocean", 50., 0, 15).is_none());
}
