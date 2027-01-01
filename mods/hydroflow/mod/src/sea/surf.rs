//! When a wave breaks on the shore. `surf.wgsl` in Skyreach draws the same ones from the same numbers, so spray and sound
//! belong to the crest that everybody sees.
use super::coast::{MARK, SECOND};
use super::waves::State;

/// Waves in a day of the game and seconds between two of them.
const DAY: f64 = 150.;
const GAP: f64 = 8.;
/// Waves from one large one to the next.
const SET: f64 = 6.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Breaker {
    /// Seconds since the crest went by.
    pub after: f32,
    /// Seconds it needed from here to the land.
    pub time: f32,
    /// Blocks from trough to crest.
    pub high: f32,
    /// From 0 to 1: how much of it has turned into foam.
    pub broken: f32,
}

fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The last wave that passed the middle of a column, `word` being what `Chart` says of it.
pub fn breaker(word: u32, x: i32, z: i32, ticks: f64, State(state): State) -> Option<Breaker> {
    if word < MARK {
        return None;
    }
    let byte = |shift: u32| (word >> shift & 255) as f32;
    let (time, depth, open) = (byte(0) / SECOND, byte(8) / 10., byte(16) / 255.);
    let (x, z) = (f64::from(x) + 0.5, f64::from(z) + 0.5);
    let ahead = 0.16 * (0.047 * x + 0.031 * z).sin() + 0.13 * (-0.036 * x + 0.059 * z + 1.7).sin();
    let turns = DAY * (ticks / 24000.).rem_euclid(1.) + f64::from(time) / GAP - 0.004 * (0.8944272 * x + 0.4472136 * z) + ahead;
    let number = turns.floor().rem_euclid(DAY);
    let lot = (number * 0.618034).fract() as f32;
    let group = 0.62 + 0.38 * (std::f64::consts::TAU * number / SET).cos() as f32;
    let along = 0.5 + 0.17 * ((0.19 * x + 0.11 * z + 2.4 * number).sin() + (-0.07 * x + 0.23 * z + 3.9 * number).sin()) as f32;
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let high = mix(0.32, 1.35, state) * mix(group, 1., 0.45 * state) * mix(0.75, 1.2, lot) * open.sqrt();
    let speed = (9.81 * depth.max(0.5)).sqrt();
    let breaks = 1. - ease(0.55, 1.1, (depth / (0.7 + 2.7 * high)).min(time * speed / (1.6 + 4. * high)));
    let broken = breaks * ease(0.44, 0.62, along + 0.55 * state) * ease(0.05, 0.3, open);
    Some(Breaker { after: (turns.rem_euclid(1.) * GAP) as f32, time, high, broken })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(time: f32, depth: f32, open: f32) -> u32 {
        MARK | ((open * 255.) as u32) << 16 | ((depth * 10.) as u32) << 8 | (time * SECOND) as u32
    }

    fn day(word: u32, state: f32) -> Vec<Breaker> {
        (0..24000).filter_map(|t| breaker(word, 40, -7, f64::from(t), State(state))).collect()
    }

    #[test]
    fn a_wave_comes_every_eight_seconds_and_reaches_the_land_last() {
        let near = day(word(0.5, 1., 1.), 1.);
        assert_eq!(near.iter().filter(|wave| wave.after < 0.05).count(), 150);
        // What passes a second further out arrives here a second later.
        let (out, land) = (word(2., 3., 1.), word(1., 1.5, 1.));
        for t in (0..24000).step_by(77) {
            let [a, b] = [(out, t), (land, t + 20)].map(|(word, t)| breaker(word, 40, -7, f64::from(t), State(1.)).unwrap().after);
            assert!((a - b).abs() < 0.01 || (a - b).abs() > 7.9, "{a} {b}");
        }
    }

    #[test]
    fn a_storm_breaks_everywhere_and_a_calm_sea_in_places() {
        let share = |state| {
            let waves = day(word(0.3, 1., 1.), state);
            waves.iter().filter(|wave| wave.broken > 0.5).count() as f32 / waves.len() as f32
        };
        assert!((0.2..0.8).contains(&share(0.)), "{}", share(0.));
        assert!(share(1.) > 0.98, "{}", share(1.));
        assert!(day(word(3., 9., 1.), 0.).iter().all(|wave| wave.broken == 0.), "deep water");
        assert!(breaker(0x3e00_1122, 0, 0, 5., State(1.)).is_none(), "a river is no coast");
    }

    /// Both copies write their numbers the same way, so each of them has to be found in the other.
    #[test]
    fn skyreach_draws_the_same_surf() {
        let pack = include_str!("../../../../skyreach/shaders/pack/surf.wgsl");
        for line in [
            "const SURF_DAY = 150.0;",
            "const SURF_GAP = 8.0;",
            "const SURF_SET = 6.0;",
            "0.16 * sin(dot(p, vec2<f32>(0.047, 0.031))) + 0.13 * sin(dot(p, vec2<f32>(-0.036, 0.059)) + 1.7)",
            "time / SURF_GAP - 0.004 * dot(p, WAVE_WIND) + ahead",
            "fract(number * 0.618034)",
            "0.62 + 0.38 * cos(2.0 * PI * number / SURF_SET)",
            "0.5 + 0.17 * (sin(dot(p, vec2<f32>(0.19, 0.11)) + 2.4 * number) + sin(dot(p, vec2<f32>(-0.07, 0.23)) + 3.9 * number))",
            "mix(0.32, 1.35, state) * mix(group, 1.0, 0.45 * state) * mix(0.75, 1.2, lot) * sqrt(open)",
            "smoothstep(0.55, 1.1, min(depth / (0.7 + 2.7 * high), time * speed / (1.6 + 4.0 * high)))",
            "smoothstep(0.44, 0.62, along + 0.55 * state)",
            "smoothstep(0.05, 0.3, open)",
        ] {
            assert!(pack.contains(line), "{line}");
        }
    }
}
