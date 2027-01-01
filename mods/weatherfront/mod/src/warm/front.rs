//! Weather that travels over the land: a wall of sand, a wall of rain, a cyclone.
use super::{seconds, smooth};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Sand,
    Downpour,
    Cyclone,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Sand, Self::Downpour, Self::Cyclone];

    /// Blocks a second.
    pub fn speed(self) -> f64 {
        match self {
            Self::Sand => 9.,
            Self::Downpour => 7.5,
            Self::Cyclone => 3.5,
        }
    }

    /// How far away it sets out, so that one sees it come.
    pub fn distance(self) -> f64 {
        match self {
            Self::Sand => 620.,
            Self::Downpour => 420.,
            Self::Cyclone => RADIUS as f64 + 60.,
        }
    }

    /// Seconds that it stays over one place. A cyclone takes as long as it needs to cross it.
    pub fn lasts(self, dice: f32) -> f32 {
        match self {
            Self::Sand => 130. + 90. * dice,
            Self::Downpour => 90. + 80. * dice,
            Self::Cyclone => (2. * RADIUS as f64 / self.speed()) as f32,
        }
    }
}

/// A cyclone: how far it reaches, where its wind is strongest and how wide the quiet middle is.
pub const RADIUS: f32 = 760.;
pub const WALL: f32 = 130.;
pub const EYE: f32 = 75.;
/// A front is forgotten this far beside its way.
const WIDE: f64 = 2600.;
/// Seconds after which even the steam behind a downpour is gone.
const AFTER: f64 = 220.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Front {
    pub kind: Kind,
    /// Where its edge, or the middle of a cyclone, is at the tick `start`.
    pub from: [f64; 2],
    /// The direction in which it moves, in radians from +X to +Z.
    pub way: f32,
    pub start: i64,
    /// Seconds.
    pub lasts: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Here {
    /// Blocks to the edge, negative behind it.
    pub ahead: f32,
    pub inside: f32,
    pub storm: f32,
    pub wind: [f32; 2],
    pub eye: f32,
    /// Seconds since the rear edge went by.
    pub since: Option<f32>,
}

impl Front {
    pub fn new(kind: Kind, from: [f64; 2], way: f32, start: i64, lasts: f32) -> Self {
        Self { kind, from, way, start, lasts }
    }

    /// Sets out so that it crosses `target` and gets there as soon as its `distance` allows.
    pub fn towards(kind: Kind, target: [f64; 2], way: f32, start: i64, lasts: f32) -> Self {
        let back = -kind.distance();
        let [x, z] = heading(way);
        Self::new(kind, [target[0] + x * back, target[1] + z * back], way, start, lasts)
    }

    /// The edge, or the middle of a cyclone, at a tick.
    pub fn middle(&self, now: f64) -> [f64; 2] {
        let gone = seconds(now - self.start as f64) * self.kind.speed();
        let [x, z] = heading(self.way);
        [self.from[0] + x * gone, self.from[1] + z * gone]
    }

    /// Blocks along and beside its way from the edge to a place.
    fn offset(&self, pos: [f64; 2], now: f64) -> [f64; 2] {
        let edge = self.middle(now);
        let [x, z] = heading(self.way);
        let [dx, dz] = [pos[0] - edge[0], pos[1] - edge[1]];
        [dx * x + dz * z, dz * x - dx * z]
    }

    /// Whether anything of it can still be felt at a place, now or later.
    pub fn matters(&self, pos: [f64; 2], now: f64) -> bool {
        let [ahead, beside] = self.offset(pos, now);
        let speed = self.kind.speed();
        let (front, rear) = match self.kind {
            Kind::Cyclone => (RADIUS as f64 * 2.5, -(RADIUS as f64) - 60.),
            _ => (self.kind.distance() * 2.5, -speed * (f64::from(self.lasts) + AFTER)),
        };
        beside.abs() < WIDE && ahead < front && ahead > rear
    }

    pub fn at(&self, pos: [f64; 2], now: f64) -> Here {
        let [ahead, beside] = self.offset(pos, now);
        let [x, z] = heading(self.way).map(|v| v as f32);
        let speed = self.kind.speed() as f32;
        let (ahead, beside) = (ahead as f32, beside as f32);
        if self.kind == Kind::Cyclone {
            let away = ahead.hypot(beside);
            let eye = 1. - smooth(EYE * 0.75, EYE * 1.25, away);
            let force = (1. - smooth(WALL, RADIUS, away)).powf(0.8) * smooth(EYE * 0.8, WALL, away);
            // Arms of heavier rain wind around the middle.
            let turn = beside.atan2(ahead);
            let arms = 0.5 + 0.5 * (2. * turn + away * 0.016).sin();
            let near = 1. - smooth(WALL * 1.2, WALL * 2.5, away);
            // The air circles the middle and drifts towards it.
            let [fx, fz] = [ahead / away.max(1.), beside / away.max(1.)];
            let [along, aside] = [-fz - 0.35 * fx, fx - 0.35 * fz];
            return Here {
                ahead: away - RADIUS,
                inside: force.sqrt() * (0.5 + 0.5 * arms.max(near)),
                storm: (0.35 + 0.65 * force).min(1.),
                wind: [(along * x - aside * z) * force * 1.6, (along * z + aside * x) * force * 1.6],
                eye,
                since: None,
            };
        }
        let deep = speed * self.lasts;
        let (sharp, tail) = if self.kind == Kind::Sand { (26., 0.35) } else { (14., 0.12) };
        let inside = smooth(6., -sharp, ahead) * (1. - smooth(-deep * (1. - tail), -deep, ahead).clamp(0., 1.));
        let strength = if self.kind == Kind::Sand { 1. } else { 0.55 };
        // Air is pushed ahead of the front.
        let gust = inside.max(0.45 * smooth(150., 10., ahead)) * if ahead > 0. { 1. } else { inside.sqrt() };
        Here {
            ahead,
            inside,
            storm: if self.kind == Kind::Sand { 1. } else { 0.8 },
            wind: [x * gust * strength, z * gust * strength],
            eye: 0.,
            since: (ahead < -deep).then(|| (-deep - ahead) / speed),
        }
    }

    /// Far away it is only a bank over the horizon. It towers up on its way, and long after it has passed it sinks again.
    pub fn risen(&self, ahead: f32) -> f32 {
        let deep = self.kind.speed() as f32 * self.lasts;
        match self.kind {
            Kind::Sand => smooth(615., 430., ahead) * smooth(-deep - 1500., -deep - 500., ahead),
            Kind::Downpour => smooth(415., 270., ahead) * smooth(-deep - 1300., -deep - 400., ahead),
            Kind::Cyclone => smooth(58., -60., ahead),
        }
    }

    /// Cover, height of growth and rain over a cell of the cloud map, or nothing where the front changes none.
    pub fn clouds(&self, pos: [f64; 2], now: f64) -> Option<[f32; 3]> {
        let here = self.at(pos, now);
        match self.kind {
            Kind::Sand => None,
            Kind::Downpour => {
                let deep = self.kind.speed() as f32 * self.lasts;
                // The towers lean out over the land before the rain.
                let over = smooth(170., 20., here.ahead) * (1. - smooth(-deep - 60., -deep - 220., here.ahead));
                let tower = smooth(140., 0., here.ahead) * (1. - smooth(-deep * 0.5, -deep, here.ahead));
                (over > 0.01).then_some([over, tower, here.inside])
            }
            Kind::Cyclone => {
                let away = here.ahead + RADIUS;
                let over = (1. - smooth(RADIUS * 0.9, RADIUS * 1.25, away)) * (1. - here.eye);
                let ring = 1. - smooth(WALL, WALL * 3., away);
                (over > 0.01 || here.eye > 0.01).then_some([over, (0.35 + 0.65 * ring) * (1. - here.eye), here.inside])
            }
        }
    }
}

fn heading(way: f32) -> [f64; 2] {
    let way = f64::from(way);
    [way.cos(), way.sin()]
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: f32 = 100.;

    #[test]
    fn it_reaches_the_target_on_time_from_any_side() {
        for kind in Kind::ALL {
            for way in [0., 1.3, 4., -2.] {
                let target = [1000., -3000.];
                let front = Front::towards(kind, target, way, 500, kind.lasts(0.));
                assert!(front.at(target, 500.).inside < 0.01, "{kind:?} is there from the start");
                let there = 500. + 20. * kind.distance() / kind.speed();
                let now = front.at(target, there);
                if kind == Kind::Cyclone {
                    assert!(now.eye > 0.99 && now.inside < 0.01, "{now:?}");
                } else {
                    assert!(now.ahead.abs() < 0.1);
                }
                assert!(front.matters(target, 500.) && front.matters(target, there));
            }
        }
    }

    #[test]
    fn sand_hits_hard_and_fades_slowly() {
        let front = Front::new(Kind::Sand, [0., 0.], 0., 0, LONG);
        let inside = |second: f64| front.at([0., 0.], second * 20.).inside;
        assert!(inside(0.) < 0.2 && inside(4.) > 0.95 && inside(50.) > 0.95);
        assert!(inside(85.) < 0.7 && inside(85.) > 0.1);
        assert_eq!(inside(101.), 0.);
        assert!(!front.matters([0., 0.], 20. * 400.));
        // Wind blows the way the front goes, already a little before it.
        let before = front.at([40., 0.], 0.);
        assert!(before.inside == 0. && before.wind[0] > 0.2 && before.wind[1].abs() < 1e-6);
    }

    #[test]
    fn a_cyclone_turns_around_its_quiet_eye() {
        let front = Front::new(Kind::Cyclone, [0., 0.], 0.7, 0, LONG);
        let wind = |x: f64, z: f64| front.at([x, z], 0.).wind;
        let size = |[x, z]: [f32; 2]| x.hypot(z);
        assert!(size(wind(10., 0.)) < 0.01);
        assert!(size(wind(140., 0.)) > 1.4);
        assert!(size(wind(900., 0.)) < 0.01);
        // Opposite sides blow in opposite directions, and across the line to the middle.
        for [x, z] in [[140., 0.], [0., 140.], [-99., 99.]] {
            let ([a, b], [c, d]) = (wind(x, z), wind(-x, -z));
            assert!((a + c).abs() < 1e-3 && (b + d).abs() < 1e-3);
            assert!((a * x as f32 + b * z as f32).abs() < 0.5 * size([a, b]) * 140.);
        }
    }

    #[test]
    fn it_rises_out_of_nothing_and_stands_before_it_arrives() {
        for kind in Kind::ALL {
            let front = Front::towards(kind, [0., 0.], 0., 0, LONG);
            let ahead = |now: f64| front.at([0., 0.], now).ahead;
            assert!(front.risen(ahead(0.)) < 0.01, "{kind:?} stands there from the start");
            assert_eq!(front.risen(-60.), 1.);
        }
    }

    #[test]
    fn clouds_stand_over_the_rain() {
        let front = Front::new(Kind::Downpour, [0., 0.], 0., 0, LONG);
        let [cover, tower, rain] = front.clouds([-60., 0.], 0.).unwrap();
        assert!(cover > 0.95 && tower > 0.9 && rain > 0.95);
        assert!(front.clouds([60., 0.], 0.).unwrap()[2] == 0.);
        assert_eq!(front.clouds([900., 0.], 0.), None);
        let storm = Front::new(Kind::Cyclone, [0., 0.], 0., 0, LONG);
        assert!(storm.clouds([0., 0.], 0.).unwrap()[0] < 0.01);
    }
}
