//! One chance per hunt. Navigation and attack range still belong to the chase.
use super::Point;
use crate::mob_models;
use mod_api::{EntityRef, ServerHost};

pub(super) enum Bridge {
    Waiting(u8),
    Running(i64),
    Done,
}

impl Bridge {
    pub fn new(seed: u64, force: bool) -> Self {
        let n = seed.wrapping_mul(0x9e3779b97f4a7c15);
        if force || n >> 62 == 0 {
            Self::Waiting(if force { 4 } else { 3 + ((n >> 43) % 4) as u8 })
        } else {
            Self::Done
        }
    }

    pub fn interrupt(&mut self) {
        if matches!(self, Self::Running(_)) {
            *self = Self::Done;
        }
    }

    pub fn step(
        &mut self,
        host: &mut dyn ServerHost,
        e: EntityRef,
        now: i64,
        at: Point,
        eye: Point,
        visible: bool,
    ) -> bool {
        if matches!(self, Self::Done) {
            return false;
        }
        let dx = eye[0] - at[0];
        let dz = eye[2] - at[2];
        let distance = dx.hypot(dz);
        if let Self::Waiting(delay) = self {
            if !visible
                || distance < 5.
                || e.on_ground(host) != Some(true)
                || !e.velocity(host).is_some_and(|[x, _, z]| x.hypot(z) > 0.035)
            {
                return false;
            }
            *delay -= 1;
            if *delay > 0 {
                return false;
            }
            *self = Self::Running(now);
        }
        let Self::Running(since) = *self else {
            return false;
        };
        let age = now - since;
        if age >= crate::mob_models::BRIDGE_TICKS || distance < 2.1 {
            *self = Self::Done;
            return false;
        }
        let yaw = e.body_yaw(host).unwrap_or_default();
        let delta = (yaw - (-dx).atan2(dz).to_degrees() as f32 + 180.).rem_euclid(360.) - 180.;
        let pitch = (at[1] + 1.19 - eye[1])
            .atan2((distance - 0.95).max(0.5))
            .to_degrees() as f32;
        let _ = mob_models::look(host, e, |l| {
            if l.clip != "bridge" {
                l.clip = "bridge".into();
                l.since = since;
                l.still = None;
            }
            if visible && age % 2 == 0 {
                l.gaze = [delta.clamp(-90., 90.), pitch.clamp(-55., 55.)]
                    .map(|v| (v / 2.).round() as i16 * 2);
            }
        });
        true
    }
}
