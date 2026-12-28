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
    /// How far it lies on its front, to swim or to crawl, and what the game says of it.
    prone: f32,
    lies: f32,
    crawl: f32,
    glide: f32,
    /// How far a swimmer is in a stroke and a rower in a pull of the oars.
    stroke: f32,
    /// How much each hand holds an oar, the main one first.
    row: [f32; 2],
    rowed: f32,
    /// The highest speed of the boat a short while ago.
    swift: f32,
    /// The speed of a moment ago, and how fast the body turns.
    paced: f32,
    faced: Option<f32>,
    bank: Spring,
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

/// How fast the game turns an oar.
const OAR: f32 = PI / 8.;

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

/// Bends an arm until the fist is at `to`, with the elbow towards `out`.
fn fold(to: V3, out: V3) -> Limb {
    let far = length(to).clamp(1.2, UPPER + FORE - 0.1);
    let way = unit(to, Y);
    let along = (UPPER * UPPER - FORE * FORE + far * far) / (2. * far);
    let high = (UPPER * UPPER - along * along).max(0.).sqrt();
    let out = unit(sub(out, times(way, dot(out, way))), X);
    let upper = unit(add(times(way, along), times(out, high)), Y);
    let fore = unit(sub(times(way, far), times(upper, UPPER)), way);
    let bend = dot(upper, fore).clamp(-1., 1.).acos();
    let back = unit(sub(times(upper, dot(fore, upper)), fore), out);
    Limb {
        turn: Turn::onto(cross(upper, back), upper, back),
        hinge: Turn::about(X, -bend),
    }
}

/// Where a rower holds an oar, `time` into its circle. The boat's oars turn like
/// this around a pin on the rail; `side` is 1 on the left, where x is positive.
fn oar(side: f32, time: f32) -> V3 {
    let swing = |shift: f32| 0.5 + 0.5 * (shift - time).sin();
    let dip = lerp(-PI / 3., -0.262, swing(0.));
    let sweep = lerp(-PI / 4., PI / 4., swing(1.));
    let shaft = Turn::part([dip, sweep, PI / 16.]);
    // The boat's model is a little larger than the player's and points along x.
    let [x, y, z] = times(shaft.apply([0., 1., -4.7]), 1.067);
    [side * (9.6 + z), 5.2 + y, -3.2 - x]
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
/// What a body needs to turn the view of its player into its own space.
#[derive(Clone, Copy)]
struct Eyes {
    pitch: f32,
    /// How far the body lies on its front, where ahead is up along the spine.
    flat: f32,
}
impl Eyes {
    fn point(&self, p: V3) -> V3 {
        let lying = [-p[0] * 11.5, 1.5 + p[2] * 11., p[1] * 11.];
        mix(seen(p, self.pitch), lying, self.flat)
    }
    fn way(&self, v: V3) -> V3 {
        let lying = [-v[0], v[2], v[1]];
        unit(mix(seen_way(v, self.pitch), lying, self.flat), Y)
    }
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

/// An arm of a swimmer. At zero it reaches ahead, then it pulls down and back
/// and comes over the water again with the elbow high.
fn crawl_arm(own: f32, phase: f32) -> Limb {
    let over = (-phase.sin()).max(0.);
    let pull = phase.sin().max(0.);
    Limb::new(
        [
            phase - 0.35 * phase.sin() - PI + 0.10,
            0.,
            own * (0.10 + 0.30 * over + 0.12 * pull),
        ],
        -0.12 - 1.45 * over - 0.30 * pull,
    )
}
/// An arm of someone who drags themselves along the ground, seen from its
/// shoulder. The hand lies ahead at zero, holds on while the body passes it and
/// comes forward low over the ground.
fn creep_arm(own: f32, phase: f32) -> Limb {
    let (sin, cos) = phase.sin_cos();
    let to = [
        -own * (1.9 - 0.5 * cos),
        -4.6 - 3.6 * cos,
        -2.4 + 1.6 * (-sin).max(0.),
    ];
    fold(to, [-own, 0.35, 0.25])
}
/// The leg on the same side. Its knee comes up beside the hip, flat on the
/// ground, while the hand across from it reaches out.
fn creep_leg(own: f32, phase: f32) -> Limb {
    let up = 0.5 - 0.5 * phase.cos();
    Limb::new(
        [
            0.04 - 0.08 * up,
            own * 1.35 * ease(up, 0., 0.6),
            own * (0.07 + 0.80 * up),
        ],
        0.08 + 1.35 * up,
    )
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
        // The game poses the body in first person too, where the hands say what
        // they show: a stack that is put away stays in them for a moment.
        for (i, stack) in stacks.iter().enumerate() {
            if !e.who.local || now - a.drawn[i] > 2. {
                let hand = [Hand::Main, Hand::Off][i];
                a.show(now, hand, kind::held(host, stack.as_ref()));
            }
        }
        if e.who.local {
            a.using(now, crate::hands::using(host, e.player.partial));
        }
        let Some(given) = given(e.pose) else { return };
        a.follow_swing(now, e.who.local, given.game[1].y_rot);
        let sprints = entity.is_sprinting(host);
        let climbs = e.who.local
            && host
                .living(entity)
                .is_some_and(|l| l.is_climbing(host) == Some(true));
        let height = entity.position_at(host, e.player.partial);
        let grounded = if e.who.local {
            host.local_is_on_ground()
        } else {
            e.player.on_ground
        };
        let moves = Moves {
            place: e.player.walk_position,
            phase: e.player.walk_position * PACE,
            speed: e.player.walk_speed.min(1.),
            sprints: sprints.unwrap_or(e.player.walk_speed > 0.95),
            grounded,
            climbs,
            glides: e.who.local && host.local_is_fall_flying(),
            dry: if e.who.local {
                entity.is_in_water(host) == Some(false)
            } else {
                grounded
            },
            rows: rows(host, entity),
            height: height.map(|[_, y, _]| y),
            age: e.player.age,
            pitch: e.player.pitch.to_radians(),
            gaze: if e.who.local {
                camera::gaze(e.player.body_yaw)
            } else {
                None
            },
            left,
            body_yaw: e.player.body_yaw,
        };
        act(a, now, &moves, &given, e.pose);
    });
}

