// One 5 × 5 chunk sweep takes 25 ticks. Each layer takes about eight seconds at full snowfall.
pub const WIDTH: i32 = 5;
const SWEEP: f32 = (WIDTH * WIDTH) as f32;
const LAYER: f32 = 160.;

#[derive(Default, Debug, Clone, Copy)]
pub struct Depth {
    height: i32,
    amount: f32,
}

impl Depth {
    pub fn step(&mut self, [x, y, z]: [i32; 3], snow: f32, light: i32, limit: u8) -> u8 {
        if self.height != y {
            *self = Self {
                height: y,
                amount: 0.,
            };
        }
        let rate = match light {
            12.. => -2.,
            _ if snow <= 0. => -0.5,
            10.. => 0.,
            _ => snow,
        };
        self.amount = (self.amount + SWEEP * rate).clamp(0., LAYER * f32::from(limit));
        // A fixed threshold per column breaks up each advancing layer without frame noise.
        let mut h = (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x85ebca6b);
        h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
        let offset = (h >> 24) as f32 / 256.;
        (self.amount / LAYER + offset) as u8
    }

    pub fn remaining(&self) -> bool {
        self.amount > 0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_surfaces_start_bare_and_warm_light_thaws_in_steps() {
        let mut d = Depth::default();
        let p = [0, 80, 0];
        for _ in 0..21 {
            d.step(p, 1., 9, 3);
        }
        assert_eq!(d.step(p, 1., 10, 3), 3);
        assert_eq!(d.step(p, 1., 12, 3), 2);
        assert_eq!(d.step([0, 86, 0], 1., 0, 3), 0);
        for _ in 0..32 {
            d.step(p, 1., 11, 3);
        }
        assert!(!d.remaining());
    }
    #[test]
    fn growth_is_bounded_and_clear_weather_returns_to_bare_ground() {
        for x in -18..=18 {
            let mut d = Depth::default();
            let p = [x, 72, -4];
            for _ in 0..16 {
                assert!(d.step(p, 2., 0, 2) <= 2);
            }
            assert_eq!(d.step(p, 1., 0, 2), 2);
            for _ in 0..32 {
                d.step(p, 0., 0, 2);
            }
            assert!(!d.remaining());
            assert_eq!(d.step(p, 0., 0, 2), 0);
        }
    }
}
