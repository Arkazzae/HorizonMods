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

    pub fn visibility(self) -> f32 {
        1536.
            / (1. + self.rain + 2. * self.snow + 5. * self.storm + 4. * self.mist + 6. * self.dust)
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
}
