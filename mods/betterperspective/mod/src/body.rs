//! Third person: the whole body of every player. The legs walk, the chest
//! turns, and the arms reach for what the clips of the first person say.
//!
//! Space is the player model's: texels, y down, the front towards -z and the
//! right arm at -x.
use crate::actor::{self, Actor, SELF, Using};
use crate::camera;
use crate::clips::Pose;
use crate::kind;
use crate::math::*;
use mod_api::*;
use std::f32::consts::PI;

const WAIST: V3 = [0., 12., 0.];
/// From the shoulder to the elbow and on to the middle of the fist.
const UPPER: f32 = 4.;
const FORE: f32 = 5.;
/// How the game counts steps.
const PACE: f32 = 0.6662;

/// What a body carries over from one frame to the next.
#[derive(Default)]
pub struct Gait {
    at: f64,
    run: f32,
    sneak: f32,
    air: f32,
    climb: f32,
    /// How far the vertical speed bends the body: up is positive.
    rise: f32,
    height: Option<f64>,
    climbed: f32,
    /// For how long it has been neither rising nor falling.
    level: f32,
    /// How far the head turns from where the game has it, to follow the camera.
    look: [f32; 2],
    land: Spring,
    fell: f32,
    grounded: bool,
    /// How much the arms belong to a clip, the right one first.
    arms: [f32; 2],
    twist: f32,
    /// What the game says about the arms, and when it said so.
    told: f64,
    poses: [Option<ArmPose>; 2],
}

fn follow(value: &mut f32, target: f32, rate: f32, ticks: f32) {
    *value += (target - *value) * (1. - (-rate * ticks).exp());
}

/// A limb: how its upper half turns, and the hinge in its middle.
#[derive(Clone, Copy)]
struct Limb {
    turn: Turn,
    hinge: Turn,
}
impl Limb {
    /// Bends as a knee does for a positive angle and as an elbow for a negative one.
    fn new(turn: V3, bend: f32) -> Self {
        Self {
            turn: Turn::part(turn),
            hinge: Turn::about(X, bend),
        }
    }
    fn mix(&self, to: &Self, t: f32) -> Self {
        Self {
            turn: self.turn.mix(to.turn, t),
            hinge: self.hinge.mix(to.hinge, t),
        }
    }
    /// Where its end is, seen from where it starts.
    fn end(&self, upper: f32, lower: f32) -> V3 {
        let low = add([0., upper, 0.], times(self.hinge.apply(Y), lower));
        self.turn.apply(low)
    }
}

/// Bends an arm until the fist is as near to `to` as it gets, and turns the
/// forearm until a tool in the fist points along `tip`.
fn reach(side: f32, to: V3, tip: V3) -> Limb {
    let elbow = [side * 1.6, 3.4, 1.2];
    let way = unit(sub(to, elbow), [0., 0., -1.]);
    // A tool stands across the forearm, with the elbow high if need be. The
    // wrist gives way a little.
    let square = unit(across(add(way, [0., 0., -0.6]), tip), way);
    let fore = unit(mix(way, square, 0.65), way);
    let upper = unit(sub(to, times(fore, FORE)), Y);
    let back = times(unit(across(tip, fore), unit(across(Y, fore), Z)), -1.);
    let whole = Turn::onto(cross(fore, back), fore, back);
    let hinge = Turn::between(whole.back().apply(upper), Y);
    Limb {
        turn: whole.then(hinge.back()),
        hinge,
    }
}

/// A point of the first-person view, in reach of the model's arms.
fn seen(p: V3, pitch: f32) -> V3 {
    let p = [-p[0] * 11.5, 1.5 - p[1] * 13., p[2] * 9.];
    let chest = [0., 3., 0.];
    let tilt = Turn::about(X, pitch * 0.55);
    add(chest, tilt.apply(sub(p, chest)))
}
fn seen_way(v: V3, pitch: f32) -> V3 {
    Turn::about(X, pitch * 0.55).apply([-v[0], -v[1], v[2]])
}

