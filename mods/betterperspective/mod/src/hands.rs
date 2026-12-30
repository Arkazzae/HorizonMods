//! First person: the player's own arms with what they hold, moving with the body.
use crate::actor::{self, Actor, SELF, Using};
use crate::arm_pose;
use crate::clips::{self, Pose};
use crate::kind::{self, Held, Kind};
use crate::math::*;
use crate::meals;
use mod_api::*;
use std::f32::consts::PI;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How the body carries the hands: steps, leaps and turns of the head.
#[derive(Default)]
struct Carry {
    at: f64,
    /// The time and the way walked, as angles.
    time: f32,
    stride: f32,
    stroke: f32,
    climbed: f32,
    walk: f32,
    run: f32,
    sneak: f32,
    swim: f32,
    climb: f32,
    /// How far a move keeps the hands from following the body.
    busy: f32,
    lift: Spring,
    lag: [Spring; 2],
    hang: [Spring; 2],
    view: Option<[f32; 2]>,
    /// The way of the body to the right and ahead, now and a moment ago.
    pace: [f32; 2],
    before: [f32; 2],
    fell: f32,
    grounded: bool,
}

fn follow(value: &mut f32, target: f32, rate: f32, ticks: f32) {
    *value += (target - *value) * (1. - (-rate * ticks).exp());
}

impl Carry {
    fn step(&mut self, host: &dyn ClientHost, now: f64, actor: &mut Actor) {
        let ticks = (now - self.at) as f32;
        if ticks <= 0. {
            return;
        }
        self.at = now;
        let (Some(player), Some(view)) = (host.local_player(), host.local_rotation()) else {
            return;
        };
        let e = player.entity();
        if ticks > 10. {
            self.view = None;
        }
        let ticks = ticks.min(3.);
        let was = self.view.replace(view).unwrap_or(view);
        for (spring, turned) in self
            .lag
            .iter_mut()
            .zip([delta(view[0], was[0]), view[1] - was[1]])
        {
            let rate = (turned / ticks).clamp(-14., 14.);
            spring.step(rate, 0.22, 0.62, ticks);
        }
        let [x, y, z] = match (e.position(host), e.previous_position(host)) {
            (Some(p), Some(q)) => std::array::from_fn(|i| (p[i] - q[i]) as f32),
            _ => ZERO,
        };
        let ahead = x * -view[0].to_radians().sin() + z * view[0].to_radians().cos();
        let step = 0.05 * self.walk * self.stride.sin();
        let pull = [0.035 * self.lag[0].at + step, -0.9 * ahead.clamp(-0.4, 0.4)];
        for (spring, pull) in self.hang.iter_mut().zip(pull) {
            spring.step(pull, 0.16, 0.13, ticks);
        }
        let (sin, cos) = view[0].to_radians().sin_cos();
        let way = [-x * cos - z * sin, ahead].map(|v| v.clamp(-0.5, 0.5));
        for (i, way) in way.into_iter().enumerate() {
            follow(&mut self.pace[i], way, 0.75, ticks);
            follow(&mut self.before[i], self.pace[i], 0.22, ticks);
        }
        let grounded = host.local_is_on_ground();
        let riding = e.vehicle(host).is_some();
        let flat = if riding { 0. } else { x.hypot(z).min(0.6) };
        let swims = host.local_is_swimming();
        let climbs = !grounded
            && host
                .living(e)
                .is_some_and(|l| l.is_climbing(host) == Some(true));
        let runs = e.is_sprinting(host) == Some(true) && !swims && flat > 0.15;
        let steps = grounded && !swims;
        for (value, target, rate) in [
            (
                &mut self.walk,
                if steps { (flat / 0.215).min(1.) } else { 0. },
                0.35,
            ),
            (&mut self.run, if runs { 1. } else { 0. }, 0.25),
            (
                &mut self.sneak,
                f32::from(e.is_crouching(host) == Some(true)),
                0.4,
            ),
            (&mut self.swim, f32::from(swims), 0.25),
            (&mut self.climb, f32::from(climbs), 0.35),
            (&mut self.busy, f32::from(actor.active()), 0.5),
        ] {
            follow(value, target, rate, ticks);
        }
        self.time += ticks;
        self.stride += flat * 0.6 * PI * ticks;
        self.stroke += (0.12 + flat * 0.6) * ticks;
        self.climbed += y * 2.6 * ticks;
        if grounded && !self.grounded {
            self.lift.speed -= (self.fell * 0.11).min(0.11);
        }
        self.grounded = grounded;
        self.fell = if grounded { 0. } else { (-y).max(0.) };
        let still = grounded || swims || climbs || riding || host.local_is_fall_flying();
        let up = if still {
            0.
        } else {
            (-y * 0.16).clamp(-0.05, 0.10)
        };
        self.lift.step(up, 0.30, 0.55, ticks);
        let falls = !still && y < -0.35 && actor.kind(Hand::Main) == Kind::Mace;
        follow(&mut actor.raise, f32::from(falls), 0.3, ticks);
    }

