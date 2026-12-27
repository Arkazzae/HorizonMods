//! Attach the line to the last guide in the active camera view.
use crate::gear;
use mod_api::*;

// Vanilla hand origin plus the common guide offset in design/game.mjs.
const DEPTH: f32 = 0.72 + 7. / 16.;
const HEIGHT: f32 = -0.52 + 7. / 16.;
const HAND_FOV: f32 = 70.;

fn side(h: &dyn ClientHost) -> f32 {
    if h.local_player().and_then(|p| p.entity().main_arm(h)) == Some(MainHand::Left) {
        -1.
    } else {
        1.
    }
}

fn half_height(fov: f32) -> f32 {
    (fov.to_radians() * 0.5).tan()
}

fn ray(aspect: f32, side: f32, chosen: f32) -> [f32; 2] {
    let high = half_height(chosen);
    [side * 0.525 * high * aspect, -0.1 * high]
}

fn origin(h: &dyn ClientHost, side: f32) -> Option<[f32; 2]> {
    let [w, height] = h.window_size()?;
    Some(ray(
        w as f32 / height.max(1) as f32,
        side,
        h.graphics_options().fov.trunc(),
    ))
}

// FishingHookRenderer swings the near-plane ray around the world axes.
// The hand uses the separate attack transform, so compensate the difference.
fn swing_ray([x, y]: [f32; 2], yaw: f32, pitch: f32, amount: f32) -> [f32; 2] {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    let ahead = [-sy * cp, -sp, cy * cp];
    let right = [-cy, 0., -sy];
    let up = [-sy * sp, cp, cy * sp];
    let [x, y, z]: [f32; 3] = std::array::from_fn(|i| ahead[i] + x * right[i] + y * up[i]);
    let (s, c) = (0.5 * amount).sin_cos();
    let (x, z) = (x * c + z * s, z * c - x * s);
    let (s, c) = (-0.7 * amount).sin_cos();
    let dot = |[a, b, d]: [f32; 3]| a * x + b * (y * c + z * s) + d * (z * c - y * s);
    let depth = dot(ahead).max(0.25);
    [dot(right) / depth, dot(up) / depth]
}

fn guide(swing: f32, amount: f32, side: f32) -> [f32; 3] {
    let root = swing.sqrt() * std::f32::consts::PI;
    let arc = swing * std::f32::consts::PI;
    let (s, c) = (-45f32).to_radians().sin_cos();
    let (x, y, z) = (-s * 7. / 16., 7. / 16., -c * 7. / 16.);
    let (s, c) = (-80. * amount).to_radians().sin_cos();
    let (y, z) = (y * c - z * s, z * c + y * s);
    let (s, c) = (-20. * amount).to_radians().sin_cos();
    let (x, y) = (x * c - y * s, x * s + y * c);
    let (s, c) = (45. - 20. * (swing * arc).sin()).to_radians().sin_cos();
    [
        side * (0.56 - 0.4 * amount + x * c + z * s),
        -0.52 + 0.2 * (2. * root).sin() + y,
        -0.72 - 0.2 * arc.sin() + z * c - x * s,
    ]
}

/// The last guide of a rod in the hand, before the hand is moved to the line.
pub fn tip(swing: f32, side: f32) -> [f32; 3] {
    guide(swing, (swing.sqrt() * std::f32::consts::PI).sin(), side)
}

