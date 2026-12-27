//! One rule for a whole encounter. A short grace period filters head jitter.
#[derive(Clone, Copy, PartialEq)]
enum Rule {
    Shy,
    Bold,
    Restless,
}
pub struct Doubt {
    rule: Rule,
    until: i64,
    switch: i64,
    moving: bool,
    seed: u64,
}
impl Doubt {
    pub fn new(seed: u64, now: i64) -> Self {
        Self {
            rule: [Rule::Shy, Rule::Bold, Rule::Restless][(seed % 3) as usize],
            until: now + 105 + (seed % 89) as i64,
            switch: now + 18,
            moving: false,
            seed,
        }
    }
    pub fn moving(&mut self, now: i64, watched: bool, near: bool) -> Option<bool> {
        if now >= self.until || near {
            return None;
        }
        if now >= self.switch {
            let next = match self.rule {
                Rule::Shy => !watched,
                Rule::Bold => watched,
                Rule::Restless => !self.moving,
            };
            if next != self.moving {
                self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                self.switch = now
                    + if next {
                        9 + (self.seed % 14) as i64
                    } else {
                        14 + (self.seed % 28) as i64
                    };
                self.moving = next;
            }
        }
        Some(self.moving)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_same_look_can_have_opposite_results() {
        for seed in 0..3 {
            let mut d = Doubt::new(seed, 0);
            assert_eq!(d.moving(1, true, false), Some(false));
            assert_eq!(d.moving(19, true, false), Some(seed != 0));
            assert_eq!(d.moving(20, false, false), Some(true));
            assert_eq!(d.moving(30, false, true), None);
            assert_eq!(d.moving(240, false, false), None);
        }
    }
}
