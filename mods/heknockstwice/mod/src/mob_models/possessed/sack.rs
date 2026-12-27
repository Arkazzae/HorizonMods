//! The small captive looks out first. The large eye stays behind the seam.
use super::{Model, Pose, crouch, ease};
use mcc_models::{reach, relative_turn};

fn seam(model: &Model, p: &mut [Pose], open: f32, hands: f32, eye: f32) {
    for (s, lip, hand) in [
        (1., "lip_left", "captive_hand_left"),
        (-1., "lip_right", "captive_hand_right"),
    ] {
        let i = model.bone(lip).unwrap();
        p[i] = Pose::rest(model, i);
        p[i].at[0] += s * (-1.75 + 4.65 * open);
        p[i].turn = [0., s * 0.19 * open, -s * 0.065 * open];
        let h = model.bone(hand).unwrap();
        p[h] = Pose::rest(model, h);
        p[h].at[2] += -4.1 + 4.85 * hands;
        p[h].at[0] += s * (0.9 - 1.6 * hands);
        p[h].turn[1] = -s * 0.32 * hands;
        p[h].turn[2] = s * (hands - open) * 0.45;
    }
    let i = model.bone("eye").unwrap();
    p[i] = Pose::rest(model, i);
    p[i].size = [0.83, eye.max(0.01), 1.];
    p[i].at[2] -= 1.8 * (1. - ease(eye * 3.));
}

// A half stride is twelve rig pixels. During contact the hoof moves
// backwards exactly as far as the server moved the hips forwards.
const STRIDE: f32 = 1.5;

fn hoof(distance: f32, left: bool) -> (f32, f32) {
    let phase = (distance / STRIDE + if left { 0.25 } else { 0.75 }).rem_euclid(1.);
    let half = STRIDE * 4.;
    if phase < 0.5 {
        (half * (1. - 4. * phase), 0.)
    } else {
        let t = 2. * phase - 1.;
        let lift = (4. * t * (1. - t)).powi(2) * ease(distance / 0.22);
        (half * (2. * ease(t) - 1.), 2.5 * lift)
    }
}

fn walk(model: &Model, p: &mut [Pose], t: f32, distance: f32) {
    let bone = |name| model.bone(name).unwrap();
    let phase = distance * std::f32::consts::TAU / STRIDE;
    let weight = phase.cos() * ease(distance / 0.26);
    let height = 18. - 0.72 * phase.sin().powi(2);
    let hip = 0.86 * weight;
    p[bone("body")].at = [hip, height, 0.];
    let torso = [
        0.26 + 0.045 * phase.sin().powi(2),
        -0.07 * phase.sin(),
        -0.055 * weight,
    ];
    p[bone("torso")].turn = torso;
    // The sack's weight shifts under a nearly motionless eye.
    let head = relative_turn(&[torso], [0.16, 0., -0.13]);
    p[bone("head")].turn = head;
    let rope = &mut p[bone("rope")];
    rope.turn[2] += 0.11 * (phase - 0.7).sin();
    let chain = [torso, head, rope.turn];
    p[bone("doll_head")].turn = relative_turn(
        &chain,
        [
            0.08 * phase.sin(),
            -0.14,
            -0.19 + 0.12 * (phase - 1.2).sin(),
        ],
    );
    for (s, leg, arm) in [
        (
            1.,
            ["thigh_left", "shin_left", "foot_left"],
            ["arm_left", "forearm_left", "hand_left"],
        ),
        (
            -1.,
            ["thigh_right", "shin_right", "foot_right"],
            ["arm_right", "forearm_right", "hand_right"],
        ),
    ] {
        let (z, lift) = hoof(distance, s > 0.);
        let legs = reach(
            [-hip, 3. + lift - height, z],
            [9., 8.],
            [s * 0.34, 0., 1.],
            [0., -1., 0.],
        );
        let mut arms = reach(
            [s * 3.5, -17.2, 3.2 - 0.48 * z],
            [9., 11.],
            [s, -0.36, -0.4],
            [s * 0.12, -0.96, 0.32],
        );
        arms[0] = relative_turn(&[torso], arms[0]);
        for (name, turn) in leg.into_iter().zip(legs).chain(arm.into_iter().zip(arms)) {
            p[bone(name)].turn = turn;
        }
    }
    let beat = t.rem_euclid(73.);
    let tug = ease((beat - 19.) / 3.) - ease((beat - 26.) / 7.);
    let blink = ease((beat - 48.) / 2.) - ease((beat - 50.) / 2.);
    seam(
        model,
        p,
        0.44 + 0.16 * tug,
        0.6 + 0.4 * tug,
        0.56 - 0.55 * blink,
    );
}

