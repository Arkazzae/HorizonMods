//! A departure is a walk through a fixed plane. Clip in each animated bone's own frame so a horn, a finger
//! or the trailing paper can cross the seam without changing shape or reappearing on the other side.

use mod_api::{Compound, ModelPart, ModelPolygon, ModelVertex, Tag};

use super::{Model, Pose, TICKS_PER_SECOND, nbt};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub start: i64,
    pub original: f32,
    pub heading: f32,
    pub plane_yaw: f32,
    pub center: [f32; 2],
    pub approach: f32,
}

impl Crossing {
    pub(super) fn write(self, data: &mut Compound) {
        data.insert("into_tear".into(), Tag::Long(self.start));
        data.extend(nbt::floats([
            ("facing", self.original),
            ("heading", self.heading),
            ("plane_yaw", self.plane_yaw),
            ("tear_x", self.center[0]),
            ("tear_z", self.center[1]),
            ("approach", self.approach),
        ]));
    }

    pub(super) fn read(data: &Compound) -> Option<Self> {
        let f = |k| nbt::float(data, k).ok();
        Some(Self {
            start: nbt::long(data, "into_tear").ok()?,
            original: f("facing")?,
            heading: f("heading")?,
            plane_yaw: f("plane_yaw")?,
            center: [f("tear_x")?, f("tear_z")?],
            approach: f("approach")?,
        })
    }

    pub(super) fn frame(self, feet: [f64; 3], ticks: f64) -> Frame {
        let [dx, dz] = [
            f64::from(self.center[0]) - feet[0],
            f64::from(self.center[1]) - feet[2],
        ];
        let along = |yaw: f32| {
            let (s, c) = f64::from(yaw).to_radians().sin_cos();
            (dz * c - dx * s) as f32
        };
        let t = (ticks - self.start as f64) as f32 / TICKS_PER_SECOND;
        let turn = (self.heading - self.original + 180.0).rem_euclid(360.0) - 180.0;
        let hips = ease((t + 0.88) / 0.91);
        let yaw = self.original + turn * hips;
        Frame {
            yaw,
            glance: -turn.to_radians() * (ease((t + 1.26) / 0.51) - hips) * 0.56,
            stride: (self.approach - along(self.heading)).max(0.0),
            gap: along(self.plane_yaw),
            angle: (yaw - self.plane_yaw).to_radians(),
            turn_step: (hips * std::f32::consts::PI).sin(),
            weight: ease((t + 0.16) / 0.32),
        }
    }
}

