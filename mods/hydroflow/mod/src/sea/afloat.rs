//! Swimmers. The engine tests them against blocks of water, which stand still, so their tick runs as if the sea were flat
//! and the wave is added back afterwards. What drifts on the water stays flat for the game and is only drawn on the wave.
use super::REST;

/// How much of the wave is felt at a height above the surface. Deep water and the air high above it do not move.
fn share(above: f64) -> f64 {
    let t = if above > 0. { (above - 1.5) / 9. } else { (-above - 1.) / 9. }.clamp(0., 1.);
    1. - t * t * (3. - 2. * t)
}

/// Where a body at `y` would be with a flat sea, `wave` being the height of the surface above rest.
pub fn lower(y: f64, wave: f64) -> f64 {
    y - wave * share(y - REST - wave)
}

/// The other way round.
pub fn lift(flat: f64, wave: f64) -> f64 {
    let (mut low, mut high) = (flat + wave.min(0.), flat + wave.max(0.));
    for _ in 0..40 {
        let y = 0.5 * (low + high);
        if lower(y, wave) < flat { low = y } else { high = y }
    }
    0.5 * (low + high)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_comes_back_to_where_it_was() {
        for wave in [-3.5, -1., 0., 0.4, 2., 4.5] {
            for i in 0..400 {
                let y = 45. + i as f64 * 0.1;
                assert!((lift(lower(y, wave), wave) - y).abs() < 1e-6, "{y} {wave}");
            }
        }
    }

    #[test]
    fn a_swimmer_keeps_the_same_depth_on_every_wave() {
        for wave in [-3., 0., 3.] {
            assert!((lower(REST + wave - 0.4, wave) - (REST - 0.4)).abs() < 1e-9);
        }
        assert_eq!(lower(45., 3.), 45.);
        assert_eq!(lower(80., 3.), 80.);
    }
}
