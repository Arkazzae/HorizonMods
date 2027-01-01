//! Undersky uses the saved Overworld stem. Never replace the generator globally.
use mod_api::{Hooks, LevelLoadEvent, ServerHost};

const TYPE: &str = "undersky:overworld";
const MIN_Y: i32 = -512;
const HEIGHT: i32 = 1024;
const SEA_LEVEL: i32 = 63;

#[derive(Default)]
struct Undersky;

#[mod_api::horizon_mod]
impl Hooks for Undersky {
    fn level_load(&self, host: &mut dyn ServerHost, event: &mut LevelLoadEvent<'_>) {
        if event.dimension != "minecraft:overworld" {
            return;
        }
        let Some(level) = host.level(event.dimension) else {
            return;
        };
        let Some(shape) = level.dimension_type(host) else {
            return;
        };
        if shape.id != TYPE {
            return;
        }
        // A world's data packs can override the type or the noise settings independently.
        let Some(sea) = level.sea_level(host) else {
            return;
        };
        if (shape.min_y, shape.height, shape.logical_height, sea)
            != (MIN_Y, HEIGHT, HEIGHT, SEA_LEVEL)
        {
            eprintln!(
                "Undersky expected min_y={MIN_Y}, height and logical_height={HEIGHT}, sea_level={SEA_LEVEL}. Loaded min_y={}, height={}, logical_height={}, sea_level={sea}. Check this world's data packs.",
                shape.min_y, shape.height, shape.logical_height
            );
        }
    }
}

#[cfg(test)]
mod tests;
