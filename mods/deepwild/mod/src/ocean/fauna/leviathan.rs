//! The Leviathan, the one big thing in a sea. It sleeps in the deepest trench until the light of a Lanternfish sinks down
//! to it. Its plates turn blades away. It charges at lights and at swimmers, and when it hits rock instead, it lies dazed
//! with its gills open. `body` carries along what one sees of it and what one can hit.
mod body;
mod ways;

use super::{show, swim};
use crate::{
    mobs::{Player, Point, animate, distance},
    ocean::{
        chart::Chart,
        lair::{Lair, ahead},
        whirl::{self, Whirl},
    },
    place::mix,
    storm::herd::Beast,
};
use mod_api::*;
use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError, atomic::Ordering::Relaxed},
};
use ways::{broad, glide, steer, turned};

pub use body::{PLATE, Unseen, clear as clear_bodies, tick as tick_bodies};

pub const ID: &str = "deepwild:leviathan";
pub const LIGHT: &str = "deepwild:lanternfish_light";
/// From its feet, where the game has it, to its middle. And from there to its mouth and to the tip of its head.
pub const MIDDLE: f64 = 2.6;
const MOUTH: f64 = 8.5;
pub const TIP: f64 = 10.5;
/// Remembers where it sleeps.
const HOME: &str = "deepwild_lair_";

/// Blocks a tick.
const ROAMS: f64 = 0.52;
const CHARGES: f64 = 1.05;
/// Ticks.
const ROARS: i64 = 66;
const AIMS: i64 = 30;
const DAZED: i64 = 280;
const WHIRLS: i64 = 190;
const DIES: i64 = 120;
/// It goes home when there has been nobody for so long.
const BORED: i64 = 500;
/// How far it hears a light fall, sees somebody, and shows its bar.
const HEARS: f64 = 26.;
const SEES: f64 = 72.;
const BAR: f64 = 84.;
/// What a hit does to its plates, and to its open gills.
const PLATES: f32 = 0.12;
const GILLS: f32 = 1.6;
const BITE: f32 = 16.;
const CRUSH: f32 = 3.;
/// What it is worth.
pub const WORTH: i32 = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Sleep,
    Rise,
    /// It swims around whoever it is after until then.
    Circle(i64),
    Aim,
    /// It can bite once.
    Charge(bool),
    Dazed,
    Whirl(Point),
    Home,
    Dying,
    Dead,
}
#[derive(Clone, Copy, Default)]
pub struct Leviathan {
    act: Act,
    since: i64,
    lair: Option<(Point, f32)>,
    /// The middle of its sea, if the sea has sent it.
    sea: Option<[i32; 2]>,
    v: Point,
    goal: Point,
    health: f32,
    /// How often it has charged or whirled, and when it last saw somebody.
    turns: u32,
    seen: i64,
    bar: Option<BossBarRef>,
    body: body::Body,
    killer: Option<u32>,
}

/// The leviathans of the seas that have been visited, and the seas that have lost theirs for good.
static SENT: Mutex<BTreeMap<[i32; 2], u32>> = Mutex::new(BTreeMap::new());
static SLAIN: AttachmentType<Vec<[i32; 2]>> = AttachmentType {
    namespace: crate::ID,
    name: "slain_leviathans",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |seas| Ok(Compound::from([("seas".into(), Tag::List(seas.iter().flatten().map(|v| Tag::Int(*v)).collect()))])),
        decode: |data| {
            let Some(Tag::List(all)) = data.get(&"seas".into()) else { return Err(AttachmentError::Decode) };
            let all: Vec<i32> = all.iter().filter_map(|v| if let Tag::Int(v) = v { Some(*v) } else { None }).collect();
            Ok(all.chunks_exact(2).map(|at| [at[0], at[1]]).collect())
        },
    }),
    copy_on_death: false,
    sync: false,
};
/// Lights that have been dropped.
static LIGHTS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
pub fn clear() {
    lock(&SENT).clear();
    lock(&LIGHTS).clear();
    clear_bodies();
}
pub fn dropped(id: u32, kind: &str) {
    if kind == "minecraft:item" {
        lock(&LIGHTS).push(id);
    }
}

