//! Draws the weapon in the own player's hands, part by part, with their arms on it (`render_hand`), and knows where
//! its mouth is in the world: ropes, smoke and tracers start there.

use std::sync::Mutex;

use crate::Gun;
use crate::arm_pose::{ARM_SCALE, Wrist};
use crate::feel::{self, Hold, Spot};
use mod_api::{BlockEntityDrawContext, ClientHost, EntityRef, Flow, Hand, RenderHandEvent};

use super::client::{self, InHands};
use super::lock;
use crate::carry::{Body, Held, Swap, Sway};
use crate::gear_models::Part;
use crate::in_hand::{Pen, X, Y, Z, arm, axes, in_world, place};
use crate::wing;

type Point = [f64; 3];

/// Seconds that a scan lasts.
const SCANS: f32 = client::SCAN as f32 * 0.05;
/// Seconds the flash at the muzzle lasts.
const FLASH: f32 = 0.055;

/// The mouth of the weapon in view space, as last drawn.
static MOUTH: Mutex<Option<Spot>> = Mutex::new(None);
static THIRD_MOUTH: Mutex<Option<Point>> = Mutex::new(None);

/// What the own player's hands hold and how the body moves them.
#[derive(Default)]
struct View {
    swap: Swap<String>,
    shown: Option<Held<String>>,
    sway: Sway,
}
static VIEW: Mutex<Option<View>> = Mutex::new(None);

/// What the body does to a tool of this weight, for either camera. The right hand is the main one.
pub fn body(host: &dyn ClientHost, now: f64, weight: f32) -> Body {
    let mut view = lock(&VIEW);
    let sway = &mut view.get_or_insert_default().sway;
    sway.step(host, now);
    sway.body(weight)
}
fn weight(item: &str) -> f32 {
    match item {
        "musket" => 1.1,
        "hand_sonar" | "glider" => 0.8,
        _ => 1.0,
    }
}
fn drawn(item: &str) -> bool {
    client::both_hands(item) || matches!(item, "glider" | "hand_sonar")
}

pub fn set_third_mouth(rig: &Rig, side: f32, body_yaw: f32) {
    let [x, y, z] = mirror(rig.point(rig.mouth), side).map(f64::from);
    let (sin, cos) = f64::from(body_yaw).to_radians().sin_cos();
    *lock(&THIRD_MOUTH) = Some([-cos * x + sin * z, y, -sin * x - cos * z]);
}

