//! The Crystal Sloth. It hangs under the trees of the Crystal Caves and is never in a hurry. The crystals that it eats grow
//! on its back in the same colour and can be brushed off.
use crate::{
    Pos, crystal, mob_models,
    mobs::{self, Player, Point, Settler, animate, distance, face, free, mix, name, players, stack},
};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:crystal_sloth";
/// Height of its box. It hangs from the top of it.
const HIGH: f64 = 1.3;
const SETTLER: Settler =
    Settler { id: ID, biome: crystal::ID, size: [0.9, HIGH], apart: 26., most: 3, above: 30 };
/// Followed by the game time at which its crystals are ripe again.
const BARE: &str = "deepwild_bare_";
const REGROWS: i64 = 6000;
/// Blocks per tick along a tree, up to one from below, and the fastest that it falls.
const CLIMBS: f64 = 0.0135;
const RISES: f64 = 0.05;
const FALLS: f64 = 0.16;
/// It pulls itself up to a tree so many blocks above it.
const REACH: i32 = 5;
/// Ticks of its clips.
const EATS: i64 = 120;
const BRUSHES: i64 = 64;
const SHEDS: i64 = 16;
const GROWS: i64 = 60;
const WAVES: i64 = 120;
/// It greets everybody dressed as a sloth from here, and then has to think for a while.
const SEES: f64 = 9.;
const FORGETS: i64 = 900;
/// The slots of Wardrobe that make a sloth, and what belongs there in any colour. The baby is only an ornament.
const OUTFIT: [(&str, &str); 6] = [
    ("wardrobe:hat", "wardrobe:sloth_hat"),
    ("wardrobe:scarf", "wardrobe:sloth_scarf"),
    ("wardrobe:sweater", "wardrobe:sloth_sweater"),
    ("wardrobe:pants", "wardrobe:sloth_pants"),
    ("wardrobe:boots", "wardrobe:sloth_boots"),
    ("wardrobe:mittens", "wardrobe:sloth_mittens"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    /// Hangs around until this tick.
    Hang(i64),
    /// On the way to the next hold, and so many more after it.
    Climb { to: Point, way: usize, left: u32 },
    Eat { until: i64, hue: &'static str },
    /// Drops its crystals one by one.
    Brushed { until: i64, next: i64, left: u32 },
    /// The old crystals make room for others.
    Shed { until: i64, hue: &'static str },
    /// Grows crystals or waves.
    Busy(i64),
    Fall,
    /// On its back, and nothing to hold on to.
    Lie,
    Rise(Point),
}
#[derive(Clone, Copy, Default)]
struct State {
    act: Act,
    /// When it waved.
    waved: i64,
}
static SLOTHS: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    if kind == ID {
        SLOTHS.lock().unwrap().insert(id, State::default());
    }
}
pub fn leave(id: u32) {
    SLOTHS.lock().unwrap().remove(&id);
}
pub fn clear() {
    SLOTHS.lock().unwrap().clear();
}

/// It lands softly and holds its breath for as long as it takes.
pub fn unharmed(e: &LivingIncomingDamageEvent<'_>) -> bool {
    e.kind == ID && matches!(&*e.source.damage_type, "minecraft:fall" | "minecraft:drown")
}

/// The colour of its crystals and whether it has any now.
fn coat(h: &mut dyn ServerHost, e: EntityRef) -> (&'static str, bool) {
    let mut coat = (crystal::HUES[0], true);
    let _ = mob_models::look(h, e, |look| {
        let hue = crystal::HUES.into_iter().find(|hue| *hue == look.skin);
        coat = (hue.unwrap_or(crystal::HUES[0]), look.wears.as_ref().is_none_or(|w| w.iter().any(|w| w == "gems")));
    });
    coat
}
fn paint(h: &mut dyn ServerHost, e: EntityRef, hue: &str, gems: bool) {
    let _ = mob_models::look(h, e, |look| {
        look.skin = hue.into();
        let wears = look.wears.get_or_insert_default();
        wears.retain(|part| part != "gems");
        if gems {
            wears.push("gems".into());
        }
    });
}
fn shards(h: &dyn ServerHost, hue: &str, count: u32) -> Option<ItemStack> {
    stack(h, &format!("deepwild:{hue}_shard"), count)
}
/// The game time from which it can grow crystals.
fn ripe(h: &mut dyn ServerHost, e: EntityRef) -> i64 {
    let tags = e.tags(h).unwrap_or_default();
    tags.iter().filter_map(|tag| tag.strip_prefix(BARE)?.parse().ok()).max().unwrap_or(0)
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(pos), (hue, true)) = (e.position(h), coat(h, e)) else { return };
    let shards = shards(h, hue, 1 + e.id() % 3);
    event.drops.extend(shards.map(|stack| ItemDrop::new(stack, pos, [0., 0.1, 0.], 10)));
}

/// A brush takes the crystals off, and a shard of another colour changes them.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != ID {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    let pos = e.position(h)?;
    if who.is_spectator(h)? || !e.is_alive(h)? || distance(pos, who.entity().position(h)?) > 6. {
        return None;
    }
    let held = event.stack?.item().id(h).to_string();
    // A bone tames the wolf that a sloth is to the game.
    if held == "minecraft:bone" {
        return Some(InteractionResult::Fail);
    }
    let brushed = held == "minecraft:brush";
    let fed = crystal::HUES.into_iter().find(|hue| held.strip_prefix("deepwild:") == Some(&format!("{hue}_shard")));
    if !brushed && fed.is_none() {
        return None;
    }
    let act = SLOTHS.lock().unwrap().get(&e.id())?.act;
    if !matches!(act, Act::Hang(_) | Act::Climb { .. } | Act::Lie) {
        return Some(InteractionResult::Fail);
    }
    let now = e.level(h)?.game_time(h)?;
    let (hue, gems) = coat(h, e);
    let next = if let Some(new) = fed {
        if new == hue {
            return Some(InteractionResult::Fail);
        }
        if !who.is_creative(h)? {
            let living = LivingRef::new(who.entity());
            let stack = living.hand_item(h, event.hand)?;
            let _ = living.set_hand_item(h, event.hand, stack.shrink(1));
        }
        if gems {
            animate(h, e, "shed", now);
            Act::Shed { until: now + SHEDS, hue: new }
        } else {
            eat(h, e, new, now)
        }
    } else {
        if !gems {
            return Some(InteractionResult::Fail);
        }
        mobs::wear(h, who, event.hand);
        e.play_sound(h, "deepwild:entity.crystal_sloth.brush", 1., 1.);
        animate(h, e, "brush", now);
        Act::Brushed { until: now + BRUSHES, next: now + 16, left: 2 + mix(e, now) % 2 }
    };
    SLOTHS.lock().unwrap().get_mut(&e.id())?.act = next;
    Some(InteractionResult::Success)
}

