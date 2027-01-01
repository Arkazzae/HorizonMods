//! The five bugs of the nest and the tame larva. What they share is here: whom they notice, how they walk, and moves that strike at the same
//! moment as their clips. Each of them has a file of its own for what it does.
mod burrower;
mod keeper;
mod larva;
mod mother;
mod pet;
mod spitter;

use super::{scent, spit, spray};
use crate::{
    Pos, mob_models,
    mobs::{self, Home, Player, Point, Settler, animate, distance, face},
};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

const HATCHING: &str = "deepwild_hatching";
const HOME: &str = "deepwild_home_";
/// Ticks after which a bug forgets whom it can't see any more, and how far it follows.
const FORGETS: i64 = 160;
const FOLLOWS: f64 = 30.;
/// How far bugs smell somebody who has a scent.
const SMELLS: f64 = 24.;
/// This many larvae around the mother or a broken egg are enough.
const LITTER: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Larva,
    Spitter,
    Burrower,
    Keeper,
    Mother,
    /// The larva of a player.
    Pet,
}
use Kind::*;
pub use pet::{interact, raise};

impl Kind {
    pub const ALL: [Kind; 6] = [Larva, Spitter, Burrower, Keeper, Mother, Pet];
    pub fn id(self) -> &'static str {
        match self {
            Larva => "deepwild:brood_larva",
            Spitter => "deepwild:brood_spitter",
            Burrower => "deepwild:brood_burrower",
            Keeper => "deepwild:brood_keeper",
            Mother => "deepwild:brood_mother",
            Pet => "deepwild:brood_pet",
        }
    }
    fn of(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }
    /// From how far it notices somebody who neither sneaks nor smells.
    fn far(self) -> f64 {
        match self {
            Larva => 10.,
            Spitter => 15.,
            Burrower => 14.,
            Keeper => 6.,
            Mother => 40.,
            Pet => 0.,
        }
    }
    /// The scent that its death leaves on whoever killed it.
    fn stain(self) -> i32 {
        match self {
            Larva => 240,
            Spitter | Burrower => 500,
            Keeper => 900,
            Mother | Pet => 0,
        }
    }
}

pub struct Foe {
    pub player: Player,
    pub scent: u8,
    /// The bugs take them for one of their own.
    pub friend: bool,
}

/// A clip and what happens in it, by the tick.
#[derive(Debug)]
struct Move {
    clip: &'static str,
    lasts: i64,
    cues: &'static [(i64, Cue)],
}
#[derive(Clone, Copy, Debug)]
enum Cue {
    /// A blow at everybody in front, or all around: how far from its middle, how hard, how far it pushes to the side and up.
    Hit { reach: f64, around: bool, damage: f32, push: [f64; 2] },
    /// It throws itself at its target, or away from it.
    Leap(f64, f64),
    /// The ground shakes: only who stands on it is hurt.
    Quake { reach: f64, damage: f32 },
    Spit,
    Lay,
    Roar,
    /// The tame larva brings something up.
    Cough,
    Sound(&'static str),
}

#[derive(Clone, Copy, Debug, Default)]
enum Act {
    #[default]
    New,
    /// Whatever it does when nobody is there.
    Rest,
    Hunt,
    Do(&'static Move),
    /// The keeper steps aside for a friend.
    Yield,
}

#[derive(Clone, Copy, Debug)]
struct Bug {
    kind: Kind,
    act: Act,
    since: i64,
    target: Option<u32>,
    seen: i64,
    health: f32,
    /// Whether it lost health since the last look, and who struck it last.
    hit: bool,
    by: Option<u32>,
    /// When it may strike again, and when it may do its rarer trick.
    ready: i64,
    trick: i64,
    /// Where it belongs and which way it looks there.
    home: (Point, f32),
    /// Where it stands and which way it looks, and whether its plate is up. The damage hook needs them.
    pos: Point,
    yaw: f32,
    /// The mother's pivot and scythes follow the heading she committed to at the start of a move.
    move_yaw: f32,
    guarded: bool,
    pet: pet::Pet,
}
static BUGS: Mutex<BTreeMap<u32, Bug>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    let Some(kind) = Kind::of(kind) else { return };
    let new = Bug {
        kind,
        act: Act::New,
        since: 0,
        target: None,
        seen: 0,
        health: 0.,
        hit: false,
        by: None,
        ready: 0,
        trick: 0,
        home: ([0.; 3], 0.),
        pos: [0.; 3],
        yaw: 0.,
        move_yaw: 0.,
        guarded: false,
        pet: pet::Pet::default(),
    };
    BUGS.lock().unwrap().insert(id, new);
}
pub fn leave(id: u32) {
    BUGS.lock().unwrap().remove(&id);
}
pub fn clear() {
    BUGS.lock().unwrap().clear();
    spit::clear()
}

/// Remembers who strikes a bug. The plate of a keeper stops most of what comes from the front.
pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    const PLATE: f32 = 0.15;
    let mut bugs = BUGS.lock().unwrap();
    let Some(bug) = bugs.get_mut(&(e.entity as u32)) else { return };
    bug.by = u32::try_from(e.source.causing).ok().filter(|&id| id > 0);
    if let Some(from) = e.source.position
        && bug.guarded
        && ahead(bug.pos, bug.yaw, from) > 0.25
    {
        e.container.set_new_damage(e.container.new_damage() * PLATE);
    }
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(kind) = Kind::of(event.kind) else { return };
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let table = kind.id().replace(':', ":entities/");
    let loot = level.roll_loot(h, &table, pos, None, None).ok().flatten().unwrap_or_default();
    let drop = |stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10);
    event.drops.extend(loot.into_iter().map(drop));
    let killer = u32::try_from(event.source.causing).ok();
    if let Some(who) = mobs::players(h, level).iter().find(|who| who.prey && Some(who.entity.id()) == killer) {
        scent::add(h, who.entity, kind.stain());
    }
}
pub fn experience(event: &mut LivingExperienceDropEvent<'_>) {
    event.amount = match Kind::of(event.kind) {
        Some(Larva) => 2,
        Some(Keeper) => 15,
        Some(Mother) => 80,
        Some(Pet) => 0,
        _ => event.amount,
    };
}

