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

pub(super) fn model(pack: Pack, armored: bool, crouching: bool) -> &'static ModelPart {
    static ALL: LazyLock<[[ModelPart; 4]; 7]> = LazyLock::new(|| {
        Pack::ALL.map(|pack| std::array::from_fn(|i| bake(fitted(pack, i & 1 != 0), i & 2 != 0)))
    });
    &ALL[pack as usize][usize::from(armored) + 2 * usize::from(crouching)]
}

// The source model is centered six pixels behind the torso and thirteen
// below the shoulders. The skin ends at z=2 and a chestplate at z=3.
fn fitted(pack: Pack, armored: bool) -> Vec<Piece> {
    let source = pieces(pack);
    let chest = if armored { 3. } else { 2. };
    let seam = chest - 6.;
    let shell = if armored { 3.08 } else { 2.3 };
    let mut fitted = Vec::with_capacity(source.len() + 1);
    // A leather pad joins the pack to the torso inside the sleeve line.
    let straps = source.len() - 4;
    fitted.push(Piece(
        [-3.85, 1.35, seam - 0.04],
        [3.85, 12.83, shell - 6. + 0.25],
        source[straps].2,
    ));
    for (i, &Piece(mut lo, mut hi, windows)) in source.iter().enumerate() {
        if i >= straps {
            let outer = -6. - shell - 0.62;
            if hi[2] < -7. {
                // Chest strap tucked under the shoulder loop.
                lo[2] = outer;
                hi[2] = -6. - chest + 0.04;
                hi[1] = 12.82;
            } else {
                lo[1] = 12.76;
                lo[2] = outer - 0.02;
                hi[2] = shell - 6. + 0.55;
            }
        } else {
            // The traveler's roll and pockets share the main bag's anchor.
            // Its unscaled body extends a full pixel above the shoulders.
            let scale = if pack == Pack::Traveler { 0.88 } else { 1. };
            for v in [&mut lo, &mut hi] {
                v[0] *= scale;
                v[1] = 1. + (v[1] - 1.) * scale;
                v[2] = (v[2] + 4.) * scale + shell - 6.;
            }
            // Only the collar and gear above it need head clearance.
            if lo[1] >= 12. && hi[1] > 13. {
                lo[2] = lo[2].max(-0.75).min(hi[2] - 0.3);
            } else if lo[1] < 12. && hi[1] > 13. && lo[2] < -0.75 {
                hi[1] = 12.96;
            }
        }
        fitted.push(Piece(lo, hi, windows));
    }
    fitted
}
// Ground geometry uses the source boxes without the four strap pieces.
// Keep the bounds and the scale in sync with design/packs.py.
fn standing(pack: Pack) -> Vec<Piece> {
    let source = pieces(pack);
    let body = &source[..source.len() - 4];
    let span = |i: usize| {
        let min = body.iter().map(|p| p.0[i]).fold(f32::INFINITY, f32::min);
        let max = body
            .iter()
            .map(|p| p.1[i])
            .fold(f32::NEG_INFINITY, f32::max);
        (min, max)
    };
    let (base, top) = span(1);
    let (front, back) = span(2);
    let scale = (16. / (top - base)).min(1.);
    let point = |[x, y, z]: [f32; 3]| {
        [
            x * scale,
            (y - base) * scale,
            (z - (front + back) * 0.5) * scale,
        ]
    };
    body.iter()
        .map(|&Piece(lo, hi, uv)| Piece(point(lo), point(hi), uv))
        .collect()
}

pub(super) fn placed(pack: Pack) -> &'static ModelPart {
    static ALL: LazyLock<[ModelPart; 7]> =
        LazyLock::new(|| Pack::ALL.map(|pack| bake(standing(pack), false)));
    &ALL[pack as usize]
}

fn bake(boxes: Vec<Piece>, crouching: bool) -> ModelPart {
    let mut polys = Vec::new();
    for Piece(lo, hi, windows) in boxes {
        // Keep gear above the collar upright when the torso pitches forward.
        // Leave the pad, bag and straps attached to the posed torso.
        let slope = if crouching && lo[1] >= 11. && lo[2] > -6. {
            0.5_f32.tan()
        } else {
            0.
        };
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
            if axis == 2 {
                norm[2] /= slope.hypot(1.);
                norm[1] = -slope * norm[2];
            }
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
                p[2] += (p[1] - 11.) * slope;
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
            for armored in [false, true] {
                for crouching in [false, true] {
                    let faces = &model(pack, armored, crouching).polygons;
                    assert_eq!(faces.len(), (pieces(pack).len() + 1) * 6);
                    for face in faces {
                        for vertex in &face.vertices {
                            assert!(
                                (0.0..=1.0).contains(&vertex.u) && (0.0..=1.0).contains(&vertex.v)
                            );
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
    }
    #[test]
    fn placed_bags_stand_on_the_floor_and_fit_in_one_block() {
        for pack in Pack::ALL {
            let faces = &placed(pack).polygons;
            assert_eq!(faces.len(), (pieces(pack).len() - 4) * 6);
            let mut bottom = f32::INFINITY;
            for v in faces.iter().flat_map(|f| &f.vertices) {
                let [x, y, z] = v.pos;
                bottom = bottom.min(y);
                assert!(
                    x.abs() <= 8. && z.abs() <= 8. && y <= 16.001,
                    "{pack:?}: {:?}",
                    v.pos
                );
            }
            assert_eq!(bottom, 0.);
        }
    }

    #[test]
    fn all_harnesses_touch_the_torso_and_the_bag() {
        for pack in Pack::ALL {
            for armored in [false, true] {
                let mesh = fitted(pack, armored);
                let Piece(lo, hi, _) = mesh[0];
                let back = if armored { 3. } else { 2. };
                assert!((lo[2] + 6. - back).abs() < 0.05);
                assert!(
                    mesh[1..mesh.len() - 4].iter().any(|Piece(a, b, _)| {
                        (0..3).all(|axis| a[axis] < hi[axis] && b[axis] > lo[axis])
                    }),
                    "{pack:?}: pad does not touch bag"
                );
                for pair in mesh[mesh.len() - 4..].as_chunks::<2>().0 {
                    assert!(pair[0].1[1] >= pair[1].0[1]);
                    assert!(pair[1].1[2] > lo[2] && pair[1].0[1] < hi[1]);
                }
            }
        }
    }
}
