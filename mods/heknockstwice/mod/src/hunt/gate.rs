//! A clear lane beside a motionless Postman. Crossing him starts the pursuit.
use super::{Point, face, ground};
use crate::{mob_models, realm};
use mod_api::{EntityRef, LevelRef, ServerHost};

pub(super) fn place(host: &dyn ServerHost, level: LevelRef) -> Option<Point> {
    let road = realm::road_point(f64::from(realm::VALLEY[2] - 55))?;
    [2., -2.].into_iter().find_map(|side| {
        let p = ground(host, level, [road[0] + side, road[1], road[2]])?;
        (p[1] == road[1]).then_some(p)
    })
}

pub(super) struct Watch {
    shoulders: f32,
    passed: Option<i64>,
}
impl Watch {
    pub fn new(shoulders: f32) -> Self {
        Self {
            shoulders,
            passed: None,
        }
    }
    fn released(&mut self, now: i64, dz: f64) -> bool {
        if dz < -0.85 {
            self.passed.get_or_insert(now);
        }
        self.passed.is_some_and(|t| now - t >= 7)
    }
    pub fn wait(
        &mut self,
        host: &mut dyn ServerHost,
        e: EntityRef,
        now: i64,
        at: Point,
        target: Point,
        yaw: f32,
    ) -> bool {
        if self.released(now, target[2] - at[2]) {
            return false;
        }
        face(host, e, self.shoulders);
        if now % 3 == 0 {
            let turn = (self.shoulders - yaw + 180.).rem_euclid(360.) - 180.;
            let flat = (target[0] - at[0]).hypot(target[2] - at[2]);
            let pitch = (at[1] + 0.85 - target[1]).atan2(flat).to_degrees();
            let _ = mob_models::look(host, e, |look| {
                look.gaze = [
                    turn.clamp(-126., 126.) as i16,
                    pitch.clamp(-35., 54.) as i16,
                ]
            });
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approach_does_not_trigger_a_strike() {
        let mut w = Watch::new(0.);
        for t in 0..400 {
            assert!(!w.released(t, 0.));
        }
        assert!(!w.released(400, -1.));
        assert!(!w.released(406, -2.));
        assert!(w.released(407, -3.));
    }
}
