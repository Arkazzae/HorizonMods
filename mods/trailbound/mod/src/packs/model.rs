//! Worn packs follow the player's torso, including its crouch and walk rotations.
use super::{Pack, Piece, shapes};
use mod_api::*;
use std::sync::LazyLock;

fn pieces(pack: Pack) -> &'static [Piece] {
    match pack {
        Pack::Sack => shapes::SACK,
        Pack::Caver => shapes::CAVER,
        Pack::Miner => shapes::MINER,
        Pack::Rescue => shapes::RESCUE,
        Pack::Stove => shapes::STOVE,
        Pack::Diver => shapes::DIVER,
        Pack::Traveler => shapes::TRAVELER,
    }
}

pub(super) fn model(pack: Pack) -> &'static ModelPart {
    static ALL: LazyLock<[ModelPart; 7]> = LazyLock::new(|| Pack::ALL.map(bake));
    &ALL[pack as usize]
}

fn bake(pack: Pack) -> ModelPart {
    let mut polys = Vec::new();
    for &Piece(mut lo, mut hi, windows) in pieces(pack) {
        // Keep the strap on the chest and extend it back to the bag. Give the
        // skin's jacket and the back of the helmet clearance above the shoulders.
        if lo[2] < -7. {
            lo[2] -= 0.4;
            if hi[2] < -7. {
                hi[2] -= 0.4;
            } else {
                hi[2] += 2.;
            }
        } else {
            lo[2] += 1.15;
            hi[2] += 1.15;
            if hi[1] > 13. {
                lo[2] = lo[2].max(-0.75).min(hi[2] - 0.3);
            }
        }
        // Face normal, its two texture axes and the order for outward winding.
        for (face, (axis, u, v, positive)) in [
            (1, 0, 2, true),
            (1, 0, 2, false),
            (0, 2, 1, true),
            (0, 2, 1, false),
            (2, 0, 1, true),
            (2, 0, 1, false),
        ]
        .into_iter()
        .enumerate()
        {
            let [tile, x, y, w, h] = windows[[0, 0, 1, 1, 2, 3][face]];
            let ox = f32::from(tile % 20 * 16 + x);
            let oy = f32::from(tile / 20 * 16 + y);
            let mut norm = [0.; 3];
            norm[axis] = if positive { 1. } else { -1. };
            let mut points = [(false, false), (true, false), (true, true), (false, true)];
            if positive != (axis == 2) {
                points.reverse();
            }
            let vertices = points.map(|(right, high)| {
                let mut p = lo;
                if positive {
                    p[axis] = hi[axis];
                }
                if right {
                    p[u] = hi[u];
                }
                if high {
                    p[v] = hi[v];
                }
                let coord = |start: f32, size: u16, end: bool| {
                    if end {
                        start + f32::from(size) - 0.02
                    } else {
                        start + 0.02
                    }
                };
                ModelVertex::new(
                    p,
                    coord(ox, w, right) / 320.,
                    coord(oy, h, high ^ (v == 1)) / 304.,
                )
            });
            polys.push(ModelPolygon::new(vertices, norm));
        }
    }
    ModelPart::new(polys, vec![], PartPose::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_packs_have_outward_faces_and_valid_uvs() {
        for pack in Pack::ALL {
            let faces = &model(pack).polygons;
            assert_eq!(faces.len(), pieces(pack).len() * 6);
            for face in faces {
                for vertex in &face.vertices {
                    assert!((0.0..=1.0).contains(&vertex.u) && (0.0..=1.0).contains(&vertex.v));
                }
                let [a, b, c, _] = face.vertices.map(|v| v.pos);
                let u = [0, 1, 2].map(|i| b[i] - a[i]);
                let v = [0, 1, 2].map(|i| c[i] - a[i]);
                let [x, y, z] = face.normal;
                let area = x * (u[1] * v[2] - u[2] * v[1])
                    + y * (u[2] * v[0] - u[0] * v[2])
                    + z * (u[0] * v[1] - u[1] * v[0]);
                assert!(area > 0.0, "{pack:?} {face:?}");
            }
        }
    }
}
