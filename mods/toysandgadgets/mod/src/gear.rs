use crate::MOD_ID;
use mod_api::*;
pub(super) fn held(host: &dyn Host, player: PlayerRef, hand: mod_api::Hand) -> Option<String> {
    let stack = LivingRef::new(player.entity()).hand_item(host, hand)?;
    let id = stack.item().id(host).to_string();
    Some(id.strip_prefix(MOD_ID)?.strip_prefix(':')?.to_owned())
}
pub(super) fn near_block(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    let min = at.map(|v| v - 0.2);
    let max = at.map(|v| v + 0.2);
    level
        .collision_boxes(host, [min[0], min[1], min[2], max[0], max[1], max[2]])
        .is_some_and(|b| !b.is_empty())
}

/// Check the footprint once. The top of a block exactly two below is allowed.
fn room(host: &dyn ClientHost, level: LevelRef, [x, y, z]: [f64; 3]) -> f64 {
    let clear = crate::tuning::glider::OPEN_ROOM;
    let below = [
        x - 0.299,
        y - clear + 1e-5,
        z - 0.299,
        x + 0.299,
        y,
        z + 0.299,
    ];
    if level
        .collision_boxes(host, below)
        .is_some_and(|boxes| boxes.is_empty())
    {
        clear
    } else {
        0.
    }
}

use crate::{
    TICK,
    glider::{Glider, GliderEvent, GliderInput},
    heading_of, lock,
};
use std::sync::{LazyLock, Mutex};

/// How a glider looks at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    /// 0 is folded, 1 is spread.
    pub open: f32,
    /// Leaning into the turn, from -1 (right) to 1 (left).
    pub bank: f32,
    /// Blocks per second.
    pub speed: f32,
    /// Pulled up to slow down, 0 to 1.
    pub flare: f32,
    /// Seconds since it was opened.
    pub aloft: f32,
}
impl Flight {
    /// A tick later. `air` has the bank, the speed and the flare while it flies.
    fn next(self, air: Option<[f32; 3]>) -> Self {
        let open = (self.open + if air.is_some() { 0.1 } else { -0.13 }).clamp(0., 1.);
        if open == 0. {
            return Self::default();
        }
        // Folded in a turn, it stands up while it closes.
        let [bank, speed, flare] = air.unwrap_or([self.bank * 0.7, self.speed * 0.8, 0.]);
        Self {
            open,
            bank,
            speed,
            flare: crate::feel::mix(self.flare, flare, 0.3),
            aloft: self.aloft + TICK as f32,
        }
    }
    fn between([a, b]: [Self; 2], partial: f32) -> Self {
        let at = |of: fn(&Self) -> f32| crate::feel::mix(of(&a), of(&b), partial);
        Self {
            open: at(|f| f.open),
            bank: at(|f| f.bank),
            speed: at(|f| f.speed),
            flare: at(|f| f.flare),
            aloft: at(|f| f.aloft),
        }
    }
}

#[derive(Default)]
struct Wing {
    last: Option<[f64; 3]>,
    flying: Option<Glider>,
    toggle: bool,
    jumped: bool,
    /// A tick ago and now.
    seen: [Flight; 2],
}
static WING: LazyLock<Mutex<Wing>> = LazyLock::new(Mutex::default);
pub fn reset() {
    lock(&REMOTE).clear();
    *lock(&WING) = Wing::default()
}
pub fn toggle() {
    lock(&WING).toggle = true
}
pub fn view(partial: f32) -> Flight {
    Flight::between(lock(&WING).seen, partial)
}
pub fn flying() -> bool {
    lock(&WING).flying.is_some()
}

impl Wing {
    // Consume every rising edge, including the jump off a rope or the ground.
    fn open_from_back(&mut self, jump: bool, hooked: bool, worn: bool, down: f64) -> bool {
        let pressed = jump && !self.jumped;
        self.jumped = jump;
        pressed && !hooked && worn && down < 0. && self.flying.is_none()
    }
}

