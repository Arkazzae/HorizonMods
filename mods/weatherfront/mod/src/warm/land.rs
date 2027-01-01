//! Which warm land a place belongs to.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Land {
    Arid,
    Savanna,
    Tropic,
    /// Rivers and shores have the weather of the land around them.
    Between,
    Other,
}

pub fn of(biome: &str) -> Land {
    match biome.strip_prefix("minecraft:").unwrap_or(biome) {
        "desert" | "badlands" | "eroded_badlands" | "wooded_badlands" => Land::Arid,
        "savanna" | "savanna_plateau" | "windswept_savanna" => Land::Savanna,
        "jungle" | "bamboo_jungle" | "sparse_jungle" | "mangrove_swamp" | "warm_ocean" | "lukewarm_ocean"
        | "deep_lukewarm_ocean" => Land::Tropic,
        "river" | "beach" | "stony_shore" => Land::Between,
        _ => Land::Other,
    }
}

/// Places looked at around a player, in blocks.
pub const STEP: i32 = 24;
const REACH: i32 = 2;

pub fn places() -> impl Iterator<Item = [i32; 2]> {
    (-REACH..=REACH).flat_map(|z| (-REACH..=REACH).map(move |x| [x * STEP, z * STEP]))
}

/// How much of the land around a player is warm, each from 0 to 1.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Lands {
    pub arid: f32,
    pub savanna: f32,
    pub tropic: f32,
}

/// Fine enough to be unseen, coarse enough not to be sent for every step of a player.
const PARTS: f32 = 32.;

impl Lands {
    pub fn around(found: impl IntoIterator<Item = Land>) -> Self {
        let [mut arid, mut savanna, mut tropic, mut all] = [0.; 4];
        for land in found {
            match land {
                Land::Arid => arid += 1.,
                Land::Savanna => savanna += 1.,
                Land::Tropic => tropic += 1.,
                Land::Between => continue,
                Land::Other => {}
            }
            all += 1.;
        }
        let share = |n: f32| if all > 0. { (n / all * PARTS).round() / PARTS } else { 0. };
        Self { arid: share(arid), savanna: share(savanna), tropic: share(tropic) }
    }

    /// A little at a time, so that a border is no switch.
    pub fn ease(&mut self, to: Self, by: f32) {
        for (now, to) in [(&mut self.arid, to.arid), (&mut self.savanna, to.savanna), (&mut self.tropic, to.tropic)] {
            *now += (to - *now).clamp(-by, by);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_river_has_the_weather_of_its_banks() {
        let mixed = Lands::around([Land::Tropic, Land::Between, Land::Between, Land::Tropic]);
        assert_eq!(mixed, Lands { tropic: 1., ..Lands::default() });
        assert_eq!(Lands::around([Land::Between; 25]), Lands::default());
        let border = Lands::around([Land::Arid, Land::Other, Land::Savanna, Land::Other]);
        assert_eq!((border.arid, border.savanna), (0.25, 0.25));
    }

    #[test]
    fn easing_arrives_and_stops() {
        let mut now = Lands::default();
        let to = Lands { arid: 1., ..Lands::default() };
        for _ in 0..50 {
            now.ease(to, 0.02);
        }
        assert!((now.arid - 1.).abs() < 1e-4);
        now.ease(to, 0.02);
        assert_eq!(now, to);
    }
}
