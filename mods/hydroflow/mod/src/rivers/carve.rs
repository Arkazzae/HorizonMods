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

/// Distance from a place to the middle of a piece, half the width of the water there, and how far past the end of the
/// piece or the edge of its step the place lies.
fn reach(piece: &Piece, x: f32, z: f32) -> (f32, f32, f32) {
    let way = [piece.to[0] - piece.from[0], piece.to[1] - piece.from[1]];
    let off = [x - piece.from[0], z - piece.from[1]];
    let length = way[0].hypot(way[1]).max(1e-2);
    let along = (off[0] * way[0] + off[1] * way[1]) / length;
    let t = (along / length).clamp(0., 1.);
    let gap = (off[0] - way[0] * t).hypot(off[1] - way[1] * t);
    let half = piece.half[0] + (piece.half[1] - piece.half[0]) * t;
    (gap, half, piece.brink.map_or((along - length - half).max(0.), |brink| brink.past(x, z).max(0.)))
}

/// The smaller of two heights, with the corner between them rounded over `k` blocks.
fn lower(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}

/// What a stream wants of one column, whatever the raw land is like there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// Nothing solid stays above this.
    pub cut: f32,
    /// Everything is solid up to this.
    pub dam: f32,
    pub water: Option<i32>,
    pub flow: [f32; 2],
    pub shore: f32,
}

impl Shape {
    /// The bed of a stream seals the caves below it down to here.
    pub fn sealed(&self) -> f32 {
        self.dam - 12.
    }
}

impl Plan {
    /// None where no stream reaches.
    pub fn shape(&self, x: i32, z: i32) -> Option<Shape> {
        let near = self.chunks.get(&[x >> 4, z >> 4])?;
        let place = (x as f32, z as f32);
        let mut best: Option<(f32, f32, &Piece)> = None;
        // The current of every stream close by, and how much each of them counts. Where two meet it turns from one to the
        // other instead of jumping. A pool below a fall has none of its own, only that of the stream through it.
        let mut flow = [0.; 2];
        let mut sum = 0.;
        let mut cut = 1e4;
        let mut dam = f32::MIN;
        // All pieces shape the land together. One cut after another would leave walls between two streams.
        for piece in near.iter().map(|&i| &self.pieces[i as usize]) {
            let (gap, half, past) = reach(piece, place.0, place.1);
            let shore = gap - half;
            if gap >= BAND {
                continue;
            }
            // Past its edge the water has gone down to the next level.
            let here = piece.brink.is_none() || past == 0.;
            if here && best.is_none_or(|(_, least, _)| shore < least) {
                best = Some((gap, shore, piece));
            }
            if here && piece.speed > 0. && shore < 4. {
                let way = [piece.to[0] - piece.from[0], piece.to[1] - piece.from[1]];
                // Fastest in the middle. Beside its course the water of a pool slows down over four blocks.
                let middle = (1. - (gap / half).powi(2)).max(0.);
                let share = (0.45 + 0.55 * middle) * (1. - shore / 4.).min(1.);
                let much = (-0.9 * shore).exp();
                let speed = piece.speed * share * much / way[0].hypot(way[1]).max(1e-3);
                flow = [flow[0] + way[0] * speed, flow[1] + way[1] * speed];
                sum += much;
            }
            let level = piece.level as f32;
            // The valley gets steeper away from the water and ends before the edge of the plate.
            let out = (shore - 1.5).max(0.);
            cut = lower(cut, level + 1. + out * 0.45 + out * out * 0.03, 2.5);
            // On the low side of a slope a bank holds the water, and runs out gently.
            // Past the end of a piece it drops at once, or a waterfall would stand between two walls.
            let end = (past - 1.5).max(0.) * 2.5;
            // Beside a low step the bank is as high as the water that runs down it.
            let level = level + if piece.chute { 1. } else { 0. };
            dam = dam.max(match shore {
                _ if !piece.bank => f32::MIN,
                ..=1.5 => level - end,
                ..20. => level - end - (shore - 1.5) * 0.8,
                _ => f32::MIN,
            });
        }
        let (gap, shore, piece) = best?;
        if shore >= 0. {
            // Where many pieces meet, the rounded corners add up. The edge never sinks below the water.
            let cut = cut.max(dam).max(piece.level as f32);
            return Some(Shape { cut, dam, water: None, flow: [0.; 2], shore });
        }
        let half = gap - shore;
        let middle = 1. - (gap / half).powi(2);
        let bed = (piece.level - (1. + (half * 0.5).min(4.) * middle).round() as i32) as f32;
        let flow = flow.map(|flow| if sum > 0. { flow / sum } else { 0. });
        Some(Shape { cut: bed, dam: if piece.bank { bed } else { f32::MIN }, water: Some(piece.level), flow, shore })
    }

    /// The column at a place whose raw ground is `raw`. None where no stream changes it.
    pub fn column(&self, x: i32, z: i32, raw: f32) -> Option<Column> {
        let Shape { cut, dam, water, flow, shore } = self.shape(x, z)?;
        let ground = raw.min(cut).max(dam).round() as i32;
        (water.is_some() || ground != raw.floor() as i32).then_some(Column { ground, water, flow, shore })
    }
}