    /// What the body does to the hand on one side: 1 is the right, -1 the left.
    /// Bare hands move further than those that carry something.
    fn place(&self, side: f32, weight: f32, bare: bool, jolt: V3) -> Place {
        let free = f32::from(bare);
        let calm = 1. - 0.75 * self.busy;
        let (sin, cos) = self.stride.sin_cos();
        let breath = (self.time * 0.105).sin();
        let mut at = [0., 0.0045 * breath, 0.];
        let mut turn = [0.35 * breath, 0., 0.];
        let mut give = |part: f32, by: V3, turned: V3| {
            at = add(at, times(by, part * calm));
            turn = add(turn, times(turned, part * calm));
        };
        give(
            self.walk * (1. - self.run),
            [0.010 * sin, -0.010 * cos.abs(), 0.022 * side * sin],
            [1.2 * side * sin, 0., -sin],
        );
        // The arms pump against the legs, close to the body.
        give(
            self.run,
            [
                -(0.03 + 0.05 * free) * side,
                -0.055 + 0.105 * free + (0.055 + 0.03 * free) * side * sin,
                0.02 + (0.085 + 0.06 * free) * side * sin,
            ],
            [9. * side * sin, 6. * side, 5. * side],
        );
        give(self.sneak, [0., -0.022, 0.03], [0., 0., 3. * side]);
        // A crawl: one hand reaches out ahead while the other pulls down and back.
        let (s, c) = (self.stroke + if side < 0. { PI } else { 0. }).sin_cos();
        let far = 0.45 + 0.55 * free;
        give(
            self.swim,
            [
                -side * far * (0.10 + 0.17 * c),
                0.03 + far * (0.17 * c + 0.07 * s),
                -far * (0.08 + 0.24 * c),
            ],
            [
                far * (10. * c - 8. * s),
                side * 12. * far,
                side * 14. * far * c,
            ],
        );
        let rung = (self.climbed + if side < 0. { PI } else { 0. }).sin();
        give(
            self.climb,
            [-0.06 * side, 0.10 + 0.13 * rung, -0.04],
            [8. * rung, 0., 0.],
        );
        let [yaw, pitch] = [&self.lag[0], &self.lag[1]].map(|s| s.at * weight);
        at = add(at, [-0.0045 * yaw, self.lift.at + 0.0040 * pitch, 0.]);
        // The hands stay behind when the body starts, and go on when it stops.
        let late = [0, 1].map(|i| 0.30 * weight.min(1.) * (self.pace[i] - self.before[i]) * calm);
        let jolt = add(jolt, [-late[0], 0., late[1]]);
        at = add(at, jolt);
        turn = add(
            turn,
            [
                0.75 * pitch - 40. * self.lift.at + 60. * jolt[2],
                0.75 * yaw,
                0.55 * yaw - 50. * jolt[0] - 9. * self.before[0] * weight * calm,
            ],
        );
        let pivot = [side * 0.42, -0.62, -0.45];
        Place::moved(add(pivot, at))
            .with(Place::turned(Turn::display(turn)))
            .with(Place::moved(times(pivot, -1.)))
    }
    /// How far a free hand comes up into the view.
    fn reach(&self) -> f32 {
        (0.58 * self.run)
            .max(0.52 * self.swim)
            .max(0.50 * self.climb)
            .max(2. * self.lift.at.max(0.))
    }
}

