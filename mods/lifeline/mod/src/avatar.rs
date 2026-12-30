//! Rescue is a per-frame pose. Release the hitbox, outline and controls immediately,
//! but let arms and legs ease back into the player's current animation.
use crate::client;
use mod_api::*;

pub const RISE: u8 = 8;

fn weight(ticks: f32) -> f32 {
    let t = (ticks / f32::from(RISE)).clamp(0., 1.);
    1. - t * t * (3. - 2. * t)
}

pub fn pose(host: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    let entity = e.player_ref.entity();
    let time = e.player.death_time;
    if time > 0 {
        if entity.is_alive(host) != Some(true) {
            return;
        }
        // Horizon a397cae updates a tracked player's health after a cancelled
        // death but can retain a positive death_time. The renderer still rolls
        // that living player around their feet. Leave genuine deaths alone.
        if e.pose.root().is_none() {
            let swimming = entity.pose(host) == Some("swimming");
            let amount = client::swim(e.player.id, swimming, e.player.partial);
            let pitch = if amount > 0. && entity.is_in_water(host) == Some(true) {
                e.player.pitch
            } else {
                0.
            };
            let tilt = amount * (-90. - pitch).to_radians();
            let root = counter_roll(time as f32 + e.player.partial, tilt, swimming);
            let _ = e.pose.set_root(root);
        }
    }
    let Some((helped, elapsed)) = client::stance(e.player.id, e.player.partial) else {
        return;
    };
    apply(e.pose, helped, e.player.age, weight(elapsed));
}

// Horizon applies the death roll before the swim tilt. In the model's frame
// undo just that roll about the tilted Z axis, keeping the swim intact.
fn counter_roll(ticks: f32, tilt: f32, swimming: bool) -> PartPose {
    let angle = -std::f32::consts::FRAC_PI_2 * ((ticks - 1.) * 0.08).clamp(0., 1.).sqrt();
    let (s, c) = angle.sin_cos();
    let (y, z) = (-tilt.sin(), tilt.cos());
    let yz = y * z * (1. - c);
    let mut root = PartPose::ZERO;
    // Rotation about (0, y, z) expressed in the model's ZYX Euler angles.
    root.y_rot = (y * s).asin();
    if (y * s).abs() < 1. {
        root.x_rot = yz.atan2(c + z * z * (1. - c));
        root.z_rot = (z * s).atan2(c);
    }
    // The roll pivots at the feet. The root pivots 12 pixels higher, after
    // the swim offset (1 block down, 0.3 forward) and the avatar's scale.
    let offset = if swimming { 16. / 0.9375 } else { 0. };
    let (up, forward) = (offset - 12., offset * 0.3);
    root.x = s * (y * forward - z * up);
    root.y = (c - 1.) * z * z * up + yz * forward;
    root.z = yz * up + (c - 1.) * y * y * forward;
    root
}

fn apply(pose: &mut PlayerBodyPose, helped: bool, age: f32, amount: f32) {
    use HumanoidPart::*;
    let slow = (age * std::f32::consts::TAU / 20.).sin();
    let (raised, aside) = if helped {
        (-110., -10.)
    } else {
        (-172. + slow * 10., -12. - slow * 16.)
    };
    let parts: [(HumanoidPart, [f32; 3], [f32; 3]); 6] = [
        (Head, [0., 13.37, 8.34], [0.; 3]),
        (Body, [0., 13.37, 8.34], [-44., 0., 0.]),
        (RightArm, [-5., 14.81, 6.95], [raised, 0., aside]),
        (LeftArm, [5., 14.81, 6.95], [-78., 0., 26.]),
        (RightLeg, [-1.9, 22., 0.], [-90., 7., 0.]),
        (LeftLeg, [1.9, 22., 0.], [-90., -9., 0.]),
    ];
    let mix = |game: f32, down: f32| game + (down - game) * amount;
    for (part, at, turns) in parts {
        let Some(mut p) = pose.get(part) else {
            continue;
        };
        p.x = mix(p.x, at[0]);
        p.y = mix(p.y, at[1]);
        p.z = mix(p.z, at[2]);
        if part != Head {
            p.x_rot = mix(p.x_rot, turns[0].to_radians());
            p.y_rot = mix(p.y_rot, turns[1].to_radians());
            p.z_rot = mix(p.z_rot, turns[2].to_radians());
        }
        let _ = pose.set(part, p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_upright_again_follows_the_current_movement() {
        let mut game = PartPose::ZERO;
        game.x_rot = 0.47;
        game.y = 1.5;
        let mut last = f32::MAX;
        for tick in 0..=RISE {
            let mut pose = PlayerBodyPose::new(|_| PartPose::ZERO, |_| game);
            apply(&mut pose, true, 0., weight(f32::from(tick)));
            let body = pose.get(HumanoidPart::Body).unwrap();
            assert!(body.y < last);
            last = body.y;
            if tick == RISE {
                assert_eq!(body, game);
            }
        }
    }

    #[test]
    fn swimming_and_leaving_the_water_preserve_the_intended_body_axis() {
        // Apply the mod root, avatar Y flip, swim tilt and stale death roll
        // to the body axis. Only the flip and swim tilt should remain.
        for degrees in [0_f32, -15., -60., -90., -120., -180.] {
            let tilt = degrees.to_radians();
            for ticks in [1., 2.5, 10., 30.] {
                let root = counter_roll(ticks, tilt, degrees != 0.);
                let (sx, cx) = root.x_rot.sin_cos();
                let (sy, cy) = root.y_rot.sin_cos();
                let (sz, cz) = root.z_rot.sin_cos();
                let x = -(cz * sy * sx - sz * cx);
                let y = -(sz * sy * sx + cz * cx);
                let z = cy * sx;
                let (s, c) = tilt.sin_cos();
                let roll = std::f32::consts::FRAC_PI_2 * ((ticks - 1.) / 12.5).sqrt().min(1.);
                let (sr, cr) = roll.sin_cos();
                let after = y * c - z * s;
                assert!((x * cr - after * sr).abs() < 0.001);
                assert!((x * sr + after * cr + c).abs() < 0.001);
                assert!((y * s + z * c + s).abs() < 0.001);
            }
        }
    }

    #[test]
    fn cancelling_a_stale_roll_preserves_the_feet_and_body_axis() {
        for ticks in [1., 1.5, 6., 13.5, 42.] {
            let root = counter_roll(ticks, 0., false);
            let (s, c) = root.z_rot.sin_cos();
            assert!((root.x - 12. * s).abs() < 0.001);
            assert!((root.y - 12. + 12. * c).abs() < 0.001);
            assert!(root.z_rot <= 0.);
        }
        assert_eq!(counter_roll(1., 0., false), PartPose::ZERO);
        assert_eq!(
            counter_roll(20., 0., false).z_rot,
            -std::f32::consts::FRAC_PI_2
        );
    }
}
