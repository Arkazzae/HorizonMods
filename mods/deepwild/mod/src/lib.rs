//! Deepwild for Horizon 26.4.1.
mod echo;
mod freeze;

use mod_api::*;

type Pos = [i32; 3];
const ICE: &str = "deepwild:echo_ice";
const MOSS: &str = "deepwild:frost_moss";
const FLOWER: &str = "deepwild:frost_flower";

#[derive(Default)]
struct Deepwild;

#[mod_api::horizon_mod]
impl Hooks for Deepwild {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let ice = r.block_key(ICE);
        let moss = r.block_key(MOSS);
        let flower = r.block_key(FLOWER);
        r.block_part(ice, echo::Ice);
        r.block_part(moss, FrostPlant);
        r.block_part(flower, FrostPlant);
        let fern = r.block_key("deepwild:ice_fern");
        r.block_part(fern, FrostPlant);
        let freeze = freeze::DeepFreeze::new(r, ice, moss, flower);
        let halls = freeze::halls::Halls::new(r, freeze, fern);
        r.register_feature_type("glacier_halls", vec![], halls);
        r.register_feature_type("deep_freeze", vec![], freeze);
    }
}

struct FrostPlant;

fn supported(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
    let below = level.block_state([x, y - 1, z])?;
    Some(matches!(
        level.state_block(below)?,
        "minecraft:packed_ice" | "minecraft:blue_ice" | ICE | "minecraft:calcite"
    ))
}

#[mod_api::horizon_part]
impl BlockPart for FrostPlant {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        supported(level, e.pos)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        e: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if supported(level, e.pos)? {
            None
        } else {
            level.block_state_id("minecraft:air")
        }
    }
}
