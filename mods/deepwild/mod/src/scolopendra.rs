//! The Crystal Scolopendra, the horror of the black geode. Twelve blocks long and nearly blind, it hunts by touch. The mob
//! itself is only its head, which is all that can be hit. Everything that one sees of it hangs on a second entity.
mod body;
mod draw;
mod hunt;
mod trail;
pub mod view;
mod ways;

use crate::{
    Pos, crystal,
    mobs::{self, Home, Settler, distance, name, players, stack},
};
pub use body::ID as BODY;
use hunt::Hunter;
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:crystal_scolopendra";
const HIGH: f64 = 0.7;
const SETTLER: Settler = Settler { id: ID, home: Home::Biome(crystal::ID), size: [0.9, HIGH], apart: 64., most: 1, above: 30 };
/// Ticks for which a dead one lies around.
const LIES: i64 = 70;

#[derive(Clone, Default)]
struct State {
    hunter: Hunter,
    /// The entity that draws it, and what it was last told.
    carrier: Option<(u32, body::Body)>,
}
static ALL: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());
/// Bodies without a mob, and when they go.
static SHELLS: Mutex<Vec<(u32, i64)>> = Mutex::new(Vec::new());

/// Whether an entity may come in. A body that was saved with its chunk has no head any more.
pub fn join(h: &dyn ServerHost, e: &EntityJoinLevelEvent<'_>) -> bool {
    if e.kind == ID {
        ALL.lock().unwrap().insert(e.entity, State::default());
    }
    let marked = || h.entity(e.entity).and_then(|e| e.tags(h)).is_some_and(|tags| tags.iter().any(|tag| tag == body::MARK));
    e.kind != BODY || !e.loaded_from_disk || !marked()
}
pub fn leave(id: u32) {
    if let Some(State { carrier: Some((carrier, _)), .. }) = ALL.lock().unwrap().remove(&id) {
        SHELLS.lock().unwrap().push((carrier, i64::MIN));
    }
}
pub fn clear() {
    ALL.lock().unwrap().clear();
    SHELLS.lock().unwrap().clear();
}

/// It lives in the rock, and no fall is long for it.
pub fn unharmed(e: &LivingIncomingDamageEvent<'_>) -> bool {
    e.kind == ID && matches!(&*e.source.damage_type, "minecraft:fall" | "minecraft:in_wall" | "minecraft:cramming")
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let mut loot = level.roll_loot(h, "deepwild:entities/crystal_scolopendra", pos, None, None).ok().flatten().unwrap_or_default();
    let hue = crystal::near(h, level, pos.map(|v| v.floor() as i32)).unwrap_or(crystal::HUES[0]);
    loot.extend(stack(h, &format!("deepwild:{hue}_shard"), 4));
    // The boots of Friends & Foes are made of its plates.
    loot.extend(stack(h, "friendsandfoes:chitin_plate", 2));
    event.drops.extend(loot.into_iter().map(|stack| ItemDrop::new(stack, pos, [0., 0.1, 0.], 10)));
}

/// Under a roof close to black crystal, with room to let itself down.
fn seat(h: &dyn ServerHost, l: LevelRef, [x, floor, z]: Pos, ceiling: i32) -> Option<mobs::Point> {
    if ceiling - floor < 3 {
        return None;
    }
    let black = |n: i32| {
        let at = [x + n % 5 * 2 - 4, ceiling + n / 5 % 5 * 2 - 4, z + n / 25 * 2 - 4];
        name(h, l, at).is_some_and(|name| [crystal::BLACK, crystal::BLACK_DRUSE, crystal::BLACK_POINTED].contains(&&*name))
    };
    (0..125).any(black).then(|| [f64::from(x) + 0.5, f64::from(ceiling) - HIGH - 0.002, f64::from(z) + 0.5])
}

/// Moves the body along with the head and tells it what changed.
fn carry(h: &mut dyn ServerHost, l: LevelRef, state: &mut State, now: i64) -> Option<()> {
    let at = state.hunter.middle(now);
    let known = state.carrier.as_ref().and_then(|(id, _)| h.entity(*id)).filter(|e| e.level(h) == Some(l));
    let carrier = match known {
        Some(e) => e,
        None => {
            let data = Compound::from([("Tags".into(), Tag::List(vec![Tag::String(body::MARK.into())]))]);
            let dimension = l.dimension_id();
            let id = h.summon(dimension, BODY, at, data)?;
            state.carrier = Some((id, body::Body::default()));
            h.entity(id)?
        }
    };
    if carrier.position(h).is_none_or(|old| distance(old, at) > 0.01) {
        carrier.teleport_to(h, at, None);
    }
    let told = &mut state.carrier.as_mut()?.1;
    if *told != state.hunter.body {
        *told = state.hunter.body.clone();
        state.hunter.show(h, carrier);
    }
    Some(())
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let gone: Vec<_> = SHELLS.lock().unwrap().iter().copied().filter(|(_, until)| now >= *until).collect();
    for (id, until) in gone {
        match h.entity(id) {
            Some(e) if e.level(h) != Some(l) => continue,
            Some(e) => {
                e.discard(h);
            }
            None => {}
        }
        SHELLS.lock().unwrap().retain(|shell| *shell != (id, until));
    }
    let sample = now % 80 == 0;
    let jobs: Vec<u32> = ALL
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, state)| state.hunter.busy() || state.carrier.is_none() || (now + i64::from(**id)) % 5 == 0)
        .map(|(&id, _)| id)
        .collect();
    if jobs.is_empty() && !sample {
        return;
    }
    let peaceful = l.difficulty(h) == Some("peaceful");
    let players = players(h, l);
    if sample && !peaceful {
        mobs::settle(h, l, now, &players, &SETTLER, |h, open, ceiling| seat(h, l, open, ceiling));
    }
    // No lock spans a call into the host: a bite can end a life.
    for id in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) {
            continue;
        }
        if peaceful {
            e.discard(h);
            continue;
        }
        let Some(mut state) = ALL.lock().unwrap().get(&id).cloned() else { continue };
        if e.is_alive(h) != Some(true) {
            // What falls down is the body, which stays for a while.
            if let Some((carrier, _)) = state.carrier.take() {
                state.hunter.die(now);
                if let Some(carrier) = h.entity(carrier) {
                    state.hunter.show(h, carrier);
                }
                SHELLS.lock().unwrap().push((carrier, now + LIES));
                ALL.lock().unwrap().remove(&id);
            }
            continue;
        }
        state.hunter.step(h, l, e, now, &players);
        let place = state.hunter.place(now);
        if e.position(h).is_none_or(|old| distance(old, place) > 0.01) {
            e.teleport_to(h, place, None);
        }
        e.set_velocity(h, [0.; 3]);
        e.set_fall_distance(h, 0.);
        carry(h, l, &mut state, now);
        if let Some(kept) = ALL.lock().unwrap().get_mut(&id) {
            *kept = state;
        }
    }
}
