// The server keeps a normal, damageable hitbox and uses collision-aware
// navigation. The client sinks the plates into the floor without editing terrain.
pub fn soft(block: &str) -> bool {
    matches!(
        block,
        "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:gravel" | "minecraft:rooted_dirt"
    )
}

pub fn footstep(ground: bool, sneaking: bool, delta: [f64; 3]) -> bool {
    ground && !sneaking && (0.015..1.5).contains(&delta[0].hypot(delta[2]))
}

#[derive(Clone, Copy, Default)]
pub struct Hunt {
    trail: Option<([f64; 3], i64)>,
    strike: Option<(u32, i64)>,
    recover_until: i64,
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Listen,
    Follow([f64; 3], bool),
    Strike(u32, bool),
    Hit(u32),
    Wait,
}

impl Hunt {
    pub fn winding_up(&self) -> bool {
        self.strike.is_some()
    }
    pub fn tick(
        &mut self,
        now: i64,
        soil: bool,
        sound: Option<(u32, [f64; 3], f64, bool)>,
    ) -> Action {
        if let Some((id, due)) = self.strike {
            if now < due {
                return Action::Wait;
            }
            self.strike = None;
            return Action::Hit(id);
        }
        if now < self.recover_until {
            return Action::Wait;
        }
        if let Some((id, pos, distance, visible)) = sound {
            if visible && distance <= 2.2 {
                self.trail = None;
                self.strike = Some((id, now + if soil { 15 } else { 5 }));
                self.recover_until = now + if soil { 40 } else { 30 };
                return Action::Strike(id, soil);
            }
            self.trail = Some((pos, now + 25));
        }
        if let Some((pos, until)) = self.trail
            && now < until
        {
            return Action::Follow(pos, soil);
        }
        Action::Listen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NEAR: Option<(u32, [f64; 3], f64, bool)> = Some((3, [1., 0., 0.], 1., true));
    #[test]
    fn only_audible_steps_start_a_hunt() {
        for (ground, sneak, dx, expected) in [
            (true, false, 0., false),
            (true, true, 0.2, false),
            (false, false, 0.2, false),
            (true, false, 0.2, true),
            (true, false, 90., false),
        ] {
            assert_eq!(footstep(ground, sneak, [dx, 0., 0.]), expected);
        }
        let mut hunt = Hunt::default();
        assert_eq!(hunt.tick(0, true, None), Action::Listen);
        let last = [6., 1., 0.];
        assert_eq!(
            hunt.tick(5, true, Some((4, last, 6., false))),
            Action::Follow(last, true)
        );
        assert_eq!(hunt.tick(10, false, None), Action::Follow(last, false));
        assert_eq!(hunt.tick(30, true, None), Action::Listen);
    }
    #[test]
    fn warning_precedes_a_single_strike_on_the_original_target() {
        let mut hunt = Hunt::default();
        assert_eq!(hunt.tick(0, true, NEAR), Action::Strike(3, true));
        assert_eq!(hunt.tick(10, true, NEAR), Action::Wait);
        assert_eq!(hunt.tick(15, true, None), Action::Hit(3));
        assert_eq!(hunt.tick(20, true, NEAR), Action::Wait);
        assert_eq!(hunt.tick(40, false, NEAR), Action::Strike(3, false));
        assert_eq!(hunt.tick(45, false, None), Action::Hit(3));
        assert!(soft("minecraft:gravel"));
        assert!(!soft("minecraft:stone"));
    }
}
