// Quantise to eight chunks and wait ten seconds before shrinking the tile set.
// A brief shower should not evict tiles that will have to be generated again.
#[derive(Default)]
pub struct Sight {
    chunks: u32,
    dimension: String,
    smaller_for: u16,
}

impl Sight {
    pub fn step(&mut self, dimension: &str, weather: Option<(f32, f32)>) {
        // A portal switches tile sources. The old world's shrink delay no
        // longer protects any tiles, even between two custom dimensions.
        if self.dimension != dimension {
            self.dimension.clear();
            self.dimension.push_str(dimension);
            self.chunks = 0;
            self.smaller_for = 0;
        }
        let (rain, thunder) = match dimension {
            "minecraft:the_nether" | "minecraft:the_end" => (0., 0.),
            _ => weather.unwrap_or_default(),
        };
        let blocks = 1536. / (1. + rain + 5. * thunder);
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
        sight.step("minecraft:overworld", Some((0., 0.)));
        assert_eq!(sight.distance(0, None), 96);
        assert_eq!(sight.distance(32, Some(48)), 32);
        assert_eq!(sight.distance(0, Some(16)), 16);
    }
    #[test]
    fn a_brief_storm_does_not_evict_tiles() {
        let mut sight = Sight::default();
        sight.step("minecraft:overworld", Some((0., 0.)));
        for _ in 0..200 {
            sight.step("minecraft:overworld", Some((1., 1.)));
        }
        assert_eq!(sight.chunks, 96);
        sight.step("minecraft:overworld", Some((1., 1.)));
        assert_eq!(sight.chunks, 16);
        sight.step("minecraft:overworld", Some((0., 0.)));
        assert_eq!(sight.chunks, 96);
    }

    #[test]
    fn dry_dimensions_ignore_weather_from_the_previous_world() {
        let mut sight = Sight::default();
        for id in ["minecraft:the_nether", "minecraft:the_end"] {
            sight.step(id, Some((1., 1.)));
            assert_eq!(sight.distance(0, None), 96);
            assert_eq!(sight.distance(48, Some(32)), 32);
        }
    }

    #[test]
    fn changing_dimensions_applies_local_weather_immediately() {
        let mut sight = Sight::default();
        sight.step("test:pocket", None);
        assert_eq!(sight.distance(0, None), 96);
        sight.step("test:storm", Some((1., 1.)));
        assert_eq!(sight.distance(0, None), 16);
        sight.step("minecraft:the_end", None);
        sight.step("minecraft:overworld", Some((1., 0.)));
        assert_eq!(sight.distance(0, None), 48);
    }
}
