//! The blocks of water in one column of a stream. Still water fills the bed. Where the next piece of the stream lies lower,
//! the water runs down in a slope or falls.
use super::{Patch, Shape, shapes};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Water {
    Still,
    /// Runs on, as high as vanilla's `level` from 1 to 7.
    Running(u8),
    Falling,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub y: i32,
    pub water: Water,
}

/// How far the slope below a step reaches.
const SLOPE: i32 = 4;

pub fn cells(seed: i64, x: i32, z: i32) -> Vec<Cell> {
    column(&mut around(seed), x, z)
}

/// Shapes of columns that lie close together.
pub fn around(seed: i64) -> impl FnMut(i32, i32) -> Option<Shape> {
    let mut patches: Vec<([i32; 2], Option<Arc<Patch>>)> = Vec::new();
    move |x, z| {
        let chunk = [x >> 4, z >> 4];
        let found = patches.iter().position(|(at, _)| *at == chunk).unwrap_or_else(|| {
            patches.push((chunk, shapes(seed, chunk[0], chunk[1])));
            patches.len() - 1
        });
        patches[found].1.as_ref().and_then(|patch| patch.at(x, z)).copied()
    }
}

/// The blocks of a column that have to be ground, from below, or water would run out of its bed. Caves are dug after the
/// valleys, through the bed of a stream as well as behind its waterfalls.
pub fn walls(shape: &mut impl FnMut(i32, i32) -> Option<Shape>, x: i32, z: i32) -> Vec<i32> {
    let Some(here) = shape(x, z) else { return Vec::new() };
    // Without a bank the land is as it was, and may lie lower than the water.
    let firm = here.dam.round() as i32;
    let mut blocks: Vec<i32> = if here.water.is_some() { vec![firm.saturating_sub(1), firm] } else { Vec::new() };
    for [x, z] in [[x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]] {
        if let Some((level, bed)) = shape(x, z).and_then(|side| Some((side.water?, side.cut as i32))) {
            blocks.extend(bed + 1..=level + 1);
        }
    }
    blocks.retain(|&y| y <= firm && here.dam > f32::MIN);
    blocks.sort_unstable();
    blocks.dedup();
    blocks
}

pub fn column(shape: &mut impl FnMut(i32, i32) -> Option<Shape>, x: i32, z: i32) -> Vec<Cell> {
    let Some((level, bed)) = shape(x, z).and_then(|here| Some((here.water?, here.cut as i32))) else { return Vec::new() };
    let mut cells: Vec<Cell> = (bed + 1..=level).map(|y| Cell { y, water: Water::Still }).collect();
    // The nearest higher water, along the water.
    let mut seen = vec![[x, z]];
    let mut from = 0;
    for far in 1..=SLOPE {
        let until = seen.len();
        let mut top = None;
        for i in from..until {
            let [x, z] = seen[i];
            for next in [[x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]] {
                if seen.contains(&next) {
                    continue;
                }
                let Some(water) = shape(next[0], next[1]).and_then(|next| next.water) else { continue };
                if water > level {
                    top = top.max(Some(water));
                } else if water == level {
                    seen.push(next);
                }
            }
        }
        if let Some(top) = top {
            if far == 1 {
                cells.extend((level + 1..top).map(|y| Cell { y, water: Water::Falling }));
                cells.push(Cell { y: top, water: Water::Running(1) });
            } else if top == level + 1 {
                cells.push(Cell { y: top, water: Water::Running((far * 2 - 1) as u8) });
            }
            break;
        }
        from = until;
    }
    cells
}

/// Whether water still reaches running water, which `water` gives as its amount and whether it is a spring. Once somebody
/// builds a dam this fails for the first block below it, and as that dries up for one after the other.
pub fn fed(water: impl Fn([i32; 3]) -> Option<(u8, bool)>, [x, y, z]: [i32; 3]) -> bool {
    let amount = water([x, y, z]).map_or(0, |(amount, _)| amount);
    water([x, y + 1, z]).is_some()
        || [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]
            .into_iter()
            .filter_map(&water)
            .any(|(other, spring)| spring || other > amount)
}