/// Close to the eye a raised tool stays in the picture. Seen from outside the
/// arm takes it further up and back.
fn broad(pose: &Pose) -> Pose {
    let part = ease(pose.at[1], -0.47, -0.39) * ease(pose.at[2], -1.04, -0.90);
    let mut p = *pose;
    p.at = add(p.at, times([0.05, 0.15, 0.28], part));
    let tip = add(p.tip, [0., 0., 0.65 * part * p.tip[1].max(0.)]);
    p.tip = unit(tip, Y);
    p.edge = unit(across(p.edge, p.tip), Z);
    p
}

/// One leg in the walk. `phase` is zero when it is furthest back.
fn step(phase: f32, speed: f32, run: f32) -> Limb {
    let lift = (phase + 0.35).sin().max(0.);
    let knee = speed * (0.14 + lift * lerp(0.85, 1.65, run));
    let swing = phase.cos() * lerp(0.62, 0.95, run) - 0.10;
    Limb::new([speed * swing - 0.38 * knee, 0., 0.], knee)
}

/// How far the hips come down so that the lower foot stands on the ground.
fn sink(legs: &[Limb; 2]) -> f32 {
    let foot = |l: &Limb| l.end(6., 6.)[1];
    12. - foot(&legs[0]).max(foot(&legs[1]))
}

fn place(pose: &mut PlayerBodyPose, part: HumanoidPart, at: V3, limb: &Limb) {
    let Some(mut p) = pose.get(part) else { return };
    [p.x, p.y, p.z] = at;
    [p.x_rot, p.y_rot, p.z_rot] = limb.turn.angles();
    let _ = pose.set(part, p);
    let (axis, angle) = limb.hinge.axis();
    let (axis, angle) = if axis[0] < 0. {
        (times(axis, -1.), -angle)
    } else {
        (axis, angle)
    };
    let _ = pose.set_bend(part, (-axis[2]).atan2(axis[0]), angle);
}

/// Remembers what the game says about a player's arms and the item in use.
pub fn told(host: &dyn ClientHost, e: &GetArmPoseEvent<'_>) {
    let id = whose(host, e.entity_id);
    let h = e.humanoid;
    actor::with(id, |a| {
        a.gait.told = actor::now(0.);
        a.gait.poses = [Some(h.main_arm_pose), Some(h.off_arm_pose)];
        if id != SELF {
            let using = h.use_hand.map(|hand| Using {
                hand,
                animation: h.use_animation,
                ticks: h.ticks_using_item as f32,
                total: 25.,
            });
            a.using(actor::now(0.), using);
        }
    });
}
fn whose(host: &dyn ClientHost, id: u32) -> u32 {
    let own = host.local_player().map(|p| p.entity().id());
    if own == Some(id) { SELF } else { id }
}

/// Arms that the game holds in a way of their own: aiming, blocking and the like.
fn special(pose: Option<ArmPose>) -> bool {
    !matches!(pose, None | Some(ArmPose::Empty | ArmPose::Item))
}

const PARTS: [HumanoidPart; 6] = [
    HumanoidPart::Head,
    HumanoidPart::Body,
    HumanoidPart::RightArm,
    HumanoidPart::LeftArm,
    HumanoidPart::RightLeg,
    HumanoidPart::LeftLeg,
];