/// Eats a crystal of this colour. The next ones on its back will have it.
fn eat(h: &mut dyn ServerHost, e: EntityRef, hue: &'static str, now: i64) -> Act {
    let (_, gems) = coat(h, e);
    if !gems {
        paint(h, e, hue, false);
    }
    animate(h, e, "eat", now);
    Act::Eat { until: now + EATS, hue }
}

/// Whether somebody wears all the clothes of a sloth.
fn dressed(h: &mut dyn ServerHost, who: PlayerRef) -> bool {
    let key = u64::from(who.entity().id());
    OUTFIT.into_iter().all(|(provider, piece)| {
        let worn = ItemPlace::Mod { provider, key }.stack(h);
        worn.is_some_and(|stack| stack.item().id(h).to_string().starts_with(piece))
    })
}

fn holds(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) -> bool {
    name(h, l, [x, y + 1, z]).is_some_and(|name| crystal::holds(&name))
}
/// Where it hangs in a cell under a tree.
fn under([x, y, z]: Pos) -> Point {
    [f64::from(x) + 0.5, f64::from(y) + 1. - HIGH, f64::from(z) + 0.5]
}
/// The cell that its claws are in.
fn cell([x, y, z]: Point) -> Pos {
    [x, y + HIGH - 0.5, z].map(|n| n.floor() as i32)
}
fn fits(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Point) -> bool {
    let half = SETTLER.size[0] / 2.;
    let body = [x - half, y + 0.01, z - half, x + half, y + HIGH - 0.01, z + half];
    l.has_collisions(h, body) == Some(false)
}
/// A tree right above that it can pull itself up to.
fn above(h: &dyn ServerHost, l: LevelRef, pos: Point) -> Option<Point> {
    let [x, y, z] = cell(pos);
    let top = (y..=y + REACH).find(|y| !free(h, l, [x, y + 1, z]))?;
    let at = under([x, top, z]);
    (holds(h, l, [x, top, z]) && fits(h, l, at)).then_some(at)
}

