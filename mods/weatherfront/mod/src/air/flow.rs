//! Carries things with the wind: second order where the air is smooth, first order where it isn't (monotonized
//! central limiter, van Leer 1977), so nothing overshoots and what leaves one cube always arrives in the next.

use super::{AREA, Field, LEVELS, SIDE, at};

type Row = [f32; SIDE];

fn row(field: &[f32], level: usize, z: usize) -> &Row {
    field[at(level, z, 0)..][..SIDE]
        .try_into()
        .expect("a row is as long as the map")
}

/// What crosses the face between `b` and `c` in a step. `a` and `d` are the neighbours behind them, `speed` is in cubes
/// per step.
#[inline(always)]
fn crossing(a: f32, b: f32, c: f32, d: f32, speed: f32) -> f32 {
    let step = c - b;
    let (from, behind) = if speed >= 0.0 { (b, b - a) } else { (c, d - c) };
    let least = |a: f32, b: f32| if a < b { a } else { b };
    let steep = least(
        least(2.0 * step.abs(), 2.0 * behind.abs()),
        0.5 * (step + behind).abs(),
    );
    let slope = if step * behind > 0.0 {
        steep.copysign(step)
    } else {
        0.0
    };
    let pace = speed.abs();
    speed * from + 0.5 * pace * (1.0 - pace) * slope
}

fn cross(out: &mut [f32], [a, b, c, d]: [&Row; 4], speed: &Row) {
    let out: &mut Row = out.try_into().expect("a row is as long as the map");
    for i in 0..SIDE {
        out[i] = crossing(a[i], b[i], c[i], d[i], speed[i]);
    }
}

/// Moves `what` for one step. `wind` holds the speeds through the lower x, bottom and lower z faces of each cube;
/// nothing passes the ground and the lid.
pub fn carry(what: &mut Field, [x, up, z]: [&Field; 3], flux: &mut Field) {
    // Capture vertical flow before changing any level. The ground and lid
    // are both closed, so they share the zero plane at index zero.
    flux[..AREA].fill(0.0);
    for level in 1..LEVELS {
        let levels = [
            level.saturating_sub(2),
            level - 1,
            level,
            (level + 1).min(LEVELS - 1),
        ];
        for line in 0..SIDE {
            let q = levels.map(|level| row(what, level, line));
            cross(
                &mut flux[at(level, line, 0)..][..SIDE],
                q,
                row(up, level, line),
            );
        }
    }

    // Only the north-south faces still need neighbouring rows. Save one
    // plane of those, then finish each row while its east-west flow is hot.
    let mut north = [[0.0; SIDE]; SIDE];
    for level in 0..LEVELS {
        for (line, face) in north.iter_mut().enumerate() {
            let q = [SIDE - 2, SIDE - 1, 0, 1].map(|away| row(what, level, (line + away) % SIDE));
            cross(face, q, row(z, level, line));
        }
        for line in 0..SIDE {
            let (q, speed) = (row(what, level, line), row(x, level, line));
            let mut wide = [0.0; SIDE + 4];
            wide[2..SIDE + 2].copy_from_slice(q);
            wide[..2].copy_from_slice(&q[SIDE - 2..]);
            wide[SIDE + 2..].copy_from_slice(&q[..2]);
            let mut through = [0.0; SIDE + 1];
            for i in 0..SIDE {
                through[i] = crossing(wide[i], wide[i + 1], wide[i + 2], wide[i + 3], speed[i]);
            }
            through[SIDE] = through[0];
            let (near, far) = (&north[line], &north[(line + 1) % SIDE]);
            let below = row(flux, level, line);
            let above = row(flux, (level + 1) % LEVELS, line);
            let out = &mut what[at(level, line, 0)..][..SIDE];
            for i in 0..SIDE {
                let change = (through[i] - through[i + 1]) + (near[i] - far[i]);
                out[i] += change + below[i] - above[i];
            }
        }
    }
}

/// The wind between the cubes of the wind: speeds are kept on faces, so a cube around a face of `axis` (0 is x, 1 is up,
/// 2 is z) has its own faces halfway between those.
pub fn between(out: &mut [Field; 3], wind: [&Field; 3], axis: usize) {
    for (out, wind) in out.iter_mut().zip(wind) {
        for level in 0..LEVELS {
            for line in 0..SIDE {
                let here = row(wind, level, line);
                let out = &mut out[at(level, line, 0)..][..SIDE];
                match axis {
                    0 => {
                        out[0] = 0.5 * (here[SIDE - 1] + here[0]);
                        for i in 1..SIDE {
                            out[i] = 0.5 * (here[i - 1] + here[i]);
                        }
                    }
                    1 => mean(out, here, row(wind, level.saturating_sub(1), line)),
                    _ => mean(out, here, row(wind, level, (line + SIDE - 1) % SIDE)),
                }
            }
        }
    }
}

fn mean(out: &mut [f32], a: &Row, b: &Row) {
    for i in 0..SIDE {
        out[i] = 0.5 * (a[i] + b[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_place_transport_matches_faces_of_the_unchanged_field() {
        let field = |seed: usize| {
            (0..AREA * LEVELS)
                .map(|i| ((i * seed + i / SIDE * 7 + i / AREA * 3) % 293) as f32 / 1024.0 - 0.14)
                .collect::<Field>()
        };
        let original = field(13);
        let (x, up, z) = (field(11), field(31), field(47));
        let mut result = original.clone();
        let mut flux = vec![f32::NAN; AREA * LEVELS];
        carry(&mut result, [&x, &up, &z], &mut flux);

        for l in 0..LEVELS {
            for j in 0..SIDE {
                for i in 0..SIDE {
                    let face = |speed: f32, sample: [usize; 4]| {
                        let [a, b, c, d] = sample.map(|index| original[index]);
                        crossing(a, b, c, d, speed)
                    };
                    let east = |k| {
                        face(
                            x[at(l, j, k)],
                            [SIDE - 2, SIDE - 1, 0, 1].map(|d| at(l, j, (k + d) % SIDE)),
                        )
                    };
                    let north = |k| {
                        face(
                            z[at(l, k, i)],
                            [SIDE - 2, SIDE - 1, 0, 1].map(|d| at(l, (k + d) % SIDE, i)),
                        )
                    };
                    let vertical = |k: usize| {
                        if k == 0 || k == LEVELS {
                            return 0.0;
                        }
                        face(
                            up[at(k, j, i)],
                            [k.saturating_sub(2), k - 1, k, (k + 1).min(LEVELS - 1)]
                                .map(|y| at(y, j, i)),
                        )
                    };
                    let dx = east(i) - east((i + 1) % SIDE);
                    let dz = north(j) - north((j + 1) % SIDE);
                    let index = at(l, j, i);
                    let expected = original[index] + (dx + dz + vertical(l) - vertical(l + 1));
                    assert_eq!(
                        result[index].to_bits(),
                        expected.to_bits(),
                        "cell {i} {l} {j}"
                    );
                }
            }
        }
    }
}