pub(super) fn pose(
    model: &Model,
    p: &mut [Pose],
    clip: &str,
    age: f32,
    gaze: [i16; 2],
    distance: f32,
) {
    let t = age.max(0.);
    let folded = matches!(clip, "sack_fold" | "sack_rise");
    let miss = clip == "sack_miss";
    let biting = clip == "attack";
    if clip == "fit" {
        seam(model, p, 0., 0., 0.);
        return;
    }
    if !folded
        && !miss
        && !biting
        && !matches!(
            clip,
            "sack_reach" | "walk" | "sack_lift" | "sack_lower" | "sack_brace" | "sack_tuck"
        )
    {
        return;
    }
    for (i, v) in p.iter_mut().enumerate() {
        *v = Pose::rest(model, i);
    }
    if matches!(
        clip,
        "walk" | "sack_lift" | "sack_lower" | "sack_brace" | "sack_tuck"
    ) {
        return walk(model, p, t, distance);
    }
    let bone = |name| model.bone(name).unwrap();
    let root = bone("body");
    let chest = bone("torso");
    let head = bone("head");
    let doll = bone("doll_head");
    let rise = if clip == "sack_fold" { 0. } else { t };
    let notice = if clip == "sack_fold" {
        ease((t - 11.) / 3.)
    } else {
        1.
    };
    let first = ease((rise - 4.) / 3.);
    let up = 0.25 * first + 0.75 * ease((rise - 13.) / 8.);
    let stretch = if miss {
        1. - ease(t / 4.)
    } else if biting {
        1. - ease((t - 6.) / 13.)
    } else {
        ease(t / 8.)
    };
    let drop = if folded {
        11.2 - 9.2 * up
    } else {
        3. + 4. * stretch
    };
    crouch(model, p, root, drop);
    let pitch = if folded {
        1.04 - 0.78 * up
    } else {
        0.29 + 0.49 * stretch
    };
    p[chest].turn[0] = pitch;
    let tilt = if folded {
        0.41 - 0.24 * first - 0.3 * ease((rise - 16.) / 2.)
    } else {
        -0.16 * (1. - stretch)
    };
    let nod = if folded {
        0.40 - 0.34 * first + 0.1 * up
    } else {
        0.07 + 0.05 * stretch
    };
    p[head].turn = [nod - pitch, 0., tilt];
    let chain = [p[chest].turn, p[head].turn, p[bone("rope")].turn];
    let aim = f32::from(gaze[0]).to_radians();
    p[doll].turn = relative_turn(
        &chain,
        [
            0.95 * (1. - notice),
            -0.9 * (1. - notice) + notice * (aim - 0.14),
            0.23 - 0.42 * notice,
        ],
    );
    p[bone("doll_eye")].size[1] = notice.max(0.01);
    p[bone("doll_jaw")].turn[0] = 0.38 * (ease((rise - 2.) / 3.) - ease((rise - 12.) / 2.));
    if folded {
        // The long strands bend forward where they meet the ground.
        for strand in [
            "doll_beard1_0",
            "doll_beard2_0",
            "doll_beard3_0",
            "doll_beard4_0",
            "doll_beard5_0",
        ] {
            p[bone(strand)].turn[0] -= 0.72 * (1. - ease((rise - 5.) / 3.)) * notice;
        }
        seam(
            model,
            p,
            0.37 * first + 0.07 * up,
            ease(rise / 4.) - 0.4 * up,
            0.56 * ease((rise - 9.) / 2.),
        );
    } else {
        let closed = if miss {
            ease(t / 3.)
        } else if biting {
            ease((t - 10.) / 9.)
        } else {
            0.
        };
        seam(
            model,
            p,
            (0.44 + 0.56 * stretch) * (1. - closed),
            (0.6 + 0.4 * stretch) * (1. - closed),
            0.56 * (1. - stretch) * (1. - closed),
        );
    }
    // Solve the elbows outside the hood. Both wrists bear weight before the
    // shoulders rise. The shorter leg segments stay folded under the coat.
    for (s, arm, elbow, hand, fingers, tip) in [
        (
            1.,
            "arm_left",
            "forearm_left",
            "hand_left",
            "fingers_left",
            "talon_left",
        ),
        (
            -1.,
            "arm_right",
            "forearm_right",
            "hand_right",
            "fingers_right",
            "talon_right",
        ),
    ] {
        let shoulder_y = p[root].at[1] + 11. * pitch.cos();
        let shoulder_z = 11. * pitch.sin();
        let (goal, palm) = if folded {
            let pull = ease((rise - if s > 0. { 11. } else { 14. }) / 9.);
            (
                [
                    s * (6.5 - 3. * pull),
                    4.6 + 6.8 * pull.sqrt() - shoulder_y,
                    14. - 8. * pull - shoulder_z,
                ],
                [s * 0.12, -0.36 - 0.6 * pull, 1. - 0.68 * pull],
            )
        } else {
            let wide = if biting {
                1. - ease(t / 9.)
            } else if miss {
                0.
            } else {
                1.
            };
            (
                [
                    s * (-5. + wide * 11.),
                    -9. + 9. * stretch,
                    13. + 5. * stretch,
                ],
                [-s * 0.7, 0., 1.],
            )
        };
        let [a, b, c] = reach(goal, [9., 11.], [s, -0.36, -0.4], palm);
        p[bone(arm)].turn = relative_turn(&[p[chest].turn], a);
        p[bone(elbow)].turn = b;
        p[bone(hand)].turn = c;
        p[bone(fingers)].turn[0] = if folded { 0.12 } else { 0.45 - 0.73 * stretch };
        p[bone(tip)].turn[0] = if folded { -0.21 } else { 0.75 - 0.9 * stretch };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn doll_moves_before_the_large_eye_and_the_seam_closes_on_capture() {
        let model = Model::find("krampus_sack").unwrap();
        let frame = |clip, t| {
            let mut p: Vec<_> = (0..model.bones.len())
                .map(|i| Pose::rest(model, i))
                .collect();
            pose(model, &mut p, clip, t, [30, 0], 0.);
            assert!(p.iter().all(|v| {
                v.at.iter()
                    .chain(&v.turn)
                    .chain(&v.size)
                    .all(|x| x.is_finite())
            }));
            p
        };
        let eye = model.bone("eye").unwrap();
        let doll = model.bone("doll_head").unwrap();
        let lip = model.bone("lip_left").unwrap();
        assert_ne!(
            frame("sack_fold", 1.)[doll].turn,
            frame("sack_fold", 20.)[doll].turn
        );
        assert!(frame("sack_rise", 5.)[eye].size[1] < 0.05);
        assert!(frame("sack_rise", 12.)[eye].size[1] > 0.5);
        assert_eq!(frame("sack_reach", 9.)[lip].at, frame("attack", 0.)[lip].at);
        assert!(frame("attack", 20.)[lip].at[0] < 0.5);
        for clip in [
            "sack_fold",
            "sack_rise",
            "sack_reach",
            "sack_miss",
            "attack",
        ] {
            for i in 0..50 {
                frame(clip, i as f32 * 0.5);
            }
        }
    }
}
