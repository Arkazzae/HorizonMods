//! Caplings: small mushrooms that walk. They follow the one with the glowing hat in a row, dance in the fairy ring every
//! few minutes, and pull their hats down to the ground when something scares them.
use crate::{
    halls, mob_models,
    mobs::{self, Home, Player, Point, Settler, animate, distance, players, stack},
};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:capling";
const SETTLER: Settler = Settler { id: ID, home: Home::Biome(halls::ID), size: [0.6, 0.95], apart: 72., most: 7, above: 12 };
/// Its look, its hat and what it leaves behind. The first one carries the light and walks in front.
const KINDS: [[&str; 3]; 7] = [
    ["glowcap", "lamp", "deepwild:glowcap"],
    ["red", "dome", "minecraft:red_mushroom"],
    ["chanterelle", "funnel", "deepwild:chanterelle"],
    ["inkcap", "bell", "deepwild:inkcap"],
    ["warped", "slab", "minecraft:warped_fungus"],
    ["brown", "flat", "minecraft:brown_mushroom"],
    ["crimson", "tall", "minecraft:crimson_fungus"],
];
/// They dance this often and this long, and gather a while before.
const DANCES: i64 = 3600;
const DANCE: i64 = 640;
const GATHERS: i64 = 240;
/// How far from the ring they still come, and how far from its middle they dance.
const CALLS: f64 = 40.;
const ROUND: f64 = 3.4;
/// How far they look for others.
const FRIENDS: f64 = 24.;
/// Whoever wears a toadstool hat from Wardrobe is one of them: they aren't afraid, and the light walks behind.
const HAT: &str = "wardrobe:forager_hat";
const JOINS: f64 = 16.;
/// Somebody who runs scares them from here, and everybody keeps them hidden from here.
const SCARES: f64 = 4.5;
const LURKS: f64 = 2.5;
const HIDES: i64 = 70;
const SNEEZES: i64 = 36;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    /// Walks or rests until this tick.
    Roam(i64),
    /// Under its hat since this tick.
    Hide(i64),
    /// Its nose itches.
    Itch,
    Sneeze(i64),
    Dance,
}
#[derive(Clone, Copy, Default)]
struct State {
    act: Act,
    health: f32,
    kind: usize,
    pos: Point,
}
static CAPLINGS: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    if kind == ID {
        CAPLINGS.lock().unwrap().insert(id, State::default());
    }
}
pub fn leave(id: u32) {
    CAPLINGS.lock().unwrap().remove(&id);
}
pub fn clear() {
    CAPLINGS.lock().unwrap().clear();
}
/// Spores have burst beside it.
pub fn sneeze(id: u32) {
    if let Some(state) = CAPLINGS.lock().unwrap().get_mut(&id)
        && !matches!(state.act, Act::Start | Act::Sneeze(_))
    {
        state.act = Act::Itch;
    }
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let Some(pos) = e.position(h) else { return };
    let mut skin = String::new();
    let _ = mob_models::look(h, e, |look| skin = look.skin.clone());
    let kind = KINDS.iter().find(|kind| kind[0] == skin).unwrap_or(&KINDS[1]);
    let mushrooms = stack(h, kind[2], 1 + e.id() % 2);
    event.drops.extend(mushrooms.map(|stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10)));
}

/// The kind that is missing most among the ones around.
fn missing(near: impl Iterator<Item = usize>) -> usize {
    let mut count = [0; KINDS.len()];
    near.for_each(|kind| count[kind] += 1);
    (0..KINDS.len()).min_by_key(|kind| count[*kind]).unwrap_or_default()
}
/// Who walks in front of `me` in the row behind the closest light, or nobody.
fn ahead(me: u32, all: &BTreeMap<u32, State>) -> Option<Point> {
    let light = |state: &State| {
        let lights = all.iter().filter(|(_, other)| other.kind == 0 && other.act != Act::Start);
        let far = |other: &State| distance(other.pos, state.pos);
        let near = lights.filter(|(_, other)| far(other) < FRIENDS);
        near.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(id, _)| *id)
    };
    let own = all.get(&me).filter(|state| state.kind != 0)?;
    let first = light(own)?;
    let row = all.iter().filter(|(id, state)| **id < me && state.kind != 0 && light(state) == Some(first));
    let last = row.last().map_or(first, |(id, _)| *id);
    Some(all[&last].pos)
}
/// Where the Capling number `at` of `count` dances at this time. The ring turns slowly.
fn place(middle: Point, at: usize, count: usize, now: i64) -> Point {
    let angle = at as f64 / count.max(1) as f64 * std::f64::consts::TAU + now as f64 * 0.006;
    [middle[0] + angle.cos() * ROUND, middle[1], middle[2] + angle.sin() * ROUND]
}

