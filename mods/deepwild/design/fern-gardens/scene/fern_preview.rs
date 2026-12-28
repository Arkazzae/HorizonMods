//! Photo-world harness. The layout is generated separately for the selected seed.
//! Register only in the throwaway preview client.
use mod_api::*;
include!("layout.rs");
pub struct Channel(Vec<BlockKey>);
pub fn register(r: &mut dyn Registrar) {
    let ids = BLOCKS.iter().map(|(name, _)| r.block_key(name)).collect();
    r.register_feature_type("fern_gardens", vec![], Channel(ids));
}
impl FeatureType for Channel {
    fn place(&self, ctx: &mut dyn FeatureContext, origin: [i32; 3]) -> Result<bool, FeatureError> {
        let x = origin[0] & !15;
        let z = origin[2] & !15;
        let Some((_, _, runs)) = CHUNKS.iter().find(|(cx, cz, _)| *cx == x && *cz == z) else {
            return Ok(false);
        };
        if ctx.dimension() != Some("minecraft:overworld") || ctx.seed() != Some(318692349366415) {
            return Ok(false);
        }
        let palette: Vec<_> = self
            .0
            .iter()
            .enumerate()
            .map(|(i, &key)| {
                if BLOCKS[i].1.is_empty() {
                    ctx.state(key)
                } else {
                    ctx.state_with(key, BLOCKS[i].1)
                }
            })
            .collect();
        for r in runs.as_bytes().chunks_exact(5) {
            let code = |i: usize| i32::from(r[i]) - 33;
            let col = [x + code(0), code(1) - 16, z + code(2)];
            let id = palette[code(4) as usize];
            for dy in 0..code(3) {
                ctx.set_block([col[0], col[1] + dy, col[2]], id, BlockUpdateFlags::CLIENTS);
            }
        }
        Ok(true)
    }
}
