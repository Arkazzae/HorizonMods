//! Draws the weapon in the own player's hands, part by part, with their arms on it (`render_hand`), and knows where
//! its mouth is in the world: ropes, smoke and tracers start there.

use std::sync::Mutex;

use crate::Gun;
use crate::feel::{self, Hold, Spot};
use mod_api::{BlockEntityDrawContext, ClientHost, EntityRef, Flow, Hand, RenderHandEvent};

use super::client::{self, InHands};
use super::lock;
use crate::gear_models::Part;
use crate::in_hand::{Pen, X, Y, Z, arm, axes, in_world, place};

type Point = [f64; 3];

/// Seconds the flash at the muzzle lasts.
const FLASH: f32 = 0.055;

/// The mouth of the weapon in view space, as last drawn.
static MOUTH: Mutex<Option<Spot>> = Mutex::new(None);
static THIRD_MOUTH: Mutex<Option<Point>> = Mutex::new(None);

pub fn set_third_mouth(rig: &Rig, side: f32, body_yaw: f32) {
    let [x, y, z] = mirror(rig.point(rig.mouth), side).map(f64::from);
    let (sin, cos) = f64::from(body_yaw).to_radians().sin_cos();
    *lock(&THIRD_MOUTH) = Some([-cos * x + sin * z, y, -sin * x - cos * z]);
}

pub fn reset() {
    lock(&MOUTH).take();
    lock(&THIRD_MOUTH).take();
}

/// Sample one set of moving parts for either camera. Both wrists and the
/// muzzle are attached to the same transform as the visible model.
pub struct Rig {
    pub hold: Hold,
    pub grip: Spot,
    pub mouth: Spot,
    pub motion: InHands,
    pub size: f32,
}
impl Rig {
    pub fn sample(motion: InHands) -> Self {
        let (hold, grip, mouth) = match motion {
            InHands::Gun(gun, m) => (feel::hold(gun, &m), feel::grip(gun), feel::muzzle(gun)),
            InHands::Hook { rope, .. } => {
                (feel::hold_hook(&rope), feel::HOOK_GRIP, feel::HOOK_MOUTH)
            }
        };
        Self {
            hold,
            grip,
            mouth,
            motion,
            size: 1.,
        }
    }
    pub fn point(&self, point: Spot) -> Spot {
        place(
            self.hold.gun,
            self.grip,
            std::array::from_fn(|i| self.grip[i] + (point[i] - self.grip[i]) * self.size),
        )
    }
    pub fn draw(&self, d: &mut dyn BlockEntityDrawContext) {
        let light = d.light();
        let hold = &self.hold;
        let mut pen = Pen {
            draw: d,
            grip: self.grip,
        };
        pen.enter(hold.gun);
        if self.size != 1. {
            pen.sized([self.size; 3], self.grip);
        }
        match self.motion {
            InHands::Gun(gun, m) => {
                let flash = m.shot.filter(|t| *t < FLASH);
                match gun {
                    Gun::Musket => {
                        if flash.is_some() {
                            pen.draw.set_light(0x00f0_00f0);
                        }
                        musket(&mut pen, hold, flash)
                    }
                    Gun::SnowLauncher => snow_launcher(&mut pen, hold, &m),
                }
            }
            InHands::Hook { chain, out, .. } => {
                pen.part(Part::HookBody);
                let axle = [8.0, feel::HOOK_CRANK[1], feel::HOOK_CRANK[2]];
                pen.turned(
                    if chain {
                        Part::ChainHookDrum
                    } else {
                        Part::HookDrum
                    },
                    X,
                    hold.crank,
                    axle,
                );
                pen.turned(Part::HookCrank, X, hold.crank, axle);
                if !out {
                    let [x, y, z] = feel::HOOK_MOUTH;
                    pen.headed(
                        if chain { Part::ChainHook } else { Part::Hook },
                        [x, y, z + 8.0],
                        1.2,
                    );
                }
            }
        }
        pen.draw.pop();
        pen.draw.set_light(light);
    }
}
fn mirror([x, y, z]: Spot, side: f32) -> Spot {
    [side * x, y, z]
}
pub fn render(host: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
    // Eating from the off hand takes priority over an idle two-handed tool.
    if host.local_item_use().is_some_and(|u| u.hand == Hand::Off) {
        return Flow::Continue;
    }
    let item = client::held(host).unwrap_or_default();
    let wing = item == "glider";
    let tool = wing || item == "hand_sonar";
    let weapon = client::both_hands(&item);
    if !weapon {
        lock(&MOUTH).take();
    }
    if e.render.hand == Hand::Off {
        return if weapon || wing && crate::gear::view().0 > 0. {
            Flow::Cancel
        } else {
            Flow::Continue
        };
    }
    if !(weapon || tool)
        || e.render
            .stack
            .is_none_or(|s| s.item().id(host) != crate::full(&item))
    {
        return Flow::Continue;
    }
    let side = if crate::arm_pose::right(host, Hand::Main) {
        1.
    } else {
        -1.
    };
    if tool {
        return render_tool(host, e, wing, side);
    }
    let Some(mut motion) = client::in_hands(e.render.partial) else {
        return Flow::Continue;
    };
    if let InHands::Hook { rope, .. } = &mut motion {
        rope.towards = towards(host).unwrap_or_default();
        rope.towards[0] *= side;
    }
    let rig = Rig::sample(motion);
    let d = &mut *e.draw;
    d.push();
    d.scale([side, 1., 1.]);
    rig.draw(d);
    d.pop();
    let view = |p| mirror(rig.point(p), side);
    if crate::perspective() {
        let hold = rig.hold;
        arm(host, d, side, view(hold.right), None);
        let wall = match rig.motion {
            InHands::Gun(Gun::Musket, m) if m.load.is_some() && hold.left[2] < -10. => {
                let normal = mirror(hold.gun.way([-1., 0., 0.]), side);
                Some((view([8., hold.left[1], hold.left[2]]), normal, 0.015))
            }
            _ => None,
        };
        arm(host, d, -side, view(hold.left), wall);
    }
    *lock(&MOUTH) = Some(view(rig.mouth));
    Flow::Cancel
}