struct Arms {
    skin: String,
    slim: bool,
    parts: [ModelPart; 2],
}

#[derive(Default)]
struct State {
    carry: Carry,
    arms: Option<Arc<Arms>>,
    /// What the main and the other hand show.
    shown: [Option<Shown>; 2],
}
#[derive(Clone)]
struct Shown {
    stack: Option<ItemStack>,
    held: Arc<Held>,
    /// Drawn here and not by the game, another mod or as a meal.
    ours: bool,
}
impl Shown {
    fn new(host: &dyn ClientHost, stack: Option<ItemStack>) -> Self {
        let held = kind::held(host, stack.as_ref());
        let meal = stack.as_ref().is_some_and(|s| meals::known(host, s));
        Self {
            ours: !meal && !dummy(held.kind) && held.kind != Kind::Rod,
            stack,
            held,
        }
    }
    fn is(&self, stack: Option<&ItemStack>) -> bool {
        self.stack.as_ref().map(|s| s.item()) == stack.map(|s| s.item())
    }
}
/// Chooses between the item that a hand is putting away and the next one.
/// The game leaves some time for that, but none at all after a blow.
fn swap(
    host: &dyn ClientHost,
    h: &HandRender<'_>,
    now: f64,
    actor: &mut Actor,
    shown: &mut Option<Shown>,
) -> (Shown, bool) {
    let next = Shown::new(host, host.local_held_stack(h.hand));
    if let Some(old) = shown.as_ref()
        && old.held.id != next.held.id
        && actor.gives(now, h.hand)
    {
        return (old.clone(), false);
    }
    let leaves = shown.as_ref().is_some_and(|old| {
        // What the game draws can only come and go when the game says so.
        let waits = !next.ours && !next.is(h.stack);
        let stays = if old.ours {
            waits || !actor.is_away(now, h.hand)
        } else {
            old.is(h.stack)
        };
        let bare = h.hand == Hand::Off && old.held.kind == Kind::Empty;
        old.held.id != next.held.id && stays && !bare && !actor.uses_up(now, h.hand, next.held.kind)
    });
    match shown {
        Some(old) if leaves => (old.clone(), true),
        _ => (shown.insert(next).clone(), false),
    }
}
static STATE: Mutex<Option<State>> = Mutex::new(None);
fn state() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}
pub fn clear() {
    *state() = None;
}

fn arms(host: &dyn ClientHost) -> Option<Arc<Arms>> {
    let (skin, slim) = host.local_player_arm_skin()?;
    let mut state = state();
    let known = &mut state.get_or_insert_default().arms;
    if let Some(arms) = known.as_ref().filter(|a| a.skin == skin && a.slim == slim) {
        return Some(arms.clone());
    }
    let new = Arc::new(Arms {
        skin: skin.to_owned(),
        slim,
        parts: arm_pose::arms(host, slim)?,
    });
    *known = Some(new.clone());
    Some(new)
}

/// What one hand shows this frame, on its own side of the view.
pub struct Frame {
    pub side: f32,
    pub held: Arc<Held>,
    pub pose: Pose,
    rest: Pose,
    using: Option<Using>,
    /// How far something that hangs from the hand has swung out.
    swing: V3,
    carry: [Place; 2],
    reach: f32,
    /// What to draw, which may differ from what the game has in that hand.
    pub stack: Option<ItemStack>,
}

impl Frame {
    /// How far the hand is from its rest, or how far the body alone moves it.
    pub fn shift(&self, body_only: bool) -> V3 {
        let at = if body_only {
            self.carry[0].point(self.rest.at)
        } else {
            self.pose.at
        };
        sub(at, self.rest.at)
    }
}

fn dummy(kind: Kind) -> bool {
    kind == Kind::Own
}

