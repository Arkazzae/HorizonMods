//! Weather of warm lands. The host picks the fronts and tells each player what land is around them. From that, the
//! calendar and the clock both sides work out the same weather, so nothing else has to be sent.
pub mod almanac;
pub mod devils;
pub mod front;
pub mod land;

use front::{Front, Kind};
use land::Lands;

pub const DAY: i64 = 24000;
const TICKS: f64 = 20.;

pub fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// What the host tells a player.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Sky {
    /// Stands for the seed of the world in the calendar.
    pub salt: u32,
    pub lands: Lands,
    pub front: Option<Front>,
    /// A heat wave that somebody asked for lasts until this game tick.
    pub wave_until: i64,
}

/// A moment: ticks of the game for the fronts, ticks of the sun for everything that follows the hour.
#[derive(Clone, Copy, Default, Debug)]
pub struct Moment {
    pub game: f64,
    pub sun: i64,
}

/// What warm lands add to the weather. Everything is 0 elsewhere.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Warm {
    /// Sand in the air around the player.
    pub sand: f32,
    /// A downpour or a cyclone: rain, and how much of a storm it is.
    pub rain: f32,
    pub storm: f32,
    /// A heat wave.
    pub wave: f32,
    pub steam: f32,
    /// Fog between the trees at dawn.
    pub canopy: f32,
    /// Where the wind blows to, and how hard. 1 is a sandstorm.
    pub wind: [f32; 2],
    /// Air in the open sun and in the shade: 0 is pleasant, 1 is a heat wave at noon.
    pub sun: f32,
    pub shade: f32,
    /// How badly water evaporates.
    pub humid: f32,
    /// A night in the desert.
    pub chill: f32,
    /// How much of the land is dry.
    pub dry: f32,
    /// How deep in the eye of a cyclone the player stands.
    pub eye: f32,
    /// Blocks to the edge of the front. Negative behind it.
    pub ahead: f32,
}

impl Warm {
    pub fn is_dry_land(self) -> bool {
        self.dry > 0.
    }

    pub fn blows(self) -> f32 {
        self.wind[0].hypot(self.wind[1])
    }
}

/// How high the sun stands: 0 at night, 1 at noon.
pub fn sun(tick: i64) -> f32 {
    let t = tick.rem_euclid(DAY) as f32;
    (std::f32::consts::PI * t / 12000.).sin().max(0.)
}

impl Sky {
    /// `rain` is what the game itself brings to the land.
    pub fn at(&self, pos: [f64; 2], now: Moment, rain: f32) -> Warm {
        let Lands { arid, savanna, tropic } = self.lands;
        let mut w = Warm { ahead: f32::INFINITY, ..Warm::default() };
        let dry = arid + 0.45 * savanna;
        if dry + tropic <= 0. {
            return w;
        }
        w.dry = dry.min(1.);
        let tick = now.sun.rem_euclid(DAY) as f32;
        let number = now.sun.div_euclid(DAY);
        let day = almanac::day(self.salt, number);
        // The fog of a morning gathers before the day begins.
        let fog = if tick > 12000. { almanac::day(self.salt, number + 1).fog } else { day.fog };
        let mut behind = None;
        if let Some(front) = self.front {
            let here = front.at(pos, now.game);
            w.ahead = here.ahead;
            match front.kind {
                Kind::Sand => {
                    w.sand = here.inside * dry.min(1.);
                    w.wind = here.wind.map(|v| v * dry.min(1.));
                }
                Kind::Downpour | Kind::Cyclone => {
                    w.rain = here.inside * smooth(0., 0.35, tropic);
                    w.storm = w.rain * here.storm;
                    w.wind = here.wind.map(|v| v * smooth(0., 0.35, tropic));
                    w.eye = here.eye * tropic;
                    behind = (front.kind == Kind::Downpour).then_some(here.since).flatten();
                }
            }
        }
        let high = sun(now.sun);
        let forced = if now.game < self.wave_until as f64 { 1. } else { 0. };
        let daily = day.wave * smooth(1500., 4500., tick) * (1. - smooth(9500., 11800., tick));
        // A storm of sand takes the sun away, and so does an ordinary grey day.
        let clear = (1. - 0.8 * w.sand) * (1. - 0.7 * rain.max(w.rain));
        w.wave = (daily.max(forced * high.sqrt()) * dry.min(1.) * clear).clamp(0., 1.);
        // The ground steams while it is wet and the sun is on it.
        w.steam = behind.map_or(0., |s| smooth(0., 12., s) * (1. - smooth(90., 210., s)))
            * smooth(0., 0.35, high) * tropic * (1. - rain);
        w.canopy = fog * tropic * (1. - w.rain) * morning(tick);
        w.humid = (tropic * (0.45 + 0.55 * w.steam.max(w.rain).max(w.canopy))).min(1.);
        let hot = arid * 0.5 + savanna * 0.3 + tropic * 0.42;
        w.sun = ((hot * high.powf(0.7)) * clear + 0.5 * w.wave + 0.25 * w.steam).clamp(0., 1.);
        // Damp air is as hot under a tree as beside it.
        w.shade = w.sun * (0.2 + 0.45 * tropic);
        w.chill = arid * smooth(13000., 15500., tick) * (1. - smooth(22500., 23900., tick)) * (1. - 0.5 * w.sand);
        w
    }
}

