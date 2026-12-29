//! Achievements for getting about: how far the hook and the glider carry a player between two rests.

use crate::achievements::earn;
use crate::server_activity::fallen;
use crate::{hook, lock};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

type Point = [f64; 3];

/// Blocks up on the rope, on the wing, and from one rest to the next.
const RISE: f64 = 4.;
const FLIGHT: f64 = 100.;
const CROSSING: f64 = 300.;
/// A longer step in one tick is a teleport or a game that stood still. It carries nobody closer.
const LEAP: f64 = 8.;

static TRIPS: LazyLock<Mutex<HashMap<u128, Trip>>> = LazyLock::new(Mutex::default);

#[derive(Default)]
struct Trip {
    start: Point,
    last: Point,
    /// The lowest point since the hook took hold.
    low: Option<f64>,
    winged: f64,
    hooked: bool,
}

impl Trip {
    fn new(at: Point) -> Self {
        Self {
            start: at,
            last: at,
            ..Self::default()
        }
    }

    /// A tick in the air. Tells what was reached in it.
    fn go(&mut self, at: Point, hook: bool, wing: bool) -> Vec<&'static str> {
        let step = flat(self.last, at);
        if step.hypot(at[1] - self.last[1]) > LEAP {
            for i in 0..3 {
                self.start[i] += at[i] - self.last[i];
            }
            (self.last, self.low) = (at, None);
            return Vec::new();
        }
        let mut reached = Vec::new();
        let before = self.crossed();
        self.last = at;
        self.hooked |= hook;
        if hook {
            let low = self.low.get_or_insert(at[1]);
            *low = low.min(at[1]);
            if at[1] - *low >= RISE {
                self.low = None;
                reached.push("toysandgadgets:hook");
            }
        } else {
            self.low = None;
        }
        if wing {
            if self.winged < FLIGHT && self.winged + step >= FLIGHT {
                reached.push("toysandgadgets:glider");
            }
            self.winged += step;
        }
        if self.crossed() && !before {
            reached.push("toysandgadgets:air");
        }
        reached
    }

    fn crossed(&self) -> bool {
        self.hooked && self.winged > 0. && flat(self.start, self.last) >= CROSSING
    }
}

fn flat(a: Point, b: Point) -> f64 {
    (b[0] - a[0]).hypot(b[2] - a[2])
}

pub fn tick(h: &mut dyn ServerHost, p: PlayerRef, wing: bool) {
    let (e, id) = (p.entity(), p.uuid());
    let Some(at) = e.position(h) else { return };
    let rests = e.on_ground(h) != Some(false)
        || e.is_in_water(h) == Some(true)
        || e.is_passenger(h) == Some(true)
        || LivingRef::new(e).is_gliding(h) == Some(true)
        || p.abilities(h).is_none_or(|a| a.flying)
        || fallen(h, id);
    let reached = {
        let mut trips = lock(&TRIPS);
        if rests {
            trips.insert(id, Trip::new(at));
            return;
        }
        let trip = trips.entry(id).or_insert_with(|| Trip::new(at));
        trip.go(at, hook::hangs(id), wing)
    };
    for deed in reached {
        earn(h, p, deed);
    }
}

pub fn leave(id: u128) {
    lock(&TRIPS).remove(&id);
}

pub fn reset() {
    lock(&TRIPS).clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes from one point to another in steps of a block.
    fn fly(trip: &mut Trip, to: Point, hook: bool, wing: bool) -> Vec<&'static str> {
        let from = trip.last;
        let long = flat(from, to).hypot(to[1] - from[1]).ceil().max(1.);
        (1..=long as i32)
            .flat_map(|n| {
                let part = f64::from(n) / long;
                let at = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part);
                trip.go(at, hook, wing)
            })
            .collect()
    }

    #[test]
    fn the_hook_counts_only_the_way_up() {
        let mut trip = Trip::new([0., 64., 0.]);
        assert!(fly(&mut trip, [0., 50., 0.], true, false).is_empty());
        assert!(fly(&mut trip, [0., 53., 0.], true, false).is_empty());
        assert_eq!(
            fly(&mut trip, [0., 55., 0.], true, false),
            ["toysandgadgets:hook"]
        );
    }

    #[test]
    fn a_rise_without_the_rope_is_not_its_work() {
        let mut trip = Trip::new([0., 64., 0.]);
        fly(&mut trip, [0., 66., 0.], true, false);
        assert!(fly(&mut trip, [0., 80., 0.], false, false).is_empty());
        assert!(fly(&mut trip, [0., 82., 0.], true, false).is_empty());
    }

    #[test]
    fn a_flight_is_as_long_as_its_way() {
        let mut trip = Trip::new([0., 200., 0.]);
        assert!(fly(&mut trip, [60., 180., 0.], false, true).is_empty());
        assert_eq!(
            fly(&mut trip, [0., 160., 0.], false, true),
            ["toysandgadgets:glider"]
        );
        assert!(fly(&mut trip, [200., 120., 0.], false, true).is_empty());
    }

    #[test]
    fn a_crossing_needs_both_and_no_circles() {
        let mut trip = Trip::new([0., 300., 0.]);
        let wing = fly(&mut trip, [400., 200., 0.], false, true);
        assert_eq!(wing, ["toysandgadgets:glider"]);
        assert_eq!(
            fly(&mut trip, [401., 200., 0.], true, false),
            ["toysandgadgets:air"]
        );

        let mut trip = Trip::new([0., 300., 0.]);
        fly(&mut trip, [10., 300., 0.], true, false);
        for x in [200., 0., 200., 0.] {
            let reached = fly(&mut trip, [x, 290., 0.], false, true);
            assert!(!reached.contains(&"toysandgadgets:air"));
        }
    }

    #[test]
    fn a_leap_neither_helps_nor_ends_the_way() {
        let mut trip = Trip::new([0., 100., 0.]);
        fly(&mut trip, [90., 90., 0.], true, true);
        assert!(trip.go([900., 90., 0.], true, true).is_empty());
        assert_eq!(
            fly(&mut trip, [1100., 80., 0.], false, true),
            ["toysandgadgets:glider"]
        );
        assert_eq!(
            fly(&mut trip, [1111., 80., 0.], false, true),
            ["toysandgadgets:air"]
        );
    }
}