pub fn taken(id: u32) {
    lock(&LIGHTS).retain(|own| *own != id);
}

/// A light sinks, unlike everything else that one drops into water.
pub fn sink(h: &mut dyn ServerHost, l: LevelRef, now: i64) {
    let all = std::mem::take(&mut *lock(&LIGHTS));
    let mut kept = Vec::new();
    for id in all {
        // Nobody can see into another level from here.
        let Some(e) = h.entity(id).filter(|e| e.level(h) == Some(l)) else {
            kept.push(id);
            continue;
        };
        if h.item_entity(e).and_then(|item| item.stack(h)).is_none_or(|stack| stack.item().id(h) != LIGHT) {
            continue;
        }
        kept.push(id);
        let (Some([x, _, z]), Some(at)) = (e.velocity(h), e.position(h)) else { continue };
        if swim::is_wet(h, l, swim::block(at)) {
            e.set_velocity(h, [x * 0.95, -0.16, z * 0.95]);
        } else {
            continue;
        }
        if now % 6 == 0 {
            show(h, l, |signs| signs.shine, [at[0], at[1] + 0.3, at[2]], 0.12, 1);
        }
    }
    lock(&LIGHTS).extend(kept);
}
/// The nearest light in the water and how far it is.
fn light(h: &dyn ServerHost, l: LevelRef, at: Point) -> Option<(EntityRef, Point, f64)> {
    let all = lock(&LIGHTS).clone();
    let here = all.into_iter().filter_map(|id| h.entity(id)).filter(|e| e.level(h) == Some(l));
    let wet = here.filter_map(|e| e.position(h).map(|pos| (e, pos, distance(pos, at)))).filter(|(_, pos, _)| swim::is_wet(h, l, swim::block(*pos)));
    wet.min_by(|a, b| a.2.total_cmp(&b.2))
}

/// Puts the Leviathan of a sea to bed when somebody comes near.
pub fn settle(h: &mut dyn ServerHost, l: LevelRef, players: &[Player]) -> Option<()> {
    if l.difficulty(h) == Some("peaceful") || players.is_empty() {
        return None;
    }
    let chart = Chart::of(l.seed(h)?);
    for player in players {
        let [x, z] = [player.pos[0], player.pos[2]].map(|v| v.floor() as i32);
        let Some(sea) = chart.near(x, z).filter(|sea| sea.inside(x, z) > 0.) else { continue };
        let Some(Lair { at, yaw }) = sea.lair() else { continue };
        let bed = [f64::from(at[0]) + 0.5, f64::from(at[1]), f64::from(at[2]) + 0.5];
        if distance(bed, player.pos) > 118. || !l.is_loaded(h, at) || lock(&SENT).get(&sea.middle).is_some_and(|id| h.entity(*id).is_some()) {
            continue;
        }
        if SLAIN.get_existing(h, Holder::Level).ok().flatten().is_some_and(|slain| slain.contains(&sea.middle)) {
            continue;
        }
        // The rough rock may be a little higher or lower than the map says.
        let solid = |y: i32| !swim::is_wet(h, l, [at[0], y, at[2]]);
        let Some(y) = (at[1] - 6..at[1] + 8).rev().find(|y| solid(*y)) else { continue };
        let [mx, mz] = sea.middle;
        let tags = Tag::List(vec![Tag::String(format!("{HOME}{mx}_{mz}").as_str().into())]);
        let turn = Tag::List(vec![Tag::Float(yaw.to_bits()), Tag::Float(0f32.to_bits())]);
        let data = Compound::from([("Tags".into(), tags), ("Rotation".into(), turn)]);
        let dimension = l.dimension().id(h)?.to_string();
        let id = h.summon(&dimension, ID, [bed[0], f64::from(y) + 1.05, bed[2]], data)?;
        // It is there again whenever somebody comes back, so it is never saved.
        h.entity(id)?.set_saved(h, false);
        lock(&SENT).insert(sea.middle, id);
    }
    Some(())
}

