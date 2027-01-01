//! The fronts as Skyreach reads them: eight rows at the end of its `climate` buffer. `native/fronts.rs` uploads them every frame.
use crate::warm::{Warm, devils::Devil, front::{Front, Kind}};
use std::sync::{Mutex, PoisonError};

pub const ROWS: usize = 8;
/// The first of them, `C_FRONTS` in climate_layout.wgsl.
pub const FIRST_ROW: usize = 1152;
pub type Rows = [[f32; 4]; ROWS];

static ROWS_NOW: Mutex<Rows> = Mutex::new([[0.; 4]; ROWS]);

pub fn rows() -> Rows {
    *ROWS_NOW.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn set(rows: Rows) {
    *ROWS_NOW.lock().unwrap_or_else(PoisonError::into_inner) = rows;
}

/// 0: kind of the front (0 is none), way, blocks that it is deep
/// 1: its edge or middle in the world, blocks from the camera to the edge, how much of the land it is made for
/// 2: heat wave, steam, morning fog, eye of a cyclone
/// 3: wind, sand in the air, how red it is
/// 4-7: dust devils: foot in the world, height
pub fn pack(front: Option<Front>, warm: Warm, now: f64, red: f32, whirls: &[(Devil, [f64; 3])]) -> Rows {
    let mut rows = [[0.; 4]; ROWS];
    if let Some(f) = front {
        let kind = match f.kind {
            Kind::Sand => 1.,
            Kind::Downpour => 2.,
            Kind::Cyclone => 3.,
        };
        let [x, z] = f.middle(now);
        rows[0] = [kind, f.way.cos(), f.way.sin(), f.kind.speed() as f32 * f.lasts];
        rows[1] = [x as f32, z as f32, warm.ahead, if f.kind == Kind::Sand { warm.dry } else { 1. }];
    }
    rows[2] = [warm.wave, warm.steam, warm.canopy, warm.eye];
    rows[3] = [warm.wind[0], warm.wind[1], warm.sand, red];
    for (row, (devil, foot)) in rows[4..].iter_mut().zip(whirls) {
        *row = [foot[0] as f32, foot[1] as f32, foot[2] as f32, devil.height() as f32];
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_hold_the_front_and_no_more_whirls_than_fit() {
        let front = Front::new(Kind::Sand, [10., -5.], 0., 0, 100.);
        let warm = Warm { dry: 0.5, sand: 0.25, ahead: 90., ..Warm::default() };
        let devil = Devil { at: [0., 0.], size: 1., force: 1., key: 0 };
        let rows = pack(Some(front), warm, 200., 0., &[(devil, [1., 2., 3.]); 6]);
        assert_eq!(rows[0], [1., 1., 0., 900.]);
        assert_eq!(rows[1], [100., -5., 90., 0.5]);
        assert_eq!(rows[3][2], 0.25);
        assert_eq!(rows[7], [1., 2., 3., 11.]);
        assert_eq!(pack(None, Warm::default(), 0., 0., &[]), [[0.; 4]; ROWS]);
    }
}