/// Follows what the hands do. None leaves the hands to the game.
pub fn frame(host: &dyn ClientHost, h: &HandRender<'_>) -> Option<Frame> {
    if !host.setting_bool("hands").unwrap_or(true) {
        return None;
    }
    let now = actor::now(h.partial);
    let using = using(host, h.partial);
    let side = if arm_pose::right(host, h.hand) {
        1.
    } else {
        -1.
    };
    let physics = host.setting_f64("physics").unwrap_or(100.) as f32 / 100.;
    let mut state = state();
    let State { carry, shown, .. } = state.get_or_insert_default();
    actor::with(SELF, |actor| {
        let returns = actor.returns(now, h.hand);
        actor.stiff = 1. - physics;
        actor.pick(now, host.local_selected_slot());
        let shown = &mut shown[usize::from(h.hand == Hand::Off)];
        if returns {
            *shown = None;
        }
        let (Shown { stack, held, .. }, away) = swap(host, h, now, actor, shown);
        actor.show(now, h.hand, held.clone());
        if returns {
            actor.draw_again(now, h.hand);
        }
        actor.using(now, using);
        if actor.swung(now, h.hand, h.swing) {
            actor.reach(now, h.hand);
        }
        carry.step(host, now, actor);
        let weight = held.kind.weight() * physics;
        let jolt = actor
            .jolt
            .felt(now, host.local_rotation().map_or(0., |[yaw, _]| yaw));
        let bare = [held.kind == Kind::Empty, true];
        let places =
            [side, -side].map(|s| carry.place(s, weight, bare[usize::from(s != side)], jolt));
        let mut pose = actor.pose(now, h.hand);
        pose = actor.put_away(now, h.hand, away, &pose);
        let mut rest = held.rest;
        if side < 0. {
            (pose, rest) = (pose.mirrored(), rest.mirrored());
        }
        Some(Frame {
            side,
            held,
            pose: pose.moved(&places[0]),
            rest,
            using: using.filter(|u| u.hand == h.hand),
            swing: [carry.hang[0].at, 0., carry.hang[1].at],
            carry: places,
            reach: carry.reach(),
            stack,
        })
    })
}

pub fn using(host: &dyn ClientHost, partial: f32) -> Option<Using> {
    let (u, stack) = (host.local_item_use()?, host.local_item_in_use()?);
    Some(Using {
        hand: u.hand,
        animation: stack.use_animation(host),
        ticks: u.ticks_used as f32 + partial,
        total: (u.ticks_used + u.ticks_remaining) as f32,
    })
}

fn put(draw: &mut dyn BlockEntityDrawContext, place: &Place) {
    let (axis, angle) = place.turn.axis();
    draw.translate(place.at);
    draw.rotate_about(axis, angle.to_degrees(), ZERO);
    draw.scale([place.scale; 3]);
}

/// Points an arm from the elbow, near the lower corner of the view, to the
/// fist. The back of the hand turns with the handle in it.
fn point_arm(side: f32, fist: V3, tip: V3, wide: bool) -> Turn {
    let elbow = if wide {
        [side * 1.05, fist[1] - 0.52, fist[2] + 0.42]
    } else {
        [
            side * 0.68 + (fist[0] - side * 0.5) * 0.55,
            -1.00 + (fist[1] + 0.45) * 0.60,
            -0.27 + (fist[2] + 0.8) * 0.50,
        ]
    };
    // In a thrust the arm lies along the shaft, or the shaft would cut through it.
    let along = ease(dot(unit(sub(fist, elbow), Y), tip), 0.62, 0.92);
    let behind = sub(fist, times(tip, length(sub(fist, elbow))));
    let elbow = mix(elbow, behind, 0.6 * along);
    let down = unit(sub(fist, elbow), Y);
    let front = add(across(tip, down), times(across([0., 1., -0.4], down), 0.35));
    let back = times(unit(across(front, down), Y), -1.);
    Turn::onto(cross(down, back), down, back)
}

/// A high grip brings the sleeve in from the side of the screen.
fn pack_arm(side: f32) -> Turn {
    let down = unit([-side * 0.68, 0.28, -0.72], Y);
    let back = unit(across(Y, down), Y);
    Turn::onto(cross(down, back), down, back)
}