/// The bars of Leviathans begin like this, their number follows.
const BARS: &str = "deepwild:leviathan_";
/// The game keeps every bar and saves it with the world. Takes away those whose Leviathan doesn't fight here any more.
pub fn tidy_bars(h: &mut dyn ServerHost) {
    for bar in h.boss_bars() {
        let of = bar.id(h).and_then(|id| id.strip_prefix(BARS)?.parse().ok());
        if of.is_some_and(|of| super::LEVIATHANS.with(of, |own| own.bar == Some(bar)) != Some(true)) {
            bar.remove(h);
        }
    }
}
/// Whether it doesn't mind something like that.
fn is_harmless(by: &str) -> bool {
    let all = ["in_wall", "drown", "cramming", "fall", "hot_floor", "dry_out", "lava", "in_fire", "on_fire", "fly_into_wall"];
    by.strip_prefix("minecraft:").is_some_and(|by| all.contains(&by))
}
/// Whether nothing happens to it, or how much less.
pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) -> bool {
    if e.kind == PLATE && e.source.damage_type != "minecraft:generic_kill" {
        body::hit(e.entity as u32, e);
        return true;
    }
    if e.kind != ID {
        return false;
    }
    let by = &*e.source.damage_type;
    if matches!(by, "minecraft:generic_kill" | "minecraft:out_of_world") {
        return false;
    }
    let act = super::LEVIATHANS.with(e.entity as u32, |own| own.act).unwrap_or_default();
    if matches!(act, Act::Start | Act::Sleep | Act::Home | Act::Dying | Act::Dead)
        || is_harmless(by)
    {
        return true;
    }
    let open = act == Act::Dazed && !body::BY_PLATE.load(Relaxed);
    e.container.set_new_damage(e.container.new_damage() * if open { GILLS } else { PLATES });
    false
}
/// It sinks for a while before it is gone. Tells whether it still lives.
pub fn dies(h: &mut dyn ServerHost, e: &LivingDeathEvent<'_>) -> bool {
    if e.kind != ID || e.source.damage_type == "minecraft:generic_kill" {
        return false;
    }
    let Some(mob) = h.entity(e.entity) else { return false };
    let living = LivingRef::new(mob);
    let killer = living.last_attacker(h).map(|who| who.id());
    let now = mob.level(h).and_then(|l| l.game_time(h)).unwrap_or(0);
    let dies = super::LEVIATHANS.with(e.entity, |own| {
        let first = !matches!(own.act, Act::Dying | Act::Dead);
        if first {
            (own.act, own.since, own.killer) = (Act::Dying, now, killer);
        }
        first
    });
    if dies == Some(true) {
        living.set_health(h, 1.);
        animate(h, mob, "dazed", now);
        mob.play_sound(h, "deepwild:entity.leviathan.death", 4., 1.);
    }
    dies == Some(true)
}

