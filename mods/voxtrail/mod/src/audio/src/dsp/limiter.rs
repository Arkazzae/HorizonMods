//! Keeps the sum of all voices below full scale: turns down in time instead of cutting tops off.

/// Samples per piece. The sound comes two pieces later, 2 ms.
const PIECE: usize = 48;

type Piece = [[f32; PIECE]; 2];

pub struct Limiter {
    /// Coming in, waiting, going out.
    coming: Piece,
    held: Piece,
    going: Piece,
    filled: usize,
    ceiling: f32,
    /// What the held piece may be multiplied by at most, and the gain at its start.
    allowed: f32,
    gain: f32,
    release: f32,
}

impl Limiter {
    pub fn new(ceiling: f32, release_seconds: f32) -> Self {
        let empty = [[0.0; PIECE]; 2];
        Self {
            coming: empty,
            held: empty,
            going: empty,
            filled: 0,
            ceiling,
            allowed: 1.0,
            gain: 1.0,
            release: super::pace(release_seconds, super::RATE / PIECE as f32),
        }
    }

    pub fn run(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            let i = self.filled;
            (self.coming[0][i], self.coming[1][i]) = (*l, *r);
            (*l, *r) = (self.going[0][i], self.going[1][i]);
            self.filled += 1;
            if self.filled == PIECE {
                self.turn();
            }
        }
    }

    /// A piece is full. The gain goes in a straight line from border to border, and at each border it suits the pieces
    /// on both sides, so it is never too high in between.
    fn turn(&mut self) {
        self.filled = 0;
        let loudest = super::peak(&self.coming[0]).max(super::peak(&self.coming[1]));
        let allowed = if loudest > self.ceiling { self.ceiling / loudest } else { 1.0 };
        let gain = allowed.min(self.allowed).min(self.gain + (1.0 - self.gain) * self.release);
        let step = (gain - self.gain) / PIECE as f32;
        for (going, held) in self.going.iter_mut().zip(&self.held) {
            for (i, (g, h)) in going.iter_mut().zip(held).enumerate() {
                *g = h * (self.gain + step * i as f32);
            }
        }
        std::mem::swap(&mut self.held, &mut self.coming);
        self.gain = gain;
        self.allowed = allowed;
    }
}

#[cfg(test)]
mod tests {
    use super::super::test::*;
    use super::*;

    fn limit(signal: &mut [f32]) {
        let mut limiter = Limiter::new(0.9, 0.2);
        blocks(signal, |_, b| {
            let mut right = b.to_vec();
            limiter.run(b, &mut right);
            assert_eq!(b, right);
        });
    }

    #[test]
    fn quiet_sounds_pass_untouched() {
        let mut signal = tone(300.0, 9600);
        let before = signal.clone();
        limit(&mut signal);
        assert_eq!(signal[2 * PIECE..], before[..9600 - 2 * PIECE]);
    }

    #[test]
    fn loud_ones_never_get_over_and_never_crack() {
        let mut signal: Vec<f32> = tone(200.0, 48_000)
            .iter()
            .enumerate()
            .map(|(i, s)| if i / 6000 % 2 == 0 { s * 8.0 } else { s * 0.4 })
            .collect();
        limit(&mut signal);
        assert!(super::super::peak(&signal) <= 0.9001, "{}", super::super::peak(&signal));
        assert!(rms(&signal[1000..5000]) > 0.5, "still loud");
        // in the middle of a loud stretch it is a clean sine again
        let part = &signal[25_000..29_800];
        assert!(roughest(part) < 1e-3, "{}", roughest(part));
    }
}
