//! One sea for everything: what the shader draws, a boat floats on and the camera dives into.
pub mod afloat;
mod chart;
mod charts;
mod coast;
mod surf;
mod waves;

pub use chart::{Chart, Depths, MOST, SEEN};
pub use charts::{At, Charts};
pub use coast::Coast;
pub use surf::{Breaker, breaker};
pub use waves::{State, Swell, swell};

/// Top block of the sea, and how high its water stands at rest.
pub const TOP: i32 = 62;
pub const REST: f64 = TOP as f64 + 8. / 9.;

/// What one side of the game knows of the sea. In a world of one's own the server runs beside the client in one process,
/// so each has its own.
#[derive(Default)]
pub struct Side {
    pub charts: Charts,
    pub state: State,
    /// On the host: the sea around each player. Weather can be different for each of them, and a boat has to ride the
    /// waves that are seen around it.
    pub crews: Vec<Crew>,
    /// Hydroflow is on and the player is in the Overworld.
    pub awake: bool,
}

pub struct Crew {
    pub player: u128,
    pub at: [f64; 2],
    pub state: State,
}

impl Side {
    /// One tick of the weather around each player: who, where, and what the sea comes to there.
    pub fn sail(&mut self, now: &[(u128, [f64; 2], State)]) {
        self.crews.retain(|crew| now.iter().any(|(player, ..)| *player == crew.player));
        for &(player, at, goal) in now {
            match self.crews.iter_mut().find(|crew| crew.player == player) {
                Some(crew) => {
                    crew.at = at;
                    crew.state.follow(goal);
                }
                None => self.crews.push(Crew { player, at, state: goal }),
            }
        }
    }

    /// How rough the sea is at a place: as the nearest player sees it.
    fn state_at(&self, x: f64, z: f64) -> State {
        let away = |crew: &&Crew| (crew.at[0] - x).hypot(crew.at[1] - z);
        self.crews.iter().min_by(|a, b| away(a).total_cmp(&away(b))).map_or(self.state, |crew| crew.state)
    }

    /// How far the surface stands above rest, where the chart is already known.
    pub fn wave(&self, x: f64, z: f64, ticks: f64) -> Option<f64> {
        let at = [x, z].map(|v| (v / 16.).floor() as i32);
        let open = self.charts.known(at)?.open(x - f64::from(at[0] * 16), z - f64::from(at[1] * 16));
        (self.awake && open > 0.).then(|| f64::from(swell(x, z, ticks, self.state_at(x, z), open).height))
    }
}

impl Side {
    /// The wave that breaks, or last broke, over a column near the coast.
    pub fn breaker(&self, x: i32, z: i32, ticks: f64) -> Option<Breaker> {
        breaker(self.coast(x, z).filter(|_| self.awake)?, x, z, ticks, self.state)
    }

    /// The way to the land, or nowhere in the middle between two shores.
    pub fn ashore(&self, x: i32, z: i32) -> [f64; 2] {
        let time = |x, z| self.coast(x, z).map_or(0., |word| f64::from(word & 255));
        let way = [time(x - 1, z) - time(x + 1, z), time(x, z - 1) - time(x, z + 1)];
        let long = way[0].hypot(way[1]);
        way.map(|v| if long < 1. { 0. } else { v / long })
    }

    fn coast(&self, x: i32, z: i32) -> Option<u32> {
        let word = self.charts.coast([x >> 4, z >> 4])?[((z & 15) * 16 + (x & 15)) as usize];
        (word != 0).then_some(word)
    }
}

pub fn side(client: bool) -> std::sync::MutexGuard<'static, Side> {
    use std::sync::{LazyLock, Mutex, PoisonError};
    static SIDES: LazyLock<[Mutex<Side>; 2]> = LazyLock::new(Default::default);
    SIDES[usize::from(client)].lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boat_rides_the_sea_of_the_nearest_player() {
        let mut side = Side { state: State(0.25), ..Side::default() };
        assert_eq!(side.state_at(0., 0.), State(0.25));
        side.sail(&[(1, [0., 0.], State(0.)), (2, [1000., 0.], State(1.))]);
        assert_eq!((side.state_at(40., 9.), side.state_at(900., 9.)), (State(0.), State(1.)));
        // Weather that changes around a player takes its time, and nobody else feels it.
        side.sail(&[(1, [0., 0.], State(1.)), (2, [1000., 0.], State(1.))]);
        assert!(side.state_at(0., 0.).0 < 0.01 && side.state_at(1000., 0.) == State(1.));
        side.sail(&[(2, [1000., 0.], State(1.))]);
        assert_eq!(side.state_at(0., 0.), State(1.));
    }
}