impl Beast for Leviathan {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        true
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let feet = e.position(h)?;
        let living = LivingRef::new(e);
        let health = living.health(h)?;
        if self.act == Act::Start {
            self.start(h, e, feet, now)?;
            self.health = health;
        }
        let pos = [feet[0], feet[1] + MIDDLE, feet[2]];
        let lost = std::mem::replace(&mut self.health, health) - health;
        let yaw = e.rotation(h)?[0];
        self.body.carry(h, l, e, feet, yaw, players, self.act != Act::Sleep);
        // `dies` has changed what is kept of it, and not this copy.
        if let Some((act, since, killer)) = super::LEVIATHANS.with(e.id(), |own| (own.act, own.since, own.killer))
            && act == Act::Dying
        {
            (self.act, self.since, self.killer) = (act, since, killer);
        }
        let age = now - self.since;
        self.tell(h, e, pos, players, now);
        if lost > 0.01 && self.act != Act::Dying {
            self.feel(h, l, e, pos);
        }
        let near = players.iter().filter(|p| p.prey).map(|p| (p, distance(p.pos, pos))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, far)| *far < SEES);
        if near.is_some() {
            self.seen = now;
        }
        match self.act {
            Act::Start | Act::Dead => {}
            Act::Sleep => {
                // Even what has no weight sinks in water.
                e.set_velocity(h, [0.; 3]);
                if let Some((bed, yaw)) = self.lair.filter(|(bed, _)| distance(*bed, feet) > 0.4) {
                    e.teleport_to(h, bed, Some([yaw, 0.]));
                }
                if age % 90 == 20 && players.iter().any(|p| distance(p.pos, pos) < 60.) {
                    e.play_sound(h, "deepwild:entity.leviathan.breathe", 3., 1.);
                    show(h, l, |signs| signs.bubble, self.gill(pos, yaw), 1.2, 14);
                }
                if age % 5 == 0
                    && let Some((lamp, at, far)) = light(h, l, pos)
                    && far < HEARS
                {
                    show(h, l, |signs| signs.bubble, at, 0.3, 8);
                    // Whoever threw it knows what they have done, or else whoever is nearest.
                    let owner = h.item_entity(lamp).and_then(|item| item.owner(h));
                    let thrown = players.iter().find(|p| Some(p.entity) == owner).or_else(|| super::nearest(players, pos).map(|(p, _)| p));
                    if let Some(p) = thrown {
                        crate::achievements::earn(h, p.who, "deepwild:wake");
                    }
                    lamp.discard(h);
                    self.to(h, e, Act::Rise, now);
                }
            }
            Act::Rise => {
                self.goal = [0., if age > 24 { 0.11 } else { 0. }, 0.];
                glide(h, e, &mut self.v, self.goal, yaw);
                if age > ROARS {
                    self.to(h, e, Act::Circle(now + 130), now);
                }
            }
            Act::Circle(until) => self.circle(h, e, l, now, pos, near, until),
            Act::Aim => {
                let Some((at, _)) = self.target(h, l, pos, near) else {
                    self.to(h, e, Act::Circle(now + 60), now);
                    return Some(());
                };
                turned(&mut self.v, swim::way(pos, at), 0.07, 0.12);
                swim::drive_free(h, e, self.v);
                if age > AIMS {
                    self.to(h, e, Act::Charge(true), now);
                }
            }
            Act::Charge(bites) => self.charge(h, e, l, now, pos, near, bites),
            Act::Dazed => {
                let low = swim::is_free(h, l, [pos[0], pos[1] - 3., pos[2]], [0., -1., 0.], 2.);
                glide(h, e, &mut self.v, [0., if low { -0.03 } else { 0. }, 0.], yaw);
                if age % 12 == 0 {
                    show(h, l, |signs| signs.bubble, self.gill(pos, yaw), 1.4, 8);
                }
                if age > DAZED {
                    e.play_sound(h, "deepwild:entity.leviathan.roar", 3., 1.2);
                    self.to(h, e, Act::Circle(now + 110), now);
                }
            }
            Act::Whirl(at) => {
                if age % 4 == 0 {
                    let off = [pos[0] - at[0], 0., pos[2] - at[2]];
                    let far = swim::length(off).max(0.1);
                    let inward = (far - 15.) / 9.;
                    let way = [-off[2] / far - off[0] / far * inward, (at[1] + 1. - pos[1]) / 14., off[0] / far - off[2] / far * inward];
                    self.goal = steer(h, l, pos, way, 8.);
                }
                turned(&mut self.v, self.goal, 0.06, ROAMS * 1.25);
                swim::drive_free(h, e, self.v);
                if age % 24 == 0 {
                    e.play_sound(h, "deepwild:entity.leviathan.whirl", 3., 1.);
                    for p in players.iter().filter(|p| p.prey && distance(p.pos, at) < 4.5 && age > 40) {
                        p.entity.hurt(h, "minecraft:mob_attack", CRUSH, Some(e), Some(e));
                    }
                }
                if age > WHIRLS {
                    self.to(h, e, if near.is_some() { Act::Aim } else { Act::Circle(now + 60) }, now);
                }
            }
            Act::Home => self.go_home(h, e, l, now, pos, near),
            Act::Dying => {
                glide(h, e, &mut self.v, [0., -0.05, 0.], yaw);
                if age % 4 == 0 {
                    show(h, l, |signs| signs.bubble, pos, 3.5, 16);
                }
                if age > DIES {
                    self.end(h, e, l);
                }
            }
        }
        Some(())
    }
}