/// The flash: a star that is turned another way at each shot.
fn flash(pen: &mut Pen<'_>, at: Spot, age: f32, size: f32) {
    let life = 1.0 - age / FLASH;
    pen.draw.push();
    pen.draw.translate(at.map(|v| v / 16.0));
    pen.draw
        .rotate_about(Z, age * 9000.0 + at[2] * 40.0, [0.0; 3]);
    pen.draw.rotate_about(Y, 180.0, [0.0; 3]);
    pen.draw.scale([size * (0.6 + 0.4 * life); 3]);
    pen.draw.translate([-0.5; 3]);
    pen.shining(|pen| pen.part(Part::Flash));
    pen.draw.pop();
}

fn musket(pen: &mut Pen<'_>, hold: &Hold, shot: Option<f32>) {
    pen.part(Part::MusketBody);
    pen.turned(Part::MusketHammer, X, hold.hammer, [10.9, 9.8, 11.0]);
    pen.turned(
        Part::MusketTrigger,
        X,
        -22.0 * hold.trigger,
        [8.0, 8.0, 10.9],
    );
    pen.moved(Part::MusketRamrod, hold.slide);
    if let Some(tipped) = hold.horn {
        pen.draw.push();
        pen.draw.translate(hold.left.map(|v| v / 16.0));
        pen.draw.translate([0.06, 0.052, 0.]);
        pen.draw.rotate_about(Z, 25.0 - tipped, [0.; 3]);
        pen.draw.rotate_about(Y, -90., [0.; 3]);
        pen.draw.translate([-0.5; 3]);
        pen.part(Part::PowderHorn);
        pen.draw.pop();
    }
    if hold.shot_in_hand {
        let by = std::array::from_fn(|i| hold.left[i] + [3.9, 0.6, -0.1][i] - 8.0);
        pen.moved(Part::MusketBall, by);
    }
    if let Some(age) = shot {
        flash(pen, [8.0, 11.0, -19.0], age, 1.5);
        // and the powder in the pan
        flash(pen, [11.0, 12.6, 8.0], age, 0.4);
    }
}

