use crate::{
    Gun, arm_pose, client,
    client::InHands,
    feel::{self, Pose, Spot},
    gear::{self, Flight},
    gear_models::{Part, model},
    hands::Rig,
    hook,
    in_hand::{Pen, X, Y, Z},
    outfit, wing,
};
use mod_api::*;
use std::f32::consts::FRAC_PI_2 as UP;

const BLADE: f32 = 1.65;
pub fn pose(h: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    // Lift the trouser hem above the blade without raising the skater off the ice.
    if outfit::boots(e.player.id) == Some(Part::Skate) {
        crate::footwear::pose(h, e);
        for leg in [HumanoidPart::RightLeg, HumanoidPart::LeftLeg] {
            if let Some(mut p) = e.pose.get(leg) {
                p.y -= BLADE;
                let _ = e.pose.set(leg, p);
            }
        }
    }
    let flight = gear::flight(e.player.id, e.who.local, e.player.partial);
    if flight.open > 0. {
        hang(h, e, &flight);
        return;
    }
    if !crate::perspective() {
        return;
    }
    let Some(item) = gear::held(h, e.player_ref, Hand::Main) else {
        return;
    };
    if e.who.local {
        if h.local_item_use().is_some_and(|u| u.hand == Hand::Off) {
            return;
        }
        if let Some((rig, side)) = local_rig(h, e.player) {
            let slim = h.local_player_arm_skin().is_some_and(|(_, slim)| slim);
            for (sign, grip) in [(side, rig.hold.right), (-side, rig.hold.left)] {
                let [x, y, z] = rig.point(grip);
                let target = [-side * x * 16., 24. - y * 16., z * 16.];
                pose_arm(e, sign, slim, target, 5.85);
            }
            return;
        }
    }
    let pitch = e.player.pitch.to_radians();
    let yaw = e.player.head_yaw.to_radians();
    let (right, left) = match item.as_str() {
        "grappling_hook" | "chain_grappling_hook" => {
            let to = if e.who.local {
                hook::leads_to()
            } else {
                hook::points_at(e.player.id)
            };
            let (up, side) = if let Some((from, to)) = e.player_ref.entity().eye_position(h).zip(to)
            {
                let (yaw, pitch) = hook::arm(from, to);
                (
                    -UP + pitch.to_radians(),
                    ((yaw - e.player.body_yaw + 180.).rem_euclid(360.) - 180.)
                        .to_radians()
                        .clamp(-1.4, 1.4),
                )
            } else {
                (-1.1 + pitch, yaw)
            };
            ([up, side - 0.08], [up + 0.12, side + 0.5])
        }
        "musket" | "snow_launcher" => ([-1. + pitch, yaw - 0.2], [-0.95 + pitch, yaw + 0.6]),
        _ => return,
    };
    for (part, [x, y]) in [
        (HumanoidPart::RightArm, right),
        (HumanoidPart::LeftArm, left),
    ] {
        if let Some(mut a) = e.pose.get(part) {
            (a.x_rot, a.y_rot, a.z_rot) = (x, y, 0.);
            let _ = e.pose.set(part, a);
        }
    }
}

