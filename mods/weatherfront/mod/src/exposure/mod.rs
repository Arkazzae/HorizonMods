mod gauge;
pub use gauge::draw;
pub(crate) mod body;

use crate::weather::{Climate, Weather};
use body::{Conditions, Water};
use mod_api::{Host, LevelRef, LightLayer, LivingRef, PlayerRef};

pub const LAYER: &str = "weatherfront:exposure";

/// The effect of a hot bath, a hot water bottle or a spring egg. Without Deepwild there is no such effect.
fn warmed(host: &dyn Host, player: PlayerRef) -> bool {
    host.effect_key("deepwild:warmed").is_some_and(|key| {
        LivingRef::new(player.entity())
            .effects(host)
            .is_some_and(|all| all.iter().any(|effect| effect.id == key))
    })
}

fn warmth(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3], sheltered: bool) -> f32 {
    // Skip the scan in unlit terrain. Only burning sources count, not torches or lamps.
    if level
        .brightness(host, LightLayer::Block, [x, y, z])
        .unwrap_or(0)
        == 0
    {
        return 0.;
    }
    let sources = [
        "fire",
        "soul_fire",
        "campfire",
        "soul_campfire",
        "lava",
        "furnace",
        "blast_furnace",
        "smoker",
        "magma_block",
    ]
    .map(|name| host.block_key(&format!("minecraft:{name}")));
    let embercup = host.block_key("deepwild:embercup");
    let hearths = ["brick_hearth", "brick_fireplace"]
        .map(|name| host.block_key(&format!("furnitureanddecor:{name}")));
    let stove = host.block_key("foodandfestivities:stove");
    let radius = if sheltered { 10 } else { 7 };
    let mut best = radius * radius;
    for dy in -3..=3 {
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let d = dx * dx + dy * dy + dz * dz;
                if d >= best {
                    continue;
                }
                let pos = [x + dx, y + dy, z + dz];
                let Some(key) = level.block(host, pos) else {
                    continue;
                };
                if Some(key) == embercup
                    || (sources.contains(&Some(key))
                    && level.block_property(host, pos, "lit").as_deref() != Some("false"))
                    || (hearths.contains(&Some(key))
                        && level.block_property(host, pos, "lit").as_deref() == Some("true"))
                    || (Some(key) == stove
                        && level.block_property(host, pos, "warm").as_deref() == Some("hot"))
                {
                    if d <= 6 {
                        return 1.;
                    }
                    best = d;
                }
            }
        }
    }
    let distance = (best as f32).sqrt();
    let t = ((distance - 2.5) / (radius as f32 - 2.5)).clamp(0., 1.);
    1. - t * t * (3. - 2. * t)
}

pub(crate) fn sample(
    host: &dyn Host,
    level: LevelRef,
    player: PlayerRef,
    climate: Climate,
    weather: Weather,
    eye: [i32; 3],
    sheltered: bool,
) -> Conditions {
    let entity = player.entity();
    let water = if entity.is_under_water(host) == Some(true) {
        Water::Submerged
    } else if entity.is_in_water(host) == Some(true) {
        Water::Wading
    } else {
        Water::Dry
    };
    let heat = if warmed(host, player) { 1. } else { warmth(host, level, eye, sheltered) };
    let warm = weather.warm;
    // A cave and a thick roof keep the day out, a tree only takes the sun.
    let daylight = level.brightness(host, LightLayer::Sky, eye).unwrap_or(15) as f32 / 15.;
    let night = climate == Climate::Dry && warm.chill > 0.3;
    Conditions {
        cold: climate == Climate::Cold || night,
        gentle: if night { 1. - 0.6 * warm.chill } else { 0. },
        air: if sheltered { warm.shade * daylight } else { warm.sun },
        humid: warm.humid,
        wave: warm.wave > 0.5,
        sheltered,
        snow: weather.snow,
        rain: weather.rain,
        storm: weather.storm,
        water,
        heat,
        clothing: Default::default(),
        meal: 0,
    }
}
