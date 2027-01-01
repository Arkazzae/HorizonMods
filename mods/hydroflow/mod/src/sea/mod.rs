//! One sea for everything: what the shader draws, a boat floats on and the camera dives into.
pub mod afloat;
mod chart;
mod charts;
mod waves;

pub use chart::{Chart, Depths, MOST, SEEN};
pub use charts::{At, Charts};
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
    /// Hydroflow is on and the player is in the Overworld.
    pub awake: bool,
}

impl Side {
    /// How far the surface stands above rest, where the chart is already known.
    pub fn wave(&self, x: f64, z: f64, ticks: f64) -> Option<f64> {
        let at = [x, z].map(|v| (v / 16.).floor() as i32);
        let open = self.charts.known(at)?.open(x - f64::from(at[0] * 16), z - f64::from(at[1] * 16));
        (self.awake && open > 0.).then(|| f64::from(swell(x, z, ticks, self.state, open).height))
    }
}

pub fn side(client: bool) -> std::sync::MutexGuard<'static, Side> {
    use std::sync::{LazyLock, Mutex, PoisonError};
    static SIDES: LazyLock<[Mutex<Side>; 2]> = LazyLock::new(Default::default);
    SIDES[usize::from(client)].lock().unwrap_or_else(PoisonError::into_inner)
}
