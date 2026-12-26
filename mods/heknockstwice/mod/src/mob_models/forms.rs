//! Stepped poses, hit reactions and the camera-facing censor bar are visual only.
//! The server keeps the same hitbox across all forms.


use mcc_models::{Joint, Model, facing};

use super::{Act, Pose, TICKS_PER_SECOND};

/// Clips in which he stands and does nothing. The Shade doesn't even turn after anybody then.
const STANDS: [&str; 3] = ["idle", "stare", "listen"];
/// The Shade turns this many degrees at once, or not at all.
const TURNS_BY: f32 = 12.0;
/// Ticks after he stops in which he still turns to where he looks.
const SETTLES: f64 = 12.0;
/// A step longer than this isn't a step: he was put somewhere else.
const PUT: f64 = 3.0;
/// The old Censored form has a physical bar that opens into a mouth.
const BAR: &str = "censor";

/// The Shade goes from pose to pose without anything between them, and his head stays where it is.
pub(super) fn is_cut(model: &Model) -> bool {
    model.id == "krampus"
}

/// Which way the Shade is drawn, in degrees: he turns in jumps, and not at all while he stands.
pub(super) fn turned(
    act: &mut Act,
    model: &Model,
    yaw: f32,
    at: Option<[f64; 3]>,
    ticks: f64,
) -> f32 {
    let moved = at
        .zip(act.at)
        .is_some_and(|(now, then)| (0..3).any(|i| (now[i] - then[i]).abs() > PUT));
    act.at = at;
    let settled = STANDS.contains(&model.clips[act.now.clip].name) && ticks - act.changed > SETTLES;
    match act.yaw {
        Some(held) if !moved && (settled || apart(yaw, held) < TURNS_BY) => held,
        _ => *act.yaw.insert(yaw),
    }
}

fn apart(a: f32, b: f32) -> f32 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

/// Seconds since the blow that he still shows, when there is one. A dead one shows none.
pub(super) fn flinch(act: &mut Act, model: &Model, red: bool, ticks: f64) -> Option<(usize, f32)> {
    if red && !act.red {
        act.struck = Some(ticks);
    }
    act.red = red;
    let clip = model.clip("hurt")?;
    let seconds = (ticks - act.struck?) as f32 / TICKS_PER_SECOND;
    (seconds < model.clips[clip].seconds).then_some((clip, seconds))
}

fn joints(model: &Model, poses: &[Pose], mut at: Option<usize>) -> Vec<Joint> {
    let mut chain = Vec::new();
    while let Some(bone) = at {
        let pose = &poses[bone];
        chain.push(Joint {
            at: pose.at,
            turn: pose.turn,
            size: pose.size[1],
        });
        at = model.bones[bone].parent.map(usize::from);
    }
    chain.reverse();
    chain
}

/// Puts the bar between the face and the eye, which is in the frame of the feet and in blocks.
pub(super) fn face(model: &Model, poses: &mut [Pose], eye: [f64; 3]) {
    let Some(bar) = model.bone(BAR) else { return };
    let head = model.bones[bar].parent.map(usize::from);
    let chain = joints(model, poses, head);
    let ([x, y, away], neck) = (
        model.bones[bar].pivot,
        head.map_or([0.0; 3], |head| model.bones[head].pivot),
    );
    let lift = f64::from(model.lift);
    let eye = [eye[0], eye[1] - lift, eye[2]].map(|v| v * 16.0 / f64::from(model.scale));
    if let Some(joint) = facing(&chain, [x - neck[0], y - neck[1], -neck[2]], away, eye) {
        (poses[bar].at, poses[bar].turn) = (joint.at, joint.turn);
    }
}

/// A screen-aligned rectangle submitted separately from the entity. No mesh, texture or shadow.
pub(super) struct Bar {
    eyes: [f64; 3],
    forward: [f64; 3],
    unit: f64,
}

pub(super) fn track(
    act: &mut Act,
    model: &Model,
    poses: &[Pose],
    feet: [f64; 3],
    yaw: f32,
    size: f32,
    ticks: f64,
) -> Option<Bar> {
    let chain = joints(model, poses, Some(model.bone("head")?));
    let (at, forward, scale) = mcc_models::eye_line(&chain, [0.0, 0.94, 2.6]);
    let pixel = f64::from(size * model.scale) / 16.0;
    let unit = pixel * scale;
    if unit < 1e-4 {
        return None;
    }
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let rotate = |[x, y, z]: [f64; 3]| [x * cos - z * sin, y, z * cos + x * sin];
    let actual = rotate(at);
    let mut eyes = std::array::from_fn(|i| feet[i] + actual[i] * pixel);
    // Let the mask catch up after a sudden turn, without ever trailing a teleport.
    if let Some((old, then)) = act.tracked_eyes {
        let dt = ticks - then;
        if (0.0..4.0).contains(&dt) && (0..3).all(|i| (old[i] - eyes[i]).abs() < 0.8) {
            for i in 0..3 {
                eyes[i] += ((old[i] - eyes[i]) * (-dt / 1.3).exp()).clamp(-unit, unit);
            }
        }
    }
    act.tracked_eyes = Some((eyes, ticks));
    Some(Bar {
        eyes,
        forward: rotate(forward),
        unit,
    })
}

