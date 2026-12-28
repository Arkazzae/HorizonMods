//! Both the initial lock and the actual contact use the player's current eye position.
use super::{Player, Point};
use mod_api::*;

pub(super) const RADIUS: f64 = 2.0;

// Ticks since contact. The jaws snap shut at the end of grab and again
// 0.6 seconds into hold. Leave four ticks to unfurl before letting go.
pub(super) const FIRST_BITE: i64 = 15;
pub(super) const SECOND_BITE: i64 = FIRST_BITE + 12;
pub(super) const DURATION: i64 = SECOND_BITE + 4;
pub(super) const RECOVERY: i64 = 54;

#[derive(Clone, Copy)]
pub(super) struct Grip {
    pub target: u32,
    pub since: i64,
    pub previous_eye: Point,
}

impl Grip {
    // Movement comes from the client. Dampen against measured displacement
    // so repeated impulses cannot launch the player past the jaws.
    pub fn pull(&mut self, pos: Point, eye: Point, floor: bool) -> (Point, bool) {
        let [dx, dz] = [eye[0] - pos[0], eye[2] - pos[2]];
        let gap = dx.hypot(dz);
        let dy = pos[1] + (if floor { 2.42 } else { 0.58 }) - eye[1];
        let previous = std::mem::replace(&mut self.previous_eye, eye);
        let pull = (gap - 0.58).max(0.) * 0.07 / gap.max(0.001);
        let steer = |i: usize, delta: f64| {
            (-delta * pull - (eye[i] - previous[i]) * 0.46).clamp(-0.12, 0.12)
        };
        let lift = (0.078 + dy * 0.075 - (eye[1] - previous[1]) * 0.42).clamp(-0.10, 0.14);
        (
            [steer(0, dx), lift, steer(2, dz)],
            gap <= 1.36 && dy.abs() <= 0.92,
        )
    }
}

fn in_reach(base: Point, eye: Point, floor: bool) -> bool {
    let distance = (eye[0] - base[0]).hypot(eye[2] - base[2]);
    // The hanging variant's origin is three blocks below its attachment.
    let height = if floor {
        eye[1] - base[1]
    } else {
        base[1] + 3.0 - eye[1]
    };
    distance <= RADIUS && (0.0..=4.0).contains(&height)
}

pub(super) fn focus(
    h: &dyn ServerHost,
    mob: EntityRef,
    base: Point,
    p: &Player,
    floor: bool,
) -> Option<Point> {
    let eye = p.entity.eye_position(h)?;
    (p.combat
        && in_reach(base, eye, floor)
        && LivingRef::new(mob).has_line_of_sight(h, p.entity) == Some(true))
    .then_some(eye)
}

pub(super) fn aim(h: &mut dyn ServerHost, mob: EntityRef, base: Point, eye: Option<Point>) {
    let grip = eye.map(|v| std::array::from_fn(|i| ((v[i] - base[i]) * 32.0).round() as i32));
    let _ = crate::mob_models::look(h, mob, |look| look.grip = grip);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pull_brakes_an_ascending_player_and_bites_only_at_the_jaws() {
        let eye = [0., 1.62, 2.];
        let mut grip = Grip {
            target: 1,
            since: 0,
            previous_eye: eye,
        };
        let (start, contact) = grip.pull([0.; 3], eye, true);
        assert!(start[2] < 0. && start[1] > 0. && !contact);
        let (brake, contact) = grip.pull([0.; 3], [0., 2.42, 0.58], true);
        assert!(brake[1] < 0. && contact);
        assert!(!grip.pull([0.; 3], [0., 2.42, 0.58], false).1);
        assert!(grip.pull([0.; 3], [0., 0.58, 0.58], false).1);
    }

    #[test]
    fn lock_and_contact_share_a_two_block_cylinder() {
        for floor in [true, false] {
            for eye in [[0., 1.62, 2.], [1.2, 1.27, 1.6], [-2., 0.4, 0.]] {
                assert!(in_reach([0.; 3], eye, floor));
            }
            assert!(!in_reach([0.; 3], [0., 1.62, 2.001], floor));
            assert!(!in_reach([0.; 3], [1.5, 1.27, 1.5], floor));
        }
    }
    #[test]
    fn foliage_does_not_reach_through_the_anchor_or_more_than_four_blocks() {
        assert!(in_reach([0.; 3], [0., 4., 0.], true));
        assert!(!in_reach([0.; 3], [0., 4.01, 0.], true));
        assert!(!in_reach([0.; 3], [0., -0.01, 0.], true));
        assert!(in_reach([0.; 3], [0., -1., 0.], false));
        assert!(!in_reach([0.; 3], [0., -1.01, 0.], false));
        assert!(!in_reach([0.; 3], [0., 3.001, 0.], false));
    }
}
