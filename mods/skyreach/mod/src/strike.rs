//! Horizon submits the visible lightning list after the shader parameters.
//! Deliver the world-space foot once, at the start of the next render frame.
use std::cell::Cell;

thread_local! {
    static STRIKE: Cell<Option<[f32; 4]>> = const { Cell::new(None) };
}

pub fn record(at: [f64; 3], entity: u32, life: i32) {
    let [x, y, z] = at.map(|v| v as f32);
    let path = (entity % 65535 + 1) as f32;
    STRIKE.set(Some([x, y, z, if life == 0 { -path } else { path }]));
}

pub fn forget() {
    STRIKE.set(None);
}

pub fn send(rows: &mut [[f32; 4]; 8]) {
    if let Some(strike) = STRIKE.take() {
        // Keep the last four weather cells in GPU history for this upload.
        // Preserve the local weather, prism and Weatherfront layout marker.
        rows[5] = strike;
        rows[7][2] = -64012.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_strokes_reuse_the_path_and_leave_local_weather_intact() {
        let mut rows = [[0.; 4]; 8];
        rows[6] = [1., 0., 0.1, 0.];
        rows[7] = [0.8, 427., 0., 64010.];
        let at = [-4.5, 0., 20.25];
        record(at, 95, 1);
        send(&mut rows);
        assert_eq!(rows[5], [-4.5, 0., 20.25, 96.]);
        assert_eq!(rows[6], [1., 0., 0.1, 0.]);
        assert_eq!(rows[7], [0.8, 427., -64012., 64010.]);
        record(at, 95, 0);
        send(&mut rows);
        assert_eq!(rows[5][3], -96.);
        let mut clean = [[0.; 4]; 8];
        send(&mut clean);
        assert_eq!(clean, [[0.; 4]; 8]);
        record(at, 95, 1);
        forget();
        send(&mut clean);
        assert_eq!(clean, [[0.; 4]; 8]);
    }
}