impl Bar {
    fn corners(
        &self,
        camera: [f64; 3],
        right: [f64; 3],
        up: [f64; 3],
        t: f64,
    ) -> Option<[[f64; 3]; 4]> {
        let to_eye = [0, 1, 2].map(|i| camera[i] - self.eyes[i]);
        let dot = |v: [f64; 3]| (0..3).map(|i| v[i] * to_eye[i]).sum::<f64>();
        let distance = dot(to_eye).sqrt();
        if distance < 0.1 || dot(self.forward) < -0.22 * distance {
            return None;
        }
        // Move along the line of sight, preserving the projected centre and apparent size.
        let depth = (1.0 - 5.5 * self.unit / distance).max(0.35);
        let x = 0.82 * (2.31 * t).sin() + 0.37 * (5.7 * t).sin();
        let y = 0.33 * (3.4 * t).cos();
        Some(
            [[-7., -1.65], [-7., 1.65], [7., 1.65], [7., -1.65]].map(|[dx, dy]| {
                std::array::from_fn(|i| {
                    let offset = self.unit * (right[i] * (x + dx) + up[i] * (y + dy));
                    camera[i] + (offset - to_eye[i]) * depth
                })
            }),
        )
    }
}

// Tinted panes write depth before the world quads. Move the rectangle along its
// view rays just past that glass, stopping at the first other occupied cell.
fn window_depth(host: &dyn mod_api::ClientHost, bar: &Bar, camera: [f64; 3]) -> Option<f64> {
    use mod_api::{BlockMetadata, HostBlockStates};
    let ray = [0, 1, 2].map(|i| camera[i] - bar.eyes[i]);
    let distance = ray[0].hypot(ray[1]).hypot(ray[2]);
    if !(0.35..14.).contains(&distance) {
        return None;
    }
    let level = host.client_session().client_level()?;
    let mut previous = None;
    let mut crossed = false;
    for step in 0..=30 {
        let travel = f64::from(step) / 10.;
        if travel >= distance - 0.15 {
            break;
        }
        let cell = [0, 1, 2].map(|i| (bar.eyes[i] + ray[i] * travel / distance).floor() as i32);
        if previous == Some(cell) {
            continue;
        }
        previous = Some(cell);
        let state = level.block_state(host, cell)?;
        let blocks = host.block_states();
        let name = blocks.name(state.block()).ok()?;
        if name.ends_with("glass") || name.ends_with("glass_pane") {
            crossed = true;
        } else if name.ends_with("air") {
            if crossed {
                let old = (distance - 5.5 * bar.unit).max(0.35 * distance);
                return Some(((distance - travel - 0.08) / old).clamp(0.05, 1.));
            }
        } else {
            return None;
        }
    }
    None
}

/// Screen axes come from this view, independent of which way the head or body tilts.
/// Depth testing keeps the censor behind foreground blocks, including with the HUD hidden.
pub fn censor(host: &dyn mod_api::ClientHost, event: &mut mod_api::SubmitCustomGeometryEvent<'_>) {
    use mod_api::{WorldDepth, WorldQuad};
    let bars = std::mem::take(&mut super::stage().bars);
    if bars.is_empty() {
        return;
    }
    let Some(camera) = host.camera() else { return };
    let axis = |row: usize| [0, 4, 8].map(|i| f64::from(camera.view[i + row]));
    let t = (event.view.game_time as f64 + f64::from(event.view.partial_tick))
        / f64::from(TICKS_PER_SECOND);
    for bar in bars.values() {
        if let Some(mut q) = bar.corners(event.view.camera, axis(0), axis(1), t) {
            let eye = event.view.camera;
            if let Some(scale) = window_depth(host, bar, eye) {
                q = q.map(|p| [0, 1, 2].map(|i| eye[i] + (p[i] - eye[i]) * scale));
            }
            let [a, b, c, d] = q;
            let pair = [[a, b, c, d], [d, c, b, a]]
                .map(|q| WorldQuad::new(q, 0xff000000, WorldDepth::Tested));
            let _ = event.draw.quads(&pair);
        }
    }
}

/// The tops of snow layers, slabs and steps can be at fractional heights.
pub(super) fn terrain(host: &dyn mod_api::ClientHost, paper: &mut mcc_models::Paper) {
    use mod_api::{HostBlockStates, StateCollision};
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    paper.terrain(|[x, y, z]| {
        let [bx, by, bz] = [x, y, z].map(|v| v.floor() as i32);
        for row in (by - 2..=by + 1).rev() {
            let state = level.block_state(host, [bx, row, bz])?;
            let Some(StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes)) =
                host.block_states().collision(state)
            else {
                continue;
            };
            let at = |v: f64, b: i32, lo: f64, hi: f64| (lo..=hi).contains(&(v - f64::from(b)));
            let height = boxes
                .iter()
                .filter(|b| at(x, bx, b[0], b[3]) && at(z, bz, b[2], b[5]))
                .map(|b| f64::from(row) + b[4])
                .filter(|&h| h <= y + 1.05)
                .reduce(f64::max);
            if height.is_some() {
                return height;
            }
        }
        None
    });
}