impl Leviathan {
    fn start(&mut self, h: &mut dyn ServerHost, e: EntityRef, feet: Point, now: i64) -> Option<()> {
        swim::wake(h, e);
        e.set_no_physics(h, true);
        let yaw = e.rotation(h)?[0];
        self.sea = e.tags(h)?.iter().find_map(|tag| {
            let (x, z) = tag.strip_prefix(HOME)?.split_once('_')?;
            Some([x.parse().ok()?, z.parse().ok()?])
        });
        self.lair = Some((feet, yaw));
        let [x, z] = ahead(yaw);
        self.goal = [x, 0., z];
        self.v = self.goal.map(|v| v * 0.01);
        self.to(h, e, Act::Sleep, now);
        Some(())
    }
    fn to(&mut self, h: &mut dyn ServerHost, e: EntityRef, act: Act, now: i64) {
        let old = std::mem::replace(&mut self.act, act);
        self.since = now;
        let clip = |act: Act| match act {
            Act::Sleep => "sleep",
            Act::Rise => "roar",
            Act::Dazed | Act::Dying => "dazed",
            _ => "swim",
        };
        if old == Act::Start || clip(old) != clip(act) {
            animate(h, e, clip(act), if clip(act) == "swim" { 0 } else { now });
        }
        match act {
            Act::Rise => e.play_sound(h, "deepwild:entity.leviathan.roar", 5., 1.),
            Act::Aim => e.play_sound(h, "deepwild:entity.leviathan.roar", 2.5, 1.5),
            _ => false,
        };
    }
    /// Beside its neck, where it breathes.
    fn gill(&self, pos: Point, yaw: f32) -> Point {
        let [x, z] = ahead(yaw);
        let side = if self.since % 2 == 0 { 3.4 } else { -3.4 };
        [pos[0] + x * 1.5 - z * side, pos[1], pos[2] + z * 1.5 + x * side]
    }
    fn feel(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point) {
        if self.act == Act::Dazed {
            return;
        }
        // One hears that this was no use.
        e.play_sound(h, "minecraft:item.shield.block", 1.4, 0.6);
        show(h, l, |signs| signs.spark, pos, 2.2, 5);
    }
    /// The bar above, for everybody who is near.
    fn tell(&mut self, h: &mut dyn ServerHost, e: EntityRef, pos: Point, players: &[Player], now: i64) {
        let fights = !matches!(self.act, Act::Start | Act::Sleep | Act::Home | Act::Dead);
        if !fights {
            if let Some(bar) = self.bar.take() {
                bar.remove(h);
            }
            return;
        }
        let bar = match self.bar {
            Some(bar) => bar,
            None => {
                let id = format!("{BARS}{}", e.id());
                if let Some(old) = h.boss_bar(&id) {
                    old.remove(h);
                }
                let Ok(Some(bar)) = h.create_boss_bar(&id, Text::translate("entity.deepwild.leviathan", vec![])) else { return };
                bar.set_color(h, BossBarColor::Blue);
                let max = LivingRef::new(e).max_health(h).unwrap_or(400.);
                bar.set_max(h, max as i32);
                self.bar = Some(bar);
                bar
            }
        };
        let left = if self.act == Act::Dying { 0 } else { self.health.ceil() as i32 };
        if bar.value(h) != Some(left) {
            bar.set_value(h, left);
        }
        if now % 10 == 0 {
            let old = bar.players(h).unwrap_or_default();
            for who in &old {
                if players.iter().all(|p| p.who != *who || distance(p.pos, pos) > BAR) {
                    bar.remove_player(h, *who);
                }
            }
            for p in players.iter().filter(|p| distance(p.pos, pos) < BAR && !old.contains(&p.who)) {
                bar.add_player(h, p.who);
            }
        }
    }
    /// What it charges at: a light before everybody else. And whether it is one.
    fn target(&self, h: &dyn ServerHost, l: LevelRef, pos: Point, near: Option<(&Player, f64)>) -> Option<(Point, Option<EntityRef>)> {
        let lamp = light(h, l, pos).filter(|(_, _, far)| *far < 52.);
        lamp.map(|(e, at, _)| (at, Some(e))).or_else(|| near.map(|(p, _)| ([p.pos[0], p.pos[1] + 0.6, p.pos[2]], None)))
    }
    fn circle(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, pos: Point, near: Option<(&Player, f64)>, until: i64) {
        let target = self.target(h, l, pos, near);
        let Some((at, lamp)) = target else {
            if now - self.seen > BORED {
                self.to(h, e, Act::Home, now);
            }
            if now % 5 == 0 {
                self.goal = steer(h, l, pos, [self.v[0], 0., self.v[2]].map(|v| v / swim::length(self.v).max(0.01)), 12.);
            }
            turned(&mut self.v, self.goal, 0.03, ROAMS * 0.7);
            swim::drive_free(h, e, self.v);
            return;
        };
        if now % 5 == 0 {
            let off = [pos[0] - at[0], 0., pos[2] - at[2]];
            let far = swim::length(off).max(0.1);
            let inward = ((far - 25.) / 14.).clamp(-1., 1.4);
            let side = if self.turns % 2 == 0 { 1. } else { -1. };
            let way = [(-off[2] * side - off[0] * inward) / far, ((at[1] + 3. - pos[1]) / 18.).clamp(-0.6, 0.6), (off[0] * side - off[2] * inward) / far];
            self.goal = steer(h, l, pos, way, 12.);
        }
        turned(&mut self.v, self.goal, 0.045, ROAMS);
        swim::drive_free(h, e, self.v);
        if now < until || now % 5 != 0 {
            return;
        }
        let far = distance(pos, at);
        // Rock may come between them later, that is up to whoever it is after.
        let sees = swim::is_free(h, l, pos, swim::way(pos, at), far - 1.);
        if lamp.is_none() && self.turns % 3 == 2 {
            self.turns += 1;
            self.whirl(h, e, l, at, now);
        } else if sees && far > 15. || now - until > 160 {
            self.turns += 1;
            self.to(h, e, Act::Aim, now);
        }
    }
    fn whirl(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, at: Point, now: i64) {
        let whirl = Whirl { at, from: now, until: now + WHIRLS };
        for who in l.online_players(h).unwrap_or_default() {
            if who.entity().position(h).is_some_and(|pos| distance(pos, at) < 90.) {
                whirl::tell(h, who, &whirl);
            }
        }
        self.to(h, e, Act::Whirl(at), now);
    }
    fn charge(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, pos: Point, near: Option<(&Player, f64)>, bites: bool) {
        let age = now - self.since;
        let fast = (0.2 + age as f64 * 0.06).min(CHARGES);
        let way = self.v.map(|v| v / swim::length(self.v).max(0.01));
        let target = self.target(h, l, pos, near);
        let mut passed = true;
        if let Some((at, lamp)) = target {
            let to = swim::way(pos, at);
            let mouth = swim::add(pos, way, MOUTH);
            let ahead = (0..3).map(|i| to[i] * way[i]).sum::<f64>();
            passed = ahead < 0.25;
            // It hardly turns any more once it is fast.
            turned(&mut self.v, if passed { way } else { to }, if age < 14 { 0.05 } else { 0.019 }, fast);
            let close = distance(mouth, at);
            if close < 15. && bites && age % 4 == 0 {
                animate(h, e, "bite", now - (now % 32));
            }
            if let Some(lamp) = lamp.filter(|_| close < 4.) {
                lamp.discard(h);
                e.play_sound(h, "deepwild:entity.leviathan.bite", 3., 1.);
                passed = true;
            }
        } else {
            turned(&mut self.v, way, 0.01, fast);
        }
        if bites && let Some((p, _)) = near.filter(|(p, _)| distance(swim::add(pos, way, MOUTH), p.pos) < 4.6) {
            self.act = Act::Charge(false);
            e.play_sound(h, "deepwild:entity.leviathan.bite", 3., 1.);
            if !crate::mobs::shielded(h, e, p.entity) {
                p.entity.hurt(h, "minecraft:mob_attack", BITE, Some(e), Some(e));
            }
            p.who.set_velocity(h, [way[0] * 1.1, way[1] * 1.1 + 0.25, way[2] * 1.1]);
        }
        if age > 8 && broad(h, l, swim::add(pos, way, TIP + fast), way) >= 3 {
            self.crash(h, e, l, now, swim::add(pos, way, TIP));
            return;
        }
        swim::drive_free(h, e, self.v);
        if age > 90 || passed && age > 26 {
            animate(h, e, "swim", 0);
            let luck = i64::from(mix([now as i32, e.id() as i32, 3]) % 60);
            self.to(h, e, Act::Circle(now + 70 + luck), now);
        }
    }
    fn crash(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, at: Point) {
        self.v = self.v.map(|v| v * -0.12);
        // A light lures it into the rock once.
        if let Some((lamp, _, _)) = light(h, l, at).filter(|(_, _, far)| *far < 9.) {
            lamp.discard(h);
        }
        self.to(h, e, Act::Dazed, now);
        animate(h, e, "dazed", now);
        e.play_sound(h, "deepwild:entity.leviathan.crash", 4., 1.);
        show(h, l, |signs| signs.bubble, at, 2.6, 60);
        show(h, l, |signs| signs.dust, at, 2.6, 40);
    }
    fn go_home(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, pos: Point, near: Option<(&Player, f64)>) {
        let Some((bed, yaw)) = self.lair else { return };
        if near.is_some_and(|(_, far)| far < 40.) {
            self.to(h, e, Act::Circle(now + 60), now);
            return;
        }
        let goal = [bed[0], bed[1] + MIDDLE, bed[2]];
        let far = distance(pos, goal);
        // Nobody is there to see how it lies down.
        if far < 9. || now - self.since > 900 || near.is_none() && now - self.since > 200 {
            e.teleport_to(h, bed, Some([yaw, 0.]));
            e.set_velocity(h, [0.; 3]);
            swim::turn_to(h, e, { let [x, z] = ahead(yaw); [x, 0., z] });
            let living = LivingRef::new(e);
            let max = living.max_health(h).unwrap_or(400.);
            living.set_health(h, max);
            (self.v, self.health, self.turns) = ([0.; 3], max, 0);
            self.to(h, e, Act::Sleep, now);
            return;
        }
        if now % 5 == 0 {
            self.goal = steer(h, l, pos, swim::way(pos, goal), far.min(12.));
        }
        turned(&mut self.v, self.goal, 0.045, ROAMS);
        swim::drive_free(h, e, self.v);
    }
    /// It is over, and its sea is safe from now on.
    fn end(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef) {
        if let Some(bar) = self.bar.take() {
            bar.remove(h);
        }
        if let Some(sea) = self.sea {
            let mut slain = SLAIN.get_existing(h, Holder::Level).ok().flatten().unwrap_or_default();
            slain.push(sea);
            let _ = SLAIN.set(h, Holder::Level, slain);
        }
        self.act = Act::Dead;
        super::LEVIATHANS.with(e.id(), |own| own.act = Act::Dead);
        if let Some(at) = e.position(h) {
            show(h, l, |signs| signs.bubble, [at[0], at[1] + MIDDLE, at[2]], 4., 90);
        }
        // Whoever hit it last gets what it was worth.
        let killer = self.killer.and_then(|id| h.entity(id));
        e.hurt(h, "minecraft:generic_kill", 1e6, killer, killer);
    }
}
