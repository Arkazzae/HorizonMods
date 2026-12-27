//! The Postman keeps eye contact even when its spine turns the wrong way.
mod bridge;
mod face;
mod sack;
use super::{Model, Pose};
use std::f32::consts::PI;

fn ease(t: f32) -> f32 {
    let a = t.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

// Keep the toes planted under the hips while the knees fold toward the glass.
// The coat has to fold back as the heels disappear beneath it.
fn crouch(model: &Model, poses: &mut [Pose], root: usize, drop: f32) {
    poses[root].at[1] = 20. - drop;
    let leg = mcc_models::reach([0., drop - 17., 0.], [9., 8.], [0., 0., 1.], [0., -1., 0.]);
    for names in [
        ["thigh_left", "shin_left", "foot_left"],
        ["thigh_right", "shin_right", "foot_right"],
    ] {
        for (name, turn) in names.into_iter().zip(leg) {
            if let Some(i) = model.bone(name) {
                poses[i].turn = turn;
            }
        }
    }
    for name in ["coat_tail_left", "coat_tail_right"] {
        if let Some(i) = model.bone(name) {
            poses[i].turn[0] = 1.2 * ease(drop / 10.);
        }
    }
}

pub(super) fn apply(
    model: &Model,
    poses: &mut [Pose],
    clip: &str,
    t: f32,
    gaze: [i16; 2],
    distance: f32,
    actor: u32,
) {
    if model.id == "krampus_sack" {
        return sack::pose(model, poses, clip, t, gaze, distance);
    }
    if model.id != "krampus_postman" {
        return;
    }
    body(model, poses, clip, t, gaze, distance);
    face::pose(model, poses, clip, t, actor);
}

fn body(model: &Model, poses: &mut [Pose], clip: &str, t: f32, gaze: [i16; 2], distance: f32) {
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
        "post_watch" | "post_window" | "post_gate" => {
            // A single, motionless body. Only the head and the split in the face can move.
            for (bone, pose) in poses.iter_mut().enumerate() {
                *pose = Pose::rest(model, bone);
            }
            let window = clip == "post_window";
            let gate = clip == "post_gate";
            let lean = if gate {
                1.5
            } else if window {
                ease((135. - t) / 10.)
            } else {
                0.
            };
            if gate {
                crouch(model, poses, root, 5.);
                poses[chest].turn[0] = 0.27;
                for name in ["arm_left", "arm_right"] {
                    if let Some(i) = model.bone(name) {
                        poses[i].turn[0] -= 0.27;
                    }
                }
            }
            if window {
                crouch(model, poses, root, 11. * lean);
                poses[chest].turn[0] = 0.18 * lean;
                for name in ["arm_left", "forearm_left", "arm_right", "forearm_right"] {
                    if let Some(i) = model.bone(name) {
                        let angle = if name.starts_with("arm") { 0.41 } else { -1.58 };
                        poses[i].turn[0] += (angle - poses[i].turn[0]) * lean.sqrt();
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
            poses[neck].turn = [pitch - 0.18 * lean, yaw, tilt];
        }
        "post_wall" | "post_pillar" | "post_roof" | "post_hang" => {
            let hanging = clip == "post_hang";
            let step = if hanging {
                for (i, p) in poses.iter_mut().enumerate() {
                    *p = Pose::rest(model, i);
                }
                11
            } else {
                step
            };
            let roof = hanging || clip == "post_roof";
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
            if hanging {
                poses[neck].at = [0., 25.7, -4.4];
                let [yaw, pitch] = gaze.map(|v| f32::from(v).to_radians());
                let roll = PI
                    + if t < 25. {
                        -0.06
                    } else if t < 62. {
                        0.31
                    } else {
                        -0.22
                    };
                let aim =
                    mcc_models::relative_turn(&[[-pitch, 0., 0.], [0., -yaw, 0.]], [0., 0., roll]);
                poses[neck].turn =
                    mcc_models::relative_turn(&[poses[root].turn, poses[chest].turn], aim);
            }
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
                // Allow for the projection of the middle hooks beyond
                // the wrist and ankle when planted against the wall.
                let arm_goal = [s * (span - 7.1), reach * 10. + 2., gap - 9. - lift * 4.];
                let arm_pose = mcc_models::reach(
                    arm_goal,
                    [14., if s > 0. { 19. } else { 9. }],
                    [s, -0.46, -0.65],
                    [0., 0.32, 1.],
                );
                let leg_goal = [
                    s * if narrow { 3.1 } else { 8. },
                    -5. + kick * 4.8,
                    gap - 5.2 - kick_lift * 3.,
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
            let lean = ease(t / 9.) * ease((45. - t) / 9.);
            poses[root].turn = [0.; 3];
            crouch(model, poses, root, 10. * lean);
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
                ("arm_left", 0.41),
                ("forearm_left", -1.58),
            ] {
                if let Some(i) = model.bone(name) {
                    poses[i].turn[0] += (angle - poses[i].turn[0]) * lean.sqrt();
                }
            }
        }
        "bridge" => bridge::run(model, poses, [root, neck, chest], t, gaze, distance),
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
            // Keep the hips over the advancing foot during a chase.
            let pivot = if clip == "chase" { chest } else { root };
            poses[pivot].turn[1] += PI * back;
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
        let side = if clip == "bridge" {
            bridge::weight(t) * 6.5
        } else {
            0.
        };
        let (pin, forward, _) = mcc_models::eye_line(&chain, [side as f64, 23., 4.9]);
        let mut pin = pin.map(|v| v as f32);
        let drop = if matches!(
            clip,
            "post_roof" | "post_wall" | "post_pillar" | "post_hang"
        ) {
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
    fn claw_bounds(model: &Model, pose: &[Pose], name: &str) -> (f64, f64) {
        let i = model.bone(name).unwrap();
        let bone = &model.bones[i];
        let mut chain = Vec::new();
        let mut parent = Some(i);
        while let Some(j) = parent {
            chain.push(mcc_models::Joint {
                at: pose[j].at,
                turn: pose[j].turn,
                size: 1.,
            });
            parent = model.bones[j].parent.map(usize::from);
        }
        chain.reverse();
        let mut depth = f64::NEG_INFINITY;
        let mut bottom = f64::INFINITY;
        for cube in bone.cubes {
            for mask in 0..8 {
                let corner = [0, 1, 2].map(|k| {
                    let v = if mask & (1 << k) == 0 {
                        cube.from[k]
                    } else {
                        cube.to[k]
                    };
                    f64::from(v - bone.pivot[k])
                });
                let (at, _, _) = mcc_models::eye_line(&chain, corner);
                depth = depth.max(at[2]);
                bottom = bottom.min(at[1]);
            }
        }
        (depth, bottom)
    }

    #[test]
    fn planted_sack_hooves_do_not_slide() {
        let model = Model::find("krampus_sack").unwrap();
        let mut p: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        let mut previous = [None::<f64>; 2];
        for i in 0..192 {
            let distance = i as f32 / 64.;
            apply(model, &mut p, "walk", i as f32, [0; 2], distance, 0);
            let mut contact = false;
            for (j, name) in ["foot_left", "foot_right"].into_iter().enumerate() {
                let (z, y) = claw_bounds(model, &p, name);
                assert!(y > -0.005);
                if y < 0.001 {
                    contact = true;
                    let world_z = z + f64::from(distance) * 16.;
                    if let Some(last) = previous[j] {
                        assert!((world_z - last).abs() < 0.01, "{name} slid at {distance}");
                    }
                    previous[j] = Some(world_z);
                } else {
                    previous[j] = None;
                }
            }
            assert!(contact, "both hooves lifted at {distance}");
        }
    }

    #[test]
    fn sack_grip_and_beard_stay_above_the_floor() {
        let model = Model::find("krampus_sack").unwrap();
        let mut p: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        for clip in ["sack_fold", "sack_rise"] {
            for i in 0..=48 {
                let t = i as f32 * 0.5;
                for yaw in [-65, 0, 65] {
                    apply(model, &mut p, clip, t, [yaw, 0], 0., 0);
                    for name in [
                        "foot_left",
                        "talon_left",
                        "talon_right",
                        "doll_beard2_3",
                        "doll_beard3_3",
                        "doll_beard4_3",
                        "head",
                        "lip_right",
                    ] {
                        let y = claw_bounds(model, &p, name).1;
                        assert!(y > -0.02, "{clip} {t} {yaw} {name} y={y}");
                        if name.starts_with("talon") && (clip == "sack_fold" || t < 10.) {
                            assert!(y < 0.25, "{clip} {t} {name} y={y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn ceiling_smile_and_gaze_do_not_move_the_grip() {
        let model = Model::find("krampus_postman").unwrap();
        let mut pose: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        apply(model, &mut pose, "post_hang", 2., [0, 10], 0., 0);
        let first = pose.clone();
        apply(model, &mut pose, "post_hang", 51., [60, 32], 0., 0);
        for name in [
            "body",
            "torso",
            "arm_left",
            "forearm_right",
            "hand_left",
            "foot_right",
        ] {
            let i = model.bone(name).unwrap();
            assert_eq!(pose[i].turn, first[i].turn);
            assert_eq!(pose[i].at, first[i].at);
        }
        let grin = model.bone("grin").unwrap();
        assert!(pose[grin].size[0] > first[grin].size[0]);
        let chain = ["body", "torso", "head"].map(|name| {
            let p = pose[model.bone(name).unwrap()];
            mcc_models::Joint {
                at: p.at,
                turn: p.turn,
                size: 1.,
            }
        });
        let (at, forward, _) = mcc_models::eye_line(&chain, [0.; 3]);
        assert!((at[1] / 16. - 2.02).abs() < 0.02);
        assert!(forward[0] > 0.7 && forward[1] < -0.5 && forward[2] > 0.4);
    }

    #[test]
    fn bridge_keeps_eye_contact_and_plants_opposite_claws() {
        let model = Model::find("krampus_postman").unwrap();
        for n in 0..=72 {
            let time = n as f32 * 0.5;
            let mut pose: Vec<_> = (0..model.bones.len())
                .map(|i| Pose::rest(model, i))
                .collect();
            let distance = 0.11 * n as f32;
            apply(model, &mut pose, "bridge", time, [26, -8], distance, 0);
            let joints = ["body", "torso", "head"].map(|name| {
                let p = pose[model.bone(name).unwrap()];
                mcc_models::Joint {
                    at: p.at,
                    turn: p.turn,
                    size: 1.,
                }
            });
            let (_, direction, _) = mcc_models::eye_line(&joints, [0.; 3]);
            let (pitch, yaw) = (-8f64.to_radians(), 26f64.to_radians());
            let expected = [
                yaw.sin() * pitch.cos(),
                -pitch.sin(),
                yaw.cos() * pitch.cos(),
            ];
            if n > 0 && n < 72 {
                assert!(
                    (0..3).all(|k| (expected[k] - direction[k]).abs() < 0.001),
                    "{n} {direction:?}"
                );
            }
            if bridge::weight(time) < 0.999 {
                continue;
            }
            for (bone, side, lift) in [
                ("talon1_2_left", true, 5.),
                ("talon1_2_right", false, 5.),
                ("foot_talon1_left", false, 3.6),
                ("foot_talon1_right", true, 3.6),
            ] {
                let target = bridge::stride(distance, side).1 * lift;
                let bottom = claw_bounds(model, &pose, bone).1;
                assert!(
                    (bottom - f64::from(target)).abs() < 0.45 && bottom >= 0.,
                    "{time} {bone} {bottom} expected {target}"
                );
            }
        }
    }

    #[test]
    fn claws_stay_above_the_snow_at_the_window() {
        let model = Model::find("krampus_postman").unwrap();
        for (clip, end) in [("post_window", 135), ("post_glass", 45)] {
            for step in 0..=end {
                let mut pose: Vec<_> = (0..model.bones.len())
                    .map(|i| Pose::rest(model, i))
                    .collect();
                apply(model, &mut pose, clip, step as f32, [0; 2], 0., 0);
                for name in [
                    "foot_talon1_left",
                    "foot_talon1_right",
                    "talon1_2_left",
                    "talon1_2_right",
                ] {
                    let bottom = claw_bounds(model, &pose, name).1;
                    assert!(
                        bottom >= 0. && (!name.starts_with("foot") || bottom < 0.2),
                        "{clip} {step} {name} y={bottom}"
                    );
                }
            }
        }
    }

    #[test]
    fn planted_claws_reach_the_wall_and_release_on_lift() {
        let model = Model::find("krampus_postman").unwrap();
        for step in 0..24 {
            let mut pose: Vec<_> = (0..model.bones.len())
                .map(|i| Pose::rest(model, i))
                .collect();
            apply(model, &mut pose, "post_wall", step as f32, [0; 2], 0., 0);
            for (name, left, travel) in [
                ("talon1_2_left", true, 4.),
                ("talon1_2_right", false, 4.),
                ("foot_talon1_left", false, 3.),
                ("foot_talon1_right", true, 3.),
            ] {
                let (_, lift) = mcc_models::footfall(step, left);
                let actual = claw_bounds(model, &pose, name).0;
                let target = 11.2 - f64::from(lift) * travel;
                assert!(
                    (actual - target).abs() < 0.7,
                    "{step} {name} depth {actual} expected {target}"
                );
            }
        }
    }

    #[test]
    fn chase_twists_above_the_hips() {
        let model = Model::find("krampus_postman").unwrap();
        let mut pose: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        let before = pose.clone();
        apply(model, &mut pose, "chase", 20., [0, 0], 0., 0);
        for name in ["body", "thigh_left", "thigh_right"] {
            let i = model.bone(name).unwrap();
            assert_eq!(pose[i].turn, before[i].turn);
        }
        let chest = model.bone("torso").unwrap();
        assert_eq!(pose[chest].turn[1] - before[chest].turn[1], PI);
    }

    #[test]
    fn only_the_face_moves_while_watching() {
        let model = Model::find("krampus_postman").unwrap();
        let mut pose = vec![Pose::rest(model, 0); model.bones.len()];
        apply(model, &mut pose, "post_window", 5., [0, 0], 0., 0);
        let before = pose.clone();
        apply(model, &mut pose, "post_window", 55., [90, 8], 0., 0);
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
            apply(model, &mut poses, "post_roof", 10., [0; 2], 0., 0);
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
