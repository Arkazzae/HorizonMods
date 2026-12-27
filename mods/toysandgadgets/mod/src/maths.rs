//! Vectors and curves in `f64`: at the edge of the map an `f32` is too coarse for a path that must repeat exactly.

use std::f64::consts::{PI, TAU};

pub type Vec3 = [f64; 3];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn length(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

/// Unit vector, or zero for a zero vector.
pub fn unit(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 1e-9 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}

pub fn finite(a: Vec3) -> bool {
    a.iter().all(|v| v.is_finite())
}

/// The same angle between -π and π.
pub fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// Part of the way to a target covered in `dt`, when `lag` is the time constant.
pub fn settle(dt: f64, lag: f64) -> f64 {
    1.0 - (-dt / lag).exp()
}

/// The look as a unit vector. Pitch grows downwards, as in the game.
pub fn direction(heading: f64, pitch: f64) -> Vec3 {
    [
        heading.sin() * pitch.cos(),
        -pitch.sin(),
        heading.cos() * pitch.cos(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_wrap_to_the_short_way() {
        assert!((wrap(3.0 * PI / 2.0) + PI / 2.0).abs() < 1e-12);
        assert!((wrap(-3.0 * PI / 2.0) - PI / 2.0).abs() < 1e-12);
        assert_eq!(wrap(0.25), 0.25);
    }
}