/// How fast the boat goes that an entity steers.
fn rows(host: &dyn ClientHost, rider: EntityRef) -> Option<f32> {
    let boat = rider.vehicle(host)?;
    let named = boat.kind(host).is_some_and(|kind| {
        let id = kind.id(host).to_string();
        id.ends_with("boat") || id.ends_with("raft")
    });
    let drives = || {
        let first = boat.passengers(host).and_then(|all| all.first().copied());
        first.is_none_or(|first| first.id() == rider.id())
    };
    let speed = || match (boat.position(host), boat.previous_position(host)) {
        (Some(p), Some(q)) => (p[0] - q[0]).hypot(p[2] - q[2]) as f32,
        _ => 0.,
    };
    (named && drives()).then(speed)
}

/// What the game and other mods have made of the body so far.
struct Given {
    game: [PartPose; 6],
    /// Another mod holds something with the arms.
    arms: bool,
    /// How far skates and the like move the legs down.
    legs: f32,
}

/// None when another mod or an emote has the whole body.
fn given(pose: &PlayerBodyPose) -> Option<Given> {
    let [head, body, right_arm, left_arm, legs @ ..] = PARTS;
    if pose.root().is_some() || pose.is_set(head) || pose.is_set(body) {
        return None;
    }
    let mut game = [PartPose::ZERO; 6];
    for (slot, part) in game.iter_mut().zip(PARTS) {
        *slot = pose.vanilla(part)?;
    }
    let mut moved = 0.;
    for (leg, was) in legs.into_iter().zip(&game[4..]) {
        let is = pose.get(leg)?;
        let turned = [
            is.x_rot - was.x_rot,
            is.y_rot - was.y_rot,
            is.z_rot - was.z_rot,
        ];
        if length(turned) > 1e-3 || pose.is_bent(leg) {
            return None;
        }
        moved = is.y - was.y;
    }
    Some(Given {
        game,
        arms: pose.is_set(right_arm) || pose.is_set(left_arm),
        legs: moved,
    })
}

