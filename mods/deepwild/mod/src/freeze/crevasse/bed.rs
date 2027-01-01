//! How a whole whale lies in a crevasse, and which blocks its body fills. Nothing here knows about the game.
use crate::{
    crystal::room::At,
    models::{FROZEN_WHALE, Model},
};
use std::{collections::BTreeMap, sync::LazyLock};

type Spot = [f64; 3];

/// What the whale froze in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bed {
    /// It came up for air through the ice of the lake.
    Lake,
    /// The ice of a wall holds one side of it.
    Wall,
}
pub const BEDS: [Bed; 2] = [Bed::Lake, Bed::Wall];

impl Bed {
    pub fn name(self) -> &'static str {
        match self {
            Bed::Lake => "lake",
            Bed::Wall => "wall",
        }
    }
    /// Pitch, yaw and roll in degrees while the crevasse isn't turned. The head points to the start of the crevasse.
    pub fn turn(self) -> Spot {
        match self {
            Bed::Lake => [-21., -82., -9.],
            Bed::Wall => [-7., -90., 12.],
        }
    }
    /// From the middle of the block that holds the whale to the middle of the whale.
    pub fn off(self) -> Spot {
        match self {
            Bed::Lake => [-0.5, -0.45, -0.1],
            Bed::Wall => [-0.5; 3],
        }
    }
    /// The blocks around that one which the body touches, and how many quarters of their height somebody can't walk
    /// through. Zero is a corner that only reaches in.
    pub fn body(self) -> &'static BTreeMap<At, u8> {
        static BODIES: LazyLock<[BTreeMap<At, u8>; 2]> = LazyLock::new(|| BEDS.map(filled));
        &BODIES[self as usize]
    }
}

/// The point of the model that lies in the middle of its bed, in pixels.
pub const HEART: f64 = 9.;
/// Frost on the whale that nobody bumps into.
const SOFT: [&str; 3] = ["snow", "snow_head", "icicles"];
/// A cube thinner than this is a card.
const CARD: f64 = 0.5;
/// How many points of a block are looked at along each side.
const FINE: i32 = 4;

/// Turns around `axis`. The next two axes follow it in a circle.
fn spin(at: Spot, axis: usize, degrees: f64) -> Spot {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [b, c] = [(axis + 1) % 3, (axis + 2) % 3];
    let mut to = at;
    to[b] = at[b] * cos - at[c] * sin;
    to[c] = at[b] * sin + at[c] * cos;
    to
}
/// Undoes the turn of the whole whale: first its yaw, then its pitch and its roll.
fn upright(at: Spot, [pitch, yaw, roll]: Spot) -> Spot {
    spin(spin(spin(at, 1, -yaw), 0, -pitch), 2, -roll)
}
/// From the frame of the whole model into the frame of a bone, where its boxes are straight.
fn into(model: &Model, bone: usize, at: Spot) -> Spot {
    let b = &model.bones[bone];
    let at = b.parent.map_or(at, |parent| into(model, parent.into(), at));
    let [pivot, shift, turn] = [b.pivot, b.shift, b.turn].map(|v| v.map(f64::from));
    let at = std::array::from_fn(|i| at[i] - pivot[i] - shift[i]);
    let at = spin(spin(spin(at, 2, -turn[2]), 1, -turn[1]), 0, -turn[0]);
    std::array::from_fn(|i| at[i] + pivot[i])
}

fn filled(bed: Bed) -> BTreeMap<At, u8> {
    let model = &FROZEN_WHALE;
    let (off, turn, size) = (bed.off(), bed.turn(), 16. / f64::from(model.scale));
    let bones: Vec<_> = (0..model.bones.len())
        .filter(|i| !SOFT.contains(&model.bones[*i].name))
        .map(|i| {
            let cubes = model.bones[i].cubes.iter().map(|cube| [cube.from, cube.to].map(|v| v.map(f64::from)));
            let cubes: Vec<_> = cubes.filter(|[from, to]| (0..3).all(|k| to[k] - from[k] > CARD)).collect();
            // Straight lines stay straight, so four points say where all the others go.
            let to = |at: Spot| {
                let [x, y, z] = upright(std::array::from_fn(|k| at[k] - off[k]), turn).map(|v| v * size);
                into(model, i, [x, y + HEART, z])
            };
            let zero = to([0.; 3]);
            let sides = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|side| {
                let end = to(side);
                [0, 1, 2].map(|k| end[k] - zero[k])
            });
            (zero, sides, cubes)
        })
        .collect();
    let inside = |at: Spot| {
        bones.iter().any(|(zero, sides, cubes)| {
            let at = [0, 1, 2].map(|k| zero[k] + at[0] * sides[0][k] + at[1] * sides[1][k] + at[2] * sides[2][k]);
            cubes.iter().any(|[from, to]| (0..3).all(|k| at[k] > from[k] && at[k] < to[k]))
        })
    };
    let fine = |cell: i32, n: i32| f64::from(cell) + (f64::from(n) + 0.5) / f64::from(FINE) - 0.5;
    let mut body = BTreeMap::new();
    for [x, y, z] in (-12..=12).flat_map(|x| (-6..=7).flat_map(move |y| (-9..=9).map(move |z| [x, y, z]))) {
        // The highest point of each of the sixteen columns.
        let tops: Vec<_> = (0..FINE * FINE)
            .filter_map(|n| {
                let at = |up: i32| [fine(x, n % FINE), fine(y, up), fine(z, n / FINE)];
                (0..FINE).rev().find(|up| inside(at(*up)))
            })
            .collect();
        if tops.is_empty() {
            continue;
        }
        // The level that half of the block reaches.
        let high = (0..FINE).rev().find(|up| tops.iter().filter(|top| *top >= up).count() as i32 * 2 >= FINE * FINE);
        body.insert([x, y, z], high.map_or(0, |up| up as u8 + 1));
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_is_one_piece_as_long_as_the_whale() {
        for bed in BEDS {
            let body = bed.body();
            assert_eq!(body[&[0; 3]], 4, "{bed:?}: its own block is hidden");
            let firm: Vec<_> = body.iter().filter(|(_, high)| **high > 0).map(|(at, _)| *at).collect();
            let long = |i: usize| firm.iter().map(|at| at[i]).max().unwrap() - firm.iter().map(|at| at[i]).min().unwrap();
            assert!((13..18).contains(&long(0)), "{bed:?} {}", long(0));
            assert!((90..260).contains(&firm.len()), "{bed:?} {}", firm.len());
            // The head is where the crevasse starts.
            let wide = |x: i32| firm.iter().filter(|at| at[0] == x).count();
            assert!(wide(-6) > wide(6), "{bed:?} {} {}", wide(-6), wide(6));
            // Nothing is cut off at the edge of the box.
            assert!(body.keys().all(|[x, y, z]| x.abs() < 12 && (-5..7).contains(y) && z.abs() < 9), "{bed:?}");
        }
    }
}
