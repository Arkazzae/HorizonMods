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

/// The free height under the feet, up to a few blocks.
fn room(host: &dyn ClientHost, level: LevelRef, at: [f64; 3]) -> f64 {
    for step in 1..=16 {
        let down = f64::from(step) * 0.25;
        let spot = [
            at[0],
            at[1] - down,
            at[2],
            at[0] + 0.01,
            at[1] - down + 0.25,
            at[2] + 0.01,
        ];
        if level
            .collision_boxes(host, spot)
            .is_some_and(|b| !b.is_empty())
        {
            return down - 0.25;
        }
    }
    4.0
}

use crate::{
    TICK,
    glider::{Glider, GliderEvent, GliderInput},
    heading_of, lock,
};
use std::sync::{LazyLock, Mutex};

#[derive(Default)]
struct Wing {
    last: Option<[f64; 3]>,
    flying: Option<Glider>,
    toggle: bool,
    open: f32,
}
static WING: LazyLock<Mutex<Wing>> = LazyLock::new(Mutex::default);
pub fn reset() {
    lock(&REMOTE).clear();
    *lock(&WING) = Wing::default()
}
pub fn toggle() {
    lock(&WING).toggle = true
}
pub fn view() -> (f32, f32, f32) {
    let w = lock(&WING);
    (
        w.open,
        w.flying.as_ref().map_or(0., |g| g.bank as f32),
        w.flying.as_ref().map_or(0., |g| g.speed as f32),
    )
}
pub fn carry(h: &mut dyn ClientHost, p: PlayerRef) {
    let e = p.entity();
    let (Some(at), Some(level), Some(turn)) = (e.position(h), e.level(h), e.rotation(h)) else {
        return;
    };
    let item = held(h, p, Hand::Main);
    let mut w = lock(&WING);
    let vel = w.last.replace(at).map_or([0.; 3], |old| {
        std::array::from_fn(|i| (at[i] - old[i]) / TICK)
    });
    let click = std::mem::take(&mut w.toggle);
    let keys = |name: &str| h.mapping(name).ok().flatten().is_some_and(|k| k.down);
    let heading = heading_of(turn[0]);
    let was = w.flying.is_some();
    if item.as_deref() != Some("glider")
        || e.is_passenger(h) == Some(true)
        || keys("key.sneak")
        || h.local_is_flying()
        || e.is_in_water(h) == Some(true)
        || e.is_alive(h) != Some(true)
    {
        w.flying = None;
    } else if click && w.flying.take().is_none() {
        w.flying = Glider::open(vel, heading, room(h, level, at), false);
    }
    if let Some(wing) = w.flying.as_mut() {
        let input = GliderInput {
            look: [heading, f64::from(turn[1]).to_radians()],
            flare: keys("key.back"),
            ..Default::default()
        };
        let wanted = wing.step(&input);
        let _ = h.move_local_player_by(wanted);
        let after = e.position(h).unwrap_or(at);
        h.set_local_player_velocity([0.; 3]);
        let moved = [0, 1, 2].map(|i| after[i] - at[i]);
        let landed =
            e.on_ground(h) == Some(true) || (wanted[1] < 0. && moved[1] > wanted[1] + 1e-3);
        if matches!(
            wing.settle(wanted, moved, landed),
            Some(GliderEvent::Landed { .. })
        ) {
            w.flying = None
        }
    }
    let flying = w.flying.is_some();
    w.open = (w.open + if flying { 0.12 } else { -0.15 }).clamp(0., 1.);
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
// A heartbeat keeps another player's open wing visible, even when they fly into view.
static REMOTE: LazyLock<Mutex<std::collections::HashMap<u32, u8>>> = LazyLock::new(Mutex::default);
pub fn seen(id: u32, open: bool) {
    if open {
        lock(&REMOTE).insert(id, 12);
    } else {
        lock(&REMOTE).remove(&id);
    }
}
pub fn age_remote() {
    lock(&REMOTE).retain(|_, age| {
        *age -= 1;
        *age > 0
    })
}
pub fn flight(id: u32, local: bool) -> (f32, f32, f32) {
    if local {
        view()
    } else if lock(&REMOTE).contains_key(&id) {
        (1., 0., 7.)
    } else {
        (0., 0., 0.)
    }
}
pub fn deployed(h: &dyn ClientHost, o: &ItemModelOwner) -> bool {
    // Third-person render snapshots may omit the local flag, even on the view entity.
    if view().0 > 0.01
        && (o.is_local_player
            || h.local_player()
                .and_then(|p| p.entity().position(h))
                .is_some_and(|at| crate::hook::distance(at, o.position) < 0.1))
    {
        return true;
    }
    let ids = lock(&REMOTE).keys().copied().collect::<Vec<_>>();
    ids.iter().any(|&id| {
        h.entity(id)
            .and_then(|e| e.position(h))
            .is_some_and(|at| crate::hook::distance(at, o.position) < 0.6)
    })
}
