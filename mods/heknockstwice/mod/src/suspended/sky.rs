//! Keep the distant Postman still until the viewer has actually noticed him.
use super::{Point, VALLEY};
use crate::descent;
use mod_api::{Camera, WorldDepth, WorldQuad};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Watcher {
    Absent,
    Waiting,
    Seen,
    Gone,
}

pub(super) struct Sky {
    visit: Option<(i64, i64)>,
    watcher: Watcher,
    pub left: i64,
    pub mesh: Vec<WorldQuad>,
}
impl Sky {
    pub const fn new() -> Self {
        Self {
            visit: None,
            watcher: Watcher::Absent,
            left: descent::FULL,
            mesh: Vec::new(),
        }
    }

    pub fn tick(&mut self, who: u128, end: i64, preview: i64, now: i64) {
        if self.visit != Some((end, preview)) {
            self.visit = Some((end, preview));
            self.watcher = if preview > 0 || descent::giant(who, end) {
                Watcher::Waiting
            } else {
                Watcher::Absent
            };
        }
        let left = (end - now).clamp(0, descent::FULL);
        let moving = self.left <= descent::THREE || left <= descent::THREE;
        if self.mesh.is_empty() || moving && self.left != left {
            self.mesh.clear();
            let drop = f64::from(descent::descent(left));
            for (i, mut p) in super::LOST.into_iter().enumerate() {
                // Keep the figures clear of the tunnel roof and the floating stairs.
                let low = [8., 6., 4.5, 6.5, 5., 7., 6., 9., 8.][i];
                p[1] += (low - p[1]) * drop;
                super::figure(&mut self.mesh, p, i);
            }
            if left <= descent::ONE {
                fracture(&mut self.mesh, f64::from(descent::finale(left)));
            }
        }
        self.left = left;
    }

    pub fn uniforms(&mut self, camera: &Camera) -> [f32; 4] {
        let (sy, cy) = camera.yaw.to_radians().sin_cos();
        let (sp, cp) = camera.pitch.to_radians().sin_cos();
        // Keep this bearing aligned with the face on the sky cylinder.
        let aim = (-sy * cp * -0.75 - sp * 0.49 - cy * cp * 0.45).clamp(-1., 1.);
        self.observe(aim);
        [
            descent::finale(self.left),
            if matches!(self.watcher, Watcher::Waiting | Watcher::Seen) {
                1.
            } else {
                0.
            },
            0.,
            0.,
        ]
    }
    fn observe(&mut self, aim: f32) {
        self.watcher = match self.watcher {
            Watcher::Waiting if aim > 0.86 => Watcher::Seen,
            Watcher::Seen if aim < -0.25 => Watcher::Gone,
            other => other,
        };
    }
}

// Stagger cracks across all four facets, keeping the glowing edges attached
// to the actual block faces. They never write to the level or cross the lane.
fn fracture(out: &mut Vec<WorldQuad>, progress: f64) {
    let [x, y, z] = VALLEY.map(f64::from);
    for side in 0..4 {
        let point = |u: f64, v: f64| -> Point {
            let (dx, dz) = match side {
                0 => (u, 8.52),
                1 => (-u, -8.52),
                2 => (8.52, -u),
                _ => (-8.52, u),
            };
            [x + 0.5 + dx, y + v, z + 0.5 + dz]
        };
        for i in 0..9 {
            let amount = (progress * 11. - i as f64).clamp(0., 2.);
            if amount == 0. {
                break;
            }
            let dir = if i % 2 == 0 { 1. } else { -1. };
            let mut u = 0.;
            let mut v = 30. + ((i * 17 + side * 7) % 27) as f64;
            for (j, dy) in [0.8, -0.25, 1.3, 0.2, 0.85, -0.22, 0.95]
                .into_iter()
                .enumerate()
            {
                let grow = (amount * 4. - j as f64).clamp(0., 1.);
                if grow == 0. {
                    break;
                }
                let w = 0.1 + 0.19 * (1. - j as f64 / 7.);
                let next = u + dir * 0.77 * grow;
                let top = v + dy * grow * if i % 3 == 0 { -1. } else { 1. };
                out.push(WorldQuad::new(
                    [
                        point(u, v + w),
                        point(u, v - w),
                        point(next, top - w),
                        point(next, top + w),
                    ],
                    0xffa93716,
                    WorldDepth::Tested,
                ));
                (u, v) = (next, top);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn must_see_the_face_before_losing_it() {
        let mut sky = Sky::new();
        sky.tick(12, 8000, 1, 1);
        sky.observe(-1.);
        assert!(sky.watcher == Watcher::Waiting);
        sky.observe(0.99);
        sky.observe(-0.9);
        sky.tick(12, 8000, 1, 2);
        sky.observe(1.);
        assert!(sky.watcher == Watcher::Gone);
    }
    #[test]
    fn figures_descend_and_cracks_recede_on_reset() {
        let mut sky = Sky::new();
        sky.tick(1, 8400, 0, 0);
        let start = sky.mesh[0].corners[0][1];
        let count = sky.mesh.len();
        sky.tick(1, 8400, 0, 8150);
        assert!(sky.mesh[0].corners[0][1] < start - 15.);
        assert!(sky.mesh.len() > count);
        sky.tick(1, 17000, 0, 8600);
        assert_eq!(sky.mesh.len(), count);
    }
}