fn snow_launcher(pen: &mut Pen<'_>, hold: &Hold, moment: &feel::Moment) {
    pen.part(Part::SnowBody);
    pen.moved(Part::SnowPump, hold.slide);
    // the ball in the hopper drops into the barrel with the pull of the pump
    let down = match moment.load {
        Some((_, p)) => (p - 0.45).clamp(0.0, 0.3) / 0.3,
        None => 0.0,
    };
    if moment.ready || moment.load.is_some() {
        pen.moved(Part::SnowBall, [0.0, -3.0 * down, 0.0]);
    }
}

// --- where things are in the world ---

/// Where the hook's rope leads, in degrees to the left and up from the middle of the view.
fn towards(host: &dyn ClientHost) -> Option<[f32; 2]> {
    let to = crate::hook::leads_to()?;
    let camera = host.camera()?;
    let way: Point = std::array::from_fn(|i| to[i] - camera.position[i]);
    let [x, y, z] = axes(&camera.view).map(|axis| (0..3).map(|i| axis[i] * way[i]).sum::<f64>());
    let flat = x.hypot(z);
    (flat > 1e-3 || y.abs() > 1e-3)
        .then(|| [(-x).atan2(-z), y.atan2(flat)].map(|v| v.to_degrees() as f32))
}

/// The mouth of the weapon in somebody's hands. The own one is where the hands were drawn, others hold it by the
/// shoulder.
pub fn mouth(host: &dyn ClientHost, who: EntityRef, partial: f32, rope: Option<Point>) -> Point {
    let own = host.local_player().is_some_and(|p| p.entity() == who);
    if own
        && let Some(at) = host
            .camera_type()
            .is_first_person()
            .then(|| *lock(&MOUTH))
            .flatten()
        && let Some(at) = in_world(host, at)
    {
        return at;
    }
    if own
        && crate::perspective()
        && !host.camera_type().is_first_person()
        && client::held(host)
            .as_deref()
            .and_then(crate::hook::rope_of)
            .is_some()
        && let Some(delta) = *lock(&THIRD_MOUTH)
        && let Some(origin) = who.position_at(host, partial)
    {
        return std::array::from_fn(|i| origin[i] + delta[i]);
    }
    mouth_outside(host, who, partial, rope)
}

/// The left hip, where a launcher hangs while the hands hold something else.
pub fn belt(host: &dyn ClientHost, who: EntityRef, partial: f32) -> Point {
    let at = who
        .position_at(host, partial)
        .or_else(|| who.position(host))
        .unwrap_or_default();

    let heading = who
        .rotation(host)
        .map_or(0.0, |turn| crate::heading_of(turn[0]));
    // behind the hip, so that the rope doesn't cross the player's own view
    let (left, back) = (0.3, 0.16);
    let hip = [
        heading.cos() * left - heading.sin() * back,
        0.92,
        -heading.sin() * left - heading.cos() * back,
    ];
    std::array::from_fn(|i| at[i] + hip[i])
}

