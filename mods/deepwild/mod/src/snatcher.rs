//! The Vine Snatcher, a plant that hunts. It hangs from the moss above low passages or stands on the moss below.
mod hunt;
pub mod rig;
pub mod swallow;

use crate::{
    meals, mob_models,
    mobs::{self, Home, Player, Point, Settler, animate, distance, players, stack},
};
use hunt::{Plant, Snare, Spot};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:vine_snatcher";
const FRUIT: &str = "deepwild:snatcher_fruit";
/// Ticks a new one needs to rise out of the moss.
const SPROUTS: i64 = 65;
const SETTLER: Settler = Settler {
    id: ID,
    home: Home::Biome(crate::garden::ID),
    size: [1.2, 3.],
    apart: 20.,
    most: 1,
    above: 12,
};
/// Open blocks under a ceiling from which the vines still reach a player.
const LOW: std::ops::RangeInclusive<i32> = 5..=7;

#[derive(Clone, Copy, Default)]
struct State {
    spot: Option<Spot>,
    snare: Snare,
}
static PLANTS: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    if kind == ID {
        PLANTS.lock().unwrap().insert(id, State::default());
    }
}
pub fn leave(id: u32) {
    PLANTS.lock().unwrap().remove(&id);
}
pub fn clear() {
    PLANTS.lock().unwrap().clear();
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    if let Some(e) = h.entity(event.entity)
        && let (Some(level), Some(pos)) = (e.level(h), e.position(h))
        && let Ok(Some(loot)) =
            level.roll_loot(h, "deepwild:entities/vine_snatcher", pos, None, None)
    {
        let drop = |stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10);
        event.drops.extend(loot.into_iter().map(drop));
    }
}

/// Shears free whoever hangs in the vines. Any other hand on the shut bud wakes it.
pub fn interact(
    h: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != ID {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    let pos = e.position(h)?;
    if who.is_spectator(h)? || !e.is_alive(h)? || distance(pos, who.entity().position(h)?) > 6. {
        return None;
    }
    let mut state = *PLANTS.lock().unwrap().get(&e.id())?;
    let spot = state.spot?;
    let level = e.level(h)?;
    let now = level.game_time(h)?;
    let sheared = event
        .stack
        .is_some_and(|s| s.item().id(h) == "minecraft:shears")
        && state.snare.cut(h, Plant { mob: e, spot }, now);
    if sheared {
        for (id, count) in [("minecraft:vine", 2), (FRUIT, 1)] {
            if let Some(stack) = stack(h, id, count) {
                let _ = level.spawn_item(h, pos[0], pos[1] + 1.25, pos[2], stack, 5);
            }
        }
        e.play_sound(h, "minecraft:entity.sheep.shear", 1., 0.8);
        mobs::wear(h, who, event.hand);
    } else if !state.snare.poke() {
        return None;
    }
    *PLANTS.lock().unwrap().get_mut(&e.id())? = state;
    Some(InteractionResult::Consume)
}

/// Roots a new plant or finds out where a loaded one stands.
fn settle(
    h: &mut dyn ServerHost,
    l: LevelRef,
    e: EntityRef,
    pos: Point,
    now: i64,
) -> Option<State> {
    h.mob(e)?.set_no_ai(h, true);
    let [x, y, z] = pos;
    let below = [x - 0.2, y - 0.1, z - 0.2, x + 0.2, y, z + 0.2];
    let rooted = e.on_ground(h) == Some(true)
        || l.collision_boxes(h, below)
            .is_some_and(|boxes| !boxes.is_empty());
    e.set_no_gravity(h, true);
    let skins = crate::models::all().find(|m| ID.ends_with(m.id))?.skins;
    let skin = match e.uuid(h).unwrap_or_default() % 6 {
        rare @ (0 | 1) => skins[rare as usize + 1],
        _ => skins[0],
    };
    let mut sprouts = false;
    let _ = mob_models::look(h, e, |look| {
        sprouts = rooted && !look.rooted;
        look.rooted = rooted;
        look.prey = None;
        look.skin = skin.into();
        look.clip.clear();
    });
    let mut state = State {
        spot: Some(Spot { at: pos, rooted }),
        ..State::default()
    };
    if sprouts {
        state.snare.sleep(now + SPROUTS);
        animate(h, e, "grow", now);
    }
    Some(state)
}

impl State {
    fn step(
        &mut self,
        h: &mut dyn ServerHost,
        l: LevelRef,
        e: EntityRef,
        now: i64,
        players: &[Player],
    ) -> Option<()> {
        let pos = e.position(h)?;
        let Some(spot) = &mut self.spot else {
            *self = settle(h, l, e, pos, now)?;
            return Some(());
        };
        // Whoever bumps into the plant shifts it a little. A command takes it further, and there it stays.
        if distance(spot.at, pos) >= 1. {
            spot.at = pos;
        } else if spot.at != pos {
            e.teleport_to(h, spot.at, None);
        }
        e.set_velocity(h, [0.; 3]);
        self.snare.step(
            h,
            Plant {
                mob: e,
                spot: *spot,
            },
            now,
            players,
        )
    }
}

/// The moss a plant grows on: the floor, or a ceiling that is low enough.
fn seat(h: &dyn ServerHost, l: LevelRef, [x, floor, z]: [i32; 3], ceiling: i32) -> Option<Point> {
    let moss = |y| mobs::name(h, l, [x, y, z]).as_deref() == Some("minecraft:moss_block");
    let y = if LOW.contains(&(ceiling - floor)) && moss(ceiling) {
        ceiling - 3
    } else if (x ^ z) & 1 == 0 && ceiling - floor >= 4 && moss(floor - 1) {
        floor
    } else {
        return None;
    };
    Some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let sample = now % 80 == 0;
    let jobs: Vec<_> = PLANTS
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, state)| {
            state.spot.is_none() || state.snare.busy() || (now + i64::from(**id)) % 5 == 0
        })
        .map(|(&id, &state)| (id, state))
        .collect();
    if jobs.is_empty() && !sample {
        return;
    }
    let peaceful = l.difficulty(h) == Some("peaceful");
    let mut players = players(h, l);
    for p in &mut players {
        p.prey &= p.who.has_item_cooldown(h, meals::DISGUISE) != Some(true);
    }
    if sample && !peaceful {
        mobs::settle(h, l, now, &players, &SETTLER, |h, open, ceiling| {
            seat(h, l, open, ceiling)
        });
    }
    // No lock spans a call into the host. A bite can remove the plant or its prey.
    for (id, mut state) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        if peaceful {
            e.discard(h);
            continue;
        }
        state.step(h, l, e, now, &players);
        if let Some(kept) = PLANTS.lock().unwrap().get_mut(&id) {
            *kept = state;
        }
    }
}
