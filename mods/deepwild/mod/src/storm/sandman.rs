//! The Sandman: a heap of sand in the dark, until somebody comes close. It throws sand and never goes into the light.
//! Lightning turns it into a statue of glass.
use super::herd::{Beast, Herd};
use crate::{
    Pos,
    achievements::earn,
    mob_models,
    mobs::{self, Home, Player, Point, Settler, animate, distance, free, name},
};
use mod_api::*;
use std::sync::OnceLock;

pub const ID: &str = "deepwild:sandman";
pub const SETTLER: Settler = Settler { id: ID, home: Home::StormCaves, size: [0.9, 1.9], apart: 26., most: 2, above: 12 };
pub static HERD: Herd<Sandman> = Herd::new();
/// It is made of glass now.
const GLASS: &str = "deepwild_glass";
const GLASS_DUST: &str = "minecraft:glass";
/// Ticks of its clips, and when in them it lets go of the sand and its arms come down.
const RISES: i64 = 48;
const SINKS: i64 = 32;
const THROWS: i64 = 32;
const LETS_GO: i64 = 15;
const AIMS: i64 = 10;
const SLAPS: i64 = 16;
const LANDS: i64 = 8;
/// It wakes up when somebody walks or sneaks past it so close, and goes after them that far.
const WAKES: [f64; 2] = [7., 3.5];
const HUNTS: f64 = 18.;
/// It doesn't go where the light is as bright as this.
const BRIGHT: i32 = 7;
/// Ticks that it waits at the edge of the light, or for somebody who is gone, and that it lies still after that.
const BORED: i64 = 300;
const LOST: i64 = 100;
const SLEEPS: i64 = 160;
const REACH: f64 = 2.1;
const SLAP: f32 = 4.;
/// Sand in the face: how far it flies and how fast, in blocks a tick, when it throws again, and what it does.
const RANGE: [f64; 2] = [3., 11.];
const FLIES: f64 = 0.9;
const AGAIN: i64 = 70;
const STINGS: f32 = 2.;
const SLOWS: i32 = 80;
const BLINDS: i32 = 25;
/// Lightning so close turns it into glass.
const STRUCK: f64 = 3.5;

static DUST: OnceLock<ParticleKey> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = DUST.set(r.particle_key("minecraft:block"));
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Lurk(i64),
    Rise(i64),
    Hunt,
    /// Since when, and where the sand goes.
    Throw(i64, Point),
    Slap(i64),
    Sink(i64),
    Glass,
}
#[derive(Clone, Copy, Default)]
pub struct Sandman {
    act: Act,
    health: f32,
    prey: u32,
    /// When it throws next, when it last saw somebody, and since when it has stood at the edge of the light.
    next: i64,
    seen: i64,
    edge: Option<i64>,
    /// The last dark place it was in.
    dark: Point,
    /// Lightning struck it, or somebody hit the statue.
    struck: bool,
    broken: bool,
}

fn cell(pos: Point) -> Pos {
    [pos[0].floor() as i32, (pos[1] + 0.01).floor() as i32, pos[2].floor() as i32]
}
fn is_day(time: i64) -> bool {
    !(12_800..23_200).contains(&time.rem_euclid(24_000))
}
fn is_lit(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    let light = |layer| l.brightness(h, layer, at).unwrap_or(0);
    light(LightLayer::Block) >= BRIGHT || (light(LightLayer::Sky) >= BRIGHT && is_day(l.day_time(h).unwrap_or(0)))
}
/// Where it settles: on sand, in the dark.
pub fn suits(h: &dyn ServerHost, l: LevelRef, at @ [x, y, z]: Pos) -> bool {
    let dark = |layer| l.brightness(h, layer, at) == Some(0);
    dark(LightLayer::Block) && dark(LightLayer::Sky) && matches!(name(h, l, [x, y - 1, z]).as_deref(), Some("minecraft:sand" | "minecraft:red_sand"))
}
pub fn is_red(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) -> bool {
    name(h, l, [x, y - 1, z]).is_some_and(|name| name.contains("red_sand") || name.ends_with("terracotta"))
}
fn sand(h: &dyn ServerHost, l: LevelRef, pos: Point) -> &'static str {
    if is_red(h, l, cell(pos)) { "minecraft:red_sand" } else { "minecraft:sand" }
}
/// Dust of a block.
fn cloud(h: &mut dyn ServerHost, l: LevelRef, block: &str, at: Point, spread: Point, count: i32) {
    if let (Some(dust), Some(state)) = (DUST.get(), h.block_state_id(block)) {
        l.send_particles(h, &ParticleOptions::simple(*dust), Some(state), at, spread, 0.06, count);
    }
}
fn sees(h: &dyn ServerHost, e: EntityRef, p: &Player) -> bool {
    LivingRef::new(e).has_line_of_sight(h, p.entity) == Some(true)
}
/// How far the sand has come, from the hand of the Sandman to where it was aimed at, and whether that is the end.
fn flown(from: Point, aim: Point, ticks: i64) -> (Point, bool) {
    let far = distance(from, aim).max(0.1);
    let part = (ticks as f64 * FLIES / far).min(1.);
    (std::array::from_fn(|i| from[i] + (aim[i] - from[i]) * part), part >= 1.)
}