const WAYS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// The next hold in one of the ways: level with this one if possible, or else one step up or down.
fn hold(h: &dyn ServerHost, l: LevelRef, from: Pos, way: usize) -> Option<Point> {
    let [dx, dz] = WAYS[way];
    let beside = |y: i32| [from[0] + dx, from[1] + y, from[2] + dz];
    [0, 1, -1].into_iter().find_map(|step| {
        let to = under(beside(step));
        // It goes aside before it goes up, and down before it goes aside.
        let corner = if step < 0 { under([from[0], from[1] - 1, from[2]]) } else { under(beside(0)) };
        (holds(h, l, beside(step)) && fits(h, l, to) && fits(h, l, corner)).then_some(to)
    })
}
/// The way for one tick towards a hold, or nothing when it is there.
fn pull(pos: Point, to: Point, speed: f64) -> Option<Point> {
    let [x, y, z] = [to[0] - pos[0], to[1] - pos[1], to[2] - pos[2]];
    let far = x.hypot(z);
    if y < -0.01 {
        Some([0., y.max(-speed), 0.])
    } else if far > 0.01 {
        Some([x, 0., z].map(|n| n / far * far.min(speed)))
    } else {
        (y > 0.01).then_some([0., y.min(speed), 0.])
    }
}

impl State {
    fn climb(&self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, now: i64, way: usize, left: u32) -> Option<Act> {
        let pos = e.position(h)?;
        // Straight on if it can, and back only if there is no other way.
        let turns = if mix(e, now) & 256 == 0 { [0, 1, 3, 2] } else { [0, 3, 1, 2] };
        let (way, to) = turns.into_iter().find_map(|turn| {
            let way = (way + turn) % 4;
            Some((way, hold(h, l, cell(pos), way)?))
        })?;
        face(h, e, pos, to);
        animate(h, e, "climb", now);
        Some(Act::Climb { to, way, left })
    }

    fn rest(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
        animate(h, e, "", now);
        Act::Hang(now + 100 + i64::from(mix(e, now) >> 12 & 127))
    }

