//! The Frizzle: a ball of fluff that rubs itself full of static in the sand. The spark goes into the next dark glass, which
//! shines for a while. A brush takes the charged fluff off.
use super::{
    herd::{Beast, Herd},
    light,
};
use crate::{
    Pos,
    achievements::earn,
    mob_models,
    mobs::{self, Home, Player, Point, Settler, animate, distance, name, stack},
};
use mod_api::*;
use std::sync::OnceLock;

pub const ID: &str = "deepwild:frizzle";
pub const SETTLER: Settler = Settler { id: ID, home: Home::StormCaves, size: [0.7, 0.75], apart: 40., most: 2, above: 12 };
pub static HERD: Herd<Frizzle> = Herd::new();
const BAIT: &str = "deepwild:living_stones";
/// The fur of a charged one still stands on end after the world was saved.
const CHARGED: &str = "deepwild_charged";
/// Ticks that it rubs itself, and until it does so again after a spark and after a brush.
const RUBS: i64 = 60;
const RESTS: i64 = 2400;
const GROWS: i64 = 3600;
/// How far it sees living stones in a hand, how close it comes, and how far it looks for dark glass.
const SEES: f64 = 9.;
const KEEPS: f64 = 2.2;
const LOOKS: i32 = 8;
/// A spark jumps so far. From further away it goes off after this many ticks on the way, if it is not too far then.
const JUMPS: f64 = 2.6;
const SEEKS: i64 = 100;
const LONGEST: f64 = 7.;
const FLEES: i64 = 50;

static PUFFS: OnceLock<[ParticleKey; 3]> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = PUFFS.set(["minecraft:block", "minecraft:electric_spark", "minecraft:heart"].map(|id| r.particle_key(id)));
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Roam(i64),
    /// Somebody has living stones.
    Follow,
    Rub(i64),
    Seek(Pos, i64),
    Flee(i64),
}
#[derive(Clone, Copy, Default)]
pub struct Frizzle {
    act: Act,
    health: f32,
    charged: bool,
    /// From then on it wants to rub itself.
    next: i64,
    /// When it looked for glass, and where it was a moment ago.
    looked: i64,
    at: Point,
}

fn holds(h: &dyn ServerHost, who: EntityRef, id: &str) -> bool {
    let living = LivingRef::new(who);
    [Hand::Main, Hand::Off].into_iter().any(|hand| living.hand_item(h, hand).is_some_and(|stack| stack.item().id(h) == id))
}
/// Whether it stands on sand, and the sand for the dust that it raises.
fn sand(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Point) -> Option<BlockState> {
    let under = [x.floor() as i32, (y - 0.1).floor() as i32, z.floor() as i32];
    matches!(name(h, l, under)?.as_str(), "minecraft:sand" | "minecraft:red_sand").then(|| l.block_state(h, under))?
}

impl Frizzle {
    fn charge(&mut self, h: &mut dyn ServerHost, e: EntityRef, on: bool) {
        self.charged = on;
        let _ = mob_models::look(h, e, |look| look.skin = if on { "charged" } else { "" }.into());
        if on { e.add_tag(h, CHARGED) } else { e.remove_tag(h, CHARGED) };
    }
    fn rub(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
        if let Some(mob) = h.mob(e) {
            mob.stop(h);
        }
        animate(h, e, "rub", now);
        Act::Rub(now + RUBS)
    }
}