/// A larva that crawls out of an egg.
pub fn larva(h: &mut dyn ServerHost, l: LevelRef, at: Point) {
    let near = l.entities_in(h, at.map(|n| n - 20.), at.map(|n| n + 20.)).unwrap_or_default();
    if near.iter().filter(|e| e.kind(h).is_some_and(|k| k.id(h) == Larva.id())).count() >= LITTER {
        return;
    }
    let Some(dimension) = l.dimension().id(h) else { return };
    let tags = Tag::List(vec![Tag::String(HATCHING.into())].into());
    h.summon(&dimension.to_string(), Larva.id(), at, Compound::from([("Tags".into(), tags)]));
}

/// The cosine between the way a mob looks and the way to a point.
fn ahead(pos: Point, yaw: f32, to: Point) -> f64 {
    let [x, z] = [to[0] - pos[0], to[2] - pos[2]];
    let yaw = f64::from(yaw).to_radians();
    (z * yaw.cos() - x * yaw.sin()) / x.hypot(z).max(0.01)
}
fn flat(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}
/// A point `far` away from `from`, on the side of `to` or, when `far` is negative, on the other side.
fn toward(from: Point, to: Point, far: f64) -> Point {
    let apart = flat(from, to).max(0.01);
    [from[0] + (to[0] - from[0]) / apart * far, from[1], from[2] + (to[2] - from[2]) / apart * far]
}

/// One bug at work.
struct Scene<'a> {
    h: &'a mut dyn ServerHost,
    l: LevelRef,
    e: EntityRef,
    mob: MobRef,
    now: i64,
    foes: &'a [Foe],
    /// A number that is different for every bug and every look.
    dice: u32,
}

