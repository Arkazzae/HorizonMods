//! The dangling head notices the player before the sack itself wakes.
use crate::mob_models;
use mod_api::{EntityRef, ServerHost};

enum Stage {
    Folded { watched: u8 },
    Rising(i64),
    Running,
    Reaching(i64),
    Missed(i64),
}

pub(super) struct Snare {
    stage: Stage,
    patience: i64,
    shoulders: f32,
    pub spider: super::sack_spider::Stance,
}

#[derive(Debug, PartialEq)]
pub(super) enum Action {
    Wait,
    Rise,
    Run,
    Reach,
    Miss,
    Catch,
    Leave,
}

pub(super) struct Sight {
    pub visible: bool,
    pub quiet: bool,
    pub watching: bool,
    pub distance: f64,
}

impl Snare {
    pub fn new(seed: u64, yaw: f32) -> Self {
        Self {
            stage: Stage::Folded { watched: 0 },
            patience: 58 + (seed % 33) as i64,
            shoulders: yaw,
            spider: Default::default(),
        }
    }

    pub fn watch(&mut self, age: i64, s: Sight) -> Action {
        use Action::*;
        match &mut self.stage {
            Stage::Folded { watched } => {
                if age >= 240 {
                    return Leave;
                }
                if s.visible && s.watching {
                    *watched = watched.saturating_add(1);
                }
                let turned = *watched >= 9 && !s.watching;
                let disturbed = s.distance < 2.4
                    || !s.quiet
                        && s.distance < 16.
                        && (turned || age >= self.patience || s.distance < 4.5);
                if s.visible && age >= 22 && disturbed {
                    self.stage = Stage::Rising(age);
                    return Rise;
                }
                Wait
            }
            Stage::Rising(start) if age - *start < 24 => Wait,
            Stage::Rising(_) => {
                self.stage = Stage::Running;
                Run
            }
            _ => Run,
        }
    }

    pub fn walking(&self) -> bool {
        matches!(self.stage, Stage::Running)
    }

    pub fn gaze(&self, host: &mut dyn ServerHost, e: EntityRef, yaw: f32) {
        let turn = (self.shoulders - yaw + 180.).rem_euclid(360.) - 180.;
        let _ = mob_models::look(host, e, |l| l.gaze[0] = turn.clamp(-65., 65.) as i16);
    }

    // One chance to connect. Breaking sight or backing away wastes the lunge.
    pub fn bite(&mut self, now: i64, close: bool, facing: bool) -> Action {
        use Action::*;
        match self.stage {
            Stage::Running if close => {
                self.stage = Stage::Reaching(now);
                Reach
            }
            Stage::Reaching(start) if now - start < 9 => Wait,
            Stage::Reaching(_) if close && facing => {
                self.stage = Stage::Running;
                Catch
            }
            Stage::Reaching(_) => {
                self.stage = Stage::Missed(now);
                Miss
            }
            Stage::Missed(start) if now - start < 15 => Wait,
            Stage::Missed(_) => {
                self.stage = Stage::Running;
                Run
            }
            _ => Run,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};
    fn sight(quiet: bool, watching: bool) -> Sight {
        Sight {
            visible: true,
            quiet,
            watching,
            distance: 6.,
        }
    }
    #[test]
    fn sneaking_past_does_not_wake_the_sack() {
        let mut s = Snare::new(0, 0.);
        for age in 0..240 {
            assert_eq!(s.watch(age, sight(true, age < 40)), Wait);
        }
        assert_eq!(s.watch(240, sight(true, false)), Leave);
    }
    #[test]
    fn break_eye_contact_then_dodge_the_single_bite() {
        let mut s = Snare::new(0, 0.);
        for age in 0..30 {
            assert_eq!(s.watch(age, sight(false, true)), Wait);
        }
        assert_eq!(s.watch(30, sight(false, false)), Rise);
        assert_eq!(s.watch(53, sight(false, false)), Wait);
        assert_eq!(s.watch(54, sight(false, false)), Run);
        assert_eq!(s.bite(60, true, true), Reach);
        assert_eq!(s.bite(68, true, true), Wait);
        assert_eq!(s.bite(69, false, true), Miss);
        assert_eq!(s.bite(70, true, true), Wait);
        assert_eq!(s.bite(84, true, true), Run);
        assert_eq!(s.bite(85, true, true), Reach);
        assert_eq!(s.bite(94, true, false), Miss);
        assert_eq!(s.bite(112, true, true), Run);
        assert_eq!(s.bite(113, true, true), Reach);
        assert_eq!(s.bite(122, true, true), Catch);
    }
}
