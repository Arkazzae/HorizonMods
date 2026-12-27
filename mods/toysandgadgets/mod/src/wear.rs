use crate::{
    Gun, Stage, client,
    client::InHands,
    gear,
    gear_models::{Part, model},
    hook,
    in_hand::{Pen, X, Y, Z},
};
use mod_api::*;
use std::f32::consts::{FRAC_PI_2 as UP, PI};

const BLADE: f32 = 1.65;
fn shoes(h: &dyn ClientHost, who: EntityRef) -> Option<Part> {
    let feet = LivingRef::new(who).equipment(h, EquipmentSlot::Feet)?;
    match feet.item().id(h).to_string().as_str() {
        "toysandgadgets:slime_boots" => Some(Part::SlimeBoot),
        "toysandgadgets:ice_skates" => Some(Part::Skate),
        _ => None,
    }
}
pub fn pose(h: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    // Lift the trouser hem above the blade without raising the skater off the ice.
    if shoes(h, e.player_ref.entity()) == Some(Part::Skate) {
        for leg in [HumanoidPart::RightLeg, HumanoidPart::LeftLeg] {
            if let Some(mut p) = e.pose.get(leg) {
                p.y -= BLADE;
                let _ = e.pose.set(leg, p);
            }
        }
    }
    if !crate::perspective() {
        return;
    }
    let Some(item) = gear::held(h, e.player_ref, Hand::Main) else {
        return;
    };
    let pitch = e.player.pitch.to_radians();
    let yaw = e.player.head_yaw.to_radians();
    let (right, left) = match item.as_str() {
        "glider" if gear::flight(e.player.id, e.who.local).0 > 0. => {
            ([-1.85, -0.06], [-1.85, 0.06])
        }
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
        "musket" | "snow_launcher" => {
            let mut r = [-1. + pitch, yaw - 0.2];
            let mut l = [-0.95 + pitch, yaw + 0.6];
            if e.who.local
                && let Some(InHands::Gun(gun, m)) = client::in_hands(e.player.partial)
            {
                let kick = m.shot.map_or(0., |t| crate::feel::jolt(t, 0.02, 0.14));
                r[0] -= m.aim * 0.52 + kick * 0.38;
                l[0] -= m.aim * 0.52 + kick * 0.3;
                if let Some((stage, p)) = m.load {
                    let work = match stage {
                        Stage::Powder | Stage::Ball => 0.35,
                        Stage::Ram => 0.35 * (p * 25.).sin(),
                        Stage::Pump => 0.3 * (p * PI).sin(),
                        Stage::Cock => 0.,
                    };
                    let up = if gun == Gun::Musket && stage != Stage::Cock {
                        0.75
                    } else {
                        0.1
                    };
                    r = [-UP - up + 0.35, -0.35];
                    l = [-UP - up * 0.6 + 0.3 - work, 0.7];
                }
            }
            (r, l)
        }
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

pub fn draw(h: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
    let Some(who) = h.entity(e.player.id) else {
        return;
    };
    let d = &mut *e.draw;
    let (open, bank, speed) = gear::flight(e.player.id, e.who.local);
    if open > 0.01 {
        d.push();
        d.translate([0., 1.5, 0.52]);
        d.rotate_about(Y, 180., [0.; 3]);
        d.rotate_about(Z, bank * 17., [0.; 3]);
        d.translate([-0.5; 3]);
        crate::hands::glider(
            &mut Pen {
                draw: d,
                grip: [8.; 3],
            },
            e.player.age / 20.,
            open,
            speed,
        );
        d.pop();
    }
    let Some(part) = shoes(h, who) else { return };
    let lift = if part == Part::Skate { BLADE } else { 0. };
    let Some(piece) = model(part) else { return };
    for leg in [HumanoidPart::RightLeg, HumanoidPart::LeftLeg] {
        let Some(p) = e.parts.and_then(|parts| parts.get(leg)).map(|l| l.pose) else {
            continue;
        };
        d.push();
        d.translate([
            (p.x + p.x.signum() * 0.32) / 16.,
            (24. - p.y) / 16.,
            -p.z / 16.,
        ]);
        for (axis, angle) in [(Z, -p.z_rot), (Y, -p.y_rot), (X, p.x_rot)] {
            d.rotate_about(axis, angle.to_degrees(), [0.; 3]);
        }
        d.translate([-0.5, -(12. + lift) / 16., -0.5]);
        let _ = d.model(piece, 0xffffffff);
        d.pop();
    }
}