impl Scene<'_> {
    fn sound(&mut self, bug: &Bug, name: &str, volume: f32) {
        let pitch = 0.9 + (self.dice >> 5 & 31) as f32 / 160.;
        self.e.play_sound(self.h, &format!("{}.{name}", bug.kind.id().replace(':', ":entity.")), volume, pitch);
    }
    fn sees(&self, foe: &Foe) -> bool {
        LivingRef::new(self.e).has_line_of_sight(self.h, foe.player.entity) == Some(true)
    }
    fn foe(&self, id: Option<u32>) -> Option<&Foe> {
        self.foes.iter().find(|foe| Some(foe.player.entity.id()) == id && foe.player.prey)
    }

    /// Whom it hunts: whom it hunted before, or the nearest one it notices.
    fn target(&mut self, bug: &mut Bug, far: f64) -> Option<(Point, f64)> {
        if let Some(foe) = self.foe(bug.target).filter(|foe| !foe.friend) {
            let away = distance(foe.player.pos, bug.pos);
            let sees = away < FOLLOWS && self.sees(foe);
            if sees {
                bug.seen = self.now;
            }
            if self.now - bug.seen < FORGETS {
                return Some((foe.player.pos, away));
            }
        }
        bug.target = None;
        let noticed = |foe: &&Foe| {
            let far = match foe.scent {
                0 if foe.player.quiet => far * 0.4,
                0 => far,
                _ => far.max(SMELLS),
            };
            foe.player.prey && !foe.friend && distance(foe.player.pos, bug.pos) < far
        };
        let mut near: Vec<_> = self.foes.iter().filter(noticed).collect();
        near.sort_by(|a, b| distance(a.player.pos, bug.pos).total_cmp(&distance(b.player.pos, bug.pos)));
        let foe = near.into_iter().find(|foe| self.sees(foe))?;
        bug.target = Some(foe.player.entity.id());
        bug.seen = self.now;
        Some((foe.player.pos, distance(foe.player.pos, bug.pos)))
    }

    fn start(&mut self, bug: &mut Bug, doing: &'static Move) {
        self.mob.stop(self.h);
        bug.move_yaw = bug.yaw;
        let _ = mob_models::look(self.h, self.e, |look| {
            look.clip = doing.clip.into();
            look.since = self.now;
        });
        (bug.act, bug.since) = (Act::Do(doing), self.now);
    }
    /// Goes on without a clip of its own, so that the model walks and stands by itself.
    fn go(&mut self, bug: &mut Bug, act: Act) {
        animate(self.h, self.e, "", self.now);
        (bug.act, bug.since) = (act, self.now);
    }
    fn face(&mut self, bug: &mut Bug, to: Point) {
        face(self.h, self.e, bug.pos, to);
        bug.yaw = (bug.pos[0] - to[0]).atan2(to[2] - bug.pos[2]).to_degrees() as f32;
    }
    fn walk(&mut self, bug: &Bug, to: Point, speed: f64) {
        if (self.now - bug.since) % 8 < 4 {
            self.mob.move_to(self.h, to, speed);
        }
    }
    /// A few steps now and then.
    fn stroll(&mut self, bug: &Bug) {
        if self.dice % 30 == 0 {
            let way = f64::from(self.dice >> 8 & 1023) / 1024. * std::f64::consts::TAU;
            let far = 3. + f64::from(self.dice >> 18 & 3);
            let [x, y, z] = bug.pos;
            self.mob.move_to(self.h, [x + way.cos() * far, y, z + way.sin() * far], 0.8);
        } else if self.dice % 97 == 0 {
            self.sound(bug, "ambient", 0.7);
        }
    }

    fn cue(&mut self, bug: &mut Bug, cue: Cue) {
        match cue {
            Cue::Sound(name) => self.sound(bug, name, 1.),
            Cue::Leap(speed, up) => {
                let Some(to) = self.foe(bug.target).map(|foe| foe.player.pos) else { return };
                let [x, _, z] = toward([0.; 3], [to[0] - bug.pos[0], 0., to[2] - bug.pos[2]], speed);
                self.e.set_velocity(self.h, [x, up, z]);
            }
            Cue::Hit { reach, around, damage, push } => {
                let hit = |foe: &&Foe| {
                    let to = foe.player.pos;
                    let front = if bug.kind == Mother {
                        mother::in_sweep(bug.pos, bug.yaw, to)
                    } else {
                        around || ahead(bug.pos, bug.yaw, to) > 0.3 || flat(bug.pos, to) < 0.8
                    };
                    foe.player.prey && front && flat(bug.pos, to) < reach && (-2.5..3.5).contains(&(to[1] - bug.pos[1]))
                };
                for foe in self.foes.iter().filter(hit) {
                    self.strike(bug, foe, damage, push);
                }
            }
            Cue::Quake { reach, damage } => {
                spray::quake(self.h, self.l, bug.pos, reach);
                for foe in self.foes {
                    let grounded = foe.player.entity.on_ground(self.h) == Some(true);
                    let level = (foe.player.pos[1] - bug.pos[1]).abs() < 2.5;
                    if foe.player.prey && grounded && level && flat(bug.pos, foe.player.pos) < reach {
                        self.strike(bug, foe, damage, [0.3, 0.7]);
                    }
                }
            }
            Cue::Spit => {
                let Some(to) = self.foe(bug.target).map(|foe| foe.player.pos) else { return };
                let mouth = toward([bug.pos[0], bug.pos[1] + 0.8, bug.pos[2]], to, 0.7);
                spit::shoot(self.l, self.e, mouth, [to[0], to[1] + 1., to[2]]);
            }
            Cue::Lay => {
                for side in [-1., 1.] {
                    let yaw = f64::from(bug.yaw).to_radians() + side * 0.35;
                    let at = [bug.pos[0] + yaw.sin() * 5., bug.pos[1] + 0.2, bug.pos[2] - yaw.cos() * 5.];
                    let free = self.l.line_of_sight(self.h, [bug.pos[0], at[1] + 0.6, bug.pos[2]], [at[0], at[1] + 0.6, at[2]]);
                    larva(self.h, self.l, if free == Some(true) { at } else { bug.pos });
                }
            }
            Cue::Cough => pet::cough(self, bug),
            Cue::Roar => {
                for foe in self.foes.iter().filter(|foe| foe.player.prey && distance(foe.player.pos, bug.pos) < 32.) {
                    scent::add(self.h, foe.player.entity, 1200);
                    mobs::effect(self.h, foe.player.entity, "minecraft:darkness", 100);
                }
            }
        }
    }
    fn strike(&mut self, bug: &Bug, foe: &Foe, damage: f32, [side, up]: [f64; 2]) {
        let hurt = foe.player.entity.hurt(self.h, "minecraft:mob_attack", damage, Some(self.e), Some(self.e));
        if hurt == Some(true) && (side > 0.3 || up > 0.3) {
            let to = foe.player.pos;
            let [x, _, z] = toward([0.; 3], [to[0] - bug.pos[0], 0., to[2] - bug.pos[2]], side);
            foe.player.who.set_velocity(self.h, [x, up, z]);
        }
    }
}