/// Only reads the place that Wardrobe registers. Without that mod it is empty.
fn kin(h: &mut dyn ServerHost, e: EntityRef) -> bool {
    let hat = ItemPlace::Mod { provider: "wardrobe:hat", key: e.id().into() }.stack(h);
    hat.is_some_and(|hat| hat.item().id(h) == HAT)
}

fn hide(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
    if let Some(mob) = h.mob(e) {
        mob.stop(h);
    }
    animate(h, e, "hide", now);
    e.play_sound(h, "deepwild:entity.capling.hide", 1., 1.);
    Act::Hide(now)
}

impl State {
    fn start(&mut self, h: &mut dyn ServerHost, e: EntityRef, all: &BTreeMap<u32, Self>) -> Option<()> {
        let mob = h.mob(e)?;
        mob.set_no_ai(h, true);
        mob.set_navigation_ticks(h, true);
        let friends = all.iter().filter(|(id, other)| {
            **id != e.id() && other.act != Act::Start && distance(other.pos, self.pos) < FRIENDS * 2.
        });
        let new = missing(friends.map(|(_, other)| other.kind));
        let mut kind = new;
        let _ = mob_models::look(h, e, |look| {
            if look.wears.is_some() {
                kind = KINDS.iter().position(|k| k[0] == look.skin).unwrap_or(new);
            }
            look.skin = KINDS[kind][0].into();
            look.wears = Some(vec![KINDS[kind][1].into()]);
            look.clip.clear();
        });
        self.kind = kind;
        Some(())
    }

