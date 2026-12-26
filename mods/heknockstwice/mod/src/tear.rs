//! A free-standing version of the rip at the end of a burlap corridor. There is no block behind it.
//! Give the opening some depth so that the last thread is still visible when walking around it.

type Quad = ([[f64; 3]; 4], u32);

const HEIGHT: i32 = 72;
const VOID: u32 = 0xff04_0305;
const CLOTH: [u32; 5] = [
    0xff43_3023,
    0xff5d_4430,
    0xff72_543b,
    0xff3d_291e,
    0xff5b_402a,
];
const TWINE: u32 = 0xffae_9167;

/// The thread breaks in the middle first, then the split runs up and down the seam.
pub(super) fn quads(at: [f64; 3], share: f32, time: f32, yaw: f32) -> Vec<Quad> {
    let mut faces = Vec::new();
    let open = f64::from(share.clamp(0.0, 1.0));
    // Fixed in the world even when the observer turns.
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let point = |x: f64, y: f64, z: f64| {
        [
            at[0] + (cos * x - sin * z) / 16.0,
            at[1] + y / 16.0,
            at[2] + (sin * x + cos * z) / 16.0,
        ]
    };
    for row in 0..HEIGHT {
        let y = f64::from(row);
        let v = (y + 0.5) / f64::from(HEIGHT);
        let reach = (1.0 - (v * 2.0 - 1.0).powi(4)).sqrt();
        let split = (open * 1.55 - (v - 0.5).abs() * 1.1).clamp(0.0, 1.0);
        if split == 0.0 {
            continue;
        }
        let center = ((v * 9.0).sin() * 1.5 + 2.0 * v - 1.0).round();
        let breath = 0.6 * (f64::from(time) * 2.3 + v * 8.0).sin();
        let width = ((21.0 + breath) * reach * split).round().max(0.5);
        let depth = 2.2 * reach * split;
        for side in [-1.0, 1.0] {
            let hash = (row * 17 + (row / 3) * 13 + if side > 0.0 { 31 } else { 0 }) as usize;
            let edge = center + side * width;
            let rim = edge + side * (1.0 + (hash % 3) as f64) * split;
            let cloth = CLOTH[hash % CLOTH.len()];
            let mut strip = |x, z, end, back, color| {
                faces.push((
                    [
                        point(x, y, z),
                        point(end, y, back),
                        point(end, y + 1.0, back),
                        point(x, y + 1.0, z),
                    ],
                    color,
                ));
            };
            // The dark interior recedes from the frayed edges on both faces.
            for face in [-1.0, 1.0] {
                let d = face * depth;
                strip(center, d * 0.7, edge, d, VOID);
                strip(edge, d, rim, d * 1.45, cloth);
                if hash % 9 == 0 || row == HEIGHT - 4 || row == 3 {
                    let end = if row == HEIGHT - 4 || row == 3 {
                        center
                    } else {
                        edge - side * (3 + hash % 4) as f64 * split
                    };
                    strip(rim, d * 1.52, end, d * 1.25, TWINE);
                }
            }
            strip(
                rim,
                -depth * 1.45,
                rim,
                depth * 1.45,
                CLOTH[(hash + 2) % CLOTH.len()],
            );
        }
    }
    faces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tear_opens_in_place_and_closes_without_a_trace() {
        let foot = [1.0, 976.0, 5.0];
        assert!(quads(foot, 0.0, 1.0, 33.0).is_empty());
        let open = quads(foot, 1.0, 1.0, 33.0);
        assert!(open.len() > quads(foot, 0.2, 1.0, 33.0).len());
        assert!(open.iter().any(|(_, color)| *color == VOID));
        for ([a, b, c, d], _) in open {
            for [x, y, z] in [a, b, c, d] {
                assert!((976.0..=980.5).contains(&y));
                assert!((x - foot[0]).hypot(z - foot[2]) < 1.85);
            }
        }
    }
}
