//! The echo around those who speak: a voice in a cave rings there, also for somebody who stands outside.

use super::echo::{Echo, echo};
use super::grid::Grid;
use crate::tuning::{ROOM_FOLLOWS, ROOMS};

/// The rooms of the last speakers, whoever spoke last at the end.
#[derive(Clone, Debug, Default)]
pub struct Rooms {
    all: Vec<(u32, Echo)>,
}

impl Rooms {
    /// Looks around everybody who speaks, `seconds` after the last time. Whoever is outside the copy of the blocks
    /// keeps what was known.
    pub fn look(&mut self, grid: &Grid, seconds: f32, speakers: &[(u32, [f64; 3])]) {
        for &(speaker, mouth) in speakers.iter().take(ROOMS) {
            let Some(now) = echo(grid, mouth) else { continue };
            let known = self.all.iter().position(|(who, _)| *who == speaker).map(|i| self.all.remove(i).1);
            self.all.push((speaker, known.map_or(now, |was| was.towards(now, seconds, ROOM_FOLLOWS))));
        }
        let old = self.all.len().saturating_sub(ROOMS);
        self.all.drain(..old);
    }

    pub fn of(&self, speaker: u32) -> Option<Echo> {
        self.all.iter().find(|(who, _)| *who == speaker).map(|(_, echo)| *echo)
    }
}
