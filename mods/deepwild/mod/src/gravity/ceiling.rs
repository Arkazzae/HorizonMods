//! Walking on ceilings. Where gravity points up, the game carries a player to the ceiling by itself. This turns them
//! head down there: the view, the keys, the steps and the jump. All of it follows from one synced attribute, so it works
//! for whatever turns gravity.
use super::field::GRAVITY;
use crate::achievements::earn;
use mod_api::*;
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Instant,
};

const SCALE: &str = "minecraft:scale";
/// Weaker pulls leave a player the way they are, so that nobody tumbles while they float.
pub const WEAK: f64 = 0.004;
/// The game measures a body again only when its pose or its scale changes. This much scale is too little to see, and tells
/// other players' games who hangs head down.
const MARK: f64 = 1. / 1024.;
/// Ticks for half a turn of the view.
const TICKS: f32 = 14.;
/// Speed of a jump without any effects.
const LEAP: f64 = 0.42;

#[derive(Default)]
struct View {
    /// How far the view has turned, from 0 to 1, a tick ago and now.
    turned: [f32; 2],
    upside_down: bool,
    /// Whether the feet are on a ceiling.
    stands: bool,
    leaps: bool,
}

static VIEW: Mutex<View> =
    Mutex::new(View { turned: [0.; 2], upside_down: false, stands: false, leaps: false });

fn view() -> MutexGuard<'static, View> {
    VIEW.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Which way up a body is under this pull. Before, it was `now`.
fn upside_down(pull: f64, now: bool) -> bool {
    if pull.abs() < WEAK { now } else { pull < 0. }
}

pub fn pull(h: &dyn Host, e: EntityRef) -> Option<f64> {
    LivingRef::new(e).attribute_value(h, GRAVITY)
}

/// Belongs to `player_tick_post` on the server.
pub fn mark(h: &mut dyn ServerHost, who: PlayerRef) {
    let living = LivingRef::new(who.entity());
    let Some(pull) = pull(h, who.entity()) else { return };
    let Ok(id) = Identifier::parse("deepwild:head_down") else { return };
    let marked = living.attribute_modifiers(h, SCALE).is_some_and(|all| all.iter().any(|m| m.id == id));
    let down = upside_down(pull, marked);
    if down && marked && who.entity().on_ground(h) == Some(true) && who.entity().level(h).and_then(|l| l.game_time(h)).is_some_and(|now| now % 20 == 0) {
        earn(h, who, "deepwild:ceiling");
    }
    if down && !marked {
        let modifier = AttributeModifier::new(id, MARK, AttributeOperation::AddMultipliedTotal);
        living.add_attribute_modifier(h, SCALE, modifier, ModifierLifetime::Transient);
    } else if marked && !down {
        living.remove_attribute_modifier(h, SCALE, &id);
    }
}

/// The eyes are as far from the ceiling as they are from the floor otherwise.
pub fn size(h: &dyn Host, e: &mut EntitySizeEvent<'_>) {
    if e.entity.kind(h).is_some_and(|kind| kind.id(h) == "minecraft:player")
        && pull(h, e.entity).is_some_and(|pull| pull < -WEAK)
    {
        let [_, height, eyes] = *e.size;
        e.size[2] = height - eyes;
    }
}

/// Belongs to `client_tick_post`.
pub fn client_tick(h: &dyn ClientHost) {
    let mut view = view();
    let Some(me) = h.local_player() else {
        *view = View::default();
        return;
    };
    let free = h.local_is_flying() || me.is_spectator(h) != Some(false);
    let down = upside_down(pull(h, me.entity()).unwrap_or_default(), view.upside_down);
    view.upside_down = down && !free;
    let [_, now] = view.turned;
    let step = if view.upside_down { 1. } else { -1. } / TICKS;
    view.turned = [now, (now + step).clamp(0., 1.)];
}