pub fn reset() {
    lock(&MOUTH).take();
    lock(&THIRD_MOUTH).take();
    lock(&VIEW).take();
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
    /// Lower, if a leap or a kick has lifted it so far that an arm would end in the picture.
    fn tucked(mut self) -> Self {
        for _ in 0..3 {
            let over = [(self.hold.left, -1.), (self.hold.right, 1.)]
                .map(|(grip, side)| shoulder(self.point(grip), side, ARM));
            self.hold.gun.at[1] -= over[0].max(over[1]).max(0.);
        }
        self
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
/// From the grip to the other end of an arm, in texels.
const ARM: f32 = 11.;
/// How far the end of an arm of this length is inside the picture, over its lower edge, when the hand is here. The four
/// corners of a regular arm are projected onto the plane of that edge. Slim arms fit inside the same width.
fn shoulder(hand: Spot, side: f32, long: f32) -> f32 {
    let slope = (crate::in_hand::HAND_FOV as f32 * 0.5).to_radians().tan();
    let [pitch, yaw, roll] = Wrist::new(hand, side).rotation;
    let (sx, cx) = pitch.sin_cos();
    let (sy, cy) = yaw.sin_cos();
    let (sz, cz) = roll.sin_cos();
    let mut inside = f32::MIN;
    for x in [-2.25, 2.25] {
        for z in [-2.25, 2.25] {
            let (x, z) = (cy * x + sy * z, cy * z - sy * x);
            let (y, z) = (-long * cx - sx * z, -long * sx + cx * z);
            let [y, z] = [sz * x + cz * y, z].map(|v| v * ARM_SCALE / 16.);
            inside = inside.max(hand[1] + y - slope * (hand[2] + z));
        }
    }
    inside
}
fn mirror([x, y, z]: Spot, side: f32) -> Spot {
    [side * x, y, z]
}
pub fn render(host: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
    // Eating from the off hand takes priority over an idle two-handed tool.
    if host.local_item_use().is_some_and(|u| u.hand == Hand::Off) {
        return Flow::Continue;
    }
    let partial = e.render.partial;
    // A deployed glider occupies both hands regardless of the selected slot.
    if crate::gear::view(partial).open > 0.01 {
        if e.render.hand == Hand::Off {
            return Flow::Cancel;
        }
        let side = if crate::arm_pose::right(host, Hand::Main) {
            1.
        } else {
            -1.
        };
        let body = body(host, client::clock(partial), weight("glider"));
        return render_glider(host, e, (20., 0.), body, side);
    }
    if e.render.hand == Hand::Off {
        let view = lock(&VIEW);
        let shown = view.as_ref().and_then(|v| v.shown.as_ref());
        let taken = shown.is_some_and(|held| {
            client::both_hands(&held.what)
                || held.what == "glider" && crate::gear::view(partial).open > 0.
        });
        return if taken { Flow::Cancel } else { Flow::Continue };
    }
    let now = client::clock(partial);
    let next = client::held(host).filter(|item| drawn(item));
    let shown = e.render.stack.map(|s| s.item().id(host).to_string());
    let shown = shown
        .as_deref()
        .and_then(|id| id.strip_prefix("toysandgadgets:"));
    let held = {
        let mut view = lock(&VIEW);
        let view = view.get_or_insert_default();
        let ready = next.is_some() && next.as_deref() == shown;
        view.shown = view.swap.step(now, next, ready, crate::perspective());
        view.shown.clone()
    };
    let side = if crate::arm_pose::right(host, Hand::Main) {
        1.
    } else {
        -1.
    };
    let Some(held) = held else {
        lock(&MOUTH).take();
        // The game still shows what has already left the hand.
        let late = !crate::perspective() && shown.is_some_and(drawn);
        return if late { Flow::Cancel } else { Flow::Continue };
    };
    let item = held.what.as_str();
    let mut body = body(host, now, weight(item));
    if side < 0. {
        body = body.mirrored();
    }
    if !client::both_hands(item) {
        lock(&MOUTH).take();
        return if item == "glider" {
            render_glider(host, e, (held.taken, held.gone), body, side)
        } else {
            render_sonar(host, e, &held, body, side)
        };
    }
    let Some(mut motion) = client::in_hands(item, partial) else {
        return Flow::Continue;
    };
    match &mut motion {
        InHands::Gun(_, m) => {
            (m.taken, m.gone, m.body) = (held.taken * 0.05, held.gone, body);
        }
        InHands::Hook { rope, .. } => {
            (rope.taken, rope.gone, rope.body) = (held.taken * 0.05, held.gone, body);
            rope.towards = towards(host).unwrap_or_default();
            rope.towards[0] *= side;
        }
    }
    let mut rig = Rig::sample(motion);
    if crate::perspective() {
        rig = rig.tucked();
    }
    let d = &mut *e.draw;
    d.push();
    d.scale([side, 1., 1.]);
    rig.draw(d);
    d.pop();
    let view = |p| mirror(rig.point(p), side);
    if crate::perspective() {
        let hold = rig.hold;
        arm(host, d, side, view(hold.right), None, false);
        let wall = match rig.motion {
            InHands::Gun(Gun::Musket, m) if m.load.is_some() && hold.left[2] < -10. => {
                let normal = mirror(hold.gun.way([-1., 0., 0.]), side);
                Some((view([8., hold.left[1], hold.left[2]]), normal, 0.015))
            }
            _ => None,
        };
        arm(host, d, -side, view(hold.left), wall, false);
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
/// Held like a stick, or spread over the head with a handle in each hand. The canopy keeps upright: it is above the
/// player and not in front of them, so that they see it when they look up.
fn render_glider(
    host: &dyn ClientHost,
    e: &mut RenderHandEvent<'_, '_>,
    (taken, gone): (f32, f32),
    body: Body,
    side: f32,
) -> Flow {
    use feel::{Pose, cross, ease, mix3};
    let partial = e.render.partial;
    let time = (crate::now(host).rem_euclid(3600) as f32 + partial) * 0.05;
    let flight = crate::gear::view(partial);
    let (open, bank) = (flight.open, flight.bank);
    let mut start = Pose {
        at: [0.42, -0.34, -0.74],
        turn: [-14., 16., 74.],
    }
    .plus(feel::swayed(body))
    .plus(feel::handled(taken * 0.05, gone));
    start.at[1] += 0.003 * (time * 1.7).sin();

    let pitch = e.render.interpolated_pitch;
    let (sin, cos) = pitch.to_radians().sin_cos();
    let seen = |[x, y, z]: Spot| [x, y * cos - z * sin, y * sin + z * cos];
    let upright = |[x, y, z]: Spot| [x, y * cos + z * sin, z * cos - y * sin];
    const SIZE: f32 = 0.86;
    let top = Pose {
        // it leans into the turn, and swings after the body
        at: [
            -0.24 * bank - 1.5 * side * body.at[0],
            1.03 + 0.05 * wing::caught(flight.aloft),
            0.,
        ],
        turn: [
            9. * flight.flare - 4. * wing::fast(flight.speed),
            0.,
            14. * bank,
        ],
    };
    // The arms are longer than the way to the handles, so that they take up what the canopy does.
    let calm = body.calmed(0.5).at;
    let grips = [1., -1.].map(|right: f32| {
        let mut to = wing::hand_in_view(&flight, right, pitch, time);
        to[0] += side * calm[0];
        to[1] += calm[1];
        if right == side {
            let from = mirror(start.at, side);
            mix3(from, to, wing::raised(open))
        } else {
            mix3([right * 0.55, -1., -0.45], to, ease(open, 0.08, 0.5))
        }
    });

    if open < 0.6 {
        e.draw.push();
        e.draw.scale([side, 1., 1.]);
        let (along, up) = (seen([0., 0., -1.]), seen([0., 1., 0.]));
        debug_assert!(feel::dot(cross(along, up), [1., 0., 0.]) > 0.9);
        let ridge = Pose::of(seen(top.at), along, up);
        let mut pen = Pen {
            draw: &mut *e.draw,
            grip: [8.; 3],
        };
        wing::bundle(&mut pen, [start, ridge], [feel::SCALE, SIZE], open);
        e.draw.pop();
    }
    e.draw.push();
    e.draw.rotate_about(X, pitch, [0.; 3]);
    let wing = wing::Wing {
        top,
        size: SIZE,
        flight,
        time,
        across: 65.,
    };
    let mut pen = Pen {
        draw: &mut *e.draw,
        grip: [8.; 3],
    };
    wing.draw(&mut pen, grips.map(upright), ARM_SCALE);
    e.draw.pop();
    if crate::perspective() {
        for (right, grip) in [1., -1.].into_iter().zip(grips) {
            if right == side || open > 0.05 {
                arm(host, e.draw, right, grip, None, true);
            }
        }
    }
    Flow::Cancel
}

fn render_sonar(
    host: &dyn ClientHost,
    e: &mut RenderHandEvent<'_, '_>,
    held: &Held<String>,
    body: Body,
    side: f32,
) -> Flow {
    use feel::{Pose, ease, jolt};
    let partial = e.render.partial;
    let time = (crate::now(host).rem_euclid(3600) as f32 + partial) * 0.05;
    let scan = client::scanned(partial);
    let start = Pose {
        at: [0.36, -0.44, -0.68],
        turn: [-6., 14., 0.],
    };
    let near = Pose {
        at: [0.12, -0.35, -0.60],
        turn: [-2., 5., 0.],
    };
    let work = scan.map_or(0., |t| ease(t, 0.12, 0.5) * ease(SCANS - t, 0., 0.4));
    // The other hand hits the switch.
    let tap = scan.map_or(0., |t| ease(t, 0., 0.14) * (1. - ease(t, 0.22, 0.5)));
    let hit = scan.map_or(0., |t| jolt(t - 0.13, 0.02, 0.07));
    let mut pose = start.mix(near, work);
    pose.at[0] += 0.014 * hit;
    pose.turn[1] -= 4. * hit;
    pose.turn[2] -= 3. * hit;
    let mut pose = pose
        .plus(feel::swayed(body))
        .plus(feel::handled(held.taken * 0.05, held.gone));
    pose.at[1] += 0.003 * (time * 1.7).sin();
    let grip = [8., 3., 8.2];
    let scan = scan.map_or(0., |t| t * 20.);
    e.draw.push();
    e.draw.scale([side, 1., 1.]);
    let mut pen = Pen { draw: e.draw, grip };
    pen.enter(pose);
    pen.part(Part::SonarBody);
    let angle = time * 40. + scan * 16.;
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
    pen.draw.pop();
    pen.draw.pop();
    if crate::perspective() {
        arm(host, e.draw, side, mirror(pose.at, side), None, false);
        if tap > 0.01 {
            let other = feel::mix3([-6., -14., 14.], [1.4, 9., 9.], tap);
            let at = mirror(place(pose, grip, other), side);
            arm(host, e.draw, -side, at, None, false);
        }
    }
    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_reach(rig: Rig) {
        let rig = rig.tucked();
        for (grip, side) in [(rig.hold.left, -1.), (rig.hold.right, 1.)] {
            let hand = rig.point(grip);
            let low = shoulder(hand, side, ARM);
            assert!(low < 0.002, "shoulder visible at grip {hand:?}: {low}");
        }
    }
    /// The furthest that steps, leaps and turns of the view move a tool.
    fn bodies() -> impl Iterator<Item = Body> {
        [-1., 0., 1.].into_iter().flat_map(|x| {
            [-1., 0., 1.].into_iter().flat_map(move |y| {
                [0., 1.].map(|run| Body {
                    run,
                    at: [0.04 * x, 0.04 * y, 0.02 * y],
                    turn: [8. * y, 7. * x, 6. * x],
                })
            })
        })
    }

    #[test]
    fn the_arms_on_the_glider_come_from_below_the_picture() {
        for pitch in [-90., -40., 0., 40., 90.] {
            for bank in [-1., 0., 1.] {
                for flare in [0., 1.] {
                    let flight = crate::gear::Flight {
                        open: 1.,
                        bank,
                        speed: 24.,
                        flare,
                        aloft: 5.,
                    };
                    for side in [-1., 1.] {
                        let hand = wing::hand_in_view(&flight, side, pitch, 0.);
                        let low = shoulder(hand, side, ARM + crate::in_hand::SLEEVE);
                        assert!(low < 0., "{hand:?}: {low}");
                    }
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
                    for body in bodies() {
                        m.body = body;
                        check_reach(Rig::sample(InHands::Gun(gun, m)));
                    }
                }
            }
        }
    }

    #[test]
    fn winch_stays_in_reach_through_a_full_turn() {
        for body in bodies() {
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
                                body,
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
