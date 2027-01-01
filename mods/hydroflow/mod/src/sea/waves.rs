//! The long waves. Skyreach draws them from the same table in `waves.wgsl`; the test below compares the two.

/// Each wave fits a whole number of times into a square of this many blocks and into a day of the game, so neither the
/// clock nor distance from the origin ever makes it jump.
const TILE: f64 = 2048.;
const DAY: f64 = 24000.;

/// Waves along x and z in a tile, waves in a day, where each begins, and how high it is on a calm day, in rain, in a
/// storm and on a pond. Lengths run from 84 blocks down to 7, at the speed real waves have in deep water. The heights
/// follow the spectrum of a growing sea (JONSWAP; Hasselmann and others, 1973).
const WAVES: [(i32, i32, i32, f32, [f32; 4]); 12] = [
    (17, 18, 165, 0.000, [0.000, 0.010, 0.472, 0.000]),
    (26, 16, 183, 2.400, [0.000, 0.037, 0.716, 0.000]),
    (37, -1, 202, 4.800, [0.000, 0.080, 0.621, 0.000]),
    (21, 40, 223, 0.917, [0.001, 0.125, 0.480, 0.000]),
    (56, -4, 248, 3.317, [0.005, 0.194, 0.419, 0.000]),
    (61, 33, 276, 5.717, [0.016, 0.229, 0.362, 0.000]),
    (49, 72, 309, 1.834, [0.030, 0.166, 0.302, 0.000]),
    (104, -33, 346, 4.234, [0.048, 0.140, 0.247, 0.004]),
    (63, 123, 390, 0.351, [0.070, 0.120, 0.199, 0.012]),
    (169, 53, 441, 2.751, [0.053, 0.099, 0.158, 0.014]),
    (225, 16, 498, 5.151, [0.043, 0.080, 0.125, 0.012]),
    (102, 266, 559, 1.268, [0.037, 0.064, 0.099, 0.010]),
];

/// How rough the sea is: 0 on a calm day, 0.5 after long rain, 1 in a full storm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State(pub f32);

impl State {
    /// What the sea comes to if the weather stays as it is.
    pub fn of(rain: f32, thunder: f32) -> Self {
        Self(0.5 * rain.clamp(0., 1.) + 0.5 * thunder.clamp(0., 1.).min(rain))
    }

    /// What a cyclone makes of the sea at some distance from its middle, measured in its radius. Its swell runs ahead of the
    /// wind, and in the eye the wind drops but the sea does not.
    pub fn under_cyclone(away: f64) -> Self {
        let t = ((away as f32 - 0.25) / 1.35).clamp(0., 1.);
        Self(1. - t * t * (3. - 2. * t))
    }