pub fn carry(h: &mut dyn ClientHost, p: PlayerRef, hooked: bool) {
    let e = p.entity();
    let (Some(at), Some(level), Some(turn)) = (e.position(h), e.level(h), e.rotation(h)) else {
        return;
    };
    let item = held(h, p, Hand::Main);
    let fallen = crate::server_activity::fallen(h, p.uuid());
    let mut w = lock(&WING);
    let vel = w.last.replace(at).map_or([0.; 3], |old| {
        std::array::from_fn(|i| (at[i] - old[i]) / TICK)
    });
    let click = std::mem::take(&mut w.toggle);
    let down = |name: &str| h.mapping(name).ok().flatten().is_some_and(|k| k.down);
    let (sneaks, flares) = (down("key.sneak"), down("key.back"));
    let heading = heading_of(turn[0]);
    let was = w.flying.is_some();
    let worn = crate::outfit::glider(e.id());
    let deploy = w.open_from_back(down("key.jump"), hooked, worn, vel[1]);
    if (!worn && item.as_deref() != Some("glider"))
        || hooked
        || h.local_is_on_ground()
        || e.is_passenger(h) == Some(true)
        || sneaks
        || h.local_is_flying()
        || e.is_in_water(h) == Some(true)
        || e.is_alive(h) != Some(true)
        || fallen
    {
        w.flying = None;
    } else if click && was {
        w.flying = None;
    } else if deploy || click {
        w.flying = Glider::open(vel, heading, room(h, level, at), false);
    }
    if let Some(wing) = w.flying.as_mut() {
        let input = GliderInput {
            look: [heading, f64::from(turn[1]).to_radians()],
            flare: flares,
            ..Default::default()
        };
        h.set_local_player_velocity(wing.step(&input));
        h.reset_local_fall_distance();
    }
    let flying = w.flying.is_some();
    let air = w
        .flying
        .as_ref()
        .map(|g| [g.bank as f32, g.speed as f32, f32::from(flares)]);
    let [_, was_seen] = w.seen;
    w.seen = [was_seen, was_seen.next(air)];
    drop(w);
    if was != flying || (flying && crate::now(h) % 5 == 0) {
        crate::server::send(
            h,
            if flying {
                crate::server::GLIDE
            } else {
                crate::server::FOLD
            },
        )
    }
}
pub fn moved(h: &mut dyn ClientHost, p: PlayerRef) {
    let mut w = lock(&WING);
    let Some(start) = w.last else { return };
    let Some(wing) = w.flying.as_mut() else {
        return;
    };
    let Some(end) = p.entity().position(h) else {
        return;
    };
    let wanted = wing.vel.map(|v| v * TICK);
    let moved = crate::maths::sub(end, start);
    let landed = h.local_is_on_ground() || (wanted[1] < 0. && moved[1] > wanted[1] + 1e-3);
    if matches!(
        wing.settle(wanted, moved, landed),
        Some(GliderEvent::Landed { .. })
    ) {
        w.flying = None;
        drop(w);
        crate::server::send(h, crate::server::FOLD);
    }
}

/// Another player's glider.
#[derive(Default)]
struct Other {
    /// Ticks until it folds unless its owner is heard of. A heartbeat keeps an open one visible, even when they fly into
    /// view.
    left: u8,
    /// Where they were a tick ago and where they looked.
    last: Option<([f64; 3], f32)>,
    seen: [Flight; 2],
}
static REMOTE: LazyLock<Mutex<std::collections::HashMap<u32, Other>>> =
    LazyLock::new(Mutex::default);
pub fn seen(id: u32, open: bool) {
    let mut others = lock(&REMOTE);
    if open {
        others.entry(id).or_default().left = 12;
    } else if let Some(other) = others.get_mut(&id) {
        other.left = 0;
    }
}
pub fn age_remote(h: &dyn ClientHost) {
    lock(&REMOTE).retain(|&id, other| {
        let [_, was] = other.seen;
        let now = h
            .entity(id)
            .and_then(|e| Some((e.position(h)?, e.rotation(h)?[0])));
        let air = (other.left > 0).then(|| {
            let Some(((at, yaw), (from, was_yaw))) = now.zip(other.last) else {
                return [was.bank, 9., 0.];
            };
            let turned = (yaw - was_yaw + 180.).rem_euclid(360.) - 180.;
            let speed = (crate::hook::distance(at, from) / TICK) as f32;
            [
                crate::feel::mix(was.bank, (-turned / 5.).clamp(-1., 1.), 0.2),
                crate::feel::mix(was.speed, speed.min(30.), 0.3),
                0.,
            ]
        });
        other.last = now;
        other.left = other.left.saturating_sub(1);
        other.seen = [was, was.next(air)];
        other.seen != [Flight::default(); 2] || other.left > 0
    })
}
pub fn flight(id: u32, local: bool, partial: f32) -> Flight {
    if local {
        return view(partial);
    }
    let others = lock(&REMOTE);
    let seen = others.get(&id).map(|other| other.seen);
    Flight::between(seen.unwrap_or_default(), partial)
}
pub fn deployed(h: &dyn ClientHost, o: &ItemModelOwner) -> bool {
    // Third-person render snapshots may omit the local flag, even on the view entity.
    if view(1.).open > 0.01
        && (o.is_local_player
            || h.local_player()
                .and_then(|p| p.entity().position(h))
                .is_some_and(|at| crate::hook::distance(at, o.position) < 0.1))
    {
        return true;
    }
    let ids: Vec<_> = lock(&REMOTE)
        .iter()
        .filter(|(_, other)| other.seen[1].open > 0.01)
        .map(|(&id, _)| id)
        .collect();
    ids.iter().any(|&id| {
        h.entity(id)
            .and_then(|e| e.position(h))
            .is_some_and(|at| crate::hook::distance(at, o.position) < 0.6)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn back_glider_needs_a_new_jump_during_descent() {
        let mut wing = Wing::default();
        assert!(!wing.open_from_back(true, false, true, 0.));
        assert!(!wing.open_from_back(true, false, true, -1.));
        assert!(!wing.open_from_back(false, false, true, -1.));
        // Even while falling, the first jump belongs to the hook.
        assert!(!wing.open_from_back(true, true, true, -3.));
        assert!(!wing.open_from_back(true, false, true, -3.));
        assert!(!wing.open_from_back(false, false, true, -3.));
        assert!(wing.open_from_back(true, false, true, -3.));
        assert!(!wing.open_from_back(false, false, true, -3.));
        assert!(!wing.open_from_back(true, false, false, -3.));
    }
}