    fn step(
        &mut self,
        h: &mut dyn ServerHost,
        e: EntityRef,
        l: LevelRef,
        now: i64,
        strangers: &[Player],
        kin: &[Player],
        all: &BTreeMap<u32, Self>,
    ) -> Option<()> {
        let pos = self.pos;
        let mob = h.mob(e)?;
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        let mix = mobs::mix(e, now);
        let scared = hit
            || strangers.iter().any(|p| {
                distance(p.pos, pos) < SCARES && !p.quiet && p.entity.is_sprinting(h) == Some(true)
            });
        let ring = halls::ring(pos).filter(|ring| distance(*ring, pos) < CALLS);
        let left = DANCES - now.rem_euclid(DANCES);
        self.act = match self.act {
            Act::Start => {
                self.start(h, e, all)?;
                Act::Roam(now)
            }
            Act::Hide(since) => {
                let alone = !strangers.iter().any(|p| distance(p.pos, pos) < LURKS && !p.quiet);
                if scared {
                    Act::Hide(now)
                } else if now >= since + HIDES && alone {
                    animate(h, e, "", now);
                    Act::Roam(now + 20)
                } else {
                    self.act
                }
            }
            _ if scared => hide(h, e, now),
            Act::Itch => {
                mob.stop(h);
                animate(h, e, "sneeze", now);
                Act::Sneeze(now)
            }
            Act::Sneeze(since) if now < since + SNEEZES => {
                if now - since == 20 {
                    e.play_sound(h, "deepwild:entity.capling.sneeze", 1., 1.);
                    halls::spores::cloud(h, l, [pos[0], pos[1] + 0.5, pos[2]]);
                }
                self.act
            }
            // The last part of the time is for the dance, and the first for the way there.
            _ if left <= DANCE + GATHERS && ring.is_some() => {
                let middle = ring?;
                let group: Vec<_> =
                    all.iter().filter(|(_, other)| distance(other.pos, middle) < CALLS).map(|(id, _)| *id).collect();
                let at = group.iter().position(|id| *id == e.id()).unwrap_or_default();
                let to = place(middle, at, group.len(), now);
                let far = distance(to, pos);
                let dances = left <= DANCE && far < 3.;
                animate(h, e, if dances { "dance" } else { "" }, now);
                mob.move_to(h, to, if dances { 0.6 } else { 1.2 });
                if dances && at == 0 && now % 40 < 5 {
                    e.play_sound(h, "deepwild:entity.capling.sing", 0.8, 0.9 + (mix % 4) as f32 * 0.12);
                }
                if dances { Act::Dance } else { Act::Roam(now) }
            }
            Act::Roam(until) if now < until => self.act,
            _ => {
                animate(h, e, "", now);
                if mix.is_multiple_of(9) {
                    e.play_sound(h, "deepwild:entity.capling.chatter", 0.5, 1.);
                }
                let friend = kin.iter().map(|p| p.pos).filter(|at| distance(*at, pos) < JOINS);
                let friend = friend.min_by(|a, b| distance(*a, pos).total_cmp(&distance(*b, pos)));
                if let Some(ahead) = ahead(e.id(), all).or(friend) {
                    let far = distance(ahead, pos);
                    if far > 1.7 {
                        mob.move_to(h, ahead, if far > 7. { 1.5 } else { 1.1 });
                    } else if far < 1.2 {
                        mob.stop(h);
                    }
                    Act::Roam(now + 5)
                } else {
                    // The light leads around the ring and never far away from it.
                    let far = 4. + f64::from(mix >> 18 & 7);
                    let way = f64::from(mix >> 8 & 1023) / 1024. * std::f64::consts::TAU;
                    let from = ring.unwrap_or(pos);
                    mob.move_to(h, [from[0] + way.cos() * far, from[1], from[2] + way.sin() * far], 0.8);
                    Act::Roam(now + 120 + i64::from(mix >> 20 & 127))
                }
            }
        };
        Some(())
    }
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let sample = now % 80 == 20;
    let mut all = CAPLINGS.lock().unwrap().clone();
    if all.is_empty() && !sample {
        return;
    }
    let players = players(h, l);
    if sample {
        mobs::settle(h, l, now, &players, &SETTLER, |h, [x, y, z], _| {
            let soil = mobs::name(h, l, [x, y - 1, z])?;
            let soil = matches!(&*soil, "minecraft:mycelium" | "minecraft:podzol" | "minecraft:rooted_dirt");
            soil.then_some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5] as Point)
        });
    }
    let (kin, strangers): (Vec<_>, Vec<_>) = players.into_iter().partition(|p| kin(h, p.entity));
    // Where everybody is, so that they find each other. No lock spans a call into the host.
    all.retain(|id, state| {
        let e = h.entity(*id).filter(|e| e.level(h) == Some(l) && e.is_alive(h) == Some(true));
        e.and_then(|e| e.position(h)).map(|pos| state.pos = pos).is_some()
    });
    let turns = |(id, state): (&u32, &State)| {
        (state.act == Act::Start || (now + i64::from(*id)) % 5 == 0).then_some(*id)
    };
    for id in all.iter().filter_map(turns).collect::<Vec<_>>() {
        let Some(e) = h.entity(id) else { continue };
        let mut state = all[&id];
        state.step(h, e, l, now, &strangers, &kin, &all);
        all.insert(id, state);
        if let Some(kept) = CAPLINGS.lock().unwrap().get_mut(&id) {
            *kept = state;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capling(kind: usize, x: f64) -> State {
        State { act: Act::Roam(0), health: 1., kind, pos: [x, 0., 0.] }
    }

    #[test]
    fn every_kind_has_its_look_and_its_hat() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        assert_eq!(model.skins.len(), KINDS.len());
        for [skin, hat, _] in KINDS {
            assert!(model.skin(skin).is_some() && model.option(hat).is_some(), "{skin} {hat}");
        }
    }

    #[test]
    fn a_group_gets_one_of_every_kind() {
        let mut group = Vec::new();
        for _ in 0..KINDS.len() {
            group.push(missing(group.clone().into_iter()));
        }
        assert_eq!(group, (0..KINDS.len()).collect::<Vec<_>>());
    }

    #[test]
    fn they_walk_in_a_row_behind_the_closest_light() {
        let all = BTreeMap::from([
            (1, capling(3, 6.)),
            (2, capling(0, 0.)),
            (3, capling(1, 2.)),
            (4, capling(0, 60.)),
            (5, capling(2, 58.)),
            (6, capling(4, 200.)),
        ]);
        let ahead = |id| ahead(id, &all).map(|pos| pos[0]);
        assert_eq!([ahead(1), ahead(3), ahead(5)], [Some(0.), Some(6.), Some(60.)]);
        assert_eq!([ahead(2), ahead(6)], [None, None], "a light leads and a lonely one roams");
    }

    #[test]
    fn dancers_share_the_ring() {
        let places: Vec<_> = (0..7).map(|at| place([10., 4., 10.], at, 7, 1234)).collect();
        for (i, a) in places.iter().enumerate() {
            assert!((distance(*a, [10., 4., 10.]) - ROUND).abs() < 1e-9);
            assert!(places[i + 1..].iter().all(|b| distance(*a, *b) > 2.));
        }
    }
}