    pub fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }

    /// One tick on. Wind raises a sea within about a minute, and it takes twice as long to settle.
    pub fn follow(&mut self, goal: Self) {
        let gap = goal.0 - self.0;
        self.0 += gap * if gap > 0. { 1. / 700. } else { 1. / 1400. };
        if gap.abs() < 1e-3 {
            self.0 = goal.0;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swell {
    pub height: f32,
    pub slope: [f32; 2],
    /// Blocks the surface rises in a tick.
    pub rise: f32,
}

/// The surface at a place, `open` being 0 on a pond and 1 on the high sea.
pub fn swell(x: f64, z: f64, ticks: f64, state: State, open: f32) -> Swell {
    use std::f64::consts::TAU;
    let mut sum = Swell::default();
    for (m, n, day, start, [calm, rain, storm, pond]) in WAVES {
        let weather = if state.0 < 0.5 { calm + (rain - calm) * state.0 * 2. } else { rain + (storm - rain) * (state.0 * 2. - 1.) };
        let high = pond + (weather - pond) * open;
        if high <= 0. {
            continue;
        }
        let turns = (f64::from(m) * x + f64::from(n) * z) / TILE - f64::from(day) * ticks / DAY;
        let phase = (turns.rem_euclid(1.) * TAU) as f32 + start;
        // Real waves have narrow crests and wide troughs, so each one is exp(sin), scaled to the slope of a plain sine.
        let bump = (phase.sin() - 1.).exp() * 2.155;
        let along = high * bump * phase.cos();
        sum.height += high * (bump - 1.0037);
        sum.slope[0] += along * m as f32 * (TAU / TILE) as f32;
        sum.slope[1] += along * n as f32 * (TAU / TILE) as f32;
        sum.rise -= along * day as f32 * (TAU / DAY) as f32;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heights(state: f32, open: f32) -> Vec<f32> {
        let mut all: Vec<f32> = (0..20000)
            .map(|i| {
                let i = f64::from(i);
                swell(i * 7.3, i * 3.9, i * 1.7, State(state), open).height
            })
            .collect();
        all.sort_by(f32::total_cmp);
        all
    }

    fn significant(h: &[f32]) -> f32 {
        4. * (h.iter().map(|h| h * h).sum::<f32>() / h.len() as f32).sqrt()
    }

    #[test]
    fn a_storm_towers_over_a_calm_sea() {
        let [calm, rain, storm, pond] = [(0., 1.), (0.5, 1.), (1., 1.), (1., 0.)].map(|(s, o)| significant(&heights(s, o)));
        assert!((0.2..0.5).contains(&calm), "{calm}");
        assert!((0.9..1.5).contains(&rain), "{rain}");
        assert!((3.0..4.5).contains(&storm), "{storm}");
        assert!(pond < 0.1, "{pond}");
        // The mean level stays, or the sea would flood its shores.
        let all = heights(1., 1.);
        assert!((all.iter().sum::<f32>() / all.len() as f32).abs() < 0.05);
    }

    #[test]
    fn nothing_jumps_at_midnight_or_far_from_the_origin() {
        let here = swell(100., 50., 23999.9999, State(1.), 1.);
        for other in [swell(100., 50., 24000.0001, State(1.), 1.), swell(100. + 2048. * 9000., 50., -1e-4, State(1.), 1.)] {
            assert!((here.height - other.height).abs() < 1e-3);
        }
    }

    #[test]
    fn slope_and_rise_match_the_height() {
        for i in 0..200 {
            let (x, z, t) = (f64::from(i) * 31.7, f64::from(i) * 13.1, f64::from(i) * 91.3);
            let at = |x, z, t| swell(x, z, t, State(0.9), 0.8);
            let (here, d) = (at(x, z, t), 0.01);
            assert!(((at(x + d, z, t).height - here.height) / d as f32 - here.slope[0]).abs() < 0.02);
            assert!(((at(x, z + d, t).height - here.height) / d as f32 - here.slope[1]).abs() < 0.02);
            assert!(((at(x, z, t + d).height - here.height) / d as f32 - here.rise).abs() < 0.02);
        }
    }

    #[test]
    fn a_cyclone_sends_its_swell_ahead_and_keeps_the_sea_high_in_its_eye() {
        let at = |away| State::under_cyclone(away).0;
        assert_eq!((at(0.), at(0.2), at(1.6), at(9.)), (1., 1., 0., 0.));
        assert!((0..40).all(|i| at(f64::from(i) * 0.05) >= at(f64::from(i + 1) * 0.05)));
        // Where the wind and the rain begin the sea is up already.
        assert!((0.3..0.6).contains(&at(1.)), "{}", at(1.));
        // It crosses a place at 3.5 blocks a second with a radius of 760. Nothing jumps when it sets out or is forgotten.
        let mut sea = State::default();
        let mut eye = 1f32;
        for tick in 0..12000 {
            let away = f64::from(tick - 4686).abs() * 0.175 / 760.;
            let before = sea.0;
            sea.follow(if away < 1.08 { State::under_cyclone(away) } else { State::default() });
            assert!((sea.0 - before).abs() < 0.002);
            if away < 0.1 {
                eye = eye.min(sea.0);
            }
        }
        assert!(eye > 0.9, "{eye}");
        assert!(sea.0 < 0.2, "{}", sea.0);
    }

    #[test]
    fn the_sea_follows_the_weather_slowly() {
        let mut sea = State::default();
        let storm = State::of(1., 1.);
        (0..100).for_each(|_| sea.follow(storm));
        assert!(sea.0 < 0.2);
        (0..4000).for_each(|_| sea.follow(storm));
        assert!(sea.0 > 0.95);
        (0..12000).for_each(|_| sea.follow(State::of(0., 0.)));
        assert_eq!(sea, State(0.));
    }

    #[test]
    fn skyreach_draws_the_same_waves() {
        let pack = include_str!("../../../../skyreach/shaders/pack/waves.wgsl");
        let rows: Vec<Vec<f32>> = pack
            .lines()
            .filter_map(|line| line.trim().strip_prefix("LongWave("))
            .map(|row| row.replace("vec4<f32>", "").split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-').filter_map(|n| n.parse().ok()).collect())
            .collect();
        let own: Vec<Vec<f32>> = WAVES
            .iter()
            .map(|&(m, n, day, start, high)| [m as f32, n as f32, day as f32, start].into_iter().chain(high).collect())
            .collect();
        assert_eq!(rows, own);
    }
}