struct Moves {
    /// How far it has walked, as the game counts it and as the legs turn.
    place: f32,
    phase: f32,
    speed: f32,
    sprints: bool,
    grounded: bool,
    climbs: bool,
    glides: bool,
    /// Whether a body that lies on its front has ground under it, not water.
    dry: bool,
    /// The speed of the boat it steers.
    rows: Option<f32>,
    height: Option<f64>,
    age: f32,
    pitch: f32,
    /// Where the camera looks, from the body, in degrees.
    gaze: Option<[f32; 2]>,
    left: bool,
    body_yaw: f32,
}
impl Moves {
    /// How far the game has laid down these legs to swim: 0 when they walk, 1
    /// when they paddle. None when the player glides, sleeps or dances. `was`
    /// answers where both would look the same.
    fn lies(&self, [right, left]: [&PartPose; 2], was: f32) -> Option<f32> {
        if [right, left]
            .iter()
            .any(|leg| leg.y_rot.abs() > 0.02 || leg.z_rot.abs() > 0.02)
        {
            return None;
        }
        let walk = [0., PI].map(|p| (self.phase + p).cos() * 1.4 * self.speed);
        let swim = [0., PI].map(|p| 0.3 * (self.place / 3. + p).cos());
        let is = [right.x_rot, left.x_rot];
        let apart: f32 = (0..2).map(|i| (swim[i] - walk[i]).powi(2)).sum();
        let part = if apart < 0.004 {
            was
        } else {
            (0..2)
                .map(|i| (is[i] - walk[i]) * (swim[i] - walk[i]))
                .sum::<f32>()
                / apart
        };
        let part = part.clamp(0., 1.);
        let fits = (0..2).all(|i| (lerp(walk[i], swim[i], part) - is[i]).abs() < 0.03);
        fits.then_some(part)
    }
    /// Whether these are the legs of a rider.
    fn sits(&self, legs: [&PartPose; 2]) -> bool {
        legs.iter().all(|leg| (leg.x_rot + PI * 0.45).abs() < 0.02)
    }
}

