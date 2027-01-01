//! The Pill Bug lives on mold. It rolls up when it is hit or pushed, and rolls a clean path through the mold in its way.
use crate::{
    Pos,
    halls::{self, mold},
    mob_models,
    mobs::{self, Home, Player, Point, Settler, animate, distance, players, stack},
};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:pill_bug";
const SETTLER: Settler = Settler { id: ID, home: Home::Biome(halls::ID), size: [0.9, 0.7], apart: 32., most: 2, above: 12 };
/// Ticks: rolling up, rolling and opening again.
const CURLS: i64 = 14;
const ROLLS: i64 = 45;
const OPENS: i64 = 28;
const SPEED: f64 = 0.36;
/// What the shell lets through while it is rolled up.
const SHELL: f32 = 0.15;
/// How far it smells mold, how long a meal takes and how long it lasts.
const SMELLS: i32 = 7;
const EATS: i64 = 48;
const FULL: i64 = 600;
/// One of so many patches of mold leaves bone meal.
const LEAVES: u32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    /// Walks or rests until this tick.
    Roam(i64),
    /// On its way to mold, for so long at most.
    Seek(Pos, i64),
    Graze(Pos, i64),
    /// Rolls up until this tick and then rolls that way.
    Curl(i64, [f64; 2]),
    Roll(i64, [f64; 2]),
    Open(i64),
}
#[derive(Clone, Copy, Default)]
struct State {
    act: Act,
    health: f32,
    hungry: i64,
}
static BUGS: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    if kind == ID {
        BUGS.lock().unwrap().insert(id, State::default());
    }
}
pub fn leave(id: u32) {
    BUGS.lock().unwrap().remove(&id);
}
pub fn clear() {
    BUGS.lock().unwrap().clear();
}

pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    let state = BUGS.lock().unwrap().get(&(e.entity as u32)).copied();
    if e.kind == ID && state.is_some_and(|state| matches!(state.act, Act::Curl(..) | Act::Roll(..))) {
        e.container.set_new_damage(e.container.new_damage() * SHELL);
    }
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let loot = level.roll_loot(h, "deepwild:entities/pill_bug", pos, None, None);
    let drop = |stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10);
    event.drops.extend(loot.ok().flatten().unwrap_or_default().into_iter().map(drop));
}

/// The way from one point to another on the ground, one block long.
fn way(from: Point, to: Point) -> [f64; 2] {
    let [x, z] = [to[0] - from[0], to[2] - from[2]];
    let far = x.hypot(z);
    if far < 1e-3 { [1., 0.] } else { [x / far, z / far] }
}

/// A push with an empty hand sends it rolling.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != ID || event.hand != Hand::Main || event.stack.is_some() {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    let (pos, from) = (e.position(h)?, who.entity().position(h)?);
    if who.is_spectator(h)? || !e.is_alive(h)? || distance(pos, from) > 6. {
        return None;
    }
    let now = e.level(h)?.game_time(h)?;
    let act = curl(h, e, pos, way(from, pos), now);
    BUGS.lock().unwrap().get_mut(&e.id())?.act = act;
    Some(InteractionResult::Consume)
}

fn curl(h: &mut dyn ServerHost, e: EntityRef, pos: Point, to: [f64; 2], now: i64) -> Act {
    if let Some(mob) = h.mob(e) {
        mob.stop(h);
    }
    mobs::face(h, e, pos, [pos[0] + to[0], pos[1], pos[2] + to[1]]);
    animate(h, e, "curl", now);
    e.play_sound(h, "deepwild:entity.pill_bug.curl", 1., 1.);
    Act::Curl(now + CURLS, to)
}

/// Takes the mold away, which sometimes leaves bone meal.
fn eat(h: &mut dyn ServerHost, l: LevelRef, at: Pos, luck: u32) -> bool {
    let eaten = mold::clear(h, l, at);
    if eaten
        && luck.is_multiple_of(LEAVES)
        && let Some(meal) = stack(h, "minecraft:bone_meal", 1)
    {
        let [x, y, z] = at.map(f64::from);
        let _ = l.spawn_item(h, x + 0.5, y + 0.3, z + 0.5, meal, 10);
    }
    eaten
}
/// The closest mold it smells.
fn smell(h: &dyn ServerHost, l: LevelRef, pos: Point) -> Option<Pos> {
    let [x, y, z] = pos.map(|n| n.floor() as i32);
    let near = -SMELLS..=SMELLS;
    let around = near.clone().flat_map(|a| (-2..=2).flat_map({
        let near = near.clone();
        move |b| near.clone().map(move |c| [a, b, c])
    }));
    let mut around: Vec<_> = around.collect();
    around.sort_by_key(|at| at.iter().map(|n| n * n).sum::<i32>());
    let mut around = around.into_iter().map(|[a, b, c]| [x + a, y + b, z + c]);
    around.find(|at| l.is_loaded(h, *at) && mold::at(h, l, *at).is_some())
}

