#[derive(Default, Clone, Copy)]
pub enum Water {
    #[default]
    Dry,
    Wading,
    Submerged,
}

#[derive(Default, Clone, Copy)]
pub struct Conditions {
    pub cold: bool,
    pub sheltered: bool,
    pub snow: f32,
    pub rain: f32,
    pub storm: f32,
    pub water: Water,
    pub heat: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Body {
    pub warmth: f32,
    pub wetness: f32,
    pub warming: bool,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            warmth: 1.,
            wetness: 0.,
            warming: false,
        }
    }
}

impl Body {
    pub fn drops(self) -> usize {
        (self.wetness * 3.).ceil() as usize
    }

    pub fn changing(self) -> bool {
        if self.warming {
            self.warmth < 1.
        } else {
            self.warmth > 0.
        }
    }

    // Stop at three hearts except when caught outside in a blizzard.
    pub fn damage(self, c: Conditions, health: f32) -> f32 {
        if self.warmth > 0. || !c.cold || self.warming {
            return 0.;
        }
        if c.storm > 0.5 && !c.sheltered {
            2.
        } else {
            (health - 6.).clamp(0., 2.)
        }
    }

    // One update per second. A soaked player loses heat twice as fast.
    pub fn step(&mut self, c: Conditions) {
        let snow = if c.sheltered { 0. } else { c.snow };
        let wind = if c.sheltered { 0. } else { c.storm };
        let chill = (1. + 0.4 * snow * (1. - self.wetness)) * (1. + wind);
        let cooling = if c.cold {
            (1. + self.wetness) * chill.min(2.) / 480.
        } else {
            0.
        };
        let mild = if c.cold { 0. } else { 1. / 120. };
        let gain = (c.heat / 60.).max(mild);
        self.warming = gain > cooling;
        self.warmth = (self.warmth + gain - cooling).clamp(0., 1.);

        let delta = match c.water {
            Water::Submerged => 1. / 4.,
            Water::Wading => 1. / 15.,
            Water::Dry => {
                let soak = if !c.sheltered && c.rain > 0. {
                    c.rain / 45.
                } else {
                    (snow / 480.).min((0.5 - self.wetness).max(0.))
                };
                let shelter = if c.sheltered { 1. / 300. } else { 0. };
                soak - (c.heat / 45.).max(mild).max(shelter)
            }
        };
        self.wetness = (self.wetness + delta).clamp(0., 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_blizzard_can_take_the_last_hearts() {
        let c = Conditions {
            cold: true,
            storm: 1.,
            ..Default::default()
        };
        let mut b = Body::default();
        assert_eq!(b.damage(c, 5.), 0.);
        b.warmth = 0.;
        assert_eq!(b.damage(c, 5.), 2.);
        let sheltered = Conditions {
            sheltered: true,
            ..c
        };
        assert_eq!(b.damage(sheltered, 5.), 0.);
        assert_eq!(b.damage(sheltered, 7.), 1.);
        b.step(Conditions { heat: 1., ..c });
        assert_eq!(b.damage(c, 5.), 0.);
    }

    #[test]
    fn diving_soaks_and_fire_drives_off_water() {
        let mut b = Body::default();
        for _ in 0..4 {
            b.step(Conditions {
                cold: true,
                water: Water::Submerged,
                ..Default::default()
            });
        }
        assert_eq!(b.wetness, 1.);
        let mut dry = Body::default();
        let start = b.warmth;
        let frost = Conditions {
            cold: true,
            ..Default::default()
        };
        b.step(frost);
        dry.step(frost);
        assert!(start - b.warmth > (1. - dry.warmth) * 1.99);
        for _ in 0..46 {
            b.step(Conditions { heat: 1., ..frost });
        }
        assert_eq!((b.warmth, b.wetness), (1., 0.));
    }
    #[test]
    fn snow_stops_at_half_wet_and_a_roof_keeps_rain_off() {
        let mut b = Body::default();
        for _ in 0..360 {
            b.step(Conditions {
                cold: true,
                snow: 1.,
                ..Default::default()
            });
        }
        assert_eq!(b.wetness, 0.5);
        for _ in 0..161 {
            b.step(Conditions {
                rain: 1.,
                sheltered: true,
                ..Default::default()
            });
        }
        assert_eq!(b.wetness, 0.);
        b.step(Conditions {
            rain: 1.,
            ..Default::default()
        });
        assert!(b.wetness > 0.);
    }
    #[test]
    fn wading_is_slower_than_diving_and_storms_accelerate_cooling() {
        let mut w = Body::default();
        let mut d = Body::default();
        for _ in 0..4 {
            w.step(Conditions {
                cold: true,
                water: Water::Wading,
                storm: 1.,
                ..Default::default()
            });
            d.step(Conditions {
                cold: true,
                ..Default::default()
            });
        }
        assert!((0.25..0.28).contains(&w.wetness));
        assert!(w.warmth < d.warmth);
    }

    #[test]
    fn gauge_stops_at_the_limits_and_counts_drops() {
        let mut b = Body::default();
        for (wetness, count) in [(0., 0), (0.01, 1), (0.5, 2), (1., 3)] {
            b.wetness = wetness;
            assert_eq!(b.drops(), count);
        }
        b.warming = true;
        assert!(!b.changing());
        b.warmth = 0.5;
        assert!(b.changing());
        b.warming = false;
        assert!(b.changing());
        b.warmth = 0.;
        assert!(!b.changing());
    }
}
