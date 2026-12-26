//! What is left of a sound on its way to the ear, and where it seems to come from.

use super::grid::{Grid, Walk};
use super::{Material, Ways};
use crate::tuning::{BODY_NEAR, CORNER, CORNER_ECHO, HUSH, HUSH_AT, MOST_DULL, MOST_LOSS, ROOM_CARRIES, WATERLINE};

/// A sound after its way through walls and around corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    /// 0 to 1: what is left of its loudness. How it fades with the distance is not in here.
    pub gain: f32,
    /// 0 to 1: what is left of it for the echo of the room. Walls and doors swallow that too, but it finds its way around
    /// corners.
    pub echo: f32,
    /// Hertz: what is left of the high notes.
    pub lowpass: f32,
    /// Where it seems to come from: its own place, or just as far away towards the opening it comes through.
    pub from: [f64; 3],
}

impl Heard {
    /// Nothing is in between.
    pub fn clear(from: [f64; 3]) -> Self {
        Self { gain: 1.0, echo: 1.0, lowpass: 20_000.0, from }
    }

    /// With only a share of what the walls take away, 0 to 1. The direction stays: an opening is where it is.
    #[must_use]
    pub fn by(self, share: f32) -> Self {
        let share = share.clamp(0.0, 1.0);
        Self {
            gain: self.gain.powf(share),
            echo: self.echo.powf(share),
            lowpass: 20_000.0 * (self.lowpass / 20_000.0).powf(share),
            ..self
        }
    }
}

/// Decibels and octaves of high notes that a sound loses.
#[derive(Clone, Copy, Default)]
struct Loss {
    quiet: f32,
    dull: f32,
}

impl Loss {
    fn add(&mut self, more: Self) {
        self.quiet += more.quiet;
        self.dull += more.dull;
    }
}

/// What a straight line crosses: all of it, and what a sound through the air loses too (leaves, water).
#[derive(Clone, Copy, Default)]
struct Crossed {
    all: Loss,
    veil: Loss,
}

/// `hush` is that of the [`super::Echo`] around the ear.
pub fn heard(grid: &Grid, ways: &Ways, hush: f32, ear: [f64; 3], from: [f64; 3]) -> Heard {
    let away: [f32; 3] = std::array::from_fn(|i| (from[i] - ear[i]) as f32);
    let far = away.iter().map(|v| v * v).sum::<f32>().sqrt();
    let clear = Heard::clear(from);
    let cell = ear.map(|v| v.floor() as i32);
    if !far.is_finite() || far < BODY_NEAR || grid.index(cell).is_none() {
        return clear;
    }
    let softened = HUSH * hush * (far / HUSH_AT).min(1.0);
    let way = away.map(|v| v / far);

    // Four lines instead of one: who steps out from behind a corner is heard bit by bit. None ends lower than the
    // sound, which often stands right on the ground.
    let flat = (way[0] * way[0] + way[2] * way[2]).sqrt();
    let side = if flat < 0.01 { [0.35, 0.0] } else { [0.35 * way[2] / flat, -0.35 * way[0] / flat] };
    let spots = [[0.0, 0.1, 0.0], [side[0], 0.1, side[1]], [-side[0], 0.1, -side[1]], [0.0, 0.5, 0.0]];
    let (mut through, mut dull) = (0.0, 0.0);
    let mut veil = Loss::default();
    for spot in spots {
        let crossed = walls(grid, ear, std::array::from_fn(|i| away[i] + spot[i]));
        let left = energy(crossed.all.quiet);
        through += left / spots.len() as f32;
        dull += left * crossed.all.dull / spots.len() as f32;
        veil.quiet += crossed.veil.quiet / spots.len() as f32;
        veil.dull += crossed.veil.dull / spots.len() as f32;
    }
    dull /= through;

    let around = if through < 0.99 { ways.around(grid, ear, from) } else { None };
    let Some(around) = around else {
        let gain = through.sqrt();
        return Heard { gain, echo: gain, lowpass: cutoff(dull + softened), from };
    };
    // The sound fades on the longer way; `from` stays as far away as it is, so that everything else that depends on
    // the distance goes on as if the sound came straight.
    let door = Material::Thin.surface();
    let detour = far / around.length.max(far);
    let quiet = veil.quiet + door.loss * around.doors;
    // Where the search ends nothing but the wall is left. Bit by bit in decibels, so that no step stands out.
    let fade = 10.0_f32.powf(-0.1 * MOST_LOSS * around.fades.powi(2));
    let by_air = energy(quiet + CORNER[0] * around.turns) * detour.powi(2) * fade;
    let by_echo = energy(quiet + CORNER_ECHO * CORNER[0] * around.turns) * detour.powf(2.0 * ROOM_CARRIES) * fade;
    let share = by_air / (through + by_air);
    let dull = (1.0 - share) * dull + share * (veil.dull + door.dull * around.doors + CORNER[1] * around.turns);
    let [gain, echo] = [by_air, by_echo].map(|air| through.max(air).sqrt());
    let lowpass = cutoff(dull + softened);
    let Some(first) = around.first else {
        return Heard { gain, echo, lowpass, from };
    };
    // Between the two directions, nearer to the louder one.
    let opening: [f32; 3] = std::array::from_fn(|i| (first[i] - ear[i]) as f32);
    let near = opening.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.01);
    let mixed: [f32; 3] = std::array::from_fn(|i| way[i] * (1.0 - share) + opening[i] / near * share);
    let long = mixed.iter().map(|v| v * v).sum::<f32>().sqrt();
    let from = if long < 0.1 { from } else { std::array::from_fn(|i| ear[i] + f64::from(mixed[i] / long * far)) };
    Heard { gain, echo, lowpass, from }
}

fn energy(decibels: f32) -> f32 {
    10.0_f32.powf(-0.1 * MOST_LOSS * (1.0 - (-decibels / MOST_LOSS).exp()))
}

fn cutoff(octaves: f32) -> f32 {
    20_000.0 * 2.0_f32.powf(-MOST_DULL * (1.0 - (-octaves / MOST_DULL).exp()))
}

/// Everything on the straight line, without the block of the ear and that of the sound itself.
fn walls(grid: &Grid, ear: [f64; 3], to: [f32; 3]) -> Crossed {
    let low = grid.origin();
    let start: [f32; 3] = std::array::from_fn(|i| (ear[i] - f64::from(low[i])) as f32);
    let far = to.iter().map(|v| v * v).sum::<f32>().sqrt();
    let goal: [i32; 3] = std::array::from_fn(|i| (start[i] + to[i]).floor() as i32);
    let mut walk = Walk::new(start, to.map(|v| v / far));
    let mut wet = grid.at(ear.map(|v| v.floor() as i32)) == Material::Water;
    let mut crossed = Crossed::default();
    while let Some(index) = walk.advance() {
        if walk.t >= far || walk.at() == goal {
            break;
        }
        let material = grid.cell(index);
        let surface = material.surface();
        let inside = walk.end().min(far) - walk.t;
        let mut loss = Loss { quiet: surface.loss * inside, dull: surface.dull * inside };
        let dry = matches!(material, Material::Air | Material::Cover | Material::Leaves);
        if dry && wet || material == Material::Water && !wet {
            (loss.quiet, loss.dull, wet) = (loss.quiet + WATERLINE[0], loss.dull + WATERLINE[1], !wet);
        }
        crossed.all.add(loss);
        if dry || material == Material::Water {
            crossed.veil.add(loss);
        }
    }
    crossed
}