/// How the player under a glider is turned: the front down and to the left, in radians. The legs trail when it is fast and
/// swing out in a turn.
fn hung(flight: &Flight) -> [f32; 2] {
    let up = feel::ease(flight.open, 0.1, 0.8);
    let down = 5. + 19. * wing::fast(flight.speed) - 13. * flight.flare;
    [up * down, up * 17. * flight.bank].map(f32::to_radians)
}
const GRIP: Spot = [7.2, 29.5, -2.6];
/// Hangs by both arms and lets the legs dangle.
fn hang(h: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>, flight: &Flight) {
    let up = wing::raised(flight.open);
    let time = e.player.age / 20.;
    let fast = wing::fast(flight.speed);
    let [lean, bank] = hung(flight);
    let mut root = PartPose::ZERO;
    (root.x_rot, root.z_rot) = (lean, bank);
    // the canopy pulls it up when it opens
    root.y = -2.2 * wing::caught(flight.aloft) * up;
    let _ = e.pose.set_root(root);
    if let Some(mut head) = e.pose.get(HumanoidPart::Head) {
        // it keeps looking where it looks
        head.x_rot -= lean;
        let _ = e.pose.set(HumanoidPart::Head, head);
    }
    let slim = e.who.local && h.local_player_arm_skin().is_some_and(|(_, slim)| slim);
    for side in [1., -1.] {
        let (arm, leg) = if side > 0. {
            (HumanoidPart::RightArm, HumanoidPart::RightLeg)
        } else {
            (HumanoidPart::LeftArm, HumanoidPart::LeftLeg)
        };
        let was = e.pose.get(arm);
        let [x, y, z] = grip(side, flight);
        pose_arm(e, side, slim, [-x, 24. - y, z], 4.7);
        if let (Some(was), Some(mut is), Some((axis, bend))) =
            (was, e.pose.get(arm), e.pose.bend(arm))
        {
            is.x_rot = feel::mix(was.x_rot, is.x_rot, up);
            is.y_rot = feel::mix(was.y_rot, is.y_rot, up);
            is.z_rot = feel::mix(was.z_rot, is.z_rot, up);
            let _ = e.pose.set(arm, is);
            let _ = e.pose.set_bend(arm, axis, bend * up);
        }
        let (Some(rest), Some(mut p)) = (e.pose.at_rest(leg), e.pose.get(leg)) else {
            continue;
        };
        let swings = (time * (2.1 + 2. * fast) + side * 1.1).sin();
        let shakes = 0.04 * fast * (time * 19. + side).sin();
        // forward when it is slowed down, and when the canopy has caught the fall
        let back = 0.12 + 0.34 * fast - 0.75 * flight.flare + 0.10 * swings + shakes
            - 0.5 * wing::caught(flight.aloft);
        let knee = 0.28 + 0.4 * fast + 0.35 * flight.flare - 0.13 * swings;
        (p.x, p.y, p.z) = (rest.x, rest.y, rest.z);
        p.x_rot = feel::mix(p.x_rot, back, up);
        p.y_rot *= 1. - up;
        p.z_rot = feel::mix(p.z_rot, 0.05 * side + 0.16 * flight.bank, up);
        let _ = e.pose.set(leg, p);
        let _ = e.pose.set_bend(leg, 0., knee.max(0.) * up);
    }
}
/// Where a hand holds its handle, in texels over the feet of a player that isn't turned.
fn grip(side: f32, flight: &Flight) -> Spot {
    let [x, y, z] = GRIP;
    [
        side * x,
        y - 1.6 * flight.flare + 0.9 * side * flight.bank,
        z,
    ]
}
/// The canopy over a player in the space of the model, that is turned round to look along -z.
fn canopy(d: &mut dyn BlockEntityDrawContext, flight: Flight, time: f32, side: f32, worn: bool) {
    let [lean, bank] = hung(&flight).map(f32::to_degrees);
    let caught = wing::caught(flight.aloft);
    let up = wing::raised(flight.open);
    d.push();
    d.rotate_about(Y, 180., [0.; 3]);
    d.translate([0., 2.2 * caught * up / 16., 0.]);
    let middle = [0., 12. / 16., 0.];
    d.rotate_about(Z, bank, middle);
    d.rotate_about(X, -lean, middle);
    let top = Pose {
        at: [0., 2.92 + 0.05 * caught, -0.04],
        // flatter than the player below it
        turn: [0.6 * lean + 12. * flight.flare, 0., 6. * flight.bank],
    };
    let mut pen = Pen {
        draw: d,
        grip: [8.; 3],
    };
    if flight.open < 0.6 {
        let folded = if worn {
            Pose {
                at: [0., 1.04, 0.29],
                turn: [0., 0., 48.],
            }
        } else {
            Pose {
                at: [side * 0.42, 0.72, -0.2],
                turn: [0., 90., 72.],
            }
        };
        let ridge = Pose {
            at: top.at,
            turn: [0., 90., 0.],
        };
        wing::bundle(&mut pen, [folded, ridge], [0.7, 1.], flight.open);
    }
    let hands = [1., -1.].map(|side| grip(side, &flight).map(|v| v / 16.));
    wing::Wing {
        top,
        size: 1.,
        flight,
        time,
        across: 0.,
    }
    .draw(&mut pen, hands, 1.);
    pen.draw.pop();
}

/// `down` is how far below the elbow the hand holds it.
fn pose_arm(e: &mut SetPlayerPoseEvent<'_>, side: f32, slim: bool, target: Spot, down: f32) {
    let part = if side > 0. {
        HumanoidPart::RightArm
    } else {
        HumanoidPart::LeftArm
    };
    let Some(mut p) = e.pose.get(part) else {
        return;
    };
    let [x, y, z] = target;
    let [pitch, yaw, bend] = arm_pose::reach([x - p.x, y - p.y, z - p.z], side, slim, [down, 0.]);
    (p.x_rot, p.y_rot, p.z_rot) = (pitch, yaw, 0.);
    let _ = e.pose.set(part, p);
    let _ = e.pose.set_bend(part, 0., bend);
}

