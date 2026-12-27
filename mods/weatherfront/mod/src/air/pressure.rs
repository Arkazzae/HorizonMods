//! Pressure that keeps air from piling up. In waves along x and z the equation falls apart into one short column for
//! each pair of waves, so it is solved exactly, without iterations.

use super::{AREA, Field, LEVELS, SIDE, at};

fn cosine(step: usize) -> f32 {
    (std::f32::consts::TAU * (step % SIDE) as f32 / SIDE as f32).cos()
}

#[derive(Clone)]
pub struct Pressure {
    /// Row `k` holds the wave `k`: a constant, cosines, sines, and the shortest one. All of length 1.
    waves: Vec<f32>,
    transposed: Vec<f32>,
    /// `1 / (diagonal - gain below)`, the only numbers the columns need.
    gain: Field,
    field: Field,
    /// For a change of base: one level.
    half: Vec<f32>,
}

impl Pressure {
    pub fn new() -> Self {
        let (even, odd) = ((1.0 / SIDE as f32).sqrt(), (2.0 / SIDE as f32).sqrt());
        let mut waves = vec![0.0; AREA];
        let mut bend = [0.0; SIDE];
        for k in 0..SIDE {
            // 0, 1 cos, 1 sin, 2 cos, 2 sin ... 32.
            let wave = k.div_ceil(2);
            bend[k] = 2.0 - 2.0 * cosine(wave);
            for n in 0..SIDE {
                waves[k * SIDE + n] = match k {
                    0 => even,
                    _ if wave == SIDE / 2 => even * cosine(wave * n),
                    _ if k % 2 == 1 => odd * cosine(wave * n),
                    _ => odd * cosine(wave * n + SIDE - SIDE / 4),
                };
            }
        }
        let mut gain = vec![0.0; AREA * LEVELS];
        for column in 1..AREA {
            let bend = bend[column % SIDE] + bend[column / SIDE];
            let mut below = 0.0;
            for level in 0..LEVELS {
                // The ground and the lid give no way.
                let sides = if level == 0 || level == LEVELS - 1 {
                    1.0
                } else {
                    2.0
                };
                below = 1.0 / (sides + bend - below);
                gain[level * AREA + column] = below;
            }
        }
        // Each transform reads whole rows, including the inverse pass.
        let mut transposed = vec![0.0; AREA];
        for i in 0..SIDE {
            for j in 0..SIDE {
                transposed[i * SIDE + j] = waves[j * SIDE + i];
            }
        }
        Self {
            waves,
            transposed,
            gain,
            field: vec![0.0; AREA * LEVELS],
            half: vec![0.0; AREA],
        }
    }

    /// How much more air leaves each cube than comes in.
    pub fn gather(&mut self, [x, up, z]: [&Field; 3]) {
        for level in 0..LEVELS {
            for line in 0..SIDE {
                let (here, next) = (at(level, line, 0), at(level, (line + 1) % SIDE, 0));
                for i in 0..SIDE {
                    let above = if level + 1 < LEVELS {
                        up[here + AREA + i]
                    } else {
                        0.0
                    };
                    let out = x[at(level, line, (i + 1) % SIDE)] - x[here + i] + z[next + i]
                        - z[here + i];
                    self.field[here + i] = -(out + above - up[here + i]);
                }
            }
        }
    }

    /// Five pieces of work: into waves, the columns, and back.
    pub fn solve(&mut self, piece: usize) {
        const HALF: usize = LEVELS / 2;
        match piece {
            0 => self.change_base(0..HALF, true),
            1 => self.change_base(HALF..LEVELS, true),
            2 => self.columns(),
            3 => self.change_base(0..HALF, false),
            4 => self.change_base(HALF..LEVELS, false),
            _ => {}
        }
    }

    fn change_base(&mut self, levels: std::ops::Range<usize>, into: bool) {
        let (left, right) = if into {
            (&self.waves, &self.transposed)
        } else {
            (&self.transposed, &self.waves)
        };
        for level in levels {
            let field = &mut self.field[level * AREA..][..AREA];
            multiply(left, field, &mut self.half);
            multiply(&self.half, right, field);
        }
    }

    fn columns(&mut self) {
        for i in 0..AREA {
            self.field[i] *= self.gain[i];
        }
        for i in AREA..AREA * LEVELS {
            self.field[i] = (self.field[i] + self.field[i - AREA]) * self.gain[i];
        }
        for i in (0..AREA * (LEVELS - 1)).rev() {
            self.field[i] += self.gain[i] * self.field[i + AREA];
        }
    }

    /// Pushes the wind from high to low.
    pub fn push(&self, [x, up, z]: [&mut Field; 3]) {
        let p = &self.field;
        for level in 0..LEVELS {
            for line in 0..SIDE {
                let (here, before) = (at(level, line, 0), at(level, (line + SIDE - 1) % SIDE, 0));
                for i in 0..SIDE {
                    x[here + i] -= p[here + i] - p[here + (i + SIDE - 1) % SIDE];
                    z[here + i] -= p[here + i] - p[before + i];
                }
                if level > 0 {
                    for i in here..here + SIDE {
                        up[i] -= p[i] - p[i - AREA];
                    }
                }
            }
        }
    }
}

// Accumulate each output row in the original order along the inner axis.
fn multiply(left: &[f32], right: &[f32], out: &mut [f32]) {
    for (row, result) in left.chunks_exact(SIDE).zip(out.chunks_exact_mut(SIDE)) {
        const WIDTH: usize = 32;
        for start in (0..SIDE).step_by(WIDTH) {
            let mut chunk = [0.; WIDTH];
            for (&scale, source) in row.iter().zip(right.chunks_exact(SIDE)) {
                for i in 0..WIDTH {
                    chunk[i] += scale * source[start + i];
                }
            }
            result[start..start + WIDTH].copy_from_slice(&chunk);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_axes_preserve_the_scalar_transform_order() {
        let mut p = Pressure::new();
        for (i, value) in p.field[..AREA].iter_mut().enumerate() {
            *value = ((i * 109 + i / SIDE * 31) % 211) as f32 / 105.0 - 1.0;
        }
        for into in [true, false] {
            let wave = |a, b| p.waves[if into { a * SIDE + b } else { b * SIDE + a }];
            let mut half = vec![0.0; AREA];
            let mut expected = vec![0.0; AREA];
            for i in 0..SIDE {
                for j in 0..SIDE {
                    for k in 0..SIDE {
                        half[i * SIDE + j] += wave(i, k) * p.field[k * SIDE + j];
                    }
                }
            }
            for i in 0..SIDE {
                for j in 0..SIDE {
                    for k in 0..SIDE {
                        expected[i * SIDE + j] += half[i * SIDE + k] * wave(j, k);
                    }
                }
            }
            p.change_base(0..1, into);
            assert_eq!(&p.field[..AREA], expected);
        }
    }
}
