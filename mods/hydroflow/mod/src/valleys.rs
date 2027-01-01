//! Streams as a part of the terrain's own density, so that chunks, distant land, villages and the map of biomes all see
//! the same valleys.
use crate::rivers::{self, Patch};
use mod_api::{DensityFunction, DensityFunctionType};
use std::sync::Arc;

/// One block in units of density. Distant land reads few heights and finds the ground between them, so there it has to
/// change as slowly as the game's own. Close up the game builds walls between two bodies of ground water wherever the
/// land is only just open, so there a valley is as empty as can be.
const SLOW: f32 = 1. / 64.;
const STEEP: f32 = 6.;
const FAR: f32 = 8.;

/// The terrain `base`, lowered to the valleys and raised to the banks of the streams.
pub fn carved(base: &str) -> String {
    format!(
        r#"{{"type":"minecraft:max","left":{{"type":"minecraft:min","left":{base},"right":{{"type":"hydroflow:rivers","part":"cut"}}}},"right":{{"type":"hydroflow:rivers","part":"fill"}}}}"#
    )
}

pub struct RiverType;

impl DensityFunctionType for RiverType {
    fn decode(&self, json: &str) -> Result<Arc<dyn DensityFunction>, String> {
        match (json.contains(r#""cut""#), json.contains(r#""fill""#)) {
            (true, false) => Ok(Arc::new(Part { cut: true })),
            (false, true) => Ok(Arc::new(Part { cut: false })),
            _ => Err(r#""part" must be "cut" or "fill""#.to_owned()),
        }
    }
}

struct Part {
    cut: bool,
}

impl Part {
    fn nothing(&self) -> f32 {
        if self.cut { FAR } else { -FAR }
    }

    fn value(&self, patch: &Patch, scale: f32, [x, y, z]: [i32; 3]) -> f32 {
        let Some(shape) = patch.at(x, z) else { return self.nothing() };
        let y = y as f32;
        // The land fills a stream up to its surface until `streambed` turns that into water. So whatever goes by the height
        // of the land meets the water and not its bed: a village lays a bridge, and distant land shows no ditch.
        let (cut, dam) = match shape.water {
            Some(level) => (level as f32, if shape.dam > f32::MIN { level as f32 } else { f32::MIN }),
            None => (shape.cut, shape.dam),
        };
        let inside = if self.cut { cut + 0.5 - y } else { (dam + 0.5 - y).min(y - shape.sealed()) };
        (inside * scale).clamp(-FAR, FAR)
    }
}

impl DensityFunction for Part {
    fn range(&self) -> [f32; 2] {
        [-FAR, FAR]
    }

    fn sample(&self, [x, y, z]: [i32; 3], seed: i64) -> f32 {
        rivers::shapes(seed, x >> 4, z >> 4).map_or(self.nothing(), |patch| self.value(&patch, STEEP, [x, y, z]))
    }

    fn fill(&self, origin: [i32; 3], step: [i32; 3], count: [usize; 3], seed: i64, out: &mut [f32]) {
        // Seen from that far a stream is thinner than the distance between two samples, and its plan costs more than it shows.
        if (step[0] >= 16 && count[0] > 1) || (step[2] >= 16 && count[2] > 1) {
            return out.fill(self.nothing());
        }
        let scale = if step[1] > 1 && count[1] > 1 { SLOW } else { STEEP };
        let at = |axis: usize, i: usize| origin[axis].wrapping_add((i as i32).wrapping_mul(step[axis]));
        for (k, slab) in out.chunks_exact_mut(count[0] * count[1]).enumerate() {
            let z = at(2, k);
            for (i, column) in slab.chunks_exact_mut(count[1]).enumerate() {
                let x = at(0, i);
                match rivers::shapes(seed, x >> 4, z >> 4).filter(|patch| patch.at(x, z).is_some()) {
                    Some(patch) => column.iter_mut().enumerate().for_each(|(j, out)| *out = self.value(&patch, scale, [x, at(1, j), z])),
                    None => column.fill(self.nothing()),
                }
            }
        }
    }
}
