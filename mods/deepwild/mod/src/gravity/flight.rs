//! Floating where nothing falls. A push off a wall carries a player on until something stops them, the keys only nudge,
//! and sneaking brakes. All of it follows from the synced pull, so it is the same in a cave and with a potion.
use super::{ceiling, fauna::tardigrade, lift};
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// How much of their speed somebody keeps each tick, and what the game leaves them of it in the air.
const KEEPS: f64 = 0.985;
const DRAG: [f64; 3] = [0.91, 0.98, 0.91];
const NUDGE: f64 = 0.004;
const BRAKE: f64 = 0.86;
/// Speed of a push off a wall, how near the wall has to be, and the ticks until the next one.
const PUSH: f64 = 0.4;
const NEAR: f64 = 0.3;
const PAUSE: u32 = 8;

#[derive(Default)]
struct Keys {
    forward: f64,
    left: f64,
    jump: bool,
    sneak: bool,
    floats: bool,
    pause: u32,
}
static KEYS: Mutex<Option<Keys>> = Mutex::new(None);

fn keys() -> MutexGuard<'static, Option<Keys>> {
    KEYS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether nothing else than the pull moves this player.
fn loose(h: &dyn ClientHost, body: EntityRef) -> bool {
    !h.local_is_flying()
        && !h.local_is_fall_flying()
        && !h.local_is_swimming()
        && body.is_passenger(h) == Some(false)
        && h.local_player().is_some_and(|me| me.is_spectator(h) == Some(false))
}

/// Belongs to `movement_input`, after the ceiling has turned the keys.
pub fn steer(h: &dyn ClientHost, e: &mut MovementInputEvent) {
    let Some(body) = h.local_player().map(PlayerRef::entity) else { return };
    let mut keys = keys();
    let keys = keys.get_or_insert_default();
    keys.floats = loose(h, body) && ceiling::pull(h, body).is_some_and(|pull| pull.abs() < ceiling::WEAK);
    keys.sneak = e.sneak;
    if keys.floats {
        (keys.forward, keys.left, keys.jump) = (f64::from(e.forward), f64::from(e.strafe), e.jump);
        (e.forward, e.strafe, e.jump) = (0., 0., false);
    }
}

/// Where somebody looks, and their left.
fn ways([yaw, pitch]: [f32; 2]) -> [[f64; 3]; 2] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [[-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()], [yaw.cos(), 0., yaw.sin()]]
}

/// The next speed of somebody who floats.
fn drift(v: [f64; 3], look: [f32; 2], [forward, left]: [f64; 2], brakes: bool) -> [f64; 3] {
    let [ahead, aside] = ways(look);
    std::array::from_fn(|i| {
        let kept = v[i] / DRAG[i] * if brakes { BRAKE } else { KEEPS };
        kept + (ahead[i] * forward + aside[i] * left) * NUDGE
    })
}

/// Belongs to `local_player_moved`.
pub fn moved(h: &mut dyn ClientHost, me: PlayerRef) {
    let body = me.entity();
    let (Some(level), Some(at), Some(v)) = (body.level(h), body.position(h), body.velocity(h)) else { return };
    let mut keys = keys();
    let Some(keys) = keys.as_mut().filter(|_| loose(h, body)) else { return };
    keys.pause = keys.pause.saturating_sub(1);
    if let Some((up, top)) = lift::below(h, level, at) {
        // Who sneaks in a lift comes down with it.
        let y = lift::speed(v[1], at[1], f64::from(top), up && !keys.sneak, 1);
        h.set_local_player_velocity([v[0], y, v[2]]);
        h.reset_local_fall_distance();
        return;
    }
    let tow = tardigrade::tow(h, body, at).filter(|_| keys.floats).unwrap_or_default();
    if !keys.floats || h.local_is_on_ground() && !keys.jump && tow == [0.; 3] {
        return;
    }
    let Some(look) = h.local_rotation() else { return };
    let mut v = drift(v, look, [keys.forward, keys.left], keys.sneak);
    if keys.jump && keys.pause == 0
        && let Some([a, b, c, d, e, f]) = body.bounding_box(h).map(|[low, high]| {
            [low[0] - NEAR, low[1] - NEAR, low[2] - NEAR, high[0] + NEAR, high[1] + NEAR, high[2] + NEAR]
        })
        && level.has_collisions(h, [a, b, c, d, e, f]) == Some(true)
    {
        let [ahead, _] = ways(look);
        v = std::array::from_fn(|i| v[i] * 0.3 + ahead[i] * PUSH);
        keys.pause = PAUSE;
    }
    v = std::array::from_fn(|i| v[i] + tow[i]);
    h.reset_local_fall_distance();
    h.set_local_player_velocity(v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_push_carries_far_and_sneaking_stops_it() {
        let after = |brakes| {
            let (mut v, mut way) = ([0., 0., PUSH], 0.);
            for _ in 0..60 {
                // The game slows a body down after each move.
                way += v[2];
                v = drift([v[0] * DRAG[0], v[1] * DRAG[1], v[2] * DRAG[2]], [0., 0.], [0.; 2], brakes);
            }
            way
        };
        assert!(after(false) > 15. && after(true) < 3.5, "{} {}", after(false), after(true));
    }

    #[test]
    fn the_keys_lead_where_one_looks() {
        // Yaw 0 is south, a pitch of -90 looks up, and the left of south is east.
        let [x, y, z] = drift([0.; 3], [0., -90.], [1., 0.], false);
        assert!(y > 0.0039 && x.abs() + z.abs() < 1e-9);
        assert!(drift([0.; 3], [0., 0.], [0., 1.], false)[0] > 0.0039);
    }
}