// Match the arm smoothing used by the local player. The line itself
// follows the camera immediately, so undo sway only with the line out.
#[derive(Clone, Copy, Default)]
pub struct HandView(Option<[[f32; 2]; 2]>);
pub fn delta(a: f32, b: f32) -> f32 {
    (a - b + 180.).rem_euclid(360.) - 180.
}
impl HandView {
    pub fn track(&mut self, rotation: [f32; 2]) {
        let old = self.0.map_or(rotation, |pair| pair[1]);
        self.0 = Some([
            old,
            std::array::from_fn(|i| old[i] + 0.5 * delta(rotation[i], old[i])),
        ]);
    }
    fn compensate(self, [x, y, z]: [f32; 3], rotation: [f32; 2], partial: f32) -> [f32; 3] {
        let Some([a, b]) = self.0 else {
            return [x, y, z];
        };
        let [yaw, pitch]: [f32; 2] = std::array::from_fn(|i| {
            (-0.1 * delta(rotation[i], a[i] + partial * (b[i] - a[i]))).to_radians()
        });
        let (s, c) = pitch.sin_cos();
        let (y, z) = (y * c - z * s, y * s + z * c);
        let (s, c) = yaw.sin_cos();
        [x * c + z * s, y, z * c - x * s]
    }
}

pub fn hand(
    h: &dyn ClientHost,
    e: &mut RenderHandEvent<'_, '_>,
    view: HandView,
    swing: Option<f32>,
) {
    let Some(stack) = e.render.stack else { return };
    if e.render.hand != Hand::Main || gear::rod(&stack.item().id(h).to_string()).is_none() {
        return;
    }
    let side = side(h);
    let Some([x, y]) = origin(h, side) else {
        return;
    };
    let Some(camera) = h.camera() else { return };
    let zoom = half_height(HAND_FOV) / half_height(camera.fov_degrees);
    let mut target = [x, y];
    let mut eye = [side * 0.56, HEIGHT, -DEPTH];
    if swing.is_some() || e.render.swing > 0. && h.client_session().client_fishing_hook().is_some()
    {
        let amount = (e.render.swing.sqrt() * std::f32::consts::PI).sin();
        // Use the same sample the world pass just used for the line.
        let progress = swing.unwrap_or(e.render.swing);
        target = swing_ray(
            target,
            camera.yaw,
            camera.pitch,
            (progress.sqrt() * std::f32::consts::PI).sin(),
        );
        eye = guide(e.render.swing, amount, side);
    }
    let desired = [target[0] * zoom * DEPTH, target[1] * zoom * DEPTH, -DEPTH];
    let desired = if swing.is_some() {
        view.compensate(desired, [camera.yaw, camera.pitch], e.render.partial)
    } else {
        desired
    };
    for ((offset, target), guide) in e.render.translation.iter_mut().zip(desired).zip(eye) {
        *offset += target - guide
    }
}

// The held item follows the animated arm, while the head can turn independently.
pub fn third_person(h: &dyn ClientHost, e: &RenderPlayerPostEvent<'_>) -> Option<[f64; 3]> {
    let side = side(h);
    let part = if side > 0. {
        HumanoidPart::RightArm
    } else {
        HumanoidPart::LeftArm
    };
    let arm = e.parts?.get(part)?.pose;
    let player = h.local_player()?.entity();
    let from = player.previous_position(h)?;
    let to = player.position(h)?;
    let mut feet =
        std::array::from_fn(|i| from[i] + (to[i] - from[i]) * f64::from(e.player.partial));
    if player.is_crouching(h) == Some(true) {
        feet[1] -= 0.125;
    }
    Some(arm_tip(feet, e.player.body_yaw, arm, side))
}

fn arm_tip(feet: [f64; 3], yaw: f32, arm: PartPose, side: f32) -> [f64; 3] {
    // ItemInHandLayer rotates the item by -90 degrees around X and 180
    // around Y, with a grip offset of (side, 2, -10) model pixels.
    let [across, up, depth] = crate::catalog::THIRD_PERSON_TIP;
    let x = -side * (1. + across) * arm.x_scale;
    let y = (10. - depth) * arm.y_scale;
    let z = (-2. - up) * arm.z_scale;
    let (s, c) = arm.x_rot.sin_cos();
    let (y, z) = (y * c - z * s, z * c + y * s);
    let (s, c) = arm.y_rot.sin_cos();
    let (x, z) = (x * c + z * s, z * c - x * s);
    let (s, c) = arm.z_rot.sin_cos();
    let (x, y) = (arm.x + x * c - y * s, arm.y + y * c + x * s);
    let z = arm.z + z;
    let (s, c) = yaw.to_radians().sin_cos();
    // PlayerRenderer scales the 24-pixel player model to 15/16 size.
    let offset = [x * c + z * s, 24. - y, x * s - z * c];
    std::array::from_fn(|i| feet[i] + f64::from(offset[i]) * (0.9375 / 16.))
}