fn ease(t: f32) -> f32 {
    let v = t.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

pub(super) struct Frame {
    pub yaw: f32,
    pub stride: f32,
    pub gap: f32,
    angle: f32,
    glance: f32,
    turn_step: f32,
    pub weight: f32,
}

impl Frame {
    pub fn pose(&self, model: &Model, poses: &mut [Pose]) {
        let bow = ease((1.85 - self.gap) / 1.2);
        if let Some(head) = model.bone("head") {
            poses[head].turn[1] += self.glance;
            poses[head].turn[0] += bow * 0.18;
        }
        if let Some(torso) = model.bone("torso") {
            poses[torso].turn[1] += self.glance * 0.46;
            poses[torso].turn[0] += bow * 0.21;
        }
        // Feel for the slit with the leading hand before dipping the horns through it.
        if model.id == "krampus_sack" {
            let reach = self.weight * ease((2.55 - self.gap) / 0.85);
            if let Some(arm) = model.bone("arm_left") {
                poses[arm].turn[0] -= 1.02 * reach;
                poses[arm].turn[2] -= 0.28 * reach;
            }
            if let Some(elbow) = model.bone("forearm_left") {
                poses[elbow].turn[0] -= 0.42 * reach;
            }
        }
        if let Some(thigh) = model.bone(if self.glance > 0.0 {
            "thigh_left"
        } else {
            "thigh_right"
        }) {
            poses[thigh].turn[0] -= 0.36 * self.turn_step;
        }
    }

    pub fn plane(&self, scale: f32) -> Plane {
        let (s, c) = self.angle.sin_cos();
        Plane {
            normal: [s, 0.0, c],
            distance: self.gap * 16.0 / scale,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Plane {
    normal: [f32; 3],
    distance: f32,
}

impl Plane {
    fn remaining(self, [x, y, z]: [f32; 3]) -> f32 {
        self.distance - (self.normal[0] * x + self.normal[1] * y + self.normal[2] * z)
    }

    // Transpose of the part's Rz * Ry * Rx * scale. The offset is measured in texels.
    fn local(self, part: &ModelPart) -> Self {
        let [x, y, z] = self.normal;
        let (s, c) = part.z_rot.sin_cos();
        let (x, y) = (c * x + s * y, c * y - s * x);
        let (s, c) = part.y_rot.sin_cos();
        let (x, z) = (c * x - s * z, c * z + s * x);
        let (s, c) = part.x_rot.sin_cos();
        let (y, z) = (c * y + s * z, c * z - s * y);
        Self {
            normal: [x * part.x_scale, y * part.y_scale, z * part.z_scale],
            distance: self.remaining([part.x, part.y, part.z]),
        }
    }

    pub fn cut(self, part: &mut ModelPart) {
        if !part.visible {
            return;
        }
        let here = self.local(part);
        for (_, child) in part.children_mut() {
            here.cut(child);
        }
        let mut extra = Vec::new();
        part.polygons.retain_mut(|face| here.clip(face, &mut extra));
        part.polygons.extend(extra);
    }

    fn clip(self, face: &mut ModelPolygon, extra: &mut Vec<ModelPolygon>) -> bool {
        let v = face.vertices;
        let d = v.map(|p| self.remaining(p.pos));
        if d.iter().all(|&x| x >= 0.0) {
            return true;
        }
        if d.iter().all(|&x| x <= 0.0) {
            return false;
        }
        // A quad cut at one corner leaves a pentagon. Horizon accepts quads only.
        let mut out = [v[0]; 5];
        let mut n = 0;
        for i in 0..4 {
            let j = (i + 1) % 4;
            if d[i] >= 0.0 {
                out[n] = v[i];
                n += 1;
            }
            if d[i] * d[j] < 0.0 {
                let t = d[i] / (d[i] - d[j]);
                let mix = |a: f32, b: f32| a + (b - a) * t;
                let pos = [0, 1, 2].map(|k| mix(v[i].pos[k], v[j].pos[k]));
                out[n] = ModelVertex::new(pos, mix(v[i].u, v[j].u), mix(v[i].v, v[j].v));
                n += 1;
            }
        }
        let [a, b, c, d, e] = out;
        if n == 5 {
            extra.push(ModelPolygon::new([a, d, e, e], face.normal));
        }
        face.vertices = [a, b, c, if n == 3 { c } else { d }];
        n >= 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::PartPose;

    #[test]
    fn a_cut_preserves_the_visible_half_and_its_texture() {
        let v = |x, z| ModelVertex::new([x, 0.0, z], x, z);
        let face = ModelPolygon::new([v(0., 0.), v(0., 1.), v(1., 1.), v(1., 0.)], [0., 1., 0.]);
        let mut part = ModelPart::new(vec![face], vec![], PartPose::ZERO);
        part.z = 2.0;
        part.z_scale = 2.0;
        Plane {
            normal: [0., 0., 1.],
            distance: 3.0,
        }
        .cut(&mut part);
        assert_eq!(
            part.polygons[0].vertices,
            [v(0., 0.), v(0., 0.5), v(1., 0.5), v(1., 0.)]
        );
        Plane {
            normal: [0., 0., 1.],
            distance: 1.0,
        }
        .cut(&mut part);
        assert!(part.polygons.is_empty());

        let mut part = ModelPart::new(vec![face], vec![], PartPose::ZERO);
        Plane {
            normal: [1., 0., 1.],
            distance: 1.5,
        }
        .cut(&mut part);
        assert_eq!(part.polygons.len(), 2);
        for vertex in part.polygons.iter().flat_map(|p| p.vertices) {
            assert!(vertex.pos[0] + vertex.pos[2] <= 1.5);
            assert_eq!(vertex.pos, [vertex.u, 0., vertex.v]);
        }
    }

    #[test]
    fn a_rotated_child_crosses_the_same_plane() {
        let mut part = ModelPart::new(vec![], vec![], PartPose::ZERO);
        part.y_rot = std::f32::consts::FRAC_PI_2;
        let plane = Plane {
            normal: [1., 0., 0.],
            distance: 2.0,
        }
        .local(&part);
        assert!((plane.remaining([0., 0., 2.])).abs() < 0.0001);
        assert!(plane.remaining([0., 0., 3.]) < 0.0);
    }
}
