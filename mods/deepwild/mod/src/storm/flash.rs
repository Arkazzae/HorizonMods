//! What lightning does to glass: a flash that runs down through it from the sky, and the charge that stays behind.
use crate::Pos;
use std::{collections::HashMap, ops::Range};

/// Blocks that the flash runs in a tick, and ticks that the glass stays bright.
const SPEED: i32 = 4;
const BRIGHT: i32 = 5;
/// Ticks that the glass stays charged.
pub const CHARGED: i64 = 600;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell {
    pub at: Pos,
    /// How far it is from the sky, along the glass.
    pub far: i32,
    /// How it shone before.
    pub was: usize,
}
/// A flash on its way through glass that is joined together.
pub struct Wave {
    /// From the sky down.
    cells: Vec<Cell>,
    start: i64,
    /// The glass before these is lit, or dark again.
    lit: usize,
    dark: usize,
}
impl Wave {
    pub fn new(mut cells: Vec<Cell>, start: i64) -> Self {
        cells.sort_by_key(|cell| (cell.far, cell.at));
        Self { cells, start, lit: 0, dark: 0 }
    }
    /// The glass that lights up now, and the glass that goes out.
    pub fn step(&mut self, now: i64) -> [Range<usize>; 2] {
        let front = (now - self.start).min(i64::from(i32::MAX / SPEED)) as i32 * SPEED;
        let reach = |from: usize, to: i32| from + self.cells[from..].iter().take_while(|cell| cell.far <= to).count();
        let (lit, dark) = (reach(self.lit, front), reach(self.dark, front - BRIGHT * SPEED));
        let steps = [self.lit..lit, self.dark..dark];
        (self.lit, self.dark) = (lit, dark);
        steps
    }
    pub fn is_over(&self) -> bool {
        self.dark == self.cells.len()
    }
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
    /// The glass that is bright right now.
    pub fn held(&self) -> impl Iterator<Item = Pos> {
        self.cells[self.dark..self.lit].iter().map(|cell| cell.at)
    }
    pub fn runs_in(&self, at: Pos) -> bool {
        self.cells.iter().any(|cell| cell.at == at)
    }
}

/// Lightning that is still in the glass. A bottle takes it out of any part of it.
pub struct Charge {
    pub glass: Vec<Pos>,
    /// The open ends. They stay bright as long as the charge is there.
    pub tips: Vec<Pos>,
    pub end: i64,
}

/// Glass that a spark of static has lit.
pub struct Spark {
    /// Where it was touched, and how far the rest is from there, along the glass.
    pub from: Pos,
    pub glass: HashMap<Pos, i32>,
    pub end: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flash_runs_down_and_goes_out_behind_itself() {
        let cells = (0..40).rev().map(|far| Cell { at: [0, 60 - far, 0], far, was: 2 }).collect();
        let mut wave = Wave::new(cells, 100);
        assert_eq!(wave.step(99), [0..0, 0..0]);
        assert_eq!(wave.step(100), [0..1, 0..0]);
        assert_eq!(wave.step(101), [1..5, 0..0]);
        assert_eq!(wave.held().count(), 5);
        assert!(wave.runs_in([0, 21, 0]) && !wave.runs_in([0, 20, 0]));
        // A step that the server missed is made up for.
        assert_eq!(wave.step(105), [5..21, 0..1]);
        assert_eq!(wave.step(114), [21..40, 1..37]);
        assert!(!wave.is_over());
        wave.step(115);
        assert!(wave.is_over());
        assert_eq!(wave.held().count(), 0);
    }
}
