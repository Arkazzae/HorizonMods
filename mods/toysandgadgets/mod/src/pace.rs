//! How often a client tells the server what goes on (docs/HORIZON.md).
//!
//! The pinned engine takes one message of the mod a tick from each player, all channels together, and lets the others
//! wait. Whoever speaks every tick is heard later and later, and so is everything else they do.

use crate::tuning::pace::{MOVING, STILL};

type Point = [f64; 3];

/// What there is to tell, next to the last message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Same,
    /// It goes on, a little further.
    Moved,
    /// Something else began or ended.
    Turned,
}

/// Decides which ticks are worth a message.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pace {
    /// Ticks since the last message, if there was one.
    quiet: Option<u32>,
}

impl Pace {
    /// Once a tick for as long as it goes on. True when it has to be told now.
    pub fn due(&mut self, news: News) -> bool {
        let quiet = self.quiet.map_or(STILL, |quiet| quiet + 1);
        let due = match news {
            News::Same => quiet >= STILL,
            News::Moved => quiet >= MOVING,
            News::Turned => true,
        };
        self.quiet = Some(if due { 0 } else { quiet });
        due
    }
}

/// Something of somebody else between two messages: it goes on the way it went.
#[derive(Clone, Copy, Debug, Default)]
pub struct Glimpse {
    at: Point,
    way: Point,
    quiet: u32,
}

impl Glimpse {
    /// It has just been seen here, and nothing is known of its way.
    pub fn new(at: Point) -> Self {
        Self {
            at,
            ..Self::default()
        }
    }

    pub fn heard(&mut self, at: Point) {
        let ticks = f64::from(self.quiet + 1);
        self.way = std::array::from_fn(|i| (at[i] - self.at[i]) / ticks);
        (self.at, self.quiet) = (at, 0);
    }

    /// A tick without a word.
    pub fn quiet(&mut self) {
        self.quiet += 1;
    }

    /// Where it is now. It doesn't run away when the next message is late.
    pub fn now(&self) -> Point {
        let ticks = f64::from(self.quiet.min(MOVING - 1));
        std::array::from_fn(|i| self.at[i] + self.way[i] * ticks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::pace::LOST;

    fn told(ticks: u32, news: impl Fn(u32) -> News) -> Vec<u32> {
        let mut pace = Pace::default();
        (0..ticks).filter(|&tick| pace.due(news(tick))).collect()
    }

    #[test]
    fn what_moves_all_the_time_is_told_every_other_tick() {
        let told = told(200, |_| News::Moved);
        assert_eq!(told[..4], [0, 2, 4, 6]);
        // room for whatever else the player does
        assert!(told.len() <= 100);
    }

    #[test]
    fn what_stays_the_same_is_told_often_enough_not_to_be_forgotten() {
        let told = told(200, |_| News::Same);
        assert_eq!(told[0], 0);
        assert!(
            told.windows(2).all(|pair| (pair[1] - pair[0]) * 2 < LOST),
            "{told:?}"
        );
        assert!(told.len() <= 40);
    }

    #[test]
    fn a_change_never_waits() {
        for at in 1..12 {
            let told = told(20, |tick| {
                if tick == at {
                    News::Turned
                } else {
                    News::Moved
                }
            });
            assert!(told.contains(&at), "{at}: {told:?}");
        }
    }

    #[test]
    fn a_flying_hook_is_seen_to_go_on_between_two_messages() {
        let mut hook = Glimpse::new([0.0; 3]);
        assert_eq!(hook.now(), [0.0; 3]);
        hook.quiet();
        hook.heard([0.0, 2.0, 6.0]);
        assert_eq!(hook.now(), [0.0, 2.0, 6.0]);
        hook.quiet();
        assert_eq!(hook.now(), [0.0, 3.0, 9.0]);
        // but not for ever
        (0..9).for_each(|_| hook.quiet());
        assert_eq!(hook.now(), [0.0, 3.0, 9.0]);
        // what stands still stays where it is
        hook.heard([1.0; 3]);
        hook.heard([1.0; 3]);
        hook.quiet();
        assert_eq!(hook.now(), [1.0; 3]);
    }
}
