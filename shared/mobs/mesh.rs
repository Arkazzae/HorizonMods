//! Boxes cut into flat faces.

use crate::models::{Cut, Model, TILE, UNSEEN};

/// A flat face of a bone.
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub bone: usize,
    /// Index into [`Model::paints`].
    pub paint: usize,
    /// From the pivot of the bone: top left, bottom left, bottom right, top right as seen from outside.
    pub corners: [[f32; 3]; 4],
    /// Pixels of the tile for those corners, 0 to 16.
    pub pixels: [[f32; 2]; 4],
}

/// Normal of a side, the axis its picture runs along, the axis it goes down along, in the order of [`crate::models::Cube::faces`].
const SIDES: [(usize, bool, usize, usize); 6] = [
    (1, true, 0, 2),
    (1, false, 0, 2),
    (0, true, 2, 1),
    (0, false, 2, 1),
    (2, true, 0, 1),
    (2, false, 0, 1),
];

/// Anything flatter than this has no face there.
const FLAT: f32 = 0.01;

impl Model {
    /// All faces of all bones, bone by bone.
    pub fn mesh(&self) -> Vec<Quad> {
        let mut quads = Vec::with_capacity(self.quads);
        for (bone, b) in self.bones.iter().enumerate() {
            for cube in b.cubes {
                let low = cube.from.map(|v| v - cube.grow);
                let high = cube.to.map(|v| v + cube.grow);
                for (side, &(normal, outward, across, down)) in SIDES.iter().enumerate() {
                    let flat = high[normal] - low[normal] < FLAT;
                    let unseen = cube.faces[side] == UNSEEN;
                    let thin = high[across] - low[across] < FLAT || high[down] - low[down] < FLAT;
                    if unseen || thin || (flat && !outward) {
                        continue;
                    }
                    let face = self.faces[cube.faces[side] as usize];
                    let level = if outward { high[normal] } else { low[normal] };
                    for [a0, a1, u0, u1] in strips(low[across], high[across], face.cut, 0) {
                        // A picture has its top at v = 0, a wall has it at the highest y.
                        let rows = if down == 1 {
                            strips(-high[1], -low[1], face.cut, 1)
                                .into_iter()
                                .map(|[a, b, u, v]| [-b, -a, v, u])
                                .collect()
                        } else {
                            strips(low[2], high[2], face.cut, 1)
                        };
                        for [q0, q1, v0, v1] in rows {
                            let ring = [
                                [a0, q0, u0, v0],
                                [a1, q0, u1, v0],
                                [a1, q1, u1, v1],
                                [a0, q1, u0, v1],
                            ];
                            let mut corners = ring.map(|[a, q, _, _]| {
                                let mut p = [0.0; 3];
                                p[across] = a - b.pivot[across];
                                p[down] = q - b.pivot[down];
                                p[normal] = level - b.pivot[normal];
                                p
                            });
                            let mut pixels = ring.map(|[_, _, u, v]| [u, v]);
                            // The game takes the normal from the winding, so every face goes around the same way.
                            if turns_inward(&corners, normal, outward) {
                                corners.reverse();
                                pixels.reverse();
                            }
                            quads.push(Quad {
                                bone,
                                paint: face.paint as usize,
                                corners,
                                pixels,
                            });
                        }
                    }
                }
            }
        }
        quads
    }

    /// Texture coordinates of a tile's pixels in a picture with this many columns and rows, 0 to 1.
    pub fn on_atlas(tile: u16, [columns, rows]: [u16; 2], pixels: [[f32; 2]; 4]) -> [[f32; 2]; 4] {
        // A hair inside, so that a neighbour never shows at the edge.
        const INSET: f32 = 1.0 / 64.0;
        let middle = [0, 1].map(|i| pixels.iter().map(|p| p[i]).sum::<f32>() / 4.0);
        pixels.map(|p| {
            let [x, y] = [0, 1].map(|i| p[i] + INSET * (middle[i] - p[i]).signum());
            [
                ((tile % columns) as f32 + x / TILE) / columns as f32,
                ((tile / columns) as f32 + y / TILE) / rows as f32,
            ]
        })
    }
}

fn turns_inward(c: &[[f32; 3]; 4], normal: usize, outward: bool) -> bool {
    let [a, b] = [1, 2].map(|i| [0, 1, 2].map(|k| c[i][k] - c[0][k]));
    let (i, j) = ((normal + 1) % 3, (normal + 2) % 3);
    (a[i] * b[j] - a[j] * b[i] > 0.0) != outward
}

/// Cuts a side into pieces no longer than a tile: from, to, and the pixels at both ends.
///
/// Short sides start at the pixel their place in the model points at, so two boxes that touch show one pattern.
fn strips(low: f32, high: f32, cut: Cut, axis: usize) -> Vec<[f32; 4]> {
    match cut {
        Cut::Whole => return vec![[low, high, 0.0, TILE]],
        Cut::Window(w) => return vec![[low, high, w[axis], w[axis] + w[axis + 2]]],
        Cut::Tiled => {}
    }
    let mut out = Vec::new();
    let mut at = low;
    while at < high - 0.001 {
        let end = (at + TILE).min(high);
        let length = end - at;
        let first = if length == TILE {
            0.0
        } else {
            low.rem_euclid(TILE).min(TILE - length)
        };
        out.push([at, end, first, first + length]);
        at += TILE;
    }
    out
}