/// The mouth of the weapon as others see it. A launcher points where its `rope` leads, a gun where its owner looks.
pub fn mouth_outside(
    host: &dyn ClientHost,
    who: EntityRef,
    partial: f32,
    rope: Option<Point>,
) -> Point {
    let at = who
        .position_at(host, partial)
        .or_else(|| who.position(host))
        .unwrap_or_default();

    let turn = who.rotation(host).unwrap_or_default();
    let (heading, pitch) = (crate::heading_of(turn[0]), f64::from(turn[1]).to_radians());
    let right = [-heading.cos(), 0.0, heading.sin()];
    let high = if who.is_shift_key_down(host) == Some(true) {
        1.05
    } else {
        1.32
    };
    let shoulder: Point =
        std::array::from_fn(|i| at[i] + if i == 1 { high } else { 0.0 } + right[i] * 0.22);
    let ahead = rope
        .map(|to| std::array::from_fn(|i| to[i] - shoulder[i]))
        .map(|way: Point| (way, way.iter().map(|v| v * v).sum::<f64>().sqrt()))
        .filter(|(_, long)| *long > 0.2)
        .map(|(way, long)| way.map(|v| v / long))
        .unwrap_or([
            heading.sin() * pitch.cos(),
            -pitch.sin(),
            heading.cos() * pitch.cos(),
        ]);
    std::array::from_fn(|i| shoulder[i] + ahead[i] * 1.1)
}
/// Rolled up over its bar, or spread over the player's head with the bar on two struts.
pub fn glider(pen: &mut Pen<'_>, time: f32, open: f32, speed: f32) {
    use feel::ease;
    const KEEL: Spot = [8., 31., 8.];
    pen.part(Part::GliderBar);
    let rolled = 1.0 - ease(open, 0.0, 0.55);
    if rolled > 0.0 {
        pen.draw.push();
        // it goes up to the keel while it unrolls
        pen.draw
            .translate([0.0, (1.0 - rolled) * (KEEL[1] - 10.5) / 16.0, 0.0]);
        pen.sized(
            [1.0, 0.3 + 0.7 * rolled, 0.3 + 0.7 * rolled],
            [8.0, 10.5, 8.0],
        );
        pen.part(Part::GliderRoll);
        pen.draw.pop();
    }
    if open <= 0.02 {
        return;
    }
    let up = ease(open, 0.0, 0.6);
    for (x, lean) in [(3.0, -12.0), (13.0, 12.0)] {
        pen.draw.push();
        pen.draw.translate([(x - 8.0) / 16.0, 0.0, 0.0]);
        pen.draw.rotate_about(Z, lean, [0.5; 3]);
        pen.sized([1.0, up, 1.0], [8.0; 3]);
        pen.part(Part::GliderStrut);
        pen.draw.pop();
    }
    let spread = ease(open, 0.3, 1.0);
    let keel = KEEL.map(|v| v / 16.0);
    pen.draw.push();
    pen.draw
        .translate([0.0, (up - 1.0) * (KEEL[1] - 10.5) / 16.0, 0.0]);
    pen.part(Part::GliderKeel);
    // the faster, the harder it flaps
    let fast = (speed / 24.0).clamp(0.0, 1.0);
    let flaps = (1.0 + 2.0 * fast) * (time * (9.0 + 20.0 * fast)).sin();
    for (part, side) in [(Part::GliderSail, 1.0), (Part::GliderSailLeft, -1.0)] {
        pen.draw.push();
        pen.draw
            .rotate_about(Z, side * (-10.0 - 74.0 * (1.0 - spread)) + flaps, keel);
        pen.sized([0.12 + 0.88 * spread, 1.0, 1.0], KEEL);
        pen.part(part);
        pen.draw.pop();
    }
    pen.draw.pop();
}

