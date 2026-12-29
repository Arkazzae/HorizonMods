//! Tells the shaders where the nearest sun prism under an open sky stands. At noon it throws a rainbow around itself.

use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
};

/// Blocks from the eye. The shaders see the blocks this far around the camera.
const REACH: f64 = 60.;

type Found = HashMap<[i32; 3], Vec<[i32; 3]>>;

/// The prisms of every section whose mesh was built.
fn sections() -> MutexGuard<'static, Found> {
    static SECTIONS: LazyLock<Mutex<Found>> = LazyLock::new(Default::default);
    SECTIONS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn found(section: [i32; 3], prisms: Vec<[i32; 3]>) {
    if prisms.is_empty() {
        sections().remove(&section);
    } else {
        sections().insert(section, prisms);
    }
}

pub fn forget() {
    sections().clear();
}

/// The place of the prism for the shaders, 0 without one. `shines` asks the world whether a place still holds a prism and
/// whether the sky is above it.
pub fn word(eye: [f64; 3], shines: impl Fn([i32; 3]) -> bool) -> f32 {
    nearest(sections().values().flatten(), eye, shines).map_or(0., pack)
}

fn nearest<'a>(
    prisms: impl Iterator<Item = &'a [i32; 3]>,
    eye: [f64; 3],
    shines: impl Fn([i32; 3]) -> bool,
) -> Option<[i32; 3]> {
    let far = |at: &[i32; 3]| -> f64 {
        (0..3)
            .map(|i| (f64::from(at[i]) + 0.5 - eye[i]).powi(2))
            .sum()
    };
    prisms
        .filter(|at| far(at) < REACH * REACH && shines(**at))
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .copied()
}

/// The place modulo 256, a byte for each axis, plus one. An `f32` holds that exactly, and the shader knows which of the
/// places is meant, because it is the one near the camera.
fn pack(at: [i32; 3]) -> f32 {
    let [x, y, z] = at.map(|n| n.rem_euclid(256) as u32);
    ((x | y << 8 | z << 16) + 1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_float_carries_the_place_exactly() {
        for at in [
            [0, 0, 0],
            [-240, 10, -234],
            [255, 319, 255],
            [-1, -64, -1],
            [29_999_999, 5, -29_999_999],
        ] {
            let word = pack(at);
            let bits = word as u32 - 1;
            assert_eq!(bits + 1, word as u32);
            let back = [bits & 255, bits >> 8 & 255, bits >> 16];
            assert_eq!(back.map(|n| n as i32), at.map(|n| n.rem_euclid(256)));
        }
    }

    #[test]
    fn only_the_nearest_prism_in_the_sun_counts() {
        found([0, 0, 0], vec![[0, 0, 0], [10, 0, 0]]);
        found([16, 0, 0], vec![[20, 0, 0]]);
        found([496, 0, 0], vec![[500, 0, 0]]);
        let eye = [11., 0., 0.];
        assert_eq!(word(eye, |_| true), pack([10, 0, 0]));
        assert_eq!(word(eye, |at| at[0] != 10), pack([20, 0, 0]));
        assert_eq!(word([300., 0., 0.], |_| true), 0.);
        // The section was built again without its prisms.
        found([0, 0, 0], Vec::new());
        assert_eq!(word(eye, |_| true), pack([20, 0, 0]));
        forget();
        assert_eq!(word(eye, |_| true), 0.);
    }
}
