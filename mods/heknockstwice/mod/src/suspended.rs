//! Silent figures anchored above the valley. They have no AI, shadows or hitboxes.
use mod_api::{ClientHost, SubmitCustomGeometryEvent, WorldDepth, WorldQuad};

// East, height above the snow, south, size and bearing. Leave the centre
// of the eclipse empty from the path into the valley.
const LOST: [[f64; 5]; 9] = [
    [-33., 30., 0., 1.65, 0.5],
    [-26., 31., -7., 1.6, 0.3],
    [-17., 35., -3., 1.85, -0.45],
    [-8., 26., 1., 1.75, 0.32],
    [-3., 32., -4., 1.42, -0.21],
    [24., 38., -19., 2.05, 0.8],
    [34., 26., -22., 1.24, 0.25],
    [-10., 32., -44., 1.7, -0.1],
    [-36., 27., -35., 1.16, 0.7],
];

type Point = [f64; 3];
fn figure(out: &mut Vec<WorldQuad>, [x, h, z, scale, yaw]: [f64; 5], i: usize) {
    let (s, c) = yaw.sin_cos();
    let unit = scale / 16.;
    let mut part = |base: Point, size: Point, lean: f64, bow: f64| {
        let (a, b) = lean.sin_cos();
        let (u, v) = bow.sin_cos();
        let p: [Point; 8] = std::array::from_fn(|mask| {
            let [w, y, d] = [0, 1, 2].map(|j| {
                if mask & (1 << j) == 0 {
                    -size[j] * 0.5
                } else {
                    size[j] * 0.5
                }
            });
            let dx = base[0] + b * w - a * y;
            let dy = base[1] + a * w + b * y * v - u * d;
            let dz = base[2] + u * y + v * d;
            [
                8192. + x + unit * (dx * c + dz * s),
                976. + h + unit * dy,
                8192. + z + unit * (dz * c - dx * s),
            ]
        });
        for (f, side) in [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [1, 3, 7, 5],
            [0, 4, 6, 2],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
        ]
        .into_iter()
        .enumerate()
        {
            let color = match f {
                1 => 0xff070407,
                2 => 0xff16090a,
                _ => 0xff030204,
            };
            out.push(WorldQuad::new(
                side.map(|j| p[j]),
                color,
                WorldDepth::Tested,
            ));
        }
    };
    let sign = if i % 2 == 0 { 1. } else { -1. };
    part([0., 5., 0.], [7., 12., 4.], 0., 0.08);
    part([0.6 * sign, 13.2, 2.1], [6.4, 6.6, 6.4], 0.13 * sign, 0.52);
    for side in [-1., 1.] {
        let spread = if side == sign { 0.26 } else { 0.12 };
        part(
            [side * (5. + spread * 5.), 4.6, 1.],
            [2.5, 12.5, 2.8],
            side * spread,
            -0.14,
        );
        part(
            [side * 2.15, -6.8, -0.45],
            [3., 12., 3.55],
            side * 0.065,
            0.13 * side * sign,
        );
    }
}
pub fn draw(host: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
    let Some(camera) = host.camera() else {
        return;
    };
    if camera.dimension != crate::realm::DIM || camera.position[0] > 8400. {
        return;
    }
    static MESH: std::sync::OnceLock<Vec<WorldQuad>> = std::sync::OnceLock::new();
    let mesh = MESH.get_or_init(|| {
        let mut out = Vec::new();
        for (i, p) in LOST.into_iter().enumerate() {
            figure(&mut out, p, i);
        }
        out
    });
    let _ = e.draw.quads(mesh);
}