impl Beast for Frizzle {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        self.act == Act::Start
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        let mob = h.mob(e)?;
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        let moves = distance(pos, std::mem::replace(&mut self.at, pos)) > 0.04;
        let mix = mobs::mix(e, now);
        let [dust, spark, _] = PUFFS.get()?;
        let bait = || {
            let near = players.iter().filter(|p| distance(p.pos, pos) < SEES && holds(h, p.entity, BAIT));
            near.min_by(|a, b| distance(a.pos, pos).total_cmp(&distance(b.pos, pos)))
        };
        self.act = match self.act {
            Act::Start => {
                mob.set_no_ai(h, true);
                mob.set_navigation_ticks(h, true);
                let charged = e.tags(h).unwrap_or_default().iter().any(|tag| tag == CHARGED);
                self.charge(h, e, charged);
                self.next = now + i64::from(mix >> 7 & 1023);
                Act::Roam(now + 20)
            }
            _ if hit => {
                let from = players.iter().map(|p| p.pos).min_by(|a, b| distance(*a, pos).total_cmp(&distance(*b, pos))).unwrap_or(pos);
                let way = (pos[2] - from[2]).atan2(pos[0] - from[0]) + f64::from(mix >> 9 & 63) / 64. - 0.5;
                mob.move_to(h, [pos[0] + way.cos() * 8., pos[1], pos[2] + way.sin() * 8.], 1.7);
                Act::Flee(now + FLEES)
            }
            Act::Flee(until) if now < until => self.act,
            Act::Rub(until) if now < until => {
                // Its feet only run at first. Then the sand lies still and the fur goes up.
                if until - now > RUBS * 2 / 5
                    && let Some(sand) = sand(h, l, pos)
                {
                    l.send_particles(h, &ParticleOptions::simple(*dust), Some(sand), [pos[0], pos[1] + 0.1, pos[2]], [0.3, 0.05, 0.3], 0.05, 6);
                    e.play_sound(h, "deepwild:entity.frizzle.rub", 0.6, 1.);
                } else if until - now <= RUBS * 2 / 5 && !self.charged {
                    self.charge(h, e, true);
                    e.play_sound(h, "deepwild:entity.frizzle.charge", 1., 1.);
                }
                self.act
            }
            Act::Rub(_) => Act::Roam(now + 20),
            Act::Seek(glass, until) => {
                let to = glass.map(|v| f64::from(v) + 0.5);
                let far = distance([pos[0], pos[1] + 0.9, pos[2]], to);
                if far < JUMPS || (now >= until && far < LONGEST) {
                    mob.stop(h);
                    mobs::face(h, e, pos, to);
                    light::touch(h, l, [pos[0], pos[1] + 0.9, pos[2]], glass);
                    self.charge(h, e, false);
                    self.next = now + RESTS + i64::from(mix >> 11 & 511);
                    Act::Roam(now + 60)
                } else if now >= until {
                    Act::Roam(now + 40)
                } else {
                    self.act
                }
            }
            act => {
                if let Some(who) = bait() {
                    if distance(who.pos, pos) > KEEPS {
                        mob.move_to(h, who.pos, 1.1);
                    } else {
                        mob.stop(h);
                        mobs::face(h, e, pos, who.pos);
                    }
                    Act::Follow
                } else if let Some(glass) = (self.charged && now >= self.looked + 60).then(|| {
                    self.looked = now;
                    light::dark(h, l, pos.map(|v| v.floor() as i32), LOOKS)
                }).flatten() {
                    mob.move_to(h, [f64::from(glass[0]) + 0.5, pos[1], f64::from(glass[2]) + 0.5], 1.3);
                    Act::Seek(glass, now + SEEKS)
                } else if matches!(act, Act::Roam(until) if now < until) {
                    act
                } else if !self.charged && now >= self.next && sand(h, l, pos).is_some() {
                    Self::rub(h, e, now)
                } else {
                    let way = f64::from(mix >> 8 & 1023) / 1024. * std::f64::consts::TAU;
                    let far = 2. + f64::from(mix >> 18 & 3);
                    mob.move_to(h, [pos[0] + way.cos() * far, pos[1], pos[2] + way.sin() * far], 0.85);
                    Act::Roam(now + 50 + i64::from(mix >> 20 & 63))
                }
            }
        };
        if !matches!(self.act, Act::Rub(_)) {
            let clip = match (self.charged, moves) {
                (true, true) => "dash",
                (true, false) => "charged",
                _ => "",
            };
            animate(h, e, clip, now);
            if self.charged && mix % 4 == 0 {
                l.send_particles(h, &ParticleOptions::simple(*spark), None, [pos[0], pos[1] + 0.7, pos[2]], [0.3, 0.25, 0.3], 0.02, 1);
            }
        }
        Some(())
    }
}

/// Living stones make it rub itself at once. A brush takes off the charged fluff.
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
    let mut own = HERD.with(e.id(), |own| *own)?;
    let l = e.level(h)?;
    let now = l.game_time(h)?;
    match held.as_str() {
        // A bone tames the wolf that it is to the game.
        "minecraft:bone" => return Some(InteractionResult::Fail),
        BAIT => {
            if own.charged || matches!(own.act, Act::Rub(_)) || sand(h, l, pos).is_none() {
                return Some(InteractionResult::Fail);
            }
            if !who.is_creative(h)? {
                let living = LivingRef::new(who.entity());
                let rest = living.hand_item(h, event.hand)?.shrink(1);
                let _ = living.set_hand_item(h, event.hand, rest);
            }
            own.act = Frizzle::rub(h, e, now);
            e.play_sound(h, "deepwild:entity.frizzle.eat", 1., 1.);
            let [.., heart] = PUFFS.get()?;
            l.send_particles(h, &ParticleOptions::simple(*heart), None, [pos[0], pos[1] + 0.9, pos[2]], [0.3, 0.15, 0.3], 0., 3);
        }
        "minecraft:brush" => {
            if !own.charged || matches!(own.act, Act::Rub(_)) {
                return Some(InteractionResult::Fail);
            }
            mobs::wear(h, who, event.hand);
            own.charge(h, e, false);
            own.next = now + GROWS;
            animate(h, e, "", now);
            e.play_sound(h, "deepwild:entity.frizzle.brush", 1., 1.);
            let fluff = stack(h, "deepwild:static_fluff", 1 + mobs::mix(e, now) % 2)?;
            let _ = l.spawn_item(h, pos[0], pos[1] + 0.6, pos[2], fluff, 10);
            earn(h, who, "deepwild:frizzle");
        }
        _ => return None,
    }
    if let Some(mob) = h.mob(e) {
        mob.set_persistence_required(h);
    }
    HERD.with(e.id(), |kept| *kept = own);
    Some(InteractionResult::SuccessServer)
}

#[cfg(test)]
mod tests {
    use super::{super::herd::THINKS, *};

    #[test]
    fn it_rubs_itself_as_long_as_the_clip_lasts() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        let clip = &model.clips[model.clip("rub").unwrap()];
        assert_eq!((clip.seconds * 20.).round() as i64, RUBS);
        assert_eq!(RUBS % THINKS, 0);
    }
}
