use crate::config::Rules;

// Clients refresh every three ticks. An explicit release takes effect immediately.
const TIMEOUT: u32 = 8;
pub const GIVE_UP: u32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Downed {
    pub remaining: u32,
    pub whole: u32,
    pub help: Option<Help>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Help {
    pub by: u128,
    pub done: u32,
    silent: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Up(u128),
    Out,
}

impl Downed {
    pub fn fall(since_up: Option<i64>, r: Rules) -> Self {
        let weak = since_up.is_some_and(|ago| (0..i64::from(r.repeat_window)).contains(&ago));
        let whole = if weak { r.countdown / 2 } else { r.countdown };
        Self {
            remaining: whole,
            whole,
            help: None,
        }
    }

    pub fn hold(&mut self, by: u128) {
        let h = self.help.get_or_insert(Help {
            by,
            done: 0,
            silent: 0,
        });
        if h.by == by {
            h.silent = 0;
        }
    }

    pub fn step(&mut self, valid: bool, needed: u32) -> Option<End> {
        if let Some(h) = &mut self.help {
            if valid && h.silent < TIMEOUT {
                h.silent += 1;
                h.done += 1;
                return (h.done >= needed).then_some(End::Up(h.by));
            }
            self.help = None;
        }
        self.remaining = self.remaining.saturating_sub(1);
        (self.remaining == 0).then_some(End::Out)
    }
}

pub fn is_final(damage: &str) -> bool {
    matches!(
        damage.strip_prefix("minecraft:").unwrap_or(damage),
        "out_of_world" | "generic_kill" | "outside_border"
    )
}
pub fn names_somebody(damage: &str) -> bool {
    let id = damage.strip_prefix("minecraft:").unwrap_or(damage);
    [
        "attack",
        "arrow",
        "trident",
        "projectile",
        "thrown",
        "fireball",
        "skull",
        "sting",
        "spit",
        "thorns",
        "player",
    ]
    .iter()
    .any(|part| id.contains(part))
        || matches!(
            id,
            "indirect_magic" | "mace_smash" | "spear" | "wind_charge" | "sonic_boom"
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::rules;
    #[test]
    fn repeat_penalty_expires() {
        let mut r = rules();
        for (ago, ticks) in [
            (None, 1200),
            (Some(-1), 1200),
            (Some(0), 600),
            (Some(5999), 600),
            (Some(6000), 1200),
        ] {
            let mut d = Downed::fall(ago, r);
            assert_eq!(d.whole, ticks);
            for _ in 1..ticks {
                assert_eq!(d.step(true, 100), None);
            }
            assert_eq!(d.step(true, 100), Some(End::Out));
        }
        r.repeat_window = 0;
        assert_eq!(Downed::fall(Some(0), r).whole, 1200);
    }
    #[test]
    fn one_helper_can_save_the_last_tick() {
        let mut d = Downed::fall(None, rules());
        d.remaining = 1;
        for i in 1..=100 {
            if i % 3 == 1 {
                d.hold(7);
            }
            d.hold(42);
            assert_eq!(d.step(true, 100), (i == 100).then_some(End::Up(7)));
            assert_eq!(d.remaining, 1);
        }
    }
    #[test]
    fn hurt_distance_and_missing_input_reset_progress() {
        let mut d = Downed::fall(None, rules());
        d.hold(1);
        d.step(true, 100);
        d.step(false, 100);
        assert!(d.help.is_none());
        d.hold(2);
        for _ in 0..TIMEOUT {
            d.step(true, 100);
        }
        assert_eq!(d.help.unwrap().done, TIMEOUT);
        d.step(true, 100);
        assert_eq!((d.help, d.remaining), (None, 1198));
    }
    #[test]
    fn only_vanilla_forced_deaths_bypass_rescue() {
        for cause in [
            "minecraft:out_of_world",
            "generic_kill",
            "minecraft:outside_border",
        ] {
            assert!(is_final(cause));
        }
        for cause in ["other:generic_kill", "minecraft:fall", "other:cold"] {
            assert!(!is_final(cause));
        }
    }
}
