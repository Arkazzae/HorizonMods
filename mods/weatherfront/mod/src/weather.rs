use crate::warm::Warm;

// Inputs are the synchronized levels and the biome's precipitation at eye height.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Climate {
    Dry,
    Mild,
    Cold,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Weather {
    pub rain: f32,
    pub storm: f32,
    pub snow: f32,
    pub mist: f32,
    pub dust: f32,
    pub warm: Warm,
}

impl Weather {
    pub fn at(climate: Climate, rain: f32, storm: f32, time: i64) -> Self {
        let rain = rain.clamp(0., 1.);
        let storm = storm.clamp(0., rain);
        // Dawn spans midnight in Minecraft ticks. No seam when the day rolls over.
        let tick = time.rem_euclid(24000) as f32;
        let dawn = (1. - tick.min(24000. - tick) / 1800.).max(0.);
        match climate {
            Climate::Dry => Self {
                dust: storm * 0.9 + rain * 0.1,
                ..Self::default()
            },
            Climate::Cold => Self {
                snow: rain,
                storm,
                ..Self::default()
            },
            Climate::Mild => Self {
                rain,
                storm,
                mist: dawn * (1. - storm) * (0.65 + 0.35 * rain),
                ..Self::default()
            },
        }
    }

    /// Adds what a warm land brings by itself. There the game's own rain raises no more than a little dust: with thunder
    /// a whole wall of sand comes.
    pub fn with(mut self, climate: Climate, warm: Warm) -> Self {
        if climate == Climate::Dry && warm.is_dry_land() {
            self.dust = warm.sand.max(self.dust.min(0.1));
        } else if climate == Climate::Mild {
            self.rain = self.rain.max(warm.rain);
            self.storm = self.storm.max(warm.storm * warm.rain);
            self.mist = self.mist.max(0.7 * warm.canopy);
        }
        self.warm = warm;
        self
    }

    /// The part of it that is left behind thick ground.
    pub fn behind(mut self, share: f32) -> Self {
        let w = &mut self.warm;
        for v in [&mut self.dust, &mut self.rain, &mut self.storm, &mut self.mist, &mut w.canopy, &mut w.steam, &mut w.rain, &mut w.wave] {
            *v *= share;
        }
        self
    }

    pub fn visibility(self) -> f32 {
        let w = self.warm;
        let thick = 42. * self.dust * self.dust + 14. * w.canopy + 9. * w.steam + 8. * w.rain * w.rain;
        1536.
            / (1. + self.rain + 2. * self.snow + 5. * self.storm + 4. * self.mist + 6. * self.dust + thick)
    }

    pub fn row(self) -> [f32; 4] {
        [self.rain, self.snow, self.mist, self.dust]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storms_match_the_biome() {
        let storm = |c| Weather::at(c, 1., 1., 6000);
        assert_eq!(storm(Climate::Dry).row(), [0., 0., 0., 1.]);
        assert_eq!(storm(Climate::Cold).row(), [0., 1., 0., 0.]);
        assert_eq!(storm(Climate::Mild).row(), [1., 0., 0., 0.]);
        assert!(storm(Climate::Cold).visibility() < Weather::default().visibility());
    }
    #[test]
    fn dawn_wraps_and_clears() {
        let mist = |time| Weather::at(Climate::Mild, 0., 0., time).mist;
        assert_eq!(mist(23999), mist(1));
        assert!(mist(0) > mist(900));
        assert_eq!(mist(6000), 0.);
    }

    #[test]
    fn a_dry_land_waits_for_its_wall_of_sand() {
        let desert = Warm { dry: 1., ..Warm::default() };
        let thunder = Weather::at(Climate::Dry, 1., 1., 6000);
        assert_eq!(thunder.with(Climate::Dry, desert).dust, 0.1);
        let wall = Warm { sand: 1., ..desert };
        let inside = thunder.with(Climate::Dry, wall);
        assert!(inside.dust == 1. && inside.visibility() < 40.);
        // Nobody told us about this land.
        assert_eq!(thunder.with(Climate::Dry, Warm::default()).dust, 1.);
    }

    #[test]
    fn a_cave_keeps_the_sand_out() {
        let wall = Warm { sand: 1., dry: 1., ..Warm::default() };
        let inside = Weather::at(Climate::Dry, 0., 0., 6000).with(Climate::Dry, wall);
        assert_eq!(inside.behind(1.).visibility(), inside.visibility());
        assert_eq!(inside.behind(0.).visibility(), Weather::default().visibility());
    }

    #[test]
    fn a_downpour_rains_where_the_level_is_dry() {
        let calm = Weather::at(Climate::Mild, 0., 0., 6000);
        let pour = calm.with(Climate::Mild, Warm { rain: 0.9, storm: 0.8, ..Warm::default() });
        assert!(pour.rain == 0.9 && pour.storm > 0.7);
        assert!(pour.visibility() < calm.visibility() / 8.);
        let snow = Weather::at(Climate::Cold, 0., 0., 0).with(Climate::Cold, Warm { rain: 1., ..Warm::default() });
        assert_eq!(snow.rain, 0.);
    }
}