fn active(h: &dyn ClientHost) -> bool {
    crate::perspective()
        && client::held(h).is_some_and(|id| client::both_hands(&id))
        && !h.local_item_use().is_some_and(|u| u.hand == Hand::Off)
}
pub fn replacing(h: &dyn ClientHost, e: &ItemModelUpdateEvent<'_>) -> bool {
    if !matches!(
        e.display,
        ItemDisplayContext::ThirdPersonRightHand | ItemDisplayContext::ThirdPersonLeftHand
    ) {
        return false;
    }
    let Some(owner) = e.owner else { return false };
    if gear::deployed(h, owner) {
        return true;
    }
    if !active(h) {
        return false;
    }
    // The display context may still be right-handed after switching the
    // main arm. Match the rendered stack to the active weapon instead.
    if h.local_held_stack(Hand::Main)
        .is_none_or(|held| held.item() != e.stack.item())
    {
        return false;
    }
    // Third-person snapshots can omit the local flag, even on the view entity.
    owner.is_local_player
        || h.local_player()
            .and_then(|p| p.entity().position(h))
            .is_some_and(|pos| same_player(pos, owner.position))
}

// The rendered owner drops by two texels when crouched. The entity stays
// at its feet, including on the frames where sneak starts and ends.
fn same_player(feet: [f64; 3], rendered: [f64; 3]) -> bool {
    let [x, y, z] = feet;
    hook::distance(feet, rendered) < 0.1 || hook::distance([x, y - 2. / 16., z], rendered) < 0.1
}

// The first-person model moves in camera space. In third person place the
// same moving parts relative to the chest, with the butt at the shoulder.
fn local_rig(h: &dyn ClientHost, player: &MobRender<'_>) -> Option<(Rig, f32)> {
    if !active(h) {
        return None;
    }
    let item = client::held(h)?;
    let mut rig = Rig::sample(client::in_hands(&item, player.partial)?);
    let side = if arm_pose::right(h, Hand::Main) {
        1.
    } else {
        -1.
    };
    let mut yaw = player.head_yaw * side;
    let mut pitch = player.pitch;
    if matches!(rig.motion, InHands::Hook { .. })
        && let Some(to) = hook::leads_to()
        && let Some(from) = h.local_player()?.entity().eye_position(h)
    {
        let (y, p) = hook::arm(from, to);
        yaw = side * ((y - player.body_yaw + 180.).rem_euclid(360.) - 180.);
        pitch = p;
    }
    let crouch = if h.local_player()?.entity().is_shift_key_down(h) == Some(true) {
        3.
    } else {
        0.
    };
    body_pose(&mut rig, yaw, pitch, crouch);
    Some((rig, side))
}
fn body_pose(rig: &mut Rig, yaw: f32, pitch: f32, crouch: f32) {
    rig.size = 0.86;
    let h = &mut rig.hold;
    let (aim, load, kick) = match rig.motion {
        InHands::Gun(gun, m) => {
            let load = if gun == Gun::Musket { m.lowered } else { 0. };
            let kick = m.shot.map_or(0., |t| feel::jolt(t, 0.02, 0.14));
            if gun == Gun::Musket {
                h.left = feel::mix3([6.7, 7.7, 5.6], h.left, load);
            } else {
                h.left = [6.5, 5., 1.5 + h.slide[2] * 0.72];
            }
            (m.aim, load, kick)
        }
        InHands::Hook { rope, .. } => {
            let crank = [
                feel::HOOK_CRANK[0],
                feel::HOOK_CRANK[1],
                feel::HOOK_CRANK[2],
            ];
            let angle = rope.crank.to_radians();
            h.left = [
                crank[0] - 1.2,
                crank[1] - 2.5 * angle.cos(),
                crank[2] - 2.5 * angle.sin(),
            ];
            (rope.follows, 0., 0.)
        }
    };
    let up = feel::ease(aim, 0., 1.);
    let pitch = pitch.clamp(-72., 72.);
    let mut pose = Pose {
        at: [2.3, 17.8 + 3.4 * up - pitch * 0.058, -5.7 + kick * 0.65],
        turn: [
            -9. + 9. * up - pitch + kick * 10.,
            31. - 18. * up - yaw.clamp(-40., 40.),
            -3. + 3. * up,
        ],
    }
    .mix(
        Pose {
            at: [3.8, 15.9, -5.45],
            turn: [32., 70., -4.],
        },
        load,
    );
    pose.at[1] -= crouch;
    pose.at = pose.at.map(|v| v / 16.);
    h.gun = pose;
    // Keep the gun rigid when the player aims up or turns away. Pull the
    // whole model toward the shoulder instead of stretching either wrist.
    for (side, grip) in [(1., rig.hold.right), (-1., rig.hold.left)] {
        let p = rig.point(grip).map(|v| v * 16.);
        let shoulder = [side * 5., 22. - crouch, 0.];
        let delta: Spot = std::array::from_fn(|i| p[i] - shoulder[i]);
        let length = feel::dot(delta, delta).sqrt();
        if length > 9.75 {
            let pull = 1. - 9.75 / length;
            for (v, d) in rig.hold.gun.at.iter_mut().zip(delta) {
                *v -= d * pull / 16.;
            }
        }
    }
}

