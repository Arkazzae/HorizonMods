//! An underground biome belonging to the configured native Overworld source.
//! A quart is 4 blocks. The bounds leave the surface and deep aquifers alone.
use mod_api::*;
use std::sync::Arc;
pub struct GardenSource;
impl BiomeMapperType for GardenSource {
    fn decode(&self, _config: &str) -> Result<Arc<dyn BiomeMapper>, String> {
        Ok(Arc::new(GardenSource))
    }
}
impl BiomeMapper for GardenSource {
    fn additional_biomes(&self) -> Vec<String> {
        vec!["deepwild:fern_gardens".into()]
    }
    fn map(&self, base: &str, quart: [i32; 3], seed: i64) -> Result<Option<u16>, String> {
        let [x, y, z] = quart;
        if !(-5..=8).contains(&y)
            || !base.starts_with("minecraft:")
            || matches!(
                base,
                "minecraft:deep_dark"
                    | "minecraft:ice_caves"
                    | "minecraft:sulfur_caves"
                    | "minecraft:dripstone_caves"
            )
        {
            return Ok(None);
        }
        let [x0, z0] = anchor(x, z, seed);
        let dx = x - x0;
        let dz = z - z0;
        let dy = y - 2;
        let ellipse = dx * dx * 6 + dz * dz * 3 + dy * dy * 46;
        Ok((ellipse < 2450).then_some(0))
    }
}
fn anchor(x: i32, z: i32, seed: i64) -> [i32; 2] {
    let i = (x + 80).div_euclid(128);
    let j = (z - 52).div_euclid(128);
    let key = seed
        .wrapping_add(i as i64 * 1771279)
        .wrapping_add(j as i64 * 3231937);
    let a = key.wrapping_mul(23412211) as u64;
    let u = ((a >> 26) & 31) as i32;
    let v = ((a >> 41) & 31) as i32;
    [i * 128 - 32 + u, j * 128 + 101 + v]
}
