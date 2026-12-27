//! An inverted run. All dimensions below are rig pixels, 16 per block.
use super::{Model, PI, Pose, ease};
use crate::mob_models::BRIDGE_TICKS;
use mcc_models::{reach, relative_turn};

// A planted claw moves back by exactly the distance covered by the body.
// The free diagonal swings round it and returns point first.
pub(super) fn stride(distance: f32, left: bool) -> (f32, f32) {
    let phase = (distance / 1.82 + if left { 0. } else { 0.5 }).rem_euclid(1.) * 2.;
    let span = 1.82 * 4.;
    if phase < 1. {
        (span * (2. * phase - 1.), 0.)
    } else {
        let t = phase - 1.;
        (span * (1. - 2. * ease(t)), 4. * t * (1. - t))
    }
}
pub(super) fn weight(t: f32) -> f32 {
    ease(t / 6.) * ease((BRIDGE_TICKS as f32 - t) / 5.)
}

pub(super) fn run(
    model: &Model,
    poses: &mut [Pose],
    bones: [usize; 3],
    t: f32,
    gaze: [i16; 2],
    distance: f32,
) {
    let w = weight(t);
    if w <= 0. {
        return;
    }
    let [root, head, chest] = bones;
    let phase = distance * 2. * PI / 1.82;
    let height = 14.4 + 0.42 * (2. * phase).cos();
    let arch = -1.47 + 0.05 * (2. * phase).sin();
    let mix = |a: f32, b: f32| a + (b - a) * w;
    let blend = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|i| mix(a[i], b[i]));
    let hip = &mut poses[root];
    hip.at = blend(hip.at, [0.65 * phase.sin(), height, -11.]);
    hip.turn = blend(hip.turn, [0., PI, 0.]);
    poses[chest].at = blend(poses[chest].at, [0.; 3]);
    poses[chest].turn = blend(poses[chest].turn, [arch, 0., 0.]);
    // Counter-rotate both the inverted pelvis and spine, even halfway
    // through the drop. The eyes never follow the shoulders around.
    let [yaw, pitch] = gaze.map(|v| f32::from(v).to_radians());
    let tilt = match t as i32 {
        0..=13 => -0.21,
        14..=16 => 0.04,
        _ => 0.38,
    };
    let aim = relative_turn(&[[-pitch, 0., 0.], [0., -yaw, 0.]], [0., 0., tilt * w]);
    poses[head].turn = relative_turn(&[poses[root].turn, poses[chest].turn], aim);
    poses[head].at = blend(poses[head].at, [0., 27., 2.2]);
    for (s, leg, arm, coat) in [
        (
            1.,
            ["thigh_left", "shin_left", "foot_left"],
            ["arm_left", "forearm_left", "hand_left"],
            "coat_tail_left",
        ),
        (
            -1.,
            ["thigh_right", "shin_right", "foot_right"],
            ["arm_right", "forearm_right", "hand_right"],
            "coat_tail_right",
        ),
    ] {
        let (kick, knee) = stride(distance, s < 0.);
        let (pull, lift) = stride(distance, s > 0.);
        let legs = reach(
            [s * 4.8, 3.05 - height + 3.6 * knee, 3.4 + kick],
            [9., 8.],
            [s * 0.52, 0.9, 1.],
            [0., -1., 0.],
        );
        let mut arms = reach(
            [
                s * if s > 0. { 15. } else { 11. },
                9.18 + lift * 5. - height - 23. * arch.cos(),
                pull - 5.,
            ],
            [14., if s > 0. { 19. } else { 9. }],
            [s, 1., 0.35],
            [0., -1., 0.],
        );
        arms[0] = relative_turn(&[[arch, 0., 0.]], arms[0]);
        for (name, turn) in leg.into_iter().zip(legs).chain(arm.into_iter().zip(arms)) {
            if let Some(i) = model.bone(name) {
                let p = &mut poses[i];
                p.at = blend(p.at, Pose::rest(model, i).at);
                p.turn = blend(p.turn, turn);
                p.size = blend(p.size, [1.; 3]);
            }
        }
        if let Some(i) = model.bone(coat) {
            poses[i].turn = blend(poses[i].turn, [-1.02, 0., s * 0.21]);
        }
    }
}