fn eased(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

pub fn roll(e: &mut CameraRollEvent) {
    let [old, new] = view().turned;
    e.roll += 180. * eased(old + (new - old) * e.partial);
}

/// Turns a move of the mouse with the view: right stays right on the screen.
fn rolled([x, y]: [f64; 2], angle: f64) -> [f64; 2] {
    let (sin, cos) = angle.sin_cos();
    [x * cos - y * sin, x * sin + y * cos]
}

pub fn look(e: &mut PlayerTurnEvent) {
    let angle = f64::from(eased(view().turned[1])) * std::f64::consts::PI;
    [e.xo, e.yo] = rolled([e.xo, e.yo], angle);
}

pub fn steer(e: &mut MovementInputEvent) {
    let mut view = view();
    e.strafe *= 1. - 2. * eased(view.turned[1]);
    if view.upside_down {
        view.leaps = e.jump && view.stands;
        e.jump = false;
    }
}

/// Belongs to `local_player_moved`, so that the server hears about it with the same step.
pub fn moved(h: &mut dyn ClientHost, me: PlayerRef) {
    let mut view = view();
    view.stands = false;
    if !view.upside_down {
        return;
    }
    let body = me.entity();
    let (Some(level), Some([low, high])) = (body.level(h), body.bounding_box(h)) else { return };
    let above = [low[0], high[1], low[2], high[0], high[1] + 0.01, high[2]];
    let Some([x, y, z]) = body.velocity(h) else { return };
    if y < 0. || level.has_collisions(h, above) != Some(true) {
        return;
    }
    h.reset_local_fall_distance();
    if std::mem::take(&mut view.leaps) {
        // A sprint carries a jump further, as it does on the floor.
        let push = if body.is_sprinting(h) == Some(true) { 0.2 } else { 0. };
        let yaw = f64::from(h.local_rotation().map_or(0., |[yaw, _]| yaw)).to_radians();
        h.set_local_player_velocity([x - yaw.sin() * push, -LEAP, z + yaw.cos() * push]);
        return;
    }
    view.stands = true;
    h.set_local_player_on_ground(true);
}

/// How far each player's body has turned over, and when that was.
static BODIES: Mutex<Option<HashMap<u128, (f32, Instant)>>> = Mutex::new(None);
/// How far a body that hangs head down is moved, in pixels of its model, so that its feet touch the ceiling.
const HANGS: f32 = 6.7;

/// Whether a body this tall has the mark. The heights are those of a player who stands, sneaks, or swims.
fn marked(tall: f64) -> bool {
    [1.8, 1.5, 0.6].iter().any(|usual| (tall / usual - 1. - MARK).abs() < MARK / 4.)
}

/// Belongs to `set_player_pose`: others, and oneself from outside, stand on the ceiling too.
pub fn pose(h: &dyn Host, e: &mut SetPlayerPoseEvent<'_>) {
    let mut bodies = BODIES.lock().unwrap_or_else(PoisonError::into_inner);
    let bodies = bodies.get_or_insert_default();
    let tall = e.player_ref.entity().bounding_box(h).map(|[low, high]| high[1] - low[1]);
    let down = tall.is_some_and(marked);
    let (id, now) = (e.player_ref.uuid(), Instant::now());
    let turned = match bodies.get(&id) {
        Some((old, since)) => {
            let step = now.duration_since(*since).as_secs_f32() * 20. / TICKS;
            (old + if down { step } else { -step }).clamp(0., 1.)
        }
        None => f32::from(u8::from(down)),
    };
    bodies.insert(id, (turned, now));
    if turned == 0. {
        return;
    }
    let part = eased(turned);
    let mut root = PartPose::ZERO;
    (root.y, root.z_rot) = (-HANGS * part, std::f32::consts::PI * part);
    let _ = e.pose.set_root(root);
    if let Some(mut head) = e.pose.vanilla(HumanoidPart::Head) {
        // The head still looks where it did.
        let back = 1. - 2. * part;
        (head.x_rot, head.y_rot) = (head.x_rot * back, head.y_rot * back);
        let _ = e.pose.set(HumanoidPart::Head, head);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floating_turns_nobody_over() {
        assert!(upside_down(-0.08, false) && !upside_down(0.08, true));
        assert!(upside_down(0., true) && !upside_down(0., false));
    }

    #[test]
    fn only_the_mark_tells_who_hangs() {
        assert!([1.8, 1.5, 0.6].iter().all(|tall| marked(tall * (1. + MARK)) && !marked(*tall)));
        // The game keeps sizes as small floats.
        assert!(marked(f64::from(1.8_f32 * (1. + MARK as f32))) && !marked(f64::from(1.8_f32)));
    }

    #[test]
    fn the_mouse_follows_the_screen() {
        let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-9;
        let half = std::f64::consts::PI;
        assert!(near(rolled([3., 1.], 0.), [3., 1.]));
        assert!(near(rolled([3., 1.], half), [-3., -1.]));
        // On its side the world's down is at the right of the screen.
        assert!(near(rolled([1., 0.], half / 2.), [0., 1.]));
    }
}
