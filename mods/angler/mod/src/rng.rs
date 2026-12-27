//! Repeatable randomness (SplitMix64): one seed gives one sequence on every computer.

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

const fn scramble(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Hash of a position: the same cell and seed always give the same number.
pub const fn hash_pos(seed: u64, x: i32, y: i32, z: i32) -> u64 {
    let a = scramble(seed.wrapping_add(GOLDEN) ^ (x as u32 as u64));
    let b = scramble(a.wrapping_add(GOLDEN) ^ (y as u32 as u64));
    scramble(b.wrapping_add(GOLDEN) ^ (z as u32 as u64))
}

#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub const fn at(seed: u64, x: i32, y: i32, z: i32) -> Self {
        Self(hash_pos(seed, x, y, z))
    }

    pub const fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(GOLDEN);
        scramble(self.0)
    }

    /// From 0 (inclusive) to 1 (exclusive).
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }

    #[cfg(test)]
    /// From 0 to `n - 1`. Panics when `n` is zero.
    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0, "drawing from an empty set");
        ((u128::from(self.next_u64()) * n as u128) >> 64) as usize
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// An index drawn by weight. `None` when the weights don't add up to more than zero.
    pub fn weighted(&mut self, weights: &[f32]) -> Option<usize> {
        let total: f32 = weights.iter().sum();
        if total <= 0.0 {
            return None;
        }
        let mut left = self.unit() * total;
        for (i, w) in weights.iter().enumerate() {
            left -= w;
            if left < 0.0 {
                return Some(i);
            }
        }
        weights.iter().rposition(|w| *w > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_seed_gives_one_sequence() {
        let (mut a, mut b) = (Rng::new(24), Rng::new(24));
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn ranges_and_weights_hold() {
        let mut rng = Rng::new(12);
        let mut hits = [0u32; 3];
        for _ in 0..30_000 {
            assert!((0.0..1.0).contains(&rng.unit()));
            assert!(rng.below(7) < 7);
            hits[rng.weighted(&[1.0, 0.0, 3.0]).unwrap()] += 1;
        }
        assert_eq!(hits[1], 0);
        let share = hits[2] as f32 / 30_000.0;
        assert!((share - 0.75).abs() < 0.02, "{share}");
        assert_eq!(rng.weighted(&[0.0]), None);
    }
}
