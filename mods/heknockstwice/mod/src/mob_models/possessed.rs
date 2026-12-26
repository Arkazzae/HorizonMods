//! The Postman keeps eye contact even when its spine turns the wrong way.
use super::{Model, Pose};
use std::f32::consts::PI;

fn ease(t: f32) -> f32 {
    let a = t.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

pub(super) fn apply(model: &Model, poses: &mut [Pose], clip: &str, t: f32, gaze: [i16; 2]) {
    if model.id != "krampus_postman" {
        return;
    }
    let (Some(root), Some(neck), Some(chest)) =
        (model.bone("body"), model.bone("head"), model.bone("torso"))
    else {
        return;
    };
    let t = t.max(0.);
    let step = t.floor() as i64;
    let twitch = (t.floor() * 1.7).sin() * (t.floor() * 0.19).cos().powi(12);
    let wave = ((t / 2.).floor() * 2. * PI / 5.).sin();
    match clip {
        "post_watch" | "post_window" => {
            // A single, motionless body. Only the head and the split in the face can move.
            for (bone, pose) in poses.iter_mut().enumerate() {
                *pose = Pose::rest(model, bone);
            }
            let window = clip == "post_window";
            if window {
                poses[root].at[1] = 9.;
                poses[chest].turn[0] = 0.18;
                for name in [
                    "thigh_left",
                    "thigh_right",
                    "shin_left",
                    "shin_right",
                    "arm_left",
                    "forearm_left",
                    "arm_right",
                    "forearm_right",
                ] {
                    if let Some(i) = model.bone(name) {
                        poses[i].turn[0] = if name.starts_with("thigh") {
                            -1.14
                        } else if name.starts_with("shin") {
                            2.32
                        } else if name.starts_with("arm") {
                            0.41
                        } else {
                            -1.58
                        };
                    }
                }
            }
            let tilt = match step {
                0..=17 => 0.04,
                18..=19 => -0.09,
                20..=59 => -0.32,
                60..=61 => 0.07,
                _ => 0.24,
            };
            let [yaw, pitch] = gaze.map(|v| f32::from(v).to_radians());
            poses[neck].turn = [pitch - if window { 0.18 } else { 0. }, yaw, tilt];
            let grin = ease((t - 16.) / 27.);
            if let Some(i) = model.bone("grin") {
                poses[i].at[2] = 3.8;
                poses[i].size = [0.35 + 0.65 * grin, 0.07 + grin, 1.];
                poses[i].turn[2] = -0.08 * grin;
            }
            if let Some(i) = model.bone("lip") {
                poses[i].size[1] = 0.22 + 0.26 * grin;
            }
            if let Some(i) = model.bone("jaw") {
                poses[i].at[1] += 1.6 * (0.78 - 0.26 * grin);
            }
        }
        "post_wall" | "post_pillar" | "post_roof" => {
            let roof = clip == "post_roof";
            let narrow = clip == "post_pillar";
            // +Y in the rig follows the climb. On the ceiling +Z (the chest) faces up.
            let roll = if !roof {
                0.
            } else {
                match step {
                    0 => 0.25,
                    1 => 0.6,
                    _ => 1.,
                }
            };
            let gap = 14.5;
            let (phase, _) = mcc_models::footfall(step, true);
            poses[root].at = [
                0.,
                18.5 + (51.2 - gap - 18.5) * roll,
                -(gap - 11.2) * (1. - roll) - 11. * roll,
            ];
            poses[root].turn = [PI * 0.5 * roll, 0., PI * roll];
            poses[chest].at = [0.; 3];
            poses[chest].turn = [0., 0., 0.06 * phase];
            poses[neck].turn = [
                if roof { -2.42 } else { -0.84 },
                0.18 * phase,
                0.24 + 0.12 * twitch,
            ];
            poses[neck].at = [0., 26., if roof { 0.5 } else { 3.8 }];
            for (s, arm, elbow, wrist, leg, knee, foot) in [
                (
                    1.,
                    "arm_left",
                    "forearm_left",
                    "hand_left",
                    "thigh_left",
                    "shin_left",
                    "foot_left",
                ),
                (
                    -1.,
                    "arm_right",
                    "forearm_right",
                    "hand_right",
                    "thigh_right",
                    "shin_right",
                    "foot_right",
                ),
            ] {
                let (reach, lift) = mcc_models::footfall(step, s > 0.);
                let (kick, kick_lift) = mcc_models::footfall(step, s < 0.);
                let span = if narrow {
                    5.4
                } else if s > 0. {
                    24.5
                } else {
                    20.5
                };
                let arm_goal = [s * (span - 7.1), reach * 10. + 2., gap - 7.7 - lift * 4.];
                let arm_pose = mcc_models::reach(
                    arm_goal,
                    [14., if s > 0. { 19. } else { 9. }],
                    [s, -0.46, -0.65],
                    [0., 0.32, 1.],
                );
                let leg_goal = [
                    s * if narrow { 3.1 } else { 8. },
                    -5. + kick * 4.8,
                    gap - 4. - kick_lift * 3.,
                ];
                let leg_pose =
                    mcc_models::reach(leg_goal, [9., 8.], [s, 0.92, -0.08], [0., -0.44, 1.]);
                for (id, angle) in [arm, elbow, wrist, leg, knee, foot]
                    .into_iter()
                    .zip(arm_pose.into_iter().chain(leg_pose))
                {
                    if let Some(i) = model.bone(id) {
                        poses[i] = Pose::rest(model, i);
                        poses[i].turn = angle;
                    }
                }
            }
        }
        "post_glass" => {
            let tap = |when: f32| ease((t - when + 3.) / 3.) * ease((when + 5. - t) / 5.);
            let hit = tap(14.) + tap(23.);
            let lean = ease(t / 9.);
            poses[root].turn = [0.; 3];
            poses[root].at[1] = 20. - 10.0 * lean;
            poses[chest].turn = [0.21 * lean, 0., 0.];
            poses[neck].turn = [
                -0.26 * lean,
                0.,
                -0.55 * ease((t - 5.) / 2.) + 0.09 * twitch,
            ];
            for (name, angle) in [
                ("arm_right", -0.18 - 0.36 * hit),
                ("forearm_right", -2.65 + 0.27 * hit),
                ("hand_right", 0.19 * hit),
                ("thigh_left", -0.87),
                ("thigh_right", -0.87),
                ("shin_left", 1.58),
                ("shin_right", 1.58),
            ] {
                if let Some(i) = model.bone(name) {
                    poses[i].turn[0] = angle * lean;
                }
            }
        }
        "chase" | "stare" => {
            // A long hold, then a short snap. The neck catches up three ticks late.
            let cycle = t.rem_euclid(197.);
            let beat = if cycle < 56. {
                cycle
            } else if cycle < 148. {
                cycle - 56.
            } else {
                cycle - 148.
            };
            let twist = |a: f32| match a.floor() as i32 {
                6 => 0.12,
                7 => 0.78,
                8..=36 => 1.,
                37 => 0.84,
                38 => 0.18,
                _ => 0.,
            };
            let back = twist(beat);
            poses[root].turn[1] += PI * back;
            poses[neck].turn[1] -= PI * twist(beat - 3.);
            poses[neck].turn[2] += back * (0.46 + 0.19 * twitch);
            for (name, k) in [
                ("arm_left", 1.),
                ("arm_right", -1.),
                ("forearm_left", -1.),
                ("forearm_right", 1.),
            ] {
                if let Some(i) = model.bone(name) {
                    poses[i].turn[2] += k * back * (1.9 + 0.39 * k * wave);
                    poses[i].turn[0] += back * (0.74 + 0.31 * wave);
                }
            }
        }
        _ => return,
    }
    // The exported upper folds are independent roots. Rebuild them from
    // the collar before the physics solver pulls on the remaining seven.
    if let Some(first) = model.bone("list0")
        && let Some(last) = model.bone("list5")
        && last == first + 5
        && poses[first].size[1] > 0.01
    {
        let chain = [root, chest].map(|i| mcc_models::Joint {
            at: poses[i].at,
            turn: poses[i].turn,
            size: poses[i].size[1],
        });
        let (pin, forward, _) = mcc_models::eye_line(&chain, [0., 23., 4.9]);
        let mut pin = pin.map(|v| v as f32);
        let drop = if matches!(clip, "post_roof" | "post_wall" | "post_pillar") {
            7.
        } else {
            ((pin[1] - 0.34) / 5.).max(0.5)
        };
        for (i, p) in poses[first..last].iter_mut().enumerate() {
            let sway = if matches!(clip, "post_window" | "post_watch") {
                0.
            } else {
                0.25 * (t * 0.22 - i as f32 * 0.6).sin()
            };
            let dx = forward[0] as f32 * 0.45 + sway + 0.9;
            let dz = forward[2] as f32 * (1.6 - i as f32 * 0.39);
            p.at = pin;
            p.turn = [-dz.atan2(drop.hypot(dx)), 0., dx.atan2(drop)];
            p.size[1] = drop.hypot(dx).hypot(dz) / 7.;
            pin = [pin[0] + dx, pin[1] - drop, pin[2] + dz];
        }
        poses[last].at = pin;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_face_moves_while_watching() {
        let model = Model::find("krampus_postman").unwrap();
        let mut pose = vec![Pose::rest(model, 0); model.bones.len()];
        apply(model, &mut pose, "post_window", 5., [0, 0]);
        let before = pose.clone();
        apply(model, &mut pose, "post_window", 55., [90, 8]);
        for name in [
            "body",
            "torso",
            "arm_left",
            "arm_right",
            "shin_right",
            "list0",
        ] {
            let i = model.bone(name).unwrap();
            assert_eq!(pose[i].turn, before[i].turn);
            assert_eq!(pose[i].at, before[i].at);
        }
        let mouth = model.bone("grin").unwrap();
        assert!(pose[mouth].size[0] > before[mouth].size[0]);
        assert_eq!(pose[model.bone("head").unwrap()].turn[1], PI / 2.);
    }

    #[test]
    fn only_postman_turns_and_the_list_follows_the_collar() {
        for id in ["krampus_sack", "krampus_postman"] {
            let model = Model::find(id).unwrap();
            let mut poses: Vec<_> = (0..model.bones.len())
                .map(|i| Pose::rest(model, i))
                .collect();
            let root = model.bone("body").unwrap();
            let before = poses[root].turn;
            apply(model, &mut poses, "post_roof", 10., [0; 2]);
            if id == "krampus_sack" {
                assert_eq!(poses[root].turn, before);
                continue;
            }
            assert!((poses[root].turn[2] - PI).abs() < 0.1);
            let strip = model.bone("list0").unwrap();
            assert!((poses[strip].at[1] - 41.6).abs() < 0.1);
            assert!((poses[root].turn[0] - PI / 2.).abs() < 0.001);
            for i in strip..strip + 5 {
                let v = [0, 1, 2].map(|n| poses[i].at[n] - poses[i + 1].at[n]);
                assert!((v[0].hypot(v[1]).hypot(v[2]) - poses[i].size[1] * 7.).abs() < 0.001);
            }
        }
    }
}