pub fn pose(host: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    if !host.setting_bool("body").unwrap_or(true) || e.player.death_time > 0 {
        return;
    }
    let id = if e.who.local { SELF } else { e.player.id };
    let now = actor::now(e.player.partial);
    let entity = e.player_ref.entity();
    let stacks = if e.who.local {
        [Hand::Main, Hand::Off].map(|h| host.local_held_stack(h))
    } else {
        host.client_living_snapshot(entity)
            .and_then(|s| s.equipment)
            .map_or([None, None], |[main, off, ..]| [main, off])
    };
    let left = entity.main_arm(host) == Some(MainHand::Left);
    actor::with(id, |a| {
        for (hand, stack) in [Hand::Main, Hand::Off].into_iter().zip(&stacks) {
            a.show(now, hand, kind::held(host, stack.as_ref()));
        }
        if e.who.local {
            a.using(now, crate::hands::using(host, e.player.partial));
        }
        let Some(vanilla) = parts(e.pose) else { return };
        a.follow_swing(now, e.who.local, vanilla[1].y_rot);
        let sprints = entity.is_sprinting(host);
        let climbs = e.who.local
            && host
                .living(entity)
                .is_some_and(|l| l.is_climbing(host) == Some(true));
        let height = entity.position_at(host, e.player.partial);
        let moves = Moves {
            phase: e.player.walk_position * PACE,
            speed: e.player.walk_speed.min(1.),
            sprints: sprints.unwrap_or(e.player.walk_speed > 0.95),
            grounded: if e.who.local {
                host.local_is_on_ground()
            } else {
                e.player.on_ground
            },
            climbs,
            height: height.map(|[_, y, _]| y),
            age: e.player.age,
            pitch: e.player.pitch.to_radians(),
            gaze: if e.who.local {
                camera::gaze(e.player.body_yaw)
            } else {
                None
            },
            left,
        };
        act(a, now, &moves, vanilla, e.pose);
    });
}

/// The parts as the game posed them, or none when another mod or an emote
/// has the body.
fn parts(pose: &PlayerBodyPose) -> Option<[PartPose; 6]> {
    if PARTS.iter().any(|p| pose.is_set(*p)) || pose.root().is_some() {
        return None;
    }
    let mut all = [PartPose::ZERO; 6];
    for (slot, part) in all.iter_mut().zip(PARTS) {
        *slot = pose.vanilla(part)?;
    }
    Some(all)
}

struct Moves {
    phase: f32,
    speed: f32,
    sprints: bool,
    grounded: bool,
    climbs: bool,
    height: Option<f64>,
    age: f32,
    pitch: f32,
    /// Where the camera looks, from the body, in degrees.
    gaze: Option<[f32; 2]>,
    left: bool,
}
impl Moves {
    /// Whether the game walks these legs. It doesn't when the player swims,
    /// glides, sleeps or dances.
    fn walks(&self, [right, left]: [&PartPose; 2]) -> bool {
        let as_walked = |leg: &PartPose, phase: f32| {
            (leg.x_rot - phase.cos() * 1.4 * self.speed).abs() < 0.02
                && leg.y_rot.abs() < 0.02
                && leg.z_rot.abs() < 0.02
        };
        as_walked(right, self.phase) && as_walked(left, self.phase + PI)
    }
    /// Whether these are the legs of a rider.
    fn sits(&self, legs: [&PartPose; 2]) -> bool {
        legs.iter().all(|leg| (leg.x_rot + PI * 0.45).abs() < 0.02)
    }
}