    fn step(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        let dice = mix(e, now);
        let hanging = !matches!(self.act, Act::Start | Act::Fall | Act::Lie | Act::Rise(_) | Act::Climb { .. });
        if hanging && e.no_gravity(h) == Some(true) {
            e.set_velocity(h, [0.; 3]);
            if !holds(h, l, cell(pos)) {
                self.act = fall(h, e, now);
                return Some(());
            }
        }
        self.act = match self.act {
            Act::Start => {
                let mob = h.mob(e)?;
                mob.set_no_ai(h, true);
                mob.set_navigation_ticks(h, true);
                e.set_no_gravity(h, true);
                let tree = above(h, l, pos);
                let hue = tree.and_then(|at| hue(h, l, cell(at)));
                let young = dice.is_multiple_of(4);
                let _ = mob_models::look(h, e, |look| {
                    if look.skin.is_empty() {
                        let hue = hue.unwrap_or(crystal::HUES[dice as usize / 4 % 3]);
                        look.skin = hue.into();
                        let parts = [("gems", true), ("baby", young)];
                        look.wears = Some(parts.into_iter().filter(|p| p.1).map(|p| p.0.into()).collect());
                    }
                    look.clip.clear();
                });
                match tree {
                    Some(at) if distance(pos, at) < 1. => {
                        e.teleport_to(h, at, None);
                        Act::Hang(now + i64::from(dice >> 12 & 127))
                    }
                    Some(at) => Act::Rise(at),
                    None => fall(h, e, now),
                }
            }
            Act::Hang(_)
                if now > self.waved + FORGETS
                    && let Some(friend) = greets(h, e, pos, players) =>
            {
                face(h, e, pos, friend);
                animate(h, e, "wave", now);
                self.waved = now;
                Act::Busy(now + WAVES)
            }
            Act::Hang(until) if now < until => self.act,
            Act::Hang(_) => {
                let tree = hue(h, l, cell(pos));
                match tree.filter(|_| dice % 5 < 2) {
                    Some(hue) => eat(h, e, hue, now),
                    None => {
                        let next = self.climb(h, l, e, now, (dice >> 5 & 3) as usize, 1 + (dice >> 20) % 5);
                        next.unwrap_or_else(|| Self::rest(h, e, now))
                    }
                }
            }
            Act::Climb { to, way, left } => match pull(pos, to, CLIMBS) {
                Some(delta) => {
                    e.move_self(h, delta);
                    // Somebody may have built into its way or taken the tree away.
                    if now % 20 > 0 || fits(h, l, to) && holds(h, l, cell(to)) {
                        self.act
                    } else if holds(h, l, cell(pos)) {
                        Self::rest(h, e, now)
                    } else {
                        fall(h, e, now)
                    }
                }
                None => {
                    let next = left.checked_sub(1).and_then(|left| self.climb(h, l, e, now, way, left));
                    next.unwrap_or_else(|| Self::rest(h, e, now))
                }
            },
            Act::Eat { until, .. } if now < until => {
                if (until - now) % 20 < 5 && until - now < 90 {
                    e.play_sound(h, "deepwild:entity.crystal_sloth.eat", 0.5, 1.);
                }
                self.act
            }
            Act::Eat { hue, .. } => {
                let due = ripe(h, e);
                if coat(h, e).1 || now < due {
                    Self::rest(h, e, now)
                } else {
                    e.remove_tag(h, &format!("{BARE}{due}"));
                    paint(h, e, hue, true);
                    animate(h, e, "grow", now);
                    e.play_sound(h, "deepwild:entity.crystal_sloth.grow", 0.8, 1.);
                    Act::Busy(now + GROWS)
                }
            }
            Act::Brushed { until, next, left } if left > 0 => {
                if now < next {
                    self.act
                } else {
                    let (hue, _) = coat(h, e);
                    if let Some(shard) = shards(h, hue, 1) {
                        let _ = l.spawn_item(h, pos[0], pos[1] - 0.1, pos[2], shard, 5);
                    }
                    e.play_sound(h, "deepwild:entity.crystal_sloth.shed", 0.8, 1.);
                    Act::Brushed { until, next: next + 12, left: left - 1 }
                }
            }
            Act::Brushed { until, .. } if now >= until => {
                let (hue, _) = coat(h, e);
                paint(h, e, hue, false);
                e.add_tag(h, &format!("{BARE}{}", now + REGROWS));
                Self::rest(h, e, now)
            }
            Act::Shed { until, hue } if now >= until => {
                paint(h, e, hue, false);
                eat(h, e, hue, now)
            }
            Act::Busy(until) if now >= until => Self::rest(h, e, now),
            Act::Fall => {
                let [x, y, z] = e.velocity(h)?;
                e.set_velocity(h, [x * 0.8, y.max(-FALLS), z * 0.8]);
                if e.on_ground(h) == Some(true) || e.is_in_water(h) == Some(true) { Act::Lie } else { self.act }
            }
            Act::Lie if e.is_in_water(h) == Some(true) => {
                e.set_velocity(h, [0., 0.06, 0.]);
                self.act
            }
            Act::Lie => match above(h, l, pos) {
                Some(at) => {
                    e.set_no_gravity(h, true);
                    animate(h, e, "climb", now);
                    Act::Rise(at)
                }
                None => self.act,
            },
            Act::Rise(to) => {
                let step = pull(pos, to, RISES);
                if let Some(delta) = step {
                    e.set_velocity(h, [0.; 3]);
                    e.move_self(h, delta);
                }
                if now % 20 == 0 && !holds(h, l, cell(to)) {
                    fall(h, e, now)
                } else if step.is_none() {
                    Self::rest(h, e, now)
                } else {
                    self.act
                }
            }
            Act::Brushed { .. } | Act::Shed { .. } | Act::Busy(_) => self.act,
        };
        Some(())
    }
}