impl Sandman {
    fn rise(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, pos: Point, now: i64, players: &[Player]) -> Act {
        if let Some(p) = players.iter().filter(|p| p.prey).min_by(|a, b| distance(a.pos, pos).total_cmp(&distance(b.pos, pos))) {
            mobs::face(h, e, pos, p.pos);
        }
        animate(h, e, "rise", now);
        e.play_sound(h, "deepwild:entity.sandman.rise", 1., 1.);
        let dust = sand(h, l, pos);
        cloud(h, l, dust, [pos[0], pos[1] + 0.3, pos[2]], [0.5, 0.2, 0.5], 24);
        self.seen = now + RISES;
        self.edge = None;
        Act::Rise(now + RISES)
    }
    fn sink(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
        if let Some(mob) = h.mob(e) {
            mob.stop(h);
        }
        animate(h, e, "sink", now);
        e.play_sound(h, "deepwild:entity.sandman.sink", 1., 1.);
        Act::Sink(now + SINKS)
    }
    /// It stays as it stood. One that lay in the sand has shot up.
    fn glaze(&self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<Act> {
        let (pos, mob) = (e.position(h)?, h.mob(e)?);
        let lay = matches!(self.act, Act::Lurk(_) | Act::Sink(_) | Act::Start);
        mob.stop(h);
        mob.set_navigation_ticks(h, false);
        mob.set_persistence_required(h);
        e.clear_fire(h);
        e.set_silent(h, true);
        e.add_tag(h, GLASS);
        let _ = mob_models::look(h, e, |look| {
            let model = crate::models::all().find(|m| ID.ends_with(m.id));
            let clip = match look.clip.as_str() {
                _ if lay => "rise",
                "" => "walk",
                clip => clip,
            };
            let long = model.and_then(|m| Some(m.clips[m.clip(clip)?].seconds)).unwrap_or(1.);
            let time = if lay { 1.9 } else { (now - look.since) as f32 / 20. };
            look.still = Some(if clip == "walk" { 0.3 } else { time.clamp(0., long) });
            look.clip = clip.into();
            look.skin = "glass".into();
        });
        let at = [pos[0], pos[1] + 1., pos[2]];
        l.play_sound(h, "deepwild:entity.sandman.freeze", at, SoundSource::Hostile, 1., 1.);
        cloud(h, l, GLASS_DUST, at, [0.4, 0.7, 0.4], 30);
        for p in players.iter().filter(|p| distance(p.pos, pos) < 32.) {
            earn(h, p.who, "deepwild:statue");
        }
        Some(Act::Glass)
    }
    fn shatter(h: &mut dyn ServerHost, e: EntityRef, l: LevelRef) -> Option<()> {
        let pos = e.position(h)?;
        let at = [pos[0], pos[1] + 1., pos[2]];
        for stack in l.roll_loot(h, "deepwild:gameplay/glass_sandman", at, None, None).ok().flatten().unwrap_or_default() {
            let _ = l.spawn_item(h, at[0], at[1], at[2], stack, 10);
        }
        cloud(h, l, GLASS_DUST, at, [0.4, 0.8, 0.4], 60);
        l.play_sound(h, "deepwild:entity.sandman.shatter", at, SoundSource::Hostile, 1., 1.);
        e.discard(h);
        Some(())
    }
    /// The sand flies on, for one tick.
    fn fling(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, pos: Point, aim: Point, ticks: i64, players: &[Player]) -> Option<bool> {
        let hand = [pos[0], pos[1] + 1.5, pos[2]];
        let (at, over) = flown(hand, aim, ticks);
        if !free(h, l, at.map(|v| v.floor() as i32)) {
            return Some(true);
        }
        let dust = sand(h, l, pos);
        cloud(h, l, dust, at, [0.22; 3], 9);
        let face = |p: &&Player| distance([p.pos[0], p.pos[1] + 1.3, p.pos[2]], at) < 1.1;
        let Some(p) = players.iter().filter(|p| p.prey).find(face) else { return Some(over) };
        // A shield keeps it off.
        if p.entity.hurt(h, "minecraft:mob_attack", STINGS, Some(e), Some(e)) == Some(true) {
            for (id, ticks, strong) in [("minecraft:slowness", SLOWS, 1), ("minecraft:blindness", BLINDS, 0)] {
                if let Some(key) = h.effect_key(id) {
                    LivingRef::new(p.entity).add_effect(h, &ActiveEffect::new(key, ticks, strong, false, true, true));
                }
            }
        }
        p.entity.play_sound(h, "deepwild:entity.sandman.hit", 1., 1.);
        Some(true)
    }
    fn hunt(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, pos: Point, now: i64, players: &[Player]) -> Option<Act> {
        let mob = h.mob(e)?;
        let here = is_lit(h, l, cell(pos));
        if !here {
            self.dark = pos;
        }
        let near = players.iter().filter(|p| p.prey && distance(p.pos, pos) < HUNTS).min_by(|a, b| distance(a.pos, pos).total_cmp(&distance(b.pos, pos)));
        let Some(p) = near else {
            mob.stop(h);
            return Some(if now > self.seen + LOST { Self::sink(h, e, now) } else { Act::Hunt });
        };
        let (far, seen) = (distance(p.pos, pos), sees(h, e, p));
        if seen {
            self.seen = now;
        } else if now > self.seen + LOST * 2 {
            return Some(Self::sink(h, e, now));
        }
        self.prey = p.entity.id();
        if seen && far < REACH {
            mob.stop(h);
            mobs::face(h, e, pos, p.pos);
            let _ = mob_models::look(h, e, |look| (look.clip, look.since) = ("slap".into(), now));
            return Some(Act::Slap(now));
        }
        if seen && (RANGE[0]..RANGE[1]).contains(&far) && now >= self.next {
            mob.stop(h);
            mobs::face(h, e, pos, p.pos);
            let _ = mob_models::look(h, e, |look| (look.clip, look.since) = ("throw".into(), now));
            e.play_sound(h, "deepwild:entity.sandman.groan", 0.8, 1.);
            self.next = now + AGAIN + i64::from(mobs::mix(e, now) >> 9 & 31);
            return Some(Act::Throw(now, p.pos));
        }
        animate(h, e, "", now);
        // Where its next steps lead, which isn't always straight to its prey.
        let speed = e.velocity(h).unwrap_or_default();
        let way = if speed[0].hypot(speed[2]) > 0.02 { [speed[0], speed[2]] } else { [p.pos[0] - pos[0], p.pos[2] - pos[2]] };
        let long = way[0].hypot(way[1]).max(1e-3);
        let ahead = [0.9, 1.7].map(|step| cell([pos[0] + way[0] / long * step, pos[1], pos[2] + way[1] / long * step]));
        if here {
            mob.move_to(h, self.dark, 1.2);
        } else if ahead.iter().any(|at| is_lit(h, l, *at)) {
            mob.stop(h);
            mobs::face(h, e, pos, p.pos);
        } else {
            self.edge = None;
            mob.move_to(h, p.pos, 1.);
            return Some(Act::Hunt);
        }
        let since = *self.edge.get_or_insert(now);
        Some(if now > since + BORED && !here { Self::sink(h, e, now) } else { Act::Hunt })
    }
}

impl Beast for Sandman {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        matches!(self.act, Act::Start | Act::Throw(..) | Act::Slap(_)) || self.struck || self.broken
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        let mob = h.mob(e)?;
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        if std::mem::take(&mut self.struck) && self.act != Act::Glass {
            self.act = self.glaze(h, e, l, now, players)?;
            return Some(());
        }
        self.act = match self.act {
            Act::Start => {
                mob.set_no_ai(h, true);
                let glass = e.tags(h).unwrap_or_default().iter().any(|tag| tag == GLASS);
                mob.set_navigation_ticks(h, !glass);
                if glass {
                    Act::Glass
                } else {
                    let red = is_red(h, l, cell(pos));
                    let _ = mob_models::look(h, e, |look| look.skin = if red { "red" } else { "" }.into());
                    animate(h, e, "lurk", now);
                    self.dark = pos;
                    Act::Lurk(now)
                }
            }
            Act::Glass => {
                // The lightning sets fire to it, and to the ground below, a moment after it has become glass.
                if e.is_on_fire(h) == Some(true) {
                    e.clear_fire(h);
                    if name(h, l, cell(pos)).as_deref() == Some("minecraft:fire")
                        && let Some(air) = h.block_state_id("minecraft:air")
                    {
                        let _ = l.set_block(h, cell(pos), air, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS);
                    }
                }
                if std::mem::take(&mut self.broken) {
                    Self::shatter(h, e, l);
                }
                Act::Glass
            }
            Act::Lurk(from) => {
                let near = |p: &&Player| p.prey && distance(p.pos, pos) < WAKES[usize::from(p.quiet)];
                let wakes = hit || (now >= from && players.iter().filter(near).any(|p| sees(h, e, p)));
                if wakes && !is_lit(h, l, cell(pos)) { self.rise(h, e, l, pos, now, players) } else { self.act }
            }
            Act::Rise(until) | Act::Sink(until) if now < until => self.act,
            Act::Rise(_) => Act::Hunt,
            Act::Sink(_) => {
                animate(h, e, "lurk", now);
                Act::Lurk(now + SLEEPS)
            }
            Act::Throw(since, aim) => {
                let ticks = now - since;
                let prey = players.iter().find(|p| p.entity.id() == self.prey);
                // It aims a moment before it lets go, so whoever keeps moving gets away.
                let aim = prey.filter(|_| ticks <= AIMS).map_or(aim, |p| [p.pos[0], p.pos[1] + 1.3, p.pos[2]]);
                if ticks <= AIMS {
                    mobs::face(h, e, pos, aim);
                }
                if ticks == LETS_GO {
                    e.play_sound(h, "deepwild:entity.sandman.throw", 1., 1.);
                }
                // Once it has landed there is nothing left to aim at.
                let landed = aim[1] < f64::from(i32::MIN);
                let over = ticks > LETS_GO && !landed && self.fling(h, e, l, pos, aim, ticks - LETS_GO, players) == Some(true);
                if ticks >= THROWS { Act::Hunt } else { Act::Throw(since, if over { [0., f64::MIN, 0.] } else { aim }) }
            }
            Act::Slap(since) => {
                if now == since + LANDS
                    && let Some(p) = players.iter().find(|p| p.entity.id() == self.prey && p.prey && distance(p.pos, pos) < REACH + 0.5)
                {
                    p.entity.hurt(h, "minecraft:mob_attack", SLAP, Some(e), Some(e));
                    e.play_sound(h, "deepwild:entity.sandman.hit", 1., 1.);
                }
                if now < since + SLAPS + 8 { self.act } else { Act::Hunt }
            }
            Act::Hunt => self.hunt(h, e, l, pos, now, players)?,
        };
        Some(())
    }
}