/// Wakes a bug that was just made or loaded.
fn wake(s: &mut Scene<'_>, bug: &mut Bug) -> Option<()> {
    s.mob.set_no_ai(s.h, true);
    s.mob.set_navigation_ticks(s.h, true);
    let tags = s.e.tags(s.h)?;
    let saved = tags.iter().find_map(|tag| {
        let mut parts = tag.strip_prefix(HOME)?.split('_').map(|n| n.parse::<f64>().ok());
        let mut next = || parts.next().flatten();
        Some(([next()?, next()?, next()?], next()? as f32))
    });
    bug.home = saved.unwrap_or((bug.pos, bug.yaw));
    if matches!(bug.kind, Keeper | Mother) {
        s.mob.set_persistence_required(s.h);
        if saved.is_none() {
            let ([x, y, z], yaw) = bug.home;
            s.e.add_tag(s.h, &format!("{HOME}{x:.1}_{y:.1}_{z:.1}_{yaw:.0}"));
        }
    }
    if bug.kind == Pet {
        bug.pet = pet::Pet::load(&tags);
    }
    let new = s.e.remove_tag(s.h, HATCHING);
    if new {
        // The game gives a new mob the health of the one it is modelled on.
        LivingRef::new(s.e).heal(s.h, 100.);
    }
    bug.health = LivingRef::new(s.e).health(s.h)?;
    if new {
        s.start(bug, &larva::HATCH);
    } else {
        s.go(bug, Act::Rest);
    }
    Some(())
}

fn step(s: &mut Scene<'_>, bug: &mut Bug) -> Option<()> {
    bug.pos = s.e.position(s.h)?;
    if bug.kind != Mother || matches!(bug.act, Act::New) {
        bug.yaw = s.e.body_yaw(s.h).unwrap_or(bug.yaw);
    }
    let health = LivingRef::new(s.e).health(s.h)?;
    bug.hit |= health < std::mem::replace(&mut bug.health, health);
    if let Act::Do(doing) = bug.act {
        let age = s.now - bug.since;
        if bug.kind == Mother {
            bug.yaw = mother::heading(doing, bug.move_yaw, age);
            mother::pose(s, bug.yaw, 0.);
        }
        for (_, cue) in doing.cues.iter().filter(|(at, _)| *at == age) {
            s.cue(bug, *cue);
        }
        if age < doing.lasts {
            return Some(());
        }
        s.go(bug, Act::Hunt);
    }
    if bug.hit
        && bug.kind != Pet
        && let Some(foe) = s.foe(bug.by)
    {
        let who = foe.player.entity;
        (bug.target, bug.seen) = (Some(who.id()), s.now);
        scent::touch(s.h, who);
    }
    if matches!(bug.act, Act::New) {
        return wake(s, bug);
    }
    match bug.kind {
        Larva => larva::step(s, bug),
        Spitter => spitter::step(s, bug),
        Burrower => burrower::step(s, bug),
        Keeper => keeper::step(s, bug),
        Mother => mother::step(s, bug),
        Pet => pet::step(s, bug),
    }
    bug.hit = false;
    Some(())
}