// Use the interpolated camera axes when looking up or down.
pub fn first_person(h: &dyn ClientHost, camera: [f64; 3], swing: f32) -> Option<[f64; 3]> {
    let side = side(h);
    let cam = h.camera()?;
    let [x, y] = swing_ray(
        origin(h, side)?,
        cam.yaw,
        cam.pitch,
        (swing.sqrt() * std::f32::consts::PI).sin(),
    );
    let view = cam.view;
    Some(std::array::from_fn(|i| {
        camera[i] + f64::from(view[4 * i] * x + view[4 * i + 1] * y - view[4 * i + 2]) * 0.65
    }))
}

pub fn curve(start: [f64; 3], end: [f64; 3], t: f64) -> [f64; 3] {
    let mut point = std::array::from_fn(|i| start[i] * (1. - t) + end[i] * t);
    let distance = (end[0] - start[0]).hypot(end[2] - start[2]);
    point[1] -= 4. * t * (1. - t) * (0.045 * distance).min(0.65);
    point
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn third_person_tip_turns_with_the_body_and_arm_in_both_hands() {
        let feet = [15., 65., -81.];
        let unit = 0.9375 / 16.;
        for side in [-1., 1.] {
            let mut arm = PartPose::offset(-5. * side, 2., 0.);
            let south = arm_tip(feet, 0., arm, side);
            let west = arm_tip(feet, 90., arm, side);
            let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-6);
            close(south[0], feet[0] - f64::from(side) * 7.08 * unit);
            close(south[1], feet[1] + 14.1 * unit);
            close(south[2], feet[2] + 20.75 * unit);
            close(west[0] - feet[0], feet[2] - south[2]);
            close(west[2] - feet[2], south[0] - feet[0]);
            arm.x_rot = -std::f32::consts::FRAC_PI_2;
            let raised = arm_tip(feet, 0., arm, side);
            close(raised[1], feet[1] + 42.75 * unit);
            close(raised[2], feet[2] + 7.9 * unit);
        }
    }
    #[test]
    fn swing_returns_the_eye_to_the_line_in_both_hands() {
        for side in [-1., 1.] {
            for progress in [0., 1.] {
                let eye = guide(progress, 0., side);
                for (got, want) in eye.into_iter().zip([side * 0.56, HEIGHT, -DEPTH]) {
                    assert!((got - want).abs() < 1e-5)
                }
            }
            for (aspect, fov) in [(16. / 9., 90.), (4. / 3., 70.), (21. / 9., 100.)] {
                let r = ray(aspect, side, fov);
                let at = swing_ray(r, 89., -40., 0.);
                for i in 0..2 {
                    assert!((r[i] - at[i]).abs() < 1e-5)
                }
            }
        }
    }
    #[test]
    fn slack_depends_on_span_and_never_moves_the_ends() {
        let a = [1234., 77., -250.];
        let b = [1234., 77., -245.];
        let c = [1234., 77., -240.];
        assert_eq!(curve(a, b, 0.), a);
        assert_eq!(curve(a, b, 1.), b);
        assert!(curve(a, b, 0.5)[1] < 77.);
        assert!(curve(a, b, 0.5)[1] > curve(a, c, 0.5)[1]);
    }
    #[test]
    fn turning_through_north_keeps_the_short_arc() {
        let mut view = HandView::default();
        view.track([179., 0.]);
        view.track([-179., 0.]);
        let p = view.compensate([0., 0., -1.], [-179., 0.], 1.);
        assert!(p[0].abs() < 0.002 && p[2] < -0.999);
    }
}