/// Fog comes with the last hours of the night and is gone two hours after sunrise.
fn morning(tick: f32) -> f32 {
    let t = if tick > 12000. { tick - DAY as f32 } else { tick };
    smooth(-2600., -900., t) * (1. - smooth(600., 2600., t))
}

pub fn seconds(ticks: f64) -> f64 {
    ticks / TICKS
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESERT: Lands = Lands { arid: 1., savanna: 0., tropic: 0. };
    const JUNGLE: Lands = Lands { arid: 0., savanna: 0., tropic: 1. };

    fn at(sky: Sky, tick: i64) -> Warm {
        sky.at([0., 0.], Moment { game: tick as f64, sun: tick }, 0.)
    }
    fn day_with(check: impl Fn(almanac::Day) -> bool) -> i64 {
        (0..400).find(|&n| check(almanac::day(0, n))).unwrap() * DAY
    }

    #[test]
    fn other_lands_keep_their_weather() {
        let sky = Sky { front: Some(Front::new(Kind::Sand, [0., 0.], 0., 0, 60.)), wave_until: i64::MAX, ..Sky::default() };
        assert_eq!(at(sky, 6000), Warm { ahead: f32::INFINITY, ..Warm::default() });
    }

    #[test]
    fn a_desert_is_hot_at_noon_and_freezes_before_dawn() {
        let sky = Sky { lands: DESERT, ..Sky::default() };
        let calm = day_with(|d| d.wave == 0.);
        let (noon, night) = (at(sky, calm + 6000), at(sky, calm + 20000));
        assert!(noon.sun > 0.45 && noon.chill == 0.);
        assert!(noon.shade <= 0.2, "the shade has to help");
        assert!(night.sun == 0. && night.chill > 0.95);
        let wave = at(sky, day_with(|d| d.wave > 0.9) + 6000);
        assert!(wave.sun > 0.9 && wave.wave > 0.85);
    }

    #[test]
    fn a_wave_on_demand_ends_when_it_should() {
        let sky = Sky { lands: DESERT, wave_until: 6100, ..Sky::default() };
        assert_eq!(at(sky, 6000).wave, 1.);
        let late = Sky { wave_until: 5900, ..sky };
        assert_eq!(at(late, 6000).wave, at(Sky { wave_until: 0, ..sky }, 6000).wave);
    }

    #[test]
    fn the_ground_steams_after_the_downpour_and_not_at_night() {
        let calm = day_with(|d| d.fog == 0.);
        for (hour, steams) in [(6000, true), (17000, false)] {
            let start = calm + hour;
            let front = Front::new(Kind::Downpour, [0., 0.], 0., start, 60.);
            let sky = Sky { lands: JUNGLE, front: Some(front), ..Sky::default() };
            let during = at(sky, start + 30 * 20);
            assert!(during.rain > 0.9 && during.steam == 0.);
            let after = at(sky, start + 100 * 20);
            assert!(after.rain < 0.01);
            assert_eq!(after.steam > 0.5, steams, "at {hour}");
        }
    }

    #[test]
    fn fog_lies_in_the_jungle_at_dawn_without_a_seam() {
        let sky = Sky { lands: JUNGLE, ..Sky::default() };
        let day = day_with(|d| d.fog > 0.6);
        assert!(at(sky, day).canopy > 0.6 && at(sky, day + 6000).canopy == 0.);
        for n in 1..60 {
            let (before, after) = (at(sky, n * DAY - 1).canopy, at(sky, n * DAY).canopy);
            assert!((before - after).abs() < 0.01, "the fog jumps from {before} to {after}");
        }
    }
}