impl Gait {
    fn step(&mut self, now: f64, m: &Moves, sneaks: bool, active: [bool; 2], gaze: [f32; 2]) {
        let ticks = (now - self.at) as f32;
        if ticks <= 0. {
            return;
        }
        if ticks > 10. {
            *self = Self {
                grounded: m.grounded,
                told: self.told,
                poses: self.poses,
                ..Self::default()
            };
        }
        self.at = now;
        let ticks = ticks.min(3.);
        let climbed = match (self.height, m.height) {
            (Some(was), Some(is)) => ((is - was) as f32 / ticks).clamp(-2., 2.),
            _ => 0.,
        };
        self.height = m.height;
        self.level = if climbed.abs() < 0.01 {
            self.level + ticks
        } else {
            0.
        };
        // The game doesn't always know it of others.
        let grounded = m.grounded || self.level > 2.;
        let runs = m.sprints && m.speed > 0.6;
        follow(&mut self.run, f32::from(runs), 0.3, ticks);
        follow(&mut self.sneak, f32::from(sneaks), 0.55, ticks);
        follow(&mut self.climb, f32::from(m.climbs), 0.4, ticks);
        let air = !grounded && !m.climbs;
        follow(&mut self.air, f32::from(air), 0.5, ticks);
        follow(&mut self.rise, climbed, 0.6, ticks);
        for (look, gaze) in self.look.iter_mut().zip(gaze) {
            follow(look, gaze, 0.35, ticks);
        }
        self.climbed += climbed * 2.6 * ticks;
        if grounded && !self.grounded {
            self.land.speed += (self.fell * 0.55).min(0.55);
        }
        self.grounded = grounded;
        self.fell = if grounded { 0. } else { (-self.rise).max(0.) };
        self.land.step(0., 0.30, 0.75, ticks);
        for (weight, active) in self.arms.iter_mut().zip(active) {
            follow(
                weight,
                f32::from(active),
                if active { 0.9 } else { 0.35 },
                ticks,
            );
        }
    }
}

impl Actor {
    /// Watches the twist that a swing gives the body, for swings no click explains.
    fn follow_swing(&mut self, now: f64, local: bool, twist: f32) {
        let was = std::mem::replace(&mut self.gait.twist, twist);
        let starts = was <= 0.005 && twist > 0.005;
        if local {
            if starts && self.unanswered(now) {
                self.reach(now, Hand::Main);
            }
        } else if starts {
            let falls = !self.gait.grounded && self.gait.rise < -0.1;
            self.guess(now, self.gait.run > 0.5, falls);
        } else {
            self.idle(now);
        }
    }
}

