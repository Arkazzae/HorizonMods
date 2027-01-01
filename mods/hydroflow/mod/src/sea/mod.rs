//! One sea for everything: what the shader draws, a boat floats on and the camera dives into.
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

pub fn side(client: bool) -> std::sync::MutexGuard<'static, Side> {
    use std::sync::{LazyLock, Mutex, PoisonError};
    static SIDES: LazyLock<[Mutex<Side>; 2]> = LazyLock::new(Default::default);
    SIDES[usize::from(client)].lock().unwrap_or_else(PoisonError::into_inner)
}
