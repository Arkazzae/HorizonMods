//! Vectors, turns and springs shared by the camera, the hands and the body.
pub type V3 = [f32; 3];
pub const X: V3 = [1., 0., 0.];
pub const Y: V3 = [0., 1., 0.];
pub const Z: V3 = [0., 0., 1.];
pub const ZERO: V3 = [0.; 3];

pub fn add(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] + b[i])
}
pub fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn times(a: V3, k: f32) -> V3 {
    a.map(|v| v * k)
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}
/// `a` at length one, or `other` when it has no direction.
pub fn unit(a: V3, other: V3) -> V3 {
    let n = length(a);
    if n > 1e-4 { times(a, 1. / n) } else { other }
}
/// `a` without its part along the unit vector `n`.
pub fn across(a: V3, n: V3) -> V3 {
    sub(a, times(n, dot(a, n)))
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn mix(a: V3, b: V3, t: f32) -> V3 {
    std::array::from_fn(|i| lerp(a[i], b[i], t))
}
/// Zero before `from`, one after `to` and smooth between them.
pub fn ease(t: f32, from: f32, to: f32) -> f32 {
    let u = ((t - from) / (to - from)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
/// The shorter way from `yaw` to `target`, in degrees.
pub fn delta(target: f32, yaw: f32) -> f32 {
    (target - yaw + 180.).rem_euclid(360.) - 180.
}

/// A rotation, as the unit quaternion x, y, z, w.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn([f32; 4]);

impl Turn {
    pub const NONE: Turn = Turn([0., 0., 0., 1.]);

    /// `angle` radians about the unit vector `axis`.
    pub fn about(axis: V3, angle: f32) -> Self {
        let (s, c) = (angle * 0.5).sin_cos();
        Self([axis[0] * s, axis[1] * s, axis[2] * s, c])
    }
    /// A model's display rotation: degrees about x, then y, then z of the turned item.
    pub fn display([x, y, z]: V3) -> Self {
        Self::about(X, x.to_radians())
            .then(Self::about(Y, y.to_radians()))
            .then(Self::about(Z, z.to_radians()))
    }
    /// The turn that takes x, y and z to three unit vectors at right angles.
    pub fn onto(x: V3, y: V3, z: V3) -> Self {
        let trace = x[0] + y[1] + z[2];
        let q = if trace > 0. {
            let s = (trace + 1.).sqrt() * 2.;
            [
                (y[2] - z[1]) / s,
                (z[0] - x[2]) / s,
                (x[1] - y[0]) / s,
                s * 0.25,
            ]
        } else if x[0] > y[1] && x[0] > z[2] {
            let s = (1. + x[0] - y[1] - z[2]).sqrt() * 2.;
            [
                s * 0.25,
                (y[0] + x[1]) / s,
                (z[0] + x[2]) / s,
                (y[2] - z[1]) / s,
            ]
        } else if y[1] > z[2] {
            let s = (1. + y[1] - x[0] - z[2]).sqrt() * 2.;
            [
                (y[0] + x[1]) / s,
                s * 0.25,
                (z[1] + y[2]) / s,
                (z[0] - x[2]) / s,
            ]
        } else {
            let s = (1. + z[2] - x[0] - y[1]).sqrt() * 2.;
            [
                (z[0] + x[2]) / s,
                (z[1] + y[2]) / s,
                s * 0.25,
                (x[1] - y[0]) / s,
            ]
        };
        Self(q).normal()
    }
    /// The frame of something long: x along `tip`, y towards `edge` as far as that is possible.
    pub fn frame(tip: V3, edge: V3) -> Self {
        let tip = unit(tip, Y);
        let spare = if tip[1].abs() < 0.9 { Y } else { X };
        let edge = unit(across(edge, tip), unit(across(spare, tip), Z));
        Self::onto(tip, edge, cross(tip, edge))
    }
    /// The smallest turn from the unit vector `a` to `b`.
    pub fn between(a: V3, b: V3) -> Self {
        let c = dot(a, b);
        if c < -0.9999 {
            let spare = if a[0].abs() < 0.9 { X } else { Y };
            return Self::about(unit(cross(a, spare), Y), std::f32::consts::PI);
        }
        let [x, y, z] = cross(a, b);
        Self([x, y, z, 1. + c]).normal()
    }
    fn normal(self) -> Self {
        let n = self.0.iter().map(|v| v * v).sum::<f32>().sqrt();
        Self(self.0.map(|v| v / n))
    }
    /// `first`, followed by this turn.
    pub fn then(self, first: Self) -> Self {
        let [ax, ay, az, aw] = self.0;
        let [bx, by, bz, bw] = first.0;
        Self([
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ])
    }
    pub fn back(self) -> Self {
        let [x, y, z, w] = self.0;
        Self([-x, -y, -z, w])
    }
    pub fn apply(self, v: V3) -> V3 {
        let [x, y, z, w] = self.0;
        let q = [x, y, z];
        let t = times(cross(q, v), 2.);
        add(add(v, times(t, w)), cross(q, t))
    }
    pub fn mix(self, other: Self, t: f32) -> Self {
        let near: f32 = (0..4).map(|i| self.0[i] * other.0[i]).sum();
        let sign = if near < 0. { -1. } else { 1. };
        Self(std::array::from_fn(|i| {
            lerp(self.0[i], other.0[i] * sign, t)
        }))
        .normal()
    }
    /// The axis and the angle in radians, 0 to pi.
    pub fn axis(self) -> (V3, f32) {
        let [x, y, z, w] = if self.0[3] < 0. {
            self.0.map(|v| -v)
        } else {
            self.0
        };
        let s = length([x, y, z]);
        (unit([x, y, z], Y), 2. * s.atan2(w))
    }
    /// The turn as one vector: along its axis, as long as its angle.
    pub fn vector(self) -> V3 {
        let (axis, angle) = self.axis();
        times(axis, angle)
    }
    pub fn from_vector(v: V3) -> Self {
        Self::about(unit(v, Y), length(v))
    }
    /// Angles about x, y and z, applied in that order, as a model part has them.
    pub fn angles(self) -> V3 {
        let (x, y, z) = (self.apply(X), self.apply(Y), self.apply(Z));
        [
            y[2].atan2(z[2]),
            (-x[2]).clamp(-1., 1.).asin(),
            x[1].atan2(x[0]),
        ]
    }
    /// Degrees that give the same turn as a display rotation.
    pub fn display_angles(self) -> V3 {
        let (x, y, z) = (self.apply(X), self.apply(Y), self.apply(Z));
        [
            (-z[1]).atan2(z[2]),
            z[0].clamp(-1., 1.).asin(),
            (-y[0]).atan2(x[0]),
        ]
        .map(f32::to_degrees)
    }
    pub fn part([x, y, z]: V3) -> Self {
        Self::about(Z, z)
            .then(Self::about(Y, y))
            .then(Self::about(X, x))
    }
}

/// A place in space: scaled, turned and then moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: V3,
    pub turn: Turn,
    pub scale: f32,
}
impl Place {
    pub const HERE: Place = Place {
        at: ZERO,
        turn: Turn::NONE,
        scale: 1.,
    };
    pub fn moved(at: V3) -> Self {
        Self { at, ..Self::HERE }
    }
    pub fn turned(turn: Turn) -> Self {
        Self { turn, ..Self::HERE }
    }
    pub fn point(&self, p: V3) -> V3 {
        add(self.at, times(self.turn.apply(p), self.scale))
    }
    /// `inner`, seen from outside this place.
    pub fn with(&self, inner: Self) -> Self {
        Self {
            at: self.point(inner.at),
            turn: self.turn.then(inner.turn),
            scale: self.scale * inner.scale,
        }
    }
    pub fn back(&self) -> Self {
        let turn = self.turn.back();
        Self {
            at: times(turn.apply(self.at), -1. / self.scale),
            turn,
            scale: 1. / self.scale,
        }
    }
}

/// A damped spring, stepped in ticks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub at: f32,
    pub speed: f32,
}
impl Spring {
    pub fn step(&mut self, target: f32, stiffness: f32, damping: f32, mut ticks: f32) {
        while ticks > 0. {
            let dt = ticks.min(0.2);
            self.speed += ((target - self.at) * stiffness - self.speed * damping) * dt;
            self.at += self.speed * dt;
            ticks -= dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: V3, b: V3) -> bool {
        length(sub(a, b)) < 1e-3
    }
    #[test]
    fn angles_rebuild_the_same_turn() {
        for angles in [[0.3, -0.8, 1.2], [-1.4, 0.2, -0.6], [2.1, 1.1, 0.4]] {
            let turn = Turn::part(angles);
            let again = Turn::part(turn.angles());
            for v in [X, Y, Z] {
                assert!(near(turn.apply(v), again.apply(v)));
            }
        }
    }
    #[test]
    fn a_frame_points_the_tip_and_leads_with_the_edge() {
        for (tip, edge) in [
            ([0.2, 0.9, -0.4], [-1., 0.1, 0.]),
            ([0., 0., -1.], [0., -1., 0.]),
            ([-1., 0., 0.], [0., 0., 1.]),
        ] {
            let turn = Turn::frame(tip, edge);
            assert!(near(turn.apply(X), unit(tip, X)));
            assert!(dot(turn.apply(Y), edge) > 0.9 * length(edge));
        }
        assert!(near(
            Turn::between(Y, [0., 0., -1.]).apply(Y),
            [0., 0., -1.]
        ));
        assert!(near(
            Turn::between(Y, [0., -1., 0.]).apply(Y),
            [0., -1., 0.]
        ));
    }
    #[test]
    fn a_place_can_be_undone() {
        let a = Place {
            at: [1., -2., 0.5],
            turn: Turn::part([0.4, 1.1, -0.7]),
            scale: 0.7,
        };
        let b = Place::moved([0.2, 0.3, -1.]).with(Place::turned(Turn::about(Z, 1.)));
        let p = [0.3, -0.6, 0.9];
        assert!(near(a.back().point(a.point(p)), p));
        assert!(near(a.with(b).point(p), a.point(b.point(p))));
    }
    #[test]
    fn a_spring_settles_at_any_frame_rate() {
        for step in [0.1, 0.33, 3.] {
            let mut s = Spring::default();
            let mut t = 0.;
            while t < 60. {
                s.step(1., 0.3, 0.6, step);
                t += step;
            }
            assert!((s.at - 1.).abs() < 0.01);
        }
    }
}
