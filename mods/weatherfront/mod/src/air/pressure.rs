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
        Self {
            waves,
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
        for level in levels {
            let field = &mut self.field[level * AREA..][..AREA];
            self.half.fill(0.0);
            for a in 0..SIDE {
                for b in 0..SIDE {
                    let wave = if into {
                        self.waves[a * SIDE + b]
                    } else {
                        self.waves[b * SIDE + a]
                    };
                    add(
                        &mut self.half[a * SIDE..][..SIDE],
                        &field[b * SIDE..][..SIDE],
                        wave,
                    );
                }
            }
            field.fill(0.0);
            // The same along x: columns of `half` with rows of waves.
            for line in 0..SIDE {
                for b in 0..SIDE {
                    let value = self.half[line * SIDE + b];
                    if into {
                        for a in 0..SIDE {
                            field[line * SIDE + a] += value * self.waves[a * SIDE + b];
                        }
                    } else {
                        add(
                            &mut field[line * SIDE..][..SIDE],
                            &self.waves[b * SIDE..][..SIDE],
                            value,
                        );
                    }
                }
            }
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

fn add(to: &mut [f32], what: &[f32], times: f32) {
    for (to, what) in to.iter_mut().zip(what) {
        *to += what * times;
    }
}
