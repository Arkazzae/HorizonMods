//! Project the inside of a cube. GUI quads interpolate UVs linearly, so use
//! a fixed grid to approximate perspective without a CPU pass over pixels.
use mod_api::{ClientHost, DrawContext, Identifier};
use std::sync::LazyLock;

const FACES: [&str; 6] = [
    "frostui:alpine/panorama_0",
    "frostui:alpine/panorama_1",
    "frostui:alpine/panorama_2",
    "frostui:alpine/panorama_3",
    "frostui:alpine/panorama_4",
    "frostui:alpine/panorama_5",
];
const GRID: usize = 16;
const STEP: f32 = 1. / GRID as f32;
type Point = [f32; 2];

pub(super) fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext, size: Point) {
    static IDS: LazyLock<[Identifier; 6]> =
        LazyLock::new(|| FACES.map(|s| Identifier::parse(s).unwrap()));
    // Leave the native panorama untouched if a pack lacks even one face.
    if IDS.iter().all(|id| host.gui_sprite(id).is_some()) {
        Camera::new(size, host.millis()).render(draw);
    }
}

struct Camera {
    size: Point,
    focal: f32,
    yaw: (f32, f32),
    pitch: (f32, f32),
}

impl Camera {
    fn new([w, h]: Point, millis: u64) -> Self {
        // Same 85° vertical FOV, 10° downward pitch and 2°/s yaw as the
        // editor. Cap the horizontal span on extreme multi-monitor layouts
        // so every visible tile lies entirely in front of the camera.
        Self {
            size: [w, h],
            focal: (0.5 * h / 42.5_f32.to_radians().tan()).max(w / 8.),
            yaw: ((millis % 180_000) as f32 * std::f32::consts::TAU / 180_000.).sin_cos(),
            pitch: 10_f32.to_radians().sin_cos(),
        }
    }

    fn project(&self, face: usize, u: f32, v: f32) -> Option<Point> {
        // Inverse of the editor's dominant-axis lookup, with +Y down.
        let [x, y, z] = match face {
            0 => [u, v, 1.],
            1 => [1., v, -u],
            2 => [-u, v, -1.],
            3 => [-1., v, u],
            4 => [u, -1., v],
            5 => [u, 1., -v],
            _ => unreachable!(),
        };
        let (sy, cy) = self.yaw;
        let (sp, cp) = self.pitch;
        let forward = x * sy + z * cy;
        let depth = y * sp + forward * cp;
        if depth <= 0.01 {
            return None;
        }
        let scale = self.focal / depth;
        Some([
            self.size[0] * 0.5 + (x * cy - z * sy) * scale,
            self.size[1] * 0.5 + (y * cp - forward * sp) * scale,
        ])
    }

    fn render(&self, draw: &mut dyn DrawContext) {
        let [w, h] = self.size;
        for (face, sprite) in FACES.iter().enumerate() {
            // Share projected corners across adjacent tiles and rows.
            let row = |j: usize| -> [Option<Point>; GRID + 1] {
                std::array::from_fn(|i| {
                    self.project(face, 2. * i as f32 * STEP - 1., 2. * j as f32 * STEP - 1.)
                })
            };
            let mut top = row(0);
            for j in 0..GRID {
                let bottom = row(j + 1);
                for i in 0..GRID {
                    let [Some(a), Some(b), Some(c), Some(d)] =
                        [top[i], top[i + 1], bottom[i + 1], bottom[i]]
                    else {
                        continue;
                    };
                    let quad = [a, b, c, d];
                    if quad.iter().all(|p| p[0] <= 0.)
                        || quad.iter().all(|p| p[0] >= w)
                        || quad.iter().all(|p| p[1] <= 0.)
                        || quad.iter().all(|p| p[1] >= h)
                    {
                        continue;
                    }
                    let u = i as f32 * STEP;
                    let v = j as f32 * STEP;
                    let uv = [[u, v], [u + STEP, v], [u + STEP, v + STEP], [u, v + STEP]];
                    draw.sprite_quad(sprite, quad, uv, None);
                }
                top = bottom;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_points_at_each_wall_in_order_and_wraps() {
        for i in 0..=4 {
            let camera = Camera::new([480., 270.], i * 45_000);
            let face = i as usize % 4;
            let [x, y] = camera.project(face, 0., 10_f32.to_radians().tan()).unwrap();
            assert!((x - 240.).abs() < 0.001 && (y - 135.).abs() < 0.001);
            assert!(camera.project((face + 2) % 4, 0., 0.).is_none());
            for v in [-1., 0., 1.] {
                assert_eq!(
                    camera.project(face, 1., v),
                    camera.project((face + 1) % 4, -1., v)
                );
            }
        }
    }

    #[derive(Default)]
    struct Projection(Vec<[Point; 4]>);

    impl DrawContext for Projection {
        fn sprite_quad(
            &mut self,
            _: &str,
            corners: [Point; 4],
            uv: [Point; 4],
            _: Option<u32>,
        ) -> bool {
            assert!(uv.iter().flatten().all(|n| (0.0..=1.0).contains(n)));
            assert!(corners.iter().flatten().all(|n| n.is_finite()));
            self.0.push(corners);
            true
        }
    }

    fn covers(quad: &[Point; 4], x: f32, y: f32) -> bool {
        (0..4).all(|i| {
            let [ax, ay] = quad[i];
            let [bx, by] = quad[(i + 1) % 4];
            (bx - ax) * (y - ay) - (by - ay) * (x - ax) >= -0.001
        })
    }

    #[test]
    fn projection_covers_the_screen_through_turns_and_seams() {
        for [w, h] in [[480., 270.], [240., 360.], [960., 270.], [1920., 270.]] {
            for time in [0, 9_500, 22_500, 44_999, 67_500, 110_000, 157_500] {
                let mut projection = Projection::default();
                Camera::new([w, h], time).render(&mut projection);
                assert!(projection.0.len() < 768);
                for x in [0., w * 0.25, w * 0.5, w * 0.75, w] {
                    for y in [0., h * 0.25, h * 0.5, h * 0.75, h] {
                        assert!(
                            projection.0.iter().any(|q| covers(q, x, y)),
                            "gap at {x},{y} on {w}×{h} at {time} ms"
                        );
                    }
                }
            }
        }
    }
}