impl Gait {
    fn step(
        &mut self,
        now: f64,
        m: &Moves,
        sneaks: bool,
        [active, holds]: [[bool; 2]; 2],
        gaze: [f32; 2],
    ) {
        let ticks = (now - self.at) as f32;
        if ticks <= 0. {
            return;
        }
        if ticks > 10. {
            *self = Self {
                grounded: m.grounded,
                told: self.told,
                poses: self.poses,
                lies: self.lies,
                prone: self.lies,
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
        follow(&mut self.paced, m.speed, 0.2, ticks);
        let turned = self
            .faced
            .replace(m.body_yaw)
            .map_or(0., |was| delta(m.body_yaw, was));
        let rate = (turned / ticks).clamp(-16., 16.) * m.speed;
        self.bank.step(rate, 0.25, 0.8, ticks);
        // The game doesn't always know it of others.
        let grounded = m.grounded || self.level > 2.;
        let runs = m.sprints && m.speed > 0.6;
        follow(&mut self.run, f32::from(runs), 0.3, ticks);
        follow(&mut self.sneak, f32::from(sneaks), 0.55, ticks);
        follow(&mut self.climb, f32::from(m.climbs), 0.4, ticks);
        let air = !grounded && !m.climbs;
        follow(&mut self.air, f32::from(air), 0.5, ticks);
        follow(&mut self.rise, climbed, 0.6, ticks);
        follow(&mut self.prone, self.lies, 0.6, ticks);
        follow(&mut self.crawl, f32::from(m.dry), 0.4, ticks);
        follow(&mut self.glide, f32::from(m.glides), 0.3, ticks);
        self.stroke += (0.06 + 0.22 * m.speed) * ticks;
        // A boat that nobody rows slows down fast, and its oars rest.
        let speed = m.rows.unwrap_or(0.);
        self.swift = speed.max(self.swift * 0.97f32.powf(ticks));
        let rows = speed > 0.02 && speed > 0.8 * self.swift;
        // The oars start a little before the boat does.
        self.rowed = if rows {
            self.rowed.max(OAR) + OAR * ticks
        } else {
            0.
        };
        for (row, holds) in self.row.iter_mut().zip(holds) {
            let on = m.rows.is_some() && (rows || !holds);
            follow(row, f32::from(on), 0.35, ticks);
        }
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

fn act(a: &mut Actor, now: f64, m: &Moves, given: &Given, pose: &mut PlayerBodyPose) {
    let [head, body, right_arm, left_arm, right_leg, left_leg] = given.game;
    let sits = m.sits([&right_leg, &left_leg]);
    let lies = if sits || m.glides {
        Some(0.)
    } else {
        m.lies([&right_leg, &left_leg], a.gait.lies)
    };
    let Some(lies) = lies else {
        a.gait.at = 0.;
        return;
    };
    a.gait.lies = lies;
    let active = [Hand::Main, Hand::Off].map(|h| a.moves(h));
    let gaze = m.gaze.map_or([0.; 2], |[yaw, pitch]| {
        [
            yaw.to_radians() - head.y_rot,
            pitch.to_radians() - head.x_rot,
        ]
    });
    let holds = [Hand::Main, Hand::Off].map(|h| a.kind(h) != kind::Kind::Empty);
    a.gait.step(now, m, body.x_rot > 0.3, [active, holds], gaze);
    let mut clips = [Hand::Main, Hand::Off].map(|h| a.pose(now, h));
    let rest = a.held(Hand::Main).map_or(clips[0], |h| h.rest);
    let using = a.in_use();
    if using.is_none() {
        clips[0] = broad(&clips[0]);
    }
    let felt = a.jolt.felt(now, m.body_yaw);
    let g = &a.gait;
    // The main hand's side: 1 is the right, as in the clips.
    let hand = if m.left { -1. } else { 1. };
    let told = if now - g.told < 2. {
        g.poses
    } else {
        [None; 2]
    };

    // Flat on its front the body has no ground to stand on.
    let flat = if sits { 0. } else { g.prone.max(g.glide) };
    let upright = 1. - flat;
    let air = if sits { 0. } else { g.air * upright };
    let (s, run) = if sits {
        (0., 0.)
    } else {
        (m.speed * (1. - air) * (1. - g.climb), g.run)
    };
    let still = 1. - s;
    let (sin, cos) = m.phase.sin_cos();
    let breath = (m.age * 0.067).sin();
    let deed = g.arms[0];
    // Arms that hold something of another mod only fit a chest that stands still.
    let free = f32::from(!given.arms);
    let lunge = clips[0].lunge * deed * free;
    let land = g.land.at.clamp(0., 1.) * free;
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
    // Weight rests on one leg and then the other.
    let idle = still * still * (1. - air) * (1. - deed) * upright;
    let rests = idle * (m.age * 0.031).sin();
    for (i, leg) in legs.iter_mut().enumerate() {
        let side = if i == 0 { 1. } else { -1. };
        let loose = (-side * rests).max(0.);
        let tilt = Limb::new([-0.10 * loose, 0., -0.035 * rests], 0.20 * loose);
        leg.turn = tilt.turn.then(leg.turn);
        leg.hinge = leg.hinge.then(tilt.hinge);
    }
    // Swimming, crawling and gliding legs.
    let creep = 1.8 * m.phase;
    for (i, leg) in legs.iter_mut().enumerate() {
        let side = if i == 0 { 1. } else { -1. };
        let kick = side * (3. * g.stroke).sin();
        let swim = Limb::new(
            [0.06 + 0.26 * kick, 0., side * 0.04],
            0.12 + 0.24 * kick.max(0.),
        );
        let lying = swim.mix(
            &creep_leg(side, creep + if i == 0 { 0. } else { PI }),
            g.crawl,
        );
        *leg = leg.mix(&lying, g.prone);
        let flutter = (m.age * 0.55 + side).sin();
        let trail = Limb::new([0.08 + 0.035 * flutter, 0., side * 0.05], 0.14);
        *leg = leg.mix(&trail, g.glide);
    }
    if given.arms {
        let upright = !sits && flat < 0.01 && body.x_rot < 0.3;
        for (leg, part) in legs.iter().zip(&PARTS[4..]).filter(|_| upright) {
            if let Some(at) = pose.get(*part) {
                place(pose, *part, [at.x, at.y, at.z], leg);
            }
        }
        let mut part = head;
        part.y_rot += g.look[0];
        part.x_rot += g.look[1];
        let _ = pose.set(HumanoidPart::Head, part);
        return;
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
    let rows = g.row[0].max(g.row[1]);
    let lean = upright * lean - 0.10 * g.glide - 0.06 * rows * (oar(1., g.rowed)[2] + 2.);
    let roll = 0.30 * g.stroke.sin() * (1. - g.crawl) - 0.10 * creep.cos() * g.crawl;
    let wriggle = 0.13 * creep.cos() * g.crawl * g.prone;
    let turn = -0.15 * s * cos * (1. + 0.4 * run) - (0.62 * away).clamp(-0.6, 0.6) * deed;
    let turn = turn * upright - roll * g.prone;
    // It leans into a start and a turn, and back to stop.
    let push = 0.30 * (m.speed - g.paced) * (1. - air) * upright;
    let bank = (0.016 * g.bank.at).clamp(-0.22, 0.22) * (1. - air) * upright;
    // A blow shoves the chest before the feet follow.
    let chest = Turn::part([
        lean + push - (2.4 * felt[2]).clamp(-0.5, 0.5),
        turn,
        0.03 * s * sin * upright + 0.02 * rests + wriggle - bank + (2.0 * felt[0]).clamp(-0.4, 0.4),
    ]);
    let carried = |p: V3| add(WAIST, chest.apply(sub(p, WAIST)));

    if !sits {
        let mut shift = PartPose::ZERO;
        shift.y = down * upright;
        shift.z = (1.6 * g.sneak - 1.2 * lunge * still + 9. * felt[2]) * upright;
        shift.x = (0.42 * rests - 7. * felt[0]) * upright;
        let _ = pose.set_root(shift);
        for (leg, part, x) in [
            (&legs[0], HumanoidPart::RightLeg, -1.9),
            (&legs[1], HumanoidPart::LeftLeg, 1.9),
        ] {
            place(pose, part, [x, 12. + given.legs, 0.], leg);
        }
    }

    let mut part = body;
    [part.x, part.y, part.z] = carried(ZERO);
    [part.x_rot, part.y_rot, part.z_rot] = chest.angles();
    let _ = pose.set(HumanoidPart::Body, part);
    let mut part = head;
    [part.x, part.y, part.z] = carried(ZERO);
    part.y_rot += g.look[0] * upright;
    part.x_rot += g.look[1] * upright + (2.2 * felt[2]).clamp(-0.4, 0.4);
    part.z_rot += 0.03 * rests;
    let _ = pose.set(HumanoidPart::Head, part);

    let eyes = Eyes {
        pitch: m.pitch,
        flat,
    };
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
        let phase = g.stroke + if own > 0. { 0. } else { PI };
        let drag = creep_arm(own, creep + if own > 0. { 0. } else { PI });
        arm = arm.mix(&crawl_arm(own, phase).mix(&drag, g.crawl), g.prone);
        let spread = Limb::new([0.24, 0., own * (0.42 + 0.03 * breath)], -0.18);
        arm = arm.mix(&spread, g.glide);
        arm.turn = Turn::NONE.mix(chest, 0.6).then(arm.turn);
        if g.row[part] > 0.01 {
            let to = sub(oar(-own, g.rowed), shoulder);
            arm = arm.mix(&fold(to, [-own * 0.7, 1.5, 0.9]), g.row[part]);
        }

        let both = told[0].is_some_and(ArmPose::two_handed);
        if special(told[part]) || (part == 1 && both) {
            let aim = [game.x_rot, game.y_rot, game.z_rot];
            arm = Limb::new(aim, 0.);
            if told[part] == Some(ArmPose::Block) {
                // The elbow gives way and the board still faces what comes.
                let bend = Turn::about(X, -0.75 - (3. * felt[2]).clamp(0., 0.5));
                arm = Limb {
                    turn: arm.turn.then(bend.back()),
                    hinge: bend,
                };
            }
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
            let to = sub(eyes.point(clip.at), shoulder);
            let blow = reach(-own, to, eyes.way(clip.tip));
            arm = arm.mix(&blow, deed);
        } else if part == 1 {
            let clip = sided(&clips[1], -hand);
            if g.arms[1] > 0.01 {
                let to = sub(eyes.point(clip.at), shoulder);
                let blow = reach(-own, to, eyes.way(clip.tip));
                arm = arm.mix(&blow, g.arms[1]);
            } else if deed > 0.01 && !holds[1] {
                let clip = sided(&clips[0], hand);
                let near = ease(clip.off[1], -1., -0.62).max(clip.both);
                let handle = fist.unwrap_or(ZERO);
                let to = mix(eyes.point(clip.off), handle, clip.both);
                let tip = eyes.way(mix(Y, clip.tip, clip.both));
                let blow = reach(-own, sub(to, shoulder), unit(tip, Y));
                arm = arm.mix(&blow, deed * near);
            }
        }
        let blows = a.blows(now, [Hand::Main, Hand::Off][part]);
        if blows > 0. {
            let [x, y, z] = Turn::part([head.x_rot, head.y_rot, 0.]).apply([0., -1.2, -5.]);
            let lips = add(carried(ZERO), [x - own * 0.6, y, z]);
            let whistle = reach(-own, sub(lips, shoulder), Y);
            arm = arm.mix(&whistle, blows);
        }
        if part == 0 {
            // The lower end of the handle, for the other hand.
            let grip = add(shoulder, arm.end(UPPER, FORE));
            let clip = sided(&clips[0], hand);
            fist = Some(sub(grip, times(eyes.way(clip.tip), 3.)));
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
            place: phase / PACE,
            phase,
            speed,
            sprints,
            grounded: true,
            climbs: false,
            glides: false,
            dry: false,
            rows: None,
            height: Some(0.),
            age: 0.,
            pitch: 0.,
            gaze: None,
            left: false,
            body_yaw: 0.,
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
                let all = given(&pose).unwrap();
                act(
                    &mut a,
                    100. + f64::from(i),
                    &walking(phase, speed, sprints),
                    &all,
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
    fn a_swimmer_is_told_from_a_walker_at_any_time() {
        let mut seen = 0.;
        for i in 0..400 {
            let (place, speed) = (i as f32 * 0.21, 0.8);
            let m = Moves {
                place,
                ..walking(place * PACE, speed, true)
            };
            let part = ease(i as f32, 100., 110.) * (1. - ease(i as f32, 300., 310.));
            let leg = |p: f32| {
                let walk = (m.phase + p).cos() * 1.4 * speed;
                let mut leg = PartPose::ZERO;
                leg.x_rot = lerp(walk, 0.3 * (place / 3. + p).cos(), part);
                leg
            };
            seen = m.lies([&leg(0.), &leg(PI)], seen).expect("neither");
            let slack = if part == 0. || part == 1. { 0.02 } else { 0.35 };
            assert!(
                (seen - part).abs() <= slack || i % 100 < 12,
                "{i}: {seen} {part}"
            );
        }
    }
    #[test]
    fn a_folded_arm_ends_where_it_should() {
        for own in [1., -1.] {
            for i in 0..64 {
                let time = i as f32 / 64. * 2. * PI;
                let to = sub(oar(-own, time), [-own * 5., 2., 0.]);
                let arm = fold(to, [-own * 0.7, 1.5, 0.9]);
                assert!(length(sub(arm.end(UPPER, FORE), to)) < 0.05, "{to:?}");
                // Lying on the front, hands and knees stay near the ground.
                let hand = creep_arm(own, time).end(UPPER, FORE);
                assert!(hand[2] < -0.5 && hand[2] > -3.);
                let foot = creep_leg(own, time).end(6., 6.);
                assert!(foot[2].abs() < 2.6, "{foot:?}");
            }
        }
    }
    #[test]
    fn a_stroke_reaches_ahead_and_pulls_under_the_body() {
        for own in [1., -1.] {
            let hand = |phase: f32| crawl_arm(own, phase).end(UPPER, FORE);
            // Lying on the front, ahead is -y and down is -z.
            assert!(hand(0.)[1] < -8.);
            assert!(hand(PI * 0.5)[2] < -6.);
            assert!(hand(PI)[1] > 6.);
            assert!(hand(PI * 1.5)[2] > 2.);
            let mut last = hand(0.);
            for i in 1..=200 {
                let next = hand(i as f32 / 100. * PI);
                assert!(length(sub(next, last)) < 0.8);
                last = next;
            }
        }
    }
    #[test]
    fn riders_keep_their_legs_and_dancers_all_of_their_pose() {
        let legs = [HumanoidPart::RightLeg, HumanoidPart::LeftLeg];
        for (angle, rides) in [(-PI * 0.45, true), (-0.9, false)] {
            let mut pose = standing(0., 0.);
            let mut all = given(&pose).unwrap();
            [all.game[4].x_rot, all.game[5].x_rot] = [angle; 2];
            let mut a = Actor::default();
            act(&mut a, 50., &walking(0., 0., false), &all, &mut pose);
            assert!(legs.iter().all(|p| !pose.is_set(*p)));
            assert_eq!(pose.is_set(HumanoidPart::RightArm), rides);
        }
    }
    #[test]
    fn arms_of_another_mod_stay_while_the_legs_run() {
        let mut pose = standing(0.4, 1.);
        let mut arm = pose.get(HumanoidPart::RightArm).unwrap();
        arm.x_rot = -1.3;
        let _ = pose.set(HumanoidPart::RightArm, arm);
        let all = given(&pose).unwrap();
        assert!(all.arms);
        let mut a = Actor::default();
        act(&mut a, 50., &walking(0.4, 1., true), &all, &mut pose);
        assert_eq!(pose.get(HumanoidPart::RightArm).unwrap().x_rot, -1.3);
        assert!(!pose.is_set(HumanoidPart::Body) && pose.root().is_none());
        assert!(pose.is_bent(HumanoidPart::RightLeg));
    }
    #[test]
    fn skates_lift_the_legs_and_an_emote_keeps_them() {
        for (turns, ours) in [(0., true), (0.4, false)] {
            let mut pose = standing(0.4, 1.);
            for leg in [HumanoidPart::RightLeg, HumanoidPart::LeftLeg] {
                let mut p = pose.get(leg).unwrap();
                (p.y, p.x_rot) = (p.y - 2., p.x_rot + turns);
                let _ = pose.set(leg, p);
            }
            let all = given(&pose);
            assert_eq!(all.is_some(), ours);
            let Some(all) = all else { continue };
            act(
                &mut Actor::default(),
                50.,
                &walking(0.4, 1., true),
                &all,
                &mut pose,
            );
            assert_eq!(pose.get(HumanoidPart::RightLeg).unwrap().y, 10.);
        }
    }
}