/// Neither the clock nor the ids may show in what comes out: many moves ask at the same beat.
fn dice(now: i64, id: u32) -> u32 {
    let mixed = (now as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(u64::from(id).wrapping_mul(0xD1B5_4A32_D192_ED03));
    let mixed = (mixed ^ mixed >> 32).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (mixed ^ mixed >> 29) as u32
}

/// What the nest is made of, where a bug may come up.
fn ground(name: &str) -> bool {
    matches!(
        name,
        "deepwild:brood_flesh" | "deepwild:brood_bumps" | "deepwild:brood_flesh_vein" | "deepwild:brood_slime" | "minecraft:deepslate"
    )
}
fn soft(s: &Scene<'_>, [x, y, z]: Point) -> bool {
    let below: Pos = [x, y - 0.5, z].map(|v| v.floor() as i32);
    mobs::name(s.h, s.l, below).is_some_and(|name| name != "minecraft:deepslate" && ground(&name))
}

/// The nest is never empty for long.
fn refill(h: &mut dyn ServerHost, l: LevelRef, now: i64, foes: &[Foe]) {
    const SETTLERS: [Settler; 3] = [
        Settler { id: "deepwild:brood_larva", home: Home::Biome(super::ID), size: [0.6, 0.5], apart: 9., most: 1, above: 12 },
        Settler { id: "deepwild:brood_spitter", home: Home::Biome(super::ID), size: [1.1, 1.1], apart: 22., most: 1, above: 12 },
        Settler { id: "deepwild:brood_burrower", home: Home::Biome(super::ID), size: [1.1, 0.9], apart: 26., most: 1, above: 12 },
    ];
    let settler = &SETTLERS[[0, 0, 1, 2][(now / 100 % 4) as usize]];
    let players: Vec<_> = foes.iter().map(|foe| &foe.player).collect();
    mobs::settle(h, l, now, &players, settler, |h, [x, y, z], roof| {
        let fits = roof - y > 1 && ground(&mobs::name(h, l, [x, y - 1, z])?);
        fits.then_some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
    });
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let sample = now % 100 == 50;
    let jobs: Vec<_> = BUGS
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, bug)| {
            matches!(bug.act, Act::New | Act::Do(_)) || bug.kind == Keeper
                || bug.kind == Mother && matches!(bug.act, Act::Hunt)
                || (now + i64::from(**id)) % 4 == 0
        })
        .map(|(&id, &bug)| (id, bug))
        .collect();
    if jobs.is_empty() && !sample && !spit::flying() {
        return;
    }
    let foes = scent::players(h, l);
    spit::tick(h, l, &foes);
    let peaceful = l.difficulty(h) == Some("peaceful");
    if sample && !peaceful {
        refill(h, l, now, &foes);
    }
    // No lock spans a call into the host.
    for (id, mut bug) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        if peaceful && !matches!(bug.kind, Keeper | Mother | Pet) {
            e.discard(h);
            continue;
        }
        let Some(mob) = h.mob(e) else { continue };
        step(&mut Scene { h, l, e, mob, now, foes: &foes, dice: dice(now, id) }, &mut bug);
        if let Some(kept) = BUGS.lock().unwrap().get_mut(&id) {
            *kept = bug;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_fit_their_clips() {
        let all: [(Kind, &[&Move]); 6] = [
            (Larva, &[&larva::HATCH, &larva::LEAP]),
            (Spitter, &[&spitter::SPIT, &spitter::DODGE]),
            (Burrower, &[&burrower::BURST, &burrower::SLASH, &burrower::DIG]),
            (Keeper, &[&keeper::PEEK, &keeper::RAM]),
            (Mother, &[&mother::WAKE, &mother::LEFT, &mother::RIGHT, &mother::REAP, &mother::SLAM, &mother::LAY]),
            (Pet, &[&larva::HATCH, &pet::CHEW, &pet::SPIT]),
        ];
        for (kind, moves) in all {
            let model = crate::models::all().find(|m| kind.id().ends_with(m.id)).unwrap();
            for doing in moves {
                let clip = &model.clips[model.clip(doing.clip).unwrap()];
                assert_eq!((clip.seconds * 20.).round() as i64, doing.lasts, "{} {}", model.id, clip.name);
                assert!(!clip.looped && doing.cues.iter().all(|(at, _)| *at < doing.lasts));
            }
        }
    }

    #[test]
    fn a_mob_knows_its_front() {
        // A yaw of 0 looks to +z, one of 90 to -x.
        assert!(ahead([0.; 3], 0., [0., 0., 5.]) > 0.99 && ahead([0.; 3], 90., [-5., 0., 0.]) > 0.99);
        assert!(ahead([0.; 3], 0., [5., 0., 0.]).abs() < 0.01 && ahead([0.; 3], 90., [5., 0., 0.]) < -0.99);
        assert_eq!(toward([1., 2., 3.], [5., 9., 3.], -2.), [-1., 2., 3.]);
    }
}