// Deepwild models the placed plant, but the inventory item is a sprite.
// Find the bottom of the main stem in model pixels.
fn stem(id: &str) -> Option<(V3, f32)> {
    let (x, z, scale) = match id {
        "minecraft:brown_mushroom" => (7., 8.5, 0.78),
        "minecraft:red_mushroom" => (7., 7., 0.78),
        "minecraft:crimson_fungus" => (7.5, 7.5, 0.68),
        "minecraft:warped_fungus" => (7., 8., 0.76),
        "deepwild:chanterelle" => (6., 6., 0.80),
        "deepwild:inkcap" => (5., 6., 0.68),
        "deepwild:coral_fungus" => (8., 8., 0.72),
        _ => return None,
    };
    Some((times([x, 0.5, z], 1. / 16.), scale))
}

/// The middle of the fist in the arm's own model.
fn palm(side: f32, slim: bool) -> V3 {
    let middle = if slim { 0.5 } else { 1. };
    [side * middle / 16., -8.6 / 16., 0.]
}

fn arm(draw: &mut dyn BlockEntityDrawContext, arms: &Arms, side: f32, at: V3, turn: Turn) {
    draw.push();
    put(draw, &Place::moved(at).with(Place::turned(turn)));
    draw.translate(palm(side, arms.slim));
    draw.model_part(&arms.parts[usize::from(side < 0.)], &arms.skin, 0xffffff);
    draw.pop();
}

/// Where the game itself puts the bare arm.
fn game_arm(side: f32, equip: f32, swing: f32) -> Place {
    let root = swing.sqrt();
    let spin = |axis: V3, degrees: f32| Place::turned(Turn::about(axis, degrees.to_radians()));
    Place::moved([
        side * (0.64 - 0.3 * (root * PI).sin()),
        0.4 * (root * 2. * PI).sin() - 0.6 - 0.6 * equip,
        -0.72 - 0.4 * (swing * PI).sin(),
    ])
    .with(spin(Y, side * 45.))
    .with(spin(Y, side * 70. * (root * PI).sin()))
    .with(spin(Z, side * -20. * (swing * swing * PI).sin()))
    .with(Place::moved([-side, 3.6, 3.5]))
    .with(spin(Z, side * 120.))
    .with(spin(X, 200.))
    .with(spin(Y, side * -135.))
    .with(Place::moved([side * 5.6, 0., 0.]))
}

/// Where the game itself puts an item, at rest, in a swing or drawn to shoot.
fn game_item(side: f32, equip: f32, swing: f32, using: Option<&Using>) -> Place {
    let spin = |axis: V3, degrees: f32| Place::turned(Turn::about(axis, degrees.to_radians()));
    let hand = Place::moved([side * 0.56, -0.52 - 0.6 * equip, -0.72]);
    let shot = using.and_then(|u| match u.animation {
        UseAnimation::Bow => {
            let p = u.ticks / 20.;
            let power = ((p * p + 2. * p) / 3.).min(1.);
            Some(([-0.2785682, 0.18344387, 0.15731531], -13.935, 35.3, power))
        }
        UseAnimation::Crossbow => {
            let power = (u.ticks / u.total.max(1.)).min(1.);
            Some(([-0.4785682, -0.094387, 0.05731531], -11.935, 65.3, power))
        }
        _ => None,
    });
    if let Some(([x, y, z], pitch, yaw, power)) = shot {
        return hand
            .with(Place::moved([side * x, y, z]))
            .with(spin(X, pitch))
            .with(spin(Y, side * yaw))
            .with(spin(Z, side * -9.785))
            .with(Place::moved([0., 0., power * 0.04]))
            .with(spin(Y, side * -45.));
    }
    let root = swing.sqrt();
    hand.with(Place::moved([
        side * -0.4 * (root * PI).sin(),
        0.2 * (root * 2. * PI).sin(),
        -0.2 * (swing * PI).sin(),
    ]))
    .with(spin(Y, side * (45. - 20. * (swing * swing * PI).sin())))
    .with(spin(Z, side * -20. * (root * PI).sin()))
    .with(spin(X, -80. * (root * PI).sin()))
    .with(spin(Y, side * -45.))
}