fn act(a: &mut Actor, now: f64, m: &Moves, vanilla: [PartPose; 6], pose: &mut PlayerBodyPose) {
    let [head, body, right_arm, left_arm, right_leg, left_leg] = vanilla;
    let sits = m.sits([&right_leg, &left_leg]);
    if !sits && !m.walks([&right_leg, &left_leg]) {
        a.gait.at = 0.;
        return;
    }
    let active = [Hand::Main, Hand::Off].map(|h| a.moves(h));
    let gaze = m.gaze.map_or([0.; 2], |[yaw, pitch]| {
        [
            yaw.to_radians() - head.y_rot,
            pitch.to_radians() - head.x_rot,
        ]
    });
    a.gait.step(now, m, body.x_rot > 0.3, active, gaze);
    let mut clips = [Hand::Main, Hand::Off].map(|h| a.pose(now, h));
    let rest = a.held(Hand::Main).map_or(clips[0], |h| h.rest);
    let holds = [Hand::Main, Hand::Off].map(|h| a.kind(h) != kind::Kind::Empty);
    let using = a.in_use();
    if using.is_none() {
        clips[0] = broad(&clips[0]);
    }
    let g = &a.gait;
    // The main hand's side: 1 is the right, as in the clips.
    let hand = if m.left { -1. } else { 1. };
    let told = if now - g.told < 2. {
        g.poses
    } else {
        [None; 2]
    };

    let air = if sits { 0. } else { g.air };
    let (s, run) = if sits {
        (0., 0.)
    } else {
        (m.speed * (1. - air) * (1. - g.climb), g.run)
    };
    let still = 1. - s;
    let (sin, cos) = m.phase.sin_cos();
    let breath = (m.age * 0.067).sin();
    let deed = g.arms[0];
    let lunge = clips[0].lunge * deed;
    let land = g.land.at.clamp(0., 1.);
    let up = (g.rise * 2.2).clamp(-1., 1.) * air;

    // The legs, the right one first.
    let mut legs = [m.phase, m.phase + PI].map(|p| step(p, s, run));
    for (i, leg) in legs.iter_mut().enumerate() {
        let side = if i == 0 { 1. } else { -1. };
        let front = f32::from(side != hand);
        let rung = (g.climbed + if i == 0 { 0. } else { PI }).sin();
        let mut thigh = -0.72 * g.sneak * (1. - 0.3 * s) - 0.60 * land;
        let mut knee = 1.30 * g.sneak * (1. - 0.3 * s) + 1.15 * land;
        // A step into the blow, with the other leg behind.
        let planted = lunge * still * (1. - air);
        thigh += planted * (0.30 - 0.86 * front);
        knee += planted * (0.22 + 0.34 * front);
        // One knee comes up in a leap, both hang in a fall.
        thigh += air * (-0.12 - 0.75 * up.max(0.) * front + 0.25 * up.max(0.) * (1. - front));
        knee += air * (0.35 + 0.80 * up.max(0.) * front + 0.12 * side);
        thigh += g.climb * (-0.55 - 0.45 * rung);
        knee += g.climb * (0.95 + 0.55 * rung);
        let extra = Limb::new([thigh, 0., side * (0.03 + 0.05 * air)], knee);
        *leg = Limb {
            turn: leg.turn.then(extra.turn),
            hinge: leg.hinge.then(extra.hinge),
        };
    }
    // A runner is in the air between two steps.
    let down =
        sink(&legs) * (1. - air) * (1. - 0.45 * run * s) + 0.6 * s * run * (2. * m.phase).cos();

    // The chest leans, breathes and turns with the arms.
    let away = (rest.at[0] - clips[0].at[0]) * hand;
    let raised = (clips[0].at[1] + 0.15).max(0.);
    let lean =
        0.05 * s + 0.20 * s * run + 0.44 * g.sneak + 0.28 * land + 0.012 * breath + 0.24 * lunge
            - 0.45 * raised * deed
            - 0.10 * up * air
            + 0.10 * g.climb;
    let turn = -0.15 * s * cos * (1. + 0.4 * run) - (0.62 * away).clamp(-0.6, 0.6) * deed;
    let chest = Turn::part([lean, turn, 0.03 * s * sin]);
    let carried = |p: V3| add(WAIST, chest.apply(sub(p, WAIST)));

    if !sits {
        let mut shift = PartPose::ZERO;
        shift.y = down;
        shift.z = 1.6 * g.sneak - 1.2 * lunge * still;
        let _ = pose.set_root(shift);
        for (leg, part, x) in [
            (&legs[0], HumanoidPart::RightLeg, -1.9),
            (&legs[1], HumanoidPart::LeftLeg, 1.9),
        ] {
            place(pose, part, [x, 12., 0.], leg);
        }
    }

    let mut part = body;
    [part.x, part.y, part.z] = carried(ZERO);
    [part.x_rot, part.y_rot, part.z_rot] = chest.angles();
    let _ = pose.set(HumanoidPart::Body, part);
    let mut part = head;
    [part.x, part.y, part.z] = carried(ZERO);
    part.y_rot += g.look[0];
    part.x_rot += g.look[1];
    let _ = pose.set(HumanoidPart::Head, part);

    // The arms. The one across from a leg goes forward with it.
    let mut fist = None;
    for (own, part, game) in [
        (hand, 0, if m.left { left_arm } else { right_arm }),
        (-hand, 1, if m.left { right_arm } else { left_arm }),
    ] {
        // 1 is the player's right side, which is -x in the model.
        let shoulder = carried([-own * 5., 2., 0.]);
        let name = if own > 0. {
            HumanoidPart::RightArm
        } else {
            HumanoidPart::LeftArm
        };
        let ahead = own * cos;
        let mut arm = Limb::new(
            [
                -ahead * s * lerp(0.52, 0.92, run) - 0.10 * s * run + 0.02 * breath,
                0.10 * own * s * run * ahead,
                own * (0.05 + 0.02 * breath + 0.10 * s * run),
            ],
            -0.12 - s * lerp(0.26 + 0.16 * ahead, 1.25 + 0.25 * ahead, run) - 0.35 * g.sneak,
        );
        if holds[part] || sits {
            // What it carries stays level in front, as do reins.
            let carry = Limb::new(
                [-0.16 - 0.25 * ahead * s, 0., own * 0.06],
                -0.55 - 0.45 * s * run,
            );
            arm = arm.mix(&carry, 0.75);
        }
        let float = Limb::new([-0.30 - 0.5 * up, 0., own * (0.45 - 0.35 * up)], -0.55);
        arm = arm.mix(&float, 0.8 * air);
        let rung = (g.climbed + if own > 0. { PI } else { 0. }).sin();
        let climb = Limb::new([-2.05 - 0.45 * rung, 0., own * 0.10], -0.55 + 0.45 * rung);
        arm = arm.mix(&climb, g.climb);
        arm.turn = Turn::NONE.mix(chest, 0.6).then(arm.turn);

        let both = told[0].is_some_and(ArmPose::two_handed);
        if special(told[part]) || (part == 1 && both) {
            let aim = [game.x_rot, game.y_rot, game.z_rot];
            arm = Limb::new(aim, 0.);
            if part == 1 && matches!(told[0], Some(ArmPose::Bow)) {
                // The string hand draws back along the arrow.
                let main = carried([-hand * 5., 2., 0.]);
                let bow = if m.left { left_arm } else { right_arm };
                let along = Turn::part([bow.x_rot, bow.y_rot, bow.z_rot]).apply(Y);
                let pull = using.map_or(0., |u| (u.ticks / 20.).min(1.));
                let string = add(main, times(along, 8. - 5.5 * pull));
                arm = reach(-own, sub(string, shoulder), [0., 0., -1.]);
            }
        } else if part == 0 && deed > 0.01 {
            let clip = sided(&clips[0], hand);
            let to = sub(seen(clip.at, m.pitch), shoulder);
            let blow = reach(-own, to, seen_way(clip.tip, m.pitch));
            arm = arm.mix(&blow, deed);
        } else if part == 1 {
            let clip = sided(&clips[1], -hand);
            if g.arms[1] > 0.01 {
                let to = sub(seen(clip.at, m.pitch), shoulder);
                let blow = reach(-own, to, seen_way(clip.tip, m.pitch));
                arm = arm.mix(&blow, g.arms[1]);
            } else if deed > 0.01 && !holds[1] {
                let clip = sided(&clips[0], hand);
                let near = ease(clip.off[1], -1., -0.62).max(clip.both);
                let handle = fist.unwrap_or(ZERO);
                let to = mix(seen(clip.off, m.pitch), handle, clip.both);
                let tip = seen_way(mix(Y, clip.tip, clip.both), m.pitch);
                let blow = reach(-own, sub(to, shoulder), unit(tip, Y));
                arm = arm.mix(&blow, deed * near);
            }
        }
        if part == 0 {
            // The lower end of the handle, for the other hand.
            let grip = add(shoulder, arm.end(UPPER, FORE));
            let clip = sided(&clips[0], hand);
            fist = Some(sub(grip, times(seen_way(clip.tip, m.pitch), 3.)));
        }
        place(pose, name, shoulder, &arm);
    }
}