/// Replace only the free end. While the list is unfolding or being reeled in,
/// the animation owns every fold, including its length.
pub(super) fn drag(
    paper: &mut mcc_models::Paper,
    model: &Model,
    poses: &mut [Pose],
    feet: [f64; 3],
    yaw: f32,
    size: f32,
    ticks: f64,
) -> bool {
    let Some(start) = model.bone("list5") else {
        return false;
    };
    let folds = &mut poses[start..start + mcc_models::FOLDS];
    if size <= 0.0 || folds.iter().any(|p| p.size[1] < 0.99) {
        return false;
    }
    let unit = f64::from(size * model.scale) / 16.0;
    let yaw = f64::from(yaw.to_radians());
    let (sin, cos) = yaw.sin_cos();
    let [x, y, z] = folds[0].at.map(|v| f64::from(v) * unit);
    let anchor = [
        feet[0] + x * cos - z * sin,
        feet[1] + y,
        feet[2] + z * cos + x * sin,
    ];
    let mut pin = folds[0].at;
    let ends = paper.pull(ticks / f64::from(TICKS_PER_SECOND), anchor, yaw, unit * 7.0);
    for (fold, end) in folds.iter_mut().zip(ends) {
        let [x, y, z] = [0, 1, 2].map(|i| (end[i] - feet[i]) / unit);
        let point = [x * cos + z * sin, y, z * cos - x * sin].map(|v| v as f32);
        let [dx, dy, dz] = [0, 1, 2].map(|i| point[i] - pin[i]);
        fold.at = pin;
        fold.turn = [-dx.hypot(dz).atan2(-dy), dx.atan2(dz), 0.0];
        fold.size = [1.0; 3];
        pin = point;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{Part, Time};
    use super::*;

    fn act(model: &Model, clip: &str) -> Act {
        Act::new(
            model,
            Part {
                clip: model.clip(clip).unwrap(),
                time: Time::Since(0),
            },
            0,
            0.0,
        )
    }

    #[test]
    fn the_shade_turns_in_jumps_and_stands_still() {
        let model = Model::find("krampus").unwrap();
        let here = Some([0.0; 3]);
        let mut chases = act(model, "chase");
        let drawn: Vec<f32> = (0..60)
            .map(|i| turned(&mut chases, model, i as f32, here, f64::from(i)))
            .collect();
        let jumps = drawn.windows(2).filter(|w| w[0] != w[1]).count();
        assert!(
            jumps == 4
                && drawn
                    .iter()
                    .zip(0..)
                    .all(|(yaw, i)| (i as f32 - yaw).abs() < TURNS_BY),
            "{drawn:?}"
        );

        let mut stands = act(model, "idle");
        assert_eq!(turned(&mut stands, model, 350.0, here, 0.0), 350.0);
        // He still turns to whom he looks at, then he is a picture.
        assert_eq!(turned(&mut stands, model, 10.0, here, 5.0), 10.0);
        assert_eq!(turned(&mut stands, model, 100.0, here, 30.0), 10.0);
        // Unless he isn't there any more.
        assert_eq!(
            turned(&mut stands, model, 100.0, Some([20.0, 0.0, 0.0]), 40.0),
            100.0
        );
    }

    #[test]
    fn a_blow_is_shown_once_for_as_long_as_its_clip() {
        let model = Model::find("krampus").unwrap();
        let mut act = act(model, "chase");
        assert_eq!(flinch(&mut act, model, false, 0.0), None);
        let (clip, seconds) = flinch(&mut act, model, true, 10.0).unwrap();
        assert_eq!((model.clips[clip].name, seconds), ("hurt", 0.0));
        // The red goes away after half a second, the blow doesn't.
        assert!(flinch(&mut act, model, true, 19.0).is_some_and(|(_, s)| s > 0.4));
        assert!(flinch(&mut act, model, false, 30.0).is_some());
        assert_eq!(flinch(&mut act, model, false, 40.0), None);
        assert!(flinch(&mut act, model, true, 50.0).is_some_and(|(_, s)| s == 0.0));
    }

    #[test]
    fn postman_censor_is_a_flat_overlay_only_in_front() {
        let model = Model::find("krampus_postman").unwrap();
        assert!(model.bone(BAR).is_none());
        let poses: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        let mut idle = act(model, "idle");
        let bar = track(&mut idle, model, &poses, [0.0; 3], 0., 1., 0.).unwrap();
        let project = |z, t| bar.corners([0., 3., z], [1., 0., 0.], [0., 1., 0.], t);
        let [a, b, c, d] = project(6., 0.).unwrap();
        assert_eq!((a[0], a[1]), (b[0], d[1]));
        assert_eq!((c[0], c[1]), (d[0], b[1]));
        assert_ne!(a[0], project(6., 0.5).unwrap()[0][0]);
        assert!(project(-6., 0.).is_none());
    }
}
