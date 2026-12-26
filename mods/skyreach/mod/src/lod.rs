// Quantise to eight chunks and wait ten seconds before shrinking the tile set.
// A brief shower should not evict tiles that will have to be generated again.
#[derive(Default)]
pub struct Sight {
    pub chunks: u32,
    smaller_for: u16,
}

impl Sight {
    pub fn step(&mut self, blocks: f32) {
        let wanted = ((blocks / 128.).ceil() as u32).clamp(2, 12) * 8;
        if wanted >= self.chunks || self.smaller_for >= 200 {
            self.chunks = wanted;
            self.smaller_for = 0;
        } else {
            self.smaller_for += 1;
        }
    }
    pub fn distance(&self, slider: u32, offer: Option<u32>) -> u32 {
        if self.chunks == 0 {
            return slider;
        }
        let cap = if slider == 0 { self.chunks } else { slider };
        self.chunks.min(cap).min(offer.unwrap_or(u32::MAX))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn respects_server_and_manual_limits() {
        let mut sight = Sight::default();
        assert_eq!(sight.distance(0, None), 0);
        sight.step(1500.);
        assert_eq!(sight.distance(0, None), 96);
        assert_eq!(sight.distance(32, Some(48)), 32);
        assert_eq!(sight.distance(0, Some(16)), 16);
    }
    #[test]
    fn a_brief_storm_does_not_evict_tiles() {
        let mut sight = Sight::default();
        sight.step(1500.);
        for _ in 0..200 {
            sight.step(190.);
        }
        assert_eq!(sight.chunks, 96);
        sight.step(190.);
        assert_eq!(sight.chunks, 16);
        sight.step(1500.);
        assert_eq!(sight.chunks, 96);
    }
}
