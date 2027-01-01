//! Achievements for what the cold does to a player and how they keep it off.
use crate::achievements::earn;
use crate::exposure::body::{Body, Conditions, Water};
use crate::warm::Warm;
use mod_api::{PlayerRef, ServerHost};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

/// Seconds under the open sky.
const BLIZZARD: u32 = 180;
const SAND: u32 = 60;

/// What a player went through since they were last dry and in calm weather.
#[derive(Default)]
struct Trial {
    soaked: bool,
    blizzard: u32,
    sand: u32,
    /// The gauge was red from the heat and the player has not cooled down since.
    hot: bool,
}

static TRIALS: LazyLock<Mutex<HashMap<u128, Trial>>> = LazyLock::new(Default::default);

impl Trial {
    /// Counts one second. Tells what was reached in it.
    fn step(&mut self, body: Body, c: Conditions, warm: Warm) -> Vec<&'static str> {
        let mut reached = Vec::new();
        if c.cold && body.warmth <= 0.25 {
            reached.push("weatherfront:cold");
        }
        if c.clothing.warmest() {
            reached.push("weatherfront:layers");
        }
        if body.wetness >= 1. {
            self.soaked = true;
        } else if body.wetness <= 0. && std::mem::take(&mut self.soaked) && c.heat > 0. {
            reached.push("weatherfront:dry");
        }
        if body.overheated() {
            self.hot = true;
            reached.push("weatherfront:heat");
        } else if body.heat <= 0. {
            self.hot = false;
        }
        if self.hot && matches!(c.water, Water::Submerged) {
            self.hot = false;
            reached.push("weatherfront:plunge");
        }
        if warm.sand < 0.5 {
            self.sand = 0;
        } else if !c.sheltered {
            self.sand += 1;
            if self.sand == SAND {
                reached.push("weatherfront:sand");
            }
        }
        if warm.eye > 0.8 && !c.sheltered {
            reached.push("weatherfront:eye");
        }
        // A roof only stops the count. The end of the blizzard ends it.
        if c.snow < 0.5 || c.storm < 0.5 {
            self.blizzard = 0;
        } else if !c.sheltered {
            self.blizzard += 1;
            if self.blizzard == BLIZZARD {
                reached.push("weatherfront:blizzard");
            }
        }
        reached
    }
}

pub fn step(host: &mut dyn ServerHost, player: PlayerRef, body: Body, c: Conditions, warm: Warm) {
    let reached = TRIALS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(player.uuid())
        .or_default()
        .step(body, c, warm);
    for deed in reached {
        earn(host, player, deed);
    }
}

/// The player died, left or only watches.
pub fn forget(player: u128) {
    TRIALS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&player);
}

pub fn stop() {
    TRIALS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calm_land() -> Warm {
        Warm::default()
    }

    fn storm() -> Conditions {
        Conditions {
            cold: true,
            snow: 1.,
            storm: 1.,
            ..Default::default()
        }
    }

    #[test]
    fn a_roof_pauses_the_blizzard_and_calm_ends_it() {
        let mut trial = Trial::default();
        let warm = Body::default();
        let roof = Conditions {
            sheltered: true,
            ..storm()
        };
        let calm = Conditions {
            storm: 0.,
            ..storm()
        };
        for c in [storm(), roof] {
            for _ in 1..BLIZZARD {
                assert!(trial.step(warm, c, calm_land()).is_empty());
            }
        }
        assert_eq!(trial.step(warm, storm(), calm_land()), ["weatherfront:blizzard"]);
        assert!(trial.step(warm, calm, calm_land()).is_empty());
        assert_eq!(trial.blizzard, 0);
    }

    #[test]
    fn only_a_soaked_player_dries_by_a_fire() {
        let wet = |wetness| Body {
            wetness,
            ..Body::default()
        };
        let fire = Conditions {
            heat: 0.5,
            ..storm()
        };
        let mut trial = Trial::default();
        trial.step(wet(0.5), fire, calm_land());
        assert!(trial.step(wet(0.), fire, calm_land()).is_empty());
        trial.step(wet(1.), storm(), calm_land());
        trial.step(wet(0.4), fire, calm_land());
        assert_eq!(trial.step(wet(0.), fire, calm_land()), ["weatherfront:dry"]);
        trial.step(wet(1.), storm(), calm_land());
        assert!(trial.step(wet(0.), storm(), calm_land()).is_empty());
        assert!(trial.step(wet(0.), fire, calm_land()).is_empty());
    }

    #[test]
    fn the_gauge_turns_red_only_in_the_cold() {
        let frozen = Body {
            warmth: 0.25,
            ..Body::default()
        };
        let mut trial = Trial::default();
        assert_eq!(trial.step(frozen, storm(), calm_land()), ["weatherfront:cold"]);
        let mild = Conditions {
            cold: false,
            ..storm()
        };
        assert!(trial.step(frozen, mild, calm_land()).is_empty());
    }

    #[test]
    fn a_plunge_counts_only_after_overheating() {
        let hot = |heat| Body { heat, ..Body::default() };
        let pool = Conditions { water: Water::Submerged, ..Default::default() };
        let mut trial = Trial::default();
        assert!(trial.step(hot(0.5), pool, calm_land()).is_empty());
        assert_eq!(trial.step(hot(0.8), Conditions::default(), calm_land()), ["weatherfront:heat"]);
        assert_eq!(trial.step(hot(0.6), pool, calm_land()), ["weatherfront:plunge"]);
        assert!(trial.step(hot(0.5), pool, calm_land()).is_empty());
    }

    #[test]
    fn sand_counts_in_the_open_and_starts_over_after_it() {
        let sand = Warm { sand: 1., ..Warm::default() };
        let mut trial = Trial::default();
        let roof = Conditions { sheltered: true, ..Default::default() };
        for c in [Conditions::default(), roof] {
            for _ in 1..SAND {
                assert!(trial.step(Body::default(), c, sand).is_empty());
            }
        }
        assert_eq!(trial.step(Body::default(), Conditions::default(), sand), ["weatherfront:sand"]);
        trial.step(Body::default(), roof, calm_land());
        assert_eq!(trial.sand, 0);
    }
}
