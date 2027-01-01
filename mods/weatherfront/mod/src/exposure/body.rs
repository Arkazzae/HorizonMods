#[derive(Default, Clone, Copy)]
pub enum Water {
    #[default]
    Dry,
    Wading,
    Submerged,
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Protection {
    insulation: u8,
    precipitation: u8,
    boots: u8,
}

/// The most that clothes keep of the heat, in percent.
const WARMEST: u8 = 65;

impl Protection {
    pub fn percentages(self) -> (u8, u8) {
        (self.insulation, self.precipitation)
    }

    /// Whether no other clothes are warmer.
    pub fn warmest(self) -> bool {
        self.insulation >= WARMEST
    }

    pub fn layer(&mut self, warmth: u8, water: u8, boots: bool) {
        self.insulation = self.insulation.saturating_add(warmth).min(WARMEST);
        self.precipitation = self.precipitation.saturating_add(water).min(60);
        if boots {
            self.boots = water.min(60);
        }
    }
}

fn remaining(blocked: u8) -> f32 {
    1. - f32::from(blocked) / 100.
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
    pub clothing: Protection,
    pub meal: u8,
    /// How much softer than in a snowy land the cold is, 0 to 1.
    pub gentle: f32,
    /// Hot air where the player stands: 0.2 is still pleasant, 1 is a heat wave at noon.
    pub air: f32,
    /// How badly water evaporates.
    pub humid: f32,
    /// A heat wave. Its sun kills.
    pub wave: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Body {
    pub warmth: f32,
    pub wetness: f32,
    /// Overheating. It only rises in a body that is warm all through.
    pub heat: f32,
    pub warming: bool,
}

/// Air up to here asks nothing of a player.
const PLEASANT: f32 = 0.2;
/// A cold drink takes away this much of the heat.
const COLD_DRINK: f32 = 0.35;

impl Default for Body {
    fn default() -> Self {
        Self {
            warmth: 1.,
            wetness: 0.,
            heat: 0.,
            warming: false,
        }
    }
}

impl Body {
    pub fn drops(self) -> usize {
        (self.wetness * 3.).ceil() as usize
    }

    /// The gauge is red.
    pub fn critical(self) -> bool {
        self.warmth <= 0.25 || self.overheated()
    }

    pub fn overheated(self) -> bool {
        self.heat >= 0.75
    }

    pub fn changing(self) -> bool {
        if self.warming {
            self.warmth < 1. || (self.heat > 0. && self.heat < 1.)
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

    // The same for the heat. Only the open sun of a heat wave goes on below three hearts.
    pub fn scorch(self, c: Conditions, health: f32) -> f32 {
        if self.heat < 1. || !self.warming {
            return 0.;
        }
        if c.wave && !c.sheltered {
            2.
        } else {
            (health - 6.).clamp(0., 2.)
        }
    }

    // Somebody else's warmth. It leaves at least half a minute to find shelter
    // or a fire, even for a soaked player in the worst blizzard.
    pub fn helped_up(&mut self) {
        self.warmth = self.warmth.max(0.35);
        self.heat = self.heat.min(0.65);
    }

    pub fn refresh(&mut self, share: f32) {
        self.heat = (self.heat - share * COLD_DRINK).max(0.);
    }

    /// What a second does to the heat. Shade, water and a wet shirt take it away, warm clothes keep it in.
    fn heating(self, c: Conditions) -> f32 {
        let over = (c.air - PLEASANT) / (1. - PLEASANT);
        let rise = if over > 0. {
            (over / 240. + c.heat / 120.) * (1. + f32::from(c.clothing.insulation) / 100.)
        } else {
            0.
        };
        let air = if over > 0. { 0. } else { 1. / 600. + (PLEASANT - c.air) / PLEASANT / 90. };
        let water = match c.water {
            Water::Submerged => 1. / 8.,
            Water::Wading => 1. / 20.,
            Water::Dry => 0.,
        };
        // Sweat and rain only cool where they evaporate.
        let sweat = self.wetness * (1. - 0.9 * c.humid) / 80.;
        rise - air - water - sweat - if c.cold { 1. / 30. } else { 0. }
    }

    // One update per second. A soaked player loses heat twice as fast.
    pub fn step(&mut self, c: Conditions) {
        let snow = if c.sheltered { 0. } else { c.snow };
        let wind = if c.sheltered { 0. } else { c.storm };
        let chill = (1. + 0.4 * snow * (1. - self.wetness)) * (1. + wind);
        let cooling = if c.cold {
            (1. + self.wetness) * chill.min(2.) / 480. * (1. - c.gentle)
                * remaining(c.clothing.insulation)
                * remaining(c.meal)
        } else {
            0.
        };
        let mild = if c.cold { 0. } else { 1. / 120. };
        let gain = (c.heat / 60.).max(mild);
        self.warming = gain > cooling;
        self.warmth = (self.warmth + gain - cooling).clamp(0., 1.);
        if self.warmth >= 1. && self.warming {
            let change = self.heating(c);
            self.warming = change > 0. || self.heat <= 0.;
            self.heat = (self.heat + change).clamp(0., 1.);
        } else {
            self.heat = (self.heat + self.heating(c).min(0.)).max(0.);
        }

        let delta = match c.water {
            Water::Submerged => 1. / 4.,
            Water::Wading => remaining(c.clothing.boots) / 15.,
            Water::Dry => {
                let through = remaining(c.clothing.precipitation);
                let soak = if !c.sheltered && c.rain > 0. {
                    c.rain / 45. * through
                } else {
                    (snow / 480. * through).min((0.5 - self.wetness).max(0.))
                };
                let shelter = if c.sheltered { 1. / 300. } else { 0. };
                // Dry heat dries in under a minute, damp air hardly at all.
                let drying = mild.max(shelter).max(c.air / 45.) * (1. - 0.85 * c.humid);
                soak - (c.heat / 45.).max(drying)
            }
        };
        self.wetness = (self.wetness + delta).clamp(0., 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_rescue_outlasts_the_blizzard_long_enough_to_walk_away() {
        let c = Conditions {
            cold: true,
            storm: 1.,
            rain: 1.,
            snow: 1.,
            ..Default::default()
        };
        let mut b = Body {
            warmth: 0.,
            wetness: 1.,
            warming: false,
            ..Body::default()
        };
        assert_eq!(b.damage(c, 6.), 2.);
        b.helped_up();
        for _ in 0..30 {
            b.step(c);
            assert_eq!(b.damage(c, 6.), 0.);
        }
        let mut warm = Body::default();
        warm.helped_up();
        assert_eq!(warm.warmth, 1.);
    }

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

    #[test]
    fn clothing_limits_only_heat_loss_and_incoming_water() {
        let mut clothing = Protection::default();
        clothing.layer(60, 40, false);
        clothing.layer(14, 22, true);
        let mut body = Body::default();
        let c = Conditions {
            cold: true,
            rain: 1.,
            clothing,
            ..Default::default()
        };
        body.step(c);
        assert!(((1. - body.warmth) * 480. - 0.35).abs() < 0.0001);
        assert!((body.wetness * 45. - 0.4).abs() < 0.00001);
        let mut snow = Body::default();
        snow.step(Conditions {
            rain: 0.,
            snow: 1.,
            ..c
        });
        assert!((snow.wetness * 480. - 0.4).abs() < 0.00001);
        let soaked = Body {
            warmth: 0.25,
            wetness: 0.8,
            warming: false,
            ..Body::default()
        };
        let mut clothed = soaked;
        let mut plain = soaked;
        let fire = Conditions {
            heat: 1.,
            sheltered: true,
            ..Default::default()
        };
        clothed.step(Conditions { clothing, ..fire });
        plain.step(fire);
        assert!(clothed == plain);
    }

    #[test]
    fn only_boots_help_while_wading_and_diving_still_soaks() {
        let mut clothing = Protection::default();
        clothing.layer(20, 30, false);
        let mut body = Body::default();
        let wade = Conditions {
            water: Water::Wading,
            ..Default::default()
        };
        body.step(Conditions { clothing, ..wade });
        assert_eq!(body.wetness, 1. / 15.);
        clothing.layer(3, 22, true);
        let mut feet = Body::default();
        feet.step(Conditions { clothing, ..wade });
        assert!((feet.wetness * 15. - 0.78).abs() < 0.00001);
        let mut dive = Body::default();
        for _ in 0..4 {
            dive.step(Conditions {
                water: Water::Submerged,
                clothing,
                ..wade
            });
        }
        assert_eq!(dive.wetness, 1.);
    }

    #[test]
    fn changing_clothes_never_resets_wetness_or_creates_heat() {
        let mut b = Body {
            warmth: 0.5,
            wetness: 0.75,
            warming: false,
            ..Body::default()
        };
        let mut clothing = Protection::default();
        clothing.layer(64, 60, false);
        assert!(!clothing.warmest());
        clothing.layer(1, 0, false);
        assert!(clothing.warmest());
        let cold = Conditions {
            cold: true,
            ..Default::default()
        };
        b.step(Conditions { clothing, ..cold });
        let before = b.warmth;
        b.step(cold);
        assert!(before < 0.5 && 0.5 - before < before - b.warmth);
        assert_eq!(b.wetness, 0.75);
    }

    fn minutes_to_overheat(c: Conditions) -> f32 {
        let mut b = Body::default();
        for second in 1..7200 {
            b.step(c);
            if b.heat >= 1. {
                return second as f32 / 60.;
            }
        }
        f32::INFINITY
    }

    #[test]
    fn heat_gives_time_to_act_and_shade_always_helps() {
        let sun = |air| Conditions { air, ..Default::default() };
        assert!((8.0..14.0).contains(&minutes_to_overheat(sun(0.5))));
        assert!((3.5..4.5).contains(&minutes_to_overheat(sun(1.))));
        assert_eq!(minutes_to_overheat(sun(0.2)), f32::INFINITY);
        let mut dressed = sun(1.);
        dressed.clothing.layer(65, 0, false);
        assert!(minutes_to_overheat(dressed) < 0.7 * minutes_to_overheat(sun(1.)));
        let mut b = Body { heat: 0.9, ..Body::default() };
        b.step(Conditions { sheltered: true, ..sun(0.2) });
        assert!(b.heat < 0.9 && !b.warming && b.changing());
    }

    #[test]
    fn water_cools_and_damp_air_keeps_the_shirt_wet() {
        let hot = Conditions { air: 0.8, ..Default::default() };
        let mut b = Body { heat: 1., ..Body::default() };
        for _ in 0..9 {
            b.step(Conditions { water: Water::Submerged, ..hot });
        }
        assert_eq!((b.heat, b.wetness), (0., 1.));
        let mut damp = b;
        for _ in 0..30 {
            b.step(hot);
            damp.step(Conditions { humid: 1., ..hot });
        }
        assert!(b.wetness < 0.5 && damp.wetness > 0.9);
        // Dry air cools a wet player well for a while, and damp air never stops the heat.
        let wet = Body { wetness: 1., ..Body::default() };
        let (mut dry_air, mut jungle) = (wet, wet);
        for _ in 0..20 {
            dry_air.step(hot);
            jungle.step(Conditions { humid: 1., ..hot });
        }
        assert!(dry_air.heat == 0. && jungle.heat > 0.03);
        b.heat = 0.5;
        b.refresh(1.);
        assert!((b.heat - 0.15).abs() < 1e-6);
    }

    #[test]
    fn only_the_sun_of_a_heat_wave_takes_the_last_hearts() {
        let hot = Conditions { air: 1., ..Default::default() };
        let mut b = Body { heat: 1., ..Body::default() };
        b.step(hot);
        assert_eq!((b.scorch(hot, 20.), b.scorch(hot, 7.), b.scorch(hot, 5.)), (2., 1., 0.));
        let wave = Conditions { wave: true, ..hot };
        assert_eq!(b.scorch(wave, 5.), 2.);
        assert_eq!(b.scorch(Conditions { sheltered: true, ..wave }, 5.), 0.);
        b.step(Conditions { water: Water::Wading, ..wave });
        assert_eq!(b.scorch(wave, 5.), 0.);
    }

    #[test]
    fn a_frozen_player_warms_up_before_overheating() {
        let hot = Conditions { air: 1., ..Default::default() };
        let mut b = Body { warmth: 0.5, ..Body::default() };
        for _ in 0..50 {
            b.step(hot);
        }
        assert!(b.warmth < 1. && b.heat == 0.);
        let night = Conditions { cold: true, gentle: 0.4, ..Default::default() };
        let mut b = Body { heat: 0.2, ..Body::default() };
        b.step(night);
        assert!((1. - b.warmth - 0.6 / 480.).abs() < 1e-6 && b.heat < 0.2);
    }
}
