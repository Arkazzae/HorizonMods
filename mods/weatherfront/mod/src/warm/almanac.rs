//! What each day brings. It only depends on the world and the number of the day, so the host and its guests agree.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Day {
    /// How strong the heat wave is, 0 on most days.
    pub wave: f32,
    /// How thick the morning fog in the jungle is.
    pub fog: f32,
    /// The hours at which fronts set out.
    pub sand: Option<i64>,
    pub downpour: Option<i64>,
    pub cyclone: Option<i64>,
}

const WAVES: f32 = 0.28;
const FOGS: f32 = 0.7;
const SANDS: f32 = 0.16;
const DOWNPOURS: f32 = 0.6;
const CYCLONES: f32 = 0.05;

fn hash(salt: u32, a: u32, b: u32) -> u32 {
    let mut h = salt ^ a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca77);
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}

/// From 0 up to but not including 1.
pub fn roll(salt: u32, a: u32, b: u32) -> f32 {
    (hash(salt, a, b) >> 8) as f32 / 16_777_216.
}

pub fn salt(seed: i64) -> u32 {
    hash(seed as u32, (seed >> 32) as u32, 0x5eed)
}

pub fn day(salt: u32, n: i64) -> Day {
    let r = |what| roll(salt, n as u32, what);
    let between = |from: f32, to: f32, what| from + (to - from) * r(what);
    let at = |from, to, what| between(from, to, what) as i64;
    let cyclone = (r(0) < CYCLONES).then(|| at(1500., 9000., 1));
    Day {
        wave: if r(2) < WAVES { between(0.75, 1., 3) } else { 0. },
        fog: if r(4) < FOGS { between(0.5, 1., 5) } else { 0. },
        sand: (r(6) < SANDS).then(|| at(2000., 11000., 7)),
        // The heat of the morning builds the clouds, so they break in the afternoon.
        downpour: (cyclone.is_none() && r(8) < DOWNPOURS).then(|| at(6300., 9800., 9)),
        cyclone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_calendar_keeps_its_odds_and_hours() {
        for salt in [0, 7, u32::MAX] {
            let days: Vec<Day> = (0..4000).map(|n| day(salt, n)).collect();
            let share = |f: &dyn Fn(&Day) -> bool| days.iter().filter(|d| f(d)).count() as f32 / 4000.;
            assert!((share(&|d| d.wave > 0.) - WAVES).abs() < 0.03);
            assert!((share(&|d| d.sand.is_some()) - SANDS).abs() < 0.03);
            assert!((share(&|d| d.cyclone.is_some()) - CYCLONES).abs() < 0.015);
            assert!(days.iter().filter_map(|d| d.downpour).all(|t| (6300..=9800).contains(&t)));
            assert!(days.iter().all(|d| d.downpour.is_none() || d.cyclone.is_none()));
        }
    }

    #[test]
    fn worlds_and_days_differ() {
        assert_eq!(day(3, 5), day(3, 5));
        assert!((0..50).any(|n| day(3, n) != day(4, n)));
        assert_ne!(salt(1), salt(1 << 32));
        assert_eq!(day(1, -1), day(1, -1));
    }
}
