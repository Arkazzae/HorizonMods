use super::plan::{Piece, Plan};
use super::plates::BAND;

/// What a stream makes of one column of the land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    /// Highest solid block.
    pub ground: i32,
    /// Top block of the water, which fills everything above the ground.
    pub water: Option<i32>,
    /// Direction of the current and its speed, 1 on an ordinary lowland stream.
    pub flow: [f32; 2],
    /// Blocks to the edge of the water, negative inside it.
    pub shore: f32,
}

/// Distance from a place to the middle of a piece, and half the width of the water there.
fn reach(piece: &Piece, x: f32, z: f32) -> (f32, f32) {
    let way = [piece.to[0] - piece.from[0], piece.to[1] - piece.from[1]];
    let off = [x - piece.from[0], z - piece.from[1]];
    let t = ((off[0] * way[0] + off[1] * way[1]) / (way[0] * way[0] + way[1] * way[1]).max(1e-4)).clamp(0., 1.);
    let gap = (off[0] - way[0] * t).hypot(off[1] - way[1] * t);
    (gap, piece.half[0] + (piece.half[1] - piece.half[0]) * t)
}

/// The smaller of two heights, with the corner between them rounded over `k` blocks.
fn lower(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}

impl Plan {
    /// The column at a place whose raw ground is `raw`. None where no stream reaches.
    pub fn column(&self, x: i32, z: i32, raw: f32) -> Option<Column> {
        let near = self.chunks.get(&[x >> 4, z >> 4])?;
        let place = (x as f32, z as f32);
        let mut best: Option<(f32, f32, &Piece)> = None;
        let mut land = raw;
        let mut dam = f32::MIN;
        // All pieces shape the land together. One cut after another would leave walls between two streams.
        for piece in near.iter().map(|&i| &self.pieces[i as usize]) {
            let (gap, half) = reach(piece, place.0, place.1);
            let shore = gap - half;
            if gap >= BAND {
                continue;
            }
            if best.is_none_or(|(_, least, _)| shore < least) {
                best = Some((gap, shore, piece));
            }
            let level = piece.level as f32;
            // The valley gets steeper away from the water and ends before the edge of the plate.
            let out = (shore - 1.5).max(0.);
            land = lower(land, level + 1. + out * 0.45 + out * out * 0.03, 2.5);
            // On the low side of a slope a bank holds the water, and runs out gently.
            dam = dam.max(if shore <= 1.5 { level } else { level - (shore - 1.5) * 0.8 });
        }
        let (gap, shore, piece) = best?;
        let way = [piece.to[0] - piece.from[0], piece.to[1] - piece.from[1]];
        let length = way[0].hypot(way[1]).max(1e-3);
        if shore < 0. {
            let half = gap - shore;
            let middle = 1. - (gap / half).powi(2);
            let deep = 1. + (half * 0.5).min(4.) * middle;
            return Some(Column {
                ground: piece.level - deep.round() as i32,
                water: Some(piece.level),
                flow: way.map(|w| w / length * piece.speed * (0.45 + 0.55 * middle)),
                shore,
            });
        }
        let ground = land.max(dam).round() as i32;
        (ground != raw.floor() as i32).then_some(Column { ground, water: None, flow: [0.; 2], shore })
    }
}