fn sided(pose: &Pose, side: f32) -> Pose {
    if side < 0. { pose.mirrored() } else { *pose }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clips;

    fn standing(phase: f32, speed: f32) -> PlayerBodyPose {
        let at = |x: f32, y: f32, x_rot: f32| [x, y, 0., x_rot, 0., 0., 1., 1., 1.];
        let rest = [
            at(0., 0., 0.),
            at(0., 0., 0.),
            at(-5., 2., 0.),
            at(5., 2., 0.),
            at(-1.9, 12., 0.),
            at(1.9, 12., 0.),
        ];
        let mut now = rest;
        now[4][3] = phase.cos() * 1.4 * speed;
        now[5][3] = (phase + PI).cos() * 1.4 * speed;
        PlayerBodyPose::from_model(rest, now)
    }
    fn walking(phase: f32, speed: f32, sprints: bool) -> Moves {
        Moves {
            phase,
            speed,
            sprints,
            grounded: true,
            climbs: false,
            height: Some(0.),
            age: 0.,
            pitch: 0.,
            gaze: None,
            left: false,
        }
    }
    /// The lowest point of each foot, with the whole model's shift.
    fn feet(pose: &PlayerBodyPose) -> [f32; 2] {
        [HumanoidPart::RightLeg, HumanoidPart::LeftLeg].map(|part| {
            let p = pose.get(part).unwrap();
            let (axis, angle) = pose.bend(part).unwrap();
            let limb = Limb {
                turn: Turn::part([p.x_rot, p.y_rot, p.z_rot]),
                hinge: Turn::about([axis.cos(), 0., -axis.sin()], angle),
            };
            p.y + limb.end(6., 6.)[1] + pose.root().unwrap().y
        })
    }

    #[test]
    fn a_foot_stays_on_the_ground_at_any_pace() {
        for (speed, sprints) in [(0., false), (0.5, false), (0.86, false), (1., true)] {
            let mut a = Actor::default();
            for i in 0..80 {
                let phase = i as f32 * 0.17;
                let mut pose = standing(phase, speed);
                let all = parts(&pose).unwrap();
                act(
                    &mut a,
                    100. + f64::from(i),
                    &walking(phase, speed, sprints),
                    all,
                    &mut pose,
                );
                let low = feet(&pose).into_iter().fold(f32::MIN, f32::max);
                let hop = if sprints { 3. } else { 0.8 };
                assert!(low < 24.8 && low > 24. - hop, "{speed} at {i}: {low}");
            }
        }
    }
    #[test]
    fn an_arm_reaches_what_is_near_and_points_the_tool() {
        for side in [1., -1.] {
            for to in [[0., 2., -7.], [side * 3., -4., -5.], [side * -3., 5., -5.]] {
                let tip = unit([0.2, -0.7, -0.6], Y);
                let arm = reach(side, to, tip);
                assert!(length(sub(arm.end(UPPER, FORE), to)) < 3.2, "{to:?}");
                let shown = arm.turn.then(arm.hinge).apply([0., 0., -1.]);
                assert!(dot(shown, tip) > 0.6, "{shown:?}");
                // The hinge turns about a level axis, as the model's joints do.
                assert!(arm.hinge.axis().0[1].abs() < 1e-3);
            }
        }
    }
    #[test]
    fn a_swing_is_wider_from_outside_and_lands_on_the_same_spot() {
        let rest = Pose::new([0.5, -0.5, -0.9], Y, [0., 0., -1.]);
        let mut widest = [0_f32; 2];
        for i in 0..100 {
            let near = clips::PICK.sample(i as f32 / 100., &rest);
            let far = broad(&near);
            for (most, p) in widest.iter_mut().zip([near, far]) {
                *most = most.max(p.at[2] + 1.06);
            }
        }
        assert!(widest[1] > 2. * widest[0], "{widest:?}");
        let strike = clips::PICK.sample(0., &rest);
        assert_eq!(broad(&strike).at, strike.at);
        let fist = clips::PUNCH.sample(0.33, &rest);
        assert_eq!(broad(&fist).at, fist.at);
    }
    #[test]
    fn riders_keep_their_legs_and_dancers_all_of_their_pose() {
        let legs = [HumanoidPart::RightLeg, HumanoidPart::LeftLeg];
        for (angle, rides) in [(-PI * 0.45, true), (-0.9, false)] {
            let mut pose = standing(0., 0.);
            let mut all = parts(&pose).unwrap();
            [all[4].x_rot, all[5].x_rot] = [angle; 2];
            let mut a = Actor::default();
            act(&mut a, 50., &walking(0., 0., false), all, &mut pose);
            assert!(legs.iter().all(|p| !pose.is_set(*p)));
            assert_eq!(pose.is_set(HumanoidPart::RightArm), rides);
        }
    }
}
