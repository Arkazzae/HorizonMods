//! Dust devils: small whirls that wander over hot sand in calm air. Where they are follows from the clock alone.
use super::{almanac::roll, seconds, smooth};

/// At most one starts in a square of this many blocks, once in so many seconds.
const SQUARE: f64 = 160.;
const TURN: f64 = 75.;
const SHARE: f32 = 0.42;
pub const RADIUS: f64 = 2.4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Devil {
    pub at: [f64; 2],
    /// From 0.6 to 1.4.
    pub size: f32,
    /// It rises and dies down.
    pub force: f32,
    pub key: u32,
}

impl Devil {
    pub fn height(&self) -> f64 {
        11. * f64::from(self.size * self.force)
    }
}

/// How many there are, 0 to 1: none in the morning, in a storm or in the rain.
pub fn busy(heat: f32, wind: f32, rain: f32) -> f32 {
    smooth(0.32, 0.75, heat) * (1. - smooth(0.02, 0.2, wind)) * (1. - smooth(0., 0.3, rain))
}

/// Those that are at most `reach` blocks away.
pub fn near(salt: u32, pos: [f64; 2], game: f64, busy: f32, reach: f64) -> Vec<Devil> {
    let mut found = Vec::new();
    if busy <= 0. {
        return found;
    }
    let time = seconds(game);
    let [cx, cz] = pos.map(|v| (v / SQUARE).floor() as i64);
    for z in cz - 1..=cz + 1 {
        for x in cx - 1..=cx + 1 {
            let square = (x as u32).wrapping_mul(0x1f1f_1f1f) ^ (z as u32).rotate_left(16);
            // Squares take turns, or all whirls of a desert would start at once.
            let shifted = time / TURN + f64::from(roll(salt, square, 1));
            let key = square ^ (shifted.floor() as i64 as u32).wrapping_mul(0x9e37_79b1);
            let dice = |n| roll(salt, key, n);
            // A rising wind wears a whirl out, it does not switch it off.
            let spared = smooth(0., 0.07, SHARE * busy - dice(2));
            if spared <= 0. {
                continue;
            }
            let age = shifted.fract() as f32;
            let way = f64::from(dice(3)) * std::f64::consts::TAU;
            let gone = f64::from(age - 0.5) * TURN * (1.6 + 1.2 * f64::from(dice(4)));
            let sway = f64::from(age * 17. + dice(5) * 6.).sin() * 4.5;
            let start = [x, z].map(|v| (v as f64 + 0.5) * SQUARE);
            let aside = [f64::from(dice(6)) - 0.5, f64::from(dice(7)) - 0.5].map(|v| v * SQUARE * 0.5);
            let at = [
                start[0] + aside[0] + way.cos() * gone - way.sin() * sway,
                start[1] + aside[1] + way.sin() * gone + way.cos() * sway,
            ];
            if (at[0] - pos[0]).hypot(at[1] - pos[1]) <= reach {
                let force = spared * smooth(0., 0.15, age) * (1. - smooth(0.8, 1., age));
                found.push(Devil { at, size: 0.6 + 0.8 * dice(8), force, key });
            }
        }
    }
    found
}

/// The speed that a whirl gives to a thing at an offset from its foot, in blocks a tick.
pub fn swirl(devil: &Devil, [dx, dy, dz]: [f64; 3]) -> Option<[f64; 3]> {
    let wide = RADIUS * f64::from(devil.size);
    let away = dx.hypot(dz);
    if away > wide * 1.5 || !(-1.5..devil.height()).contains(&dy) || devil.force < 0.2 {
        return None;
    }
    let force = f64::from(devil.force) * (1. - (away / (wide * 1.5)).powi(2));
    let [nx, nz] = [dx / away.max(0.2), dz / away.max(0.2)];
    let round = 0.22 * force;
    let pull = 0.09 * force;
    Some([-nz * round - nx * pull, 0.16 * force, nx * round - nz * pull])
}

/// How a whirl stands on the ground: the height of its foot, and how much of it is left off the sand.
#[derive(Clone, Copy)]
pub struct Stand {
    pub foot: f64,
    pub held: f32,
}

impl Stand {
    /// A step of the land or the end of the sand is met in a few ticks, not at once.
    pub fn follow(self, foot: f64, on_sand: bool) -> Self {
        let held = self.held + if on_sand { 0.06 } else { -0.06 };
        Self { foot: self.foot + (foot - self.foot) * 0.22, held: held.clamp(0., 1.) }
    }

    pub fn between(self, next: Self, part: f32) -> Self {
        Self {
            foot: self.foot + (next.foot - self.foot) * f64::from(part),
            held: self.held + (next.held - self.held) * part,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whirl_climbs_a_step_and_fades_off_the_sand() {
        let mut stand = Stand { foot: 64., held: 1. };
        for _ in 0..30 {
            let next = stand.follow(66., false);
            assert!(next.foot - stand.foot < 0.5 && stand.held - next.held < 0.07);
            assert!((stand.between(next, 0.5).foot - (stand.foot + next.foot) / 2.).abs() < 1e-9);
            stand = next;
        }
        assert!((stand.foot - 66.).abs() < 0.01);
        assert_eq!(stand.held, 0.);
    }

    #[test]
    fn they_wander_without_jumps_and_rise_from_nothing() {
        let mut seen = 0;
        let all = |t: f64| near(5, [40., -700.], t, 1., 200.);
        for step in 0..4000 {
            let t = step as f64 * 5.;
            let later = all(t + 1.);
            for a in all(t) {
                seen += 1;
                if let Some(b) = later.iter().find(|b| b.key == a.key) {
                    assert!((a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]) < 0.3);
                } else {
                    let gone = (a.at[0] - 40.).hypot(a.at[1] + 700.) > 199.;
                    assert!(gone || a.force < 0.05, "{a:?} vanished");
                }
            }
        }
        assert!(seen > 2000, "only {seen}");
    }

    #[test]
    fn a_rising_wind_wears_them_out() {
        let all = |busy: f32| near(5, [40., -700.], 9000., busy, 400.);
        let mut before = all(1.);
        assert!(!before.is_empty());
        for step in (0..1000).rev() {
            let now = all(step as f32 / 1000.);
            for a in &before {
                let left = now.iter().find(|b| b.key == a.key).map_or(0., |b| b.force);
                assert!(a.force - left < 0.02, "{a:?} fell to {left}");
            }
            before = now;
        }
        assert!(before.is_empty());
    }

    #[test]
    fn a_storm_and_a_cool_day_have_none() {
        assert_eq!(busy(0.9, 0.5, 0.), 0.);
        assert_eq!(busy(0.2, 0., 0.), 0.);
        assert_eq!(busy(0.9, 0., 1.), 0.);
        assert_eq!(busy(0.9, 0., 0.), 1.);
        assert!(near(5, [0., 0.], 100., 0., 1e6).is_empty());
    }

    #[test]
    fn a_whirl_lifts_what_is_inside_it() {
        let devil = Devil { at: [0., 0.], size: 1., force: 1., key: 0 };
        let [x, y, z] = swirl(&devil, [1., 0., 0.]).unwrap();
        assert!(y > 0.1 && z > 0.1 && x < 0.);
        assert_eq!(swirl(&devil, [6., 0., 0.]), None);
        assert_eq!(swirl(&devil, [0., 30., 0.]), None);
    }
}
