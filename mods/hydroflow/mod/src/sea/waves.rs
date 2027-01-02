//! The long waves. Skyreach draws them from the same table in `waves.wgsl`; the test below compares the two.

/// Each wave fits a whole number of times into a square of this many blocks and into a day of the game, so neither the
/// clock nor distance from the origin ever makes it jump.
const TILE: f64 = 2048.;
const DAY: f64 = 24000.;

/// Waves along x and z in a tile, waves in a day, where each begins, and how high it is on a calm day, in rain, in a
/// storm and on a pond. Lengths run from 84 blocks down to 7, at the speed real waves have in deep water. The heights
/// follow the spectrum of a growing sea (JONSWAP; Hasselmann and others, 1973). No crest reaches from shore to shore: waves
/// come in groups a few crests wide and long, which run half as fast. The last numbers place these like the waves: along x
/// and z, in a day, and where they begin.
const WAVES: [([i32; 3], f32, [f32; 4], [i32; 3], f32); 12] = [
    ([24, 7, 166], 0.000, [0.000, 0.010, 0.472, 0.000], [2, 5, 11], 1.1),
    ([22, 21, 183], 2.400, [0.000, 0.037, 0.716, 0.000], [8, -1, 15], 3.9),
    ([37, 2, 202], 4.800, [0.000, 0.080, 0.621, 0.000], [5, 8, 15], 0.4),
    ([27, 36, 222], 0.917, [0.001, 0.125, 0.480, 0.000], [11, -3, 10], 5.2),
    ([49, 28, 249], 3.317, [0.005, 0.194, 0.419, 0.000], [3, 17, 24], 2.6),
    ([47, 51, 276], 5.717, [0.016, 0.229, 0.362, 0.000], [15, -7, 10], 4.4),
    ([65, 58, 309], 1.834, [0.030, 0.166, 0.302, 0.000], [-4, 17, 15], 1.9),
    ([87, 65, 345], 4.234, [0.048, 0.140, 0.247, 0.004], [25, -11, 21], 0.0),
    ([126, 57, 390], 0.351, [0.070, 0.120, 0.199, 0.012], [6, 30, 25], 3.3),
    ([176, -21, 441], 2.751, [0.053, 0.099, 0.158, 0.014], [19, -33, 28], 5.8),
    ([218, 58, 498], 5.151, [0.043, 0.080, 0.125, 0.012], [25, 63, 45], 2.2),
    ([283, 36, 560], 1.268, [0.037, 0.064, 0.099, 0.010], [27, -62, 19], 4.9),
];

/// How much higher a wave is in the middle of a group, what keeps the sea as rough as without groups, and how far its crest
/// runs ahead there.
const GROUPED: f32 = 0.85;
const EVENED: f32 = 0.857;
const CURVED: f32 = 0.9;

/// Twelve waves alone repeat, and from a hill the sea looks like a grate. So all of it is bent a little, as by currents:
/// four wide swings along x and z in a tile, where they begin and how many blocks they move a place. Two go along x, two
/// along z.
const BENDS: [(i32, i32, f32, f32); 4] = [(3, 5, 0.3, 11.18), (-7, 6, 1.9, 7.07), (5, -4, 4.0, 10.18), (6, 9, 2.7, 6.03)];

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
    let (mut bent, mut turn) = ([x, z], [[0f32; 2]; 2]);
    for (i, (m, n, start, far)) in BENDS.into_iter().enumerate() {
        let swing = (((f64::from(m) * x + f64::from(n) * z) / TILE).rem_euclid(1.) * TAU) as f32 + start;
        bent[i / 2] += f64::from(far * swing.sin());
        for (turn, way) in turn[i / 2].iter_mut().zip([m, n]) {
            *turn += far * swing.cos() * way as f32 * (TAU / TILE) as f32;
        }
    }
    let [x, z] = bent;
    let phase = |[m, n, day]: [i32; 3], start: f32| {
        let turns = (f64::from(m) * x + f64::from(n) * z) / TILE - f64::from(day) * ticks / DAY;
        (turns.rem_euclid(1.) * TAU) as f32 + start
    };
    for (way, start, [calm, rain, storm, pond], crowd, begin) in WAVES {
        let weather = if state.0 < 0.5 { calm + (rain - calm) * state.0 * 2. } else { rain + (storm - rain) * (state.0 * 2. - 1.) };
        let most = (pond + (weather - pond) * open) * EVENED;
        if most <= 0. {
            continue;
        }
        let group = phase(crowd, begin);
        let phase = phase(way, start) + CURVED * group.cos();
        let high = most * (1. + GROUPED * group.sin());
        // Real waves have narrow crests and wide troughs, so each one is exp(sin), scaled to the slope of a plain sine.
        let bump = (phase.sin() - 1.).exp() * 2.155;
        let along = high * bump * phase.cos();
        let swelling = most * GROUPED * group.cos() * (bump - 1.0037) - CURVED * group.sin() * along;
        sum.height += high * (bump - 1.0037);
        for (sum, axis) in sum.slope.iter_mut().zip(0..) {
            *sum += (along * way[axis] as f32 + swelling * crowd[axis] as f32) * (TAU / TILE) as f32;
        }
        sum.rise -= (along * way[2] as f32 + swelling * crowd[2] as f32) * (TAU / DAY) as f32;
    }
    // The bend turns the slopes as well.
    let [a, b] = sum.slope;
    sum.slope = [a + turn[0][0] * a + turn[1][0] * b, b + turn[0][1] * a + turn[1][1] * b];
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
            .map(|&(way, start, high, crowd, begin)| {
                let all = |way: [i32; 3], start| way.map(|n| n as f32).into_iter().chain([start]);
                all(way, start).chain(high).chain(all(crowd, begin)).collect()
            })
            .collect();
        assert_eq!(rows, own);
        for (name, value) in [("GROUPED", GROUPED), ("EVENED", EVENED), ("CURVED", CURVED)] {
            assert!(pack.contains(&format!("const {name}: f32 = {value};")), "{name}");
        }
        let bends = |name: &str, of: fn((i32, i32, f32, f32)) -> f32| {
            let row = pack.lines().find_map(|line| line.strip_prefix(&format!("const BEND_{name} = vec4<f32>("))).unwrap();
            let theirs: Vec<f32> = row.trim_end_matches(");").split(", ").map(|n| n.parse().unwrap()).collect();
            assert_eq!(theirs, BENDS.map(of), "{name}");
        };
        bends("X", |b| b.0 as f32);
        bends("Z", |b| b.1 as f32);
        bends("START", |b| b.2);
        bends("FAR", |b| b.3);
    }
}