pub fn draw(h: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
    let d = &mut *e.draw;
    let flight = gear::flight(e.player.id, e.who.local, e.player.partial);
    if flight.open <= 0.01
        && e.who.local
        && let Some((rig, side)) = local_rig(h, e.player)
    {
        if matches!(rig.motion, InHands::Hook { .. }) {
            crate::hands::set_third_mouth(&rig, side, e.player.body_yaw);
        }
        d.push();
        d.rotate_about(Y, 180., [0.; 3]);
        d.scale([side, 1., 1.]);
        rig.draw(d);
        d.pop();
    }
    let worn = outfit::glider(e.player.id);
    if flight.open > 0.01 || worn {
        let left = h.entity(e.player.id).and_then(|who| who.main_arm(h)) == Some(MainHand::Left);
        let side = if left { -1. } else { 1. };
        canopy(d, flight, e.player.age / 20., side, worn);
    }
}

// Use the same posed model frame for local and tracked players. This also
// follows crouching, swimming, player scaling and custom poses.
pub fn layers(e: &mut RegisterEntityLayersEvent<'_>) {
    for shape in [PlayerModel::Wide, PlayerModel::Slim] {
        let _ = e
            .layers
            .add(LayerTarget::Player(shape), std::sync::Arc::new(Boots));
    }
}
struct Boots;
impl EntityRenderLayer for Boots {
    fn submit(
        &self,
        e: &EntityRenderState,
        parts: Option<&PosedParts>,
        d: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(part) = outfit::boots(e.id) else {
            return Ok(());
        };
        let Some(piece) = model(part) else {
            return Ok(());
        };
        let lift = if part == Part::Skate { BLADE } else { 0. };
        let stride = e.living.as_ref().map_or(0., |s| {
            (s.walk_animation_pos * 0.6662).cos() * s.walk_animation_speed.clamp(0., 1.) * 1.4
        });
        d.push();
        d.model_frame();
        for (leg, sign) in [(HumanoidPart::RightLeg, -1.), (HumanoidPart::LeftLeg, 1.)] {
            let posed = parts.and_then(|ps| ps.get(leg));
            if posed.is_some_and(|p| !p.visible) {
                continue;
            }
            let p = posed.map(|p| p.pose).unwrap_or_else(|| {
                PartPose::offset_and_rotation(sign * 1.9, 12. - lift, 0., -sign * stride, 0., 0.)
            });
            d.push();
            d.translate([(p.x + sign * 0.32) / 16., p.y / 16., p.z / 16.]);
            for (axis, angle) in [(Z, p.z_rot), (Y, p.y_rot), (X, p.x_rot)] {
                d.rotate_about(axis, angle.to_degrees(), [0.; 3]);
            }
            d.scale([p.x_scale, p.y_scale, p.z_scale]);
            d.rotate_about(X, 180., [0.; 3]);
            d.translate([-0.5, -(12. + lift) / 16., -0.5]);
            let _ = d.model(piece, 0xffffffff);
            d.pop();
        }
        d.pop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aiming_does_not_restore_the_static_weapon() {
        let feet = [3.5, 91., 1.5];
        assert!(same_player(feet, feet));
        assert!(same_player(feet, [3.5, 90.875, 1.5]));
        assert!(!same_player(feet, [3.5, 90.5, 1.5]));
        assert!(!same_player(feet, [3.75, 91., 1.5]));
    }
    #[test]
    fn both_hands_reach_the_gun_through_the_entire_reload() {
        for gun in [Gun::Musket, Gun::SnowLauncher] {
            for aim in [0., 1.] {
                for frame in 0..=crate::server::delay(gun) * 8 {
                    let ticks = frame as f32 / 8.;
                    let mut m = client::gun_moment(gun, Some(ticks));
                    m.taken = 1.;
                    m.aim = aim;
                    let mut rig = Rig::sample(InHands::Gun(gun, m));
                    body_pose(&mut rig, 0., 0., aim * 3.);
                    for (side, point) in [(1., rig.hold.right), (-1., rig.hold.left)] {
                        let [x, y, z] = rig.point(point).map(|v| v * 16.);
                        let distance = (x - side * 5.).hypot(y - 22. + aim * 3.).hypot(z);
                        assert!(
                            distance < 9.9,
                            "{gun:?} at {ticks}, side {side}, distance {distance}"
                        );
                    }
                }
            }
        }
    }
}