/// The colour of the crystal that it hangs from.
fn hue(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) -> Option<&'static str> {
    let name = name(h, l, [x, y + 1, z])?;
    crystal::HUES.into_iter().find(|hue| name == format!("deepwild:{hue}_crystal"))
}
fn fall(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
    e.set_no_gravity(h, false);
    animate(h, e, "", now);
    Act::Fall
}
fn greets(h: &mut dyn ServerHost, e: EntityRef, pos: Point, players: &[Player]) -> Option<Point> {
    let near = players.iter().filter(|p| distance(p.pos, pos) < SEES);
    near.map(|p| (p.who, p.entity, p.pos))
        .find(|(who, entity, _)| dressed(h, *who) && LivingRef::new(e).has_line_of_sight(h, *entity) == Some(true))
        .map(|(.., at)| at)
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let sample = now % 80 == 60;
    let moves = |act| matches!(act, Act::Start | Act::Climb { .. } | Act::Fall | Act::Rise(_));
    let jobs: Vec<_> = SLOTHS
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, state)| moves(state.act) || (now + i64::from(**id)) % 5 == 0)
        .map(|(&id, &state)| (id, state))
        .collect();
    if jobs.is_empty() && !sample {
        return;
    }
    let players = players(h, l);
    if sample {
        mobs::settle(h, l, now, &players, &SETTLER, |h, [x, open, z], top| {
            let at = [x, top - 1, z];
            (top - open > 3 && holds(h, l, at)).then(|| under(at))
        });
    }
    // No lock spans a call into the host.
    for (id, mut state) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        state.step(h, l, e, now, &players);
        if let Some(kept) = SLOTHS.lock().unwrap().get_mut(&id) {
            *kept = state;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_claws_reach_the_tree() {
        for at in [[3, 20, -7], [-1, -40, 0]] {
            assert_eq!(cell(under(at)), at);
        }
    }

    #[test]
    fn it_goes_around_corners() {
        let far = |from: Pos, to: Pos| {
            let (mut pos, to, mut path) = (under(from), under(to), Vec::new());
            while let Some(delta) = pull(pos, to, CLIMBS) {
                pos = std::array::from_fn(|i| pos[i] + delta[i]);
                path.push(delta);
                assert!(path.len() < 400);
            }
            assert!(distance(pos, to) < 0.02);
            path
        };
        assert!(far([0; 3], [1, 0, 0]).iter().all(|step| step[1] == 0.));
        let up = far([0; 3], [1, 1, 0]);
        assert!(up[0][0] > 0. && up.last().unwrap()[1] > 0.);
        let down = far([0; 3], [0, -1, 1]);
        assert!(down[0][1] < 0. && down.last().unwrap()[2] > 0.);
    }

    #[test]
    fn clips_last_as_long_as_the_sloth_waits() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        assert_eq!(model.skins, crystal::HUES);
        let ticks = |name| (model.clips[model.clip(name).unwrap()].seconds * 20.).round() as i64;
        assert_eq!(
            ["eat", "brush", "shed", "grow", "wave"].map(ticks),
            [EATS, BRUSHES, SHEDS, GROWS, WAVES]
        );
        assert!(["baby", "gems"].iter().all(|part| model.option(part).is_some()));
    }
}