impl State {
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        let mob = h.mob(e)?;
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        let mix = mobs::mix(e, now);
        let middle = |at: Pos| [f64::from(at[0]) + 0.5, f64::from(at[1]), f64::from(at[2]) + 0.5];
        self.act = match self.act {
            Act::Start => {
                mob.set_no_ai(h, true);
                mob.set_navigation_ticks(h, true);
                let chalk = e.uuid(h).unwrap_or_default() % 9 == 0;
                let _ = mob_models::look(h, e, |look| {
                    look.skin = if chalk { "chalk" } else { "" }.into();
                    look.clip.clear();
                });
                Act::Roam(now + 20)
            }
            Act::Curl(until, to) if now >= until => {
                animate(h, e, "roll", now);
                e.play_sound(h, "deepwild:entity.pill_bug.roll", 1., 1.);
                Act::Roll(now + ROLLS, to)
            }
            Act::Curl(..) => self.act,
            Act::Roll(until, to) => {
                let [x, y, z] = pos.map(|n| (n + 0.01).floor() as i32);
                for (a, b, c) in (-1..=1).flat_map(|a| (-1..=1).flat_map(move |b| (-1..=1).map(move |c| (a, b, c)))) {
                    eat(h, l, [x + a, y + b, z + c], mix.rotate_left((a * 9 + b * 3 + c + 13) as u32));
                }
                if now >= until {
                    animate(h, e, "uncurl", now);
                    Act::Open(now + OPENS)
                } else {
                    let fall = e.velocity(h).map_or(0., |v| v[1]);
                    e.set_velocity(h, [to[0] * SPEED, fall, to[1] * SPEED]);
                    self.act
                }
            }
            _ if hit => {
                let from = players.iter().map(|p| p.pos).min_by(|a, b| distance(*a, pos).total_cmp(&distance(*b, pos)));
                curl(h, e, pos, way(from.unwrap_or(pos), pos), now)
            }
            Act::Seek(at, until) if now < until && mold::at(h, l, at).is_some() => {
                if distance(middle(at), pos) < 1.6 {
                    mob.stop(h);
                    mobs::face(h, e, pos, middle(at));
                    animate(h, e, "graze", now);
                    e.play_sound(h, "deepwild:entity.pill_bug.graze", 0.7, 1.);
                    Act::Graze(at, now + EATS)
                } else {
                    self.act
                }
            }
            Act::Roam(until) | Act::Graze(_, until) | Act::Open(until) if now < until => self.act,
            Act::Graze(at, _) => {
                self.hungry = now + FULL + i64::from(mix >> 9 & 255);
                eat(h, l, at, mix);
                animate(h, e, "", now);
                Act::Roam(now + 30)
            }
            _ => {
                animate(h, e, "", now);
                if now >= self.hungry
                    && let Some(at) = smell(h, l, pos)
                {
                    mob.move_to(h, middle(at), 1.);
                    Act::Seek(at, now + 240)
                } else {
                    let way = f64::from(mix >> 8 & 1023) / 1024. * std::f64::consts::TAU;
                    let far = 2. + f64::from(mix >> 18 & 3);
                    mob.move_to(h, [pos[0] + way.cos() * far, pos[1], pos[2] + way.sin() * far], 0.8);
                    Act::Roam(now + 60 + i64::from(mix >> 20 & 63))
                }
            }
        };
        Some(())
    }
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let sample = now % 80 == 60;
    // A ball moves every tick.
    let due = |(id, state): &(&u32, &State)| {
        matches!(state.act, Act::Start | Act::Curl(..) | Act::Roll(..)) || (now + i64::from(**id)) % 5 == 0
    };
    let jobs: Vec<_> = BUGS.lock().unwrap().iter().filter(due).map(|(&id, &state)| (id, state)).collect();
    if jobs.is_empty() && !sample {
        return;
    }
    let players = players(h, l);
    if sample {
        mobs::settle(h, l, now, &players, &SETTLER, |h, at @ [x, y, z], _| {
            let at = [f64::from(at[0]) + 0.5, f64::from(at[1]), f64::from(at[2]) + 0.5] as Point;
            let soil = mobs::name(h, l, [x, y - 1, z])?;
            let soil = matches!(&*soil, "minecraft:mycelium" | "minecraft:podzol");
            // Where its food is.
            (soil && smell(h, l, at).is_some()).then_some(at)
        });
    }
    // No lock spans a call into the host.
    for (id, mut state) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        state.step(h, e, l, now, &players);
        if let Some(kept) = BUGS.lock().unwrap().get_mut(&id) {
            *kept = state;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_push_goes_away_from_whoever_pushes() {
        assert_eq!(way([0., 5., 0.], [0., 0., 4.]), [0., 1.]);
        assert_eq!(way([3., 0., 0.], [1., 0., 0.]), [-1., 0.]);
        assert_eq!(way([1., 0., 1.], [1., 0., 1.]), [1., 0.]);
    }

    #[test]
    fn clips_last_as_long_as_the_bug_waits() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        let ticks = |name| (model.clips[model.clip(name).unwrap()].seconds * 20.).round() as i64;
        assert_eq!([ticks("curl"), ticks("uncurl")], [CURLS, OPENS]);
    }
}
