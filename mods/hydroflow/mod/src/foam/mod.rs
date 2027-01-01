//! White water: where it falls, and who jumps into it. This only finds and measures, `spray` shows it.
pub mod entry;
pub mod falls;

/// A small random number generator, for what differs from player to player anyway.
#[derive(Clone, Debug)]
pub struct Dice(pub u64);

impl Dice {
    /// From 0 to 1.
    pub fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(&mut self, from: f64, to: f64) -> f64 {
        from + (to - from) * self.roll()
    }

    /// A whole number that is `mean` on average.
    pub fn count(&mut self, mean: f64) -> usize {
        let whole = mean.max(0.).floor();
        whole as usize + usize::from(self.roll() < mean - whole)
    }
}

pub fn ease(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests;