/// Moves what the game draws at `from` to `to`.
fn carry_over(h: &mut HandRender<'_>, to: Place, from: Place) {
    let place = Place::moved(h.translation).with(to.with(from.back()));
    let [x, y, z] = place.turn.display_angles();
    h.translation = place.at;
    h.rotation = [x, y, z];
    h.scale *= place.scale;
}

pub fn draw(host: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>, f: &Frame) -> Flow {
    let h = &mut e.render;
    let Some(arms) = arms(host) else {
        return Flow::Continue;
    };
    let hidden = host
        .local_player()
        .is_some_and(|p| p.entity().is_invisible(host) == Some(true));
    let draw = &mut *e.draw;
    draw.push();
    draw.translate(h.translation);
    let pose = &f.pose;
    let other = if h.hand == Hand::Main {
        Hand::Off
    } else {
        Hand::Main
    };
    let shoots = f.held.kind == Kind::Crossbow && f.held.rest.off != clips::AWAY;
    let both = shoots || f.using.is_some_and(|u| u.takes_both());
    let alone = h.hand == Hand::Main && host.local_held_stack(other).is_none();
    if !hidden && !dummy(f.held.kind) && (both || alone) {
        let free = add(pose.off, [0., f.reach * (1. - pose.both), 0.]);
        let free = if both { free } else { f.carry[1].point(free) };
        let handle = sub(pose.at, times(pose.tip, 0.23));
        let fist = mix(free, handle, pose.both);
        if fist[1] > -0.95 {
            let tip = mix([0., 1., -0.2], pose.tip, pose.both);
            arm(
                draw,
                &arms,
                -f.side,
                fist,
                point_arm(-f.side, fist, tip, false),
            );
        }
    }
    let flow = match &f.stack {
        None if h.stack.is_some() => {
            if h.hand == Hand::Main && !hidden {
                let turn = point_arm(f.side, pose.at, pose.tip, false);
                arm(draw, &arms, f.side, pose.at, turn);
            }
            Flow::Cancel
        }
        None if h.hand == Hand::Main && !hidden => {
            // The game draws the bare arm, so that sleeves of other mods stay on it.
            let part = Place::moved([f.side * -5. / 16., 2. / 16., 0.])
                .with(Place::turned(Turn::about(Z, f.side * 0.1)));
            let to = Place::moved(pose.at)
                .with(Place::turned(point_arm(f.side, pose.at, pose.tip, false)))
                .with(Place::moved(palm(f.side, arms.slim)));
            let from = game_arm(f.side, h.equip, h.swing).with(part);
            carry_over(h, to, from);
            Flow::Continue
        }
        None => Flow::Cancel,
        Some(_) if dummy(f.held.kind) => {
            carry_over(h, f.carry[0], Place::HERE);
            Flow::Continue
        }
        Some(stack)
            if f.held.kind == Kind::Lantern
                && let Some(block) = host.item_block(stack.item()) =>
        {
            // It keeps upright while the view tilts, and swings.
            let up = Turn::about(X, h.interpolated_pitch.to_radians()).apply(Y);
            let up = unit(add(up, f.swing), Y);
            draw.push();
            put(
                draw,
                &Place {
                    at: sub(pose.at, times(up, 0.09)),
                    turn: Turn::between(Y, up).then(Turn::about(Y, f.side * 0.4)),
                    scale: 0.5,
                },
            );
            draw.translate([-0.5, -11. / 16., -0.5]);
            draw.block(block, &[]);
            draw.pop();
            if !hidden {
                let turn = point_arm(f.side, pose.at, Y, true);
                arm(draw, &arms, f.side, pose.at, turn);
            }
            Flow::Cancel
        }
        Some(stack) => {
            let mount = &f.held.mounts[usize::from(f.side < 0.)];
            let to = Place {
                at: pose.at,
                turn: mount.turn(pose, &f.rest),
                scale: mount.size,
            }
            .with(Place::moved(times(mount.grip, -1.)));
            // Only the game knows how far a bow is drawn or whether a line is out.
            let special = f.using.is_some_and(|u| u.takes_both()) || f.held.kind == Kind::Rod;
            let cap = if !special && f.held.kind == Kind::Mushroom
                && host.is_loaded("deepwild")
                && let Some((grip, scale)) = stem(&f.held.id)
                && let Some(block) = host.item_block(stack.item())
            {
                draw.push();
                let turn = Turn::frame(pose.tip, pose.edge)
                    .then(Turn::frame(f.rest.tip, f.rest.edge).back());
                put(draw, &Place { at: pose.at, turn, scale });
                draw.translate(times(grip, -1.));
                let ok = draw.block(block, &[]);
                draw.pop();
                ok
            } else {
                false
            };
            let drawn = cap || !special && {
                let yaw = host.local_rotation().map(|[yaw, _]| yaw);
                let context = if f.side > 0. {
                    ItemDisplayContext::FirstPersonRightHand
                } else {
                    ItemDisplayContext::FirstPersonLeftHand
                };
                draw.push();
                put(draw, &to);
                let owner = yaw.filter(|_| f.held.id.contains("compass"));
                let drawn = draw.item(stack, context, owner, h.player_entity_id);
                draw.pop();
                drawn
            };
            if !hidden {
                let turn = if f.held.kind == Kind::Backpack {
                    pack_arm(f.side)
                } else {
                    point_arm(f.side, pose.at, pose.tip, false)
                };
                arm(draw, &arms, f.side, pose.at, turn);
            }
            if drawn {
                Flow::Cancel
            } else {
                carry_over(h, to, game_item(f.side, h.equip, h.swing, f.using.as_ref()));
                Flow::Continue
            }
        }
    };
    draw.pop();
    flow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pack_is_supported_from_outside_the_view() {
        for side in [-1., 1.] {
            let axis = pack_arm(side).apply(Y);
            let root = sub([side * 0.79, 0.015, -1.29], times(axis, 0.66));
            assert!(root[0] * side > -root[2] * 1.25);
        }
    }

    #[test]
    fn mushroom_caps_clear_the_wrists() {
        for (id, height) in [("minecraft:brown_mushroom", 7.), ("deepwild:inkcap", 13.)] {
            let (grip, scale) = stem(id).unwrap();
            assert!((height / 16. - grip[1]) * scale > 0.3);
        }
        assert!(stem("other:inkcap").is_none());
    }

    #[test]
    fn a_calm_body_leaves_the_hands_alone() {
        let place = Carry::default().place(1., 1., false, ZERO);
        for p in [ZERO, [0.5, -0.4, -0.8]] {
            assert!(length(sub(place.point(p), p)) < 1e-5);
        }
    }
    #[test]
    fn the_arm_comes_from_below_and_behind_the_fist() {
        for side in [1., -1.] {
            for (_, clip) in clips::ALL {
                for i in 0..=50 {
                    let rest = Pose::new([0.5, -0.42, -0.8], Y, [0., 0., -1.]);
                    let p = clip.sample(i as f32 / 50., &rest);
                    let fist = [p.at[0] * side, p.at[1], p.at[2]];
                    let way = point_arm(side, fist, p.tip, false).apply(Y);
                    assert!(way[1] > 0.3 && way[2] < -0.2, "{fist:?}: {way:?}");
                }
            }
        }
    }
    #[test]
    fn carrying_over_lands_where_the_pose_wants_it() {
        let from = game_item(1., 0.2, 0.4, None);
        let to = Place {
            at: [0.1, -0.2, -0.9],
            turn: Turn::part([0.4, -1.2, 0.6]),
            scale: 0.9,
        };
        let place = to.with(from.back());
        let [x, y, z] = place.turn.display_angles();
        let sent = Place {
            turn: Turn::display([x, y, z]),
            ..place
        };
        let p = [0.3, 0.1, -0.2];
        assert!(length(sub(sent.with(from).point(p), to.point(p))) < 1e-3);
    }
}