fn render_tool(
    host: &dyn ClientHost,
    e: &mut RenderHandEvent<'_, '_>,
    wing: bool,
    side: f32,
) -> Flow {
    use feel::{Pose, ease};
    let time = (crate::now(host).rem_euclid(3600) as f32 + e.render.partial) * 0.05;
    let (open, bank, speed) = crate::gear::view();
    let scan = client::scan() as f32;
    let work = ease(scan, 0., 5.) * ease(200. - scan, 0., 5.);
    let (pose, grip) = if wing {
        let start = Pose {
            at: [0.42, -0.34, -0.74],
            turn: [-14., 16., 74.],
        };
        let bar = Pose {
            at: [-0.05 * bank, -0.34, -0.66],
            turn: [0., 5. * bank, 17. * bank],
        };
        (start.towards(bar, open), [8., 8., 8.2])
    } else {
        let start = Pose {
            at: [0.36, -0.44, -0.68],
            turn: [-6., 14., 0.],
        };
        let near = Pose {
            at: [0.11, -0.36, -0.60],
            turn: [-4., 6., 0.],
        };
        (start.mix(near, work), [8., 3., 8.2])
    };
    e.draw.push();
    e.draw.scale([side, 1., 1.]);
    let mut pen = Pen { draw: e.draw, grip };
    pen.enter(pose);
    if wing {
        glider(&mut pen, time, open, speed)
    } else {
        pen.part(Part::SonarBody);
        let angle = time * 40. + (200. - scan) * 16.;
        pen.turned(Part::SonarDish, Y, angle, [11., 16., 8.]);
        pen.shining(|pen| {
            for i in 0..client::lamps() {
                pen.draw.push();
                pen.draw.translate([0., i as f32 * 1.05 / 16., 0.]);
                pen.tinted(Part::SonarLamp, 0xff55ffbf);
                pen.draw.pop();
            }
            pen.tinted(Part::SonarBlip, 0xff87ffef);
            if scan > 0. {
                pen.draw.push();
                pen.draw
                    .rotate_about(Z, -angle, [7. / 16., 10. / 16., 9.55 / 16.]);
                pen.tinted(Part::SonarSweep, 0xff57ffbc);
                pen.draw.pop();
            }
        });
    }
    pen.draw.pop();
    pen.draw.pop();
    if crate::perspective() {
        let right = if wing {
            [8. + 5. * open, 8., 8.2]
        } else {
            grip
        };
        arm(
            host,
            e.draw,
            side,
            mirror(place(pose, grip, right), side),
            None,
        );
        if wing && open > 0.02 {
            arm(
                host,
                e.draw,
                -side,
                mirror(
                    place(
                        pose,
                        grip,
                        feel::mix3([-6., -14., 14.], [3., 8., 8.2], open),
                    ),
                    side,
                ),
                None,
            );
        }
    }
    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arm_pose::{ARM_SCALE, Wrist};

    // Project the four shoulder corners of a regular 12-texel arm onto
    // the bottom plane of the hand camera. The grip is at texel 9, the
    // shoulder at -2. Slim arms fit inside the same width.
    fn check_reach(rig: Rig) {
        let slope = (crate::in_hand::HAND_FOV as f32 * 0.5).to_radians().tan();
        for (grip, side) in [(rig.hold.left, -1.), (rig.hold.right, 1.)] {
            let hand = rig.point(grip);
            let [pitch, yaw, roll] = Wrist::new(hand, side).rotation;
            let (sx, cx) = pitch.sin_cos();
            let (sy, cy) = yaw.sin_cos();
            let (sz, cz) = roll.sin_cos();
            for x in [-2.25, 2.25] {
                for z in [-2.25, 2.25] {
                    let (x, z) = (cy * x + sy * z, cy * z - sy * x);
                    let (y, z) = (-11. * cx - sx * z, -11. * sx + cx * z);
                    let y = sz * x + cz * y;
                    let top = hand[1] - slope * hand[2] + (y - slope * z) * ARM_SCALE / 16.;
                    assert!(top < 0., "shoulder visible at grip {hand:?}: {top}");
                }
            }
        }
    }

    #[test]
    fn standard_arms_reach_both_weapons_through_recoil_and_reloading() {
        for gun in [Gun::Musket, Gun::SnowLauncher] {
            for aim in [0., 0.25, 0.5, 0.75, 1.] {
                for frame in 0..=crate::server::delay(gun) * 16 {
                    let mut m = client::gun_moment(gun, Some(frame as f32 / 16.));
                    m.taken = 1.;
                    m.aim = aim;
                    check_reach(Rig::sample(InHands::Gun(gun, m)));
                }
            }
        }
    }

    #[test]
    fn winch_stays_in_reach_through_a_full_turn() {
        for lift in [-13., 0., 13.] {
            for follows in [0., 0.4, 0.8] {
                for pitch in [-60., 0., 70.] {
                    for yaw in [-60., 0., 70.] {
                        for angle in 0..36 {
                            let rope = feel::Rope {
                                taken: 1.,
                                crank: angle as f32 * 10.,
                                load: 1.5,
                                towards: [yaw, pitch],
                                follows,
                                winds: 1.,
                                lift,
                                ..Default::default()
                            };
                            check_reach(Rig::sample(InHands::Hook {
                                chain: false,
                                out: true,
                                rope,
                            }));
                        }
                    }
                }
            }
        }
    }
}