/// Lightning struck there.
pub fn strike(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) {
    let at = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
    for id in HERD.ids() {
        let near = h.entity(id).filter(|e| e.level(h) == Some(l)).and_then(|e| e.position(h)).is_some_and(|pos| distance(pos, at) < STRUCK);
        if near {
            HERD.with(id, |own| own.struck = true);
        }
    }
}
/// Nothing hurts the statue. Somebody's blow breaks it. Lightning doesn't burn a Sandman, for it makes glass of it.
pub fn unharmed(e: &LivingIncomingDamageEvent<'_>) -> bool {
    if e.kind != ID || matches!(e.source.damage_type, "minecraft:generic_kill" | "minecraft:out_of_world") {
        return false;
    }
    let hit = e.source.causing > 0;
    let glass = HERD.with(e.entity as u32, |own| {
        let glass = own.act == Act::Glass;
        own.broken |= glass && hit;
        glass
    });
    glass == Some(true) || matches!(e.source.damage_type, "minecraft:lightning_bolt" | "minecraft:in_fire" | "minecraft:on_fire")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_last_as_long_as_the_sandman_waits() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        let ticks = |name| (model.clips[model.clip(name).unwrap()].seconds * 20.).round() as i64;
        assert_eq!(["rise", "sink", "throw", "slap"].map(ticks), [RISES, SINKS, THROWS, SLAPS]);
        // The sand lands before its arm is down again.
        assert!(LETS_GO + (RANGE[1] / FLIES).ceil() as i64 <= THROWS);
    }

    #[test]
    fn sand_flies_straight_and_stops_where_it_was_aimed() {
        let (from, aim) = ([0., 1.5, 0.], [9., 1.5, 0.]);
        assert_eq!(flown(from, aim, 5), ([4.5, 1.5, 0.], false));
        assert_eq!(flown(from, aim, 10), (aim, true));
        assert_eq!(flown(from, aim, 40), (aim, true));
    }

    #[test]
    fn it_fears_the_sun_only_by_day() {
        assert_eq!([0, 6_000, 12_000, 18_000, 23_500, 24_000 * 3 + 6_000].map(is_day), [true, true, true, false, true, true]);
    }
}
