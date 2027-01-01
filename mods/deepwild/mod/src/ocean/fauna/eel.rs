//! The Crevice Eel. It looks out of a crack in the wall of a tunnel and slips back when somebody comes. It starts no
//! fights, but it bites whoever hits it. One without a crack swims against the current.
use super::swim;
use crate::{
    Pos,
    mobs::{Player, Point, animate, distance},
    ocean::{carve::Den, noise::swirl, pull},
    storm::herd::Beast,
};
use mod_api::*;

pub const ID: &str = "deepwild:crevice_eel";
/// Keeps where its crack is, over a save.
const DEN: &str = "deepwild_den_";
/// It hides when somebody is this close, and looks out again when they are so far away for so many ticks.
const SHY: f64 = 5.;
const BOLD: f64 = 7.5;
const WAITS: i64 = 50;
/// How far it looks out, and how deep it hides.
const OUT: f64 = 0.45;
const IN: f64 = -1.25;
const BITE: f32 = 3.;
const REACH: f64 = 2.6;

#[derive(Clone, Copy, Default)]
pub struct Eel {
    awake: bool,
    den: Option<Den>,
    /// How far it is out of its crack.
    out: f64,
    /// When it may look out again.
    shy: i64,
    /// Whom it bites, and when its teeth close.
    bites: Option<(u32, i64)>,
    health: f32,
    v: Point,
    goal: Point,
}
pub fn tag(den: Den) -> String {
    let [x, y, z] = den.at;
    format!("{DEN}{x}_{y}_{z}_{}_{}", den.out[0], den.out[1])
}
fn den(tag: &str) -> Option<Den> {
    let all: Vec<i32> = tag.strip_prefix(DEN)?.split('_').map(|v| v.parse().ok()).collect::<Option<_>>()?;
    let &[x, y, z, a, b] = all.as_slice() else { return None };
    (a.abs() + b.abs() == 1).then_some(Den { at: [x, y, z], out: [a, b] })
}
/// Where it is when it is so far out of its crack.
fn place(den: Den, out: f64) -> Point {
    let [x, y, z]: Pos = den.at;
    [f64::from(x) + 0.5 + f64::from(den.out[0]) * out, f64::from(y) + 0.22, f64::from(z) + 0.5 + f64::from(den.out[1]) * out]
}

impl Beast for Eel {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        true
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        let health = LivingRef::new(e).health(h)?;
        if !self.awake {
            swim::wake(h, e);
            self.awake = true;
            self.health = health;
            self.den = e.tags(h)?.iter().find_map(|tag| den(tag));
            self.out = if self.den.is_some() { OUT } else { 0. };
        }
        let hit = health < std::mem::replace(&mut self.health, health);
        if hit && let Some(foe) = LivingRef::new(e).last_attacker(h) {
            animate(h, e, "snap", now);
            self.bites = Some((foe.id(), now + 5));
            e.play_sound(h, "deepwild:entity.crevice_eel.bite", 1., 1.);
        }
        if let Some((foe, _)) = self.bites.take_if(|(_, due)| now >= *due)
            && let Some(foe) = h.entity(foe)
            && foe.position(h).is_some_and(|at| distance(at, pos) < REACH + 0.6)
        {
            foe.hurt(h, "minecraft:mob_attack", BITE, Some(e), Some(e));
        }
        if !swim::is_afloat(h, e) && self.den.is_none() {
            return Some(());
        }
        match self.den {
            Some(den) if distance(pos, place(den, self.out)) < 3. => self.peek(h, e, l, now, players, den, hit),
            _ => {
                self.den = None;
                self.roam(h, e, l, now, pos);
                Some(())
            }
        }
    }
}
impl Eel {
    fn peek(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player], den: Den, hit: bool) -> Option<()> {
        let front = place(den, 0.5);
        let near = super::nearest(players, front).map_or(f64::MAX, |(_, far)| far);
        // Somebody has dug its crack away.
        if now % 40 == 0 && !swim::is_wet(h, l, den.at) {
            self.den = None;
            return Some(());
        }
        let was_out = self.out > OUT * 0.5;
        if near < SHY || hit {
            if now >= self.shy && was_out && self.bites.is_none() {
                e.play_sound(h, "deepwild:entity.crevice_eel.hide", 1., 1.);
                super::show(h, l, |signs| signs.bubble, front, 0.15, 4);
            }
            self.shy = now + WAITS;
        } else if near < BOLD && now < self.shy {
            self.shy = self.shy.max(now + 10);
        }
        // It bites first and hides then.
        let goal = if now < self.shy && self.bites.is_none() { IN } else { OUT };
        let step = if self.bites.is_some() { 0.4 } else if goal < self.out { 0.22 } else { 0.035 };
        self.out += (goal - self.out).clamp(-step, step);
        if self.bites.is_none() && now % 5 == 0 {
            animate(h, e, "peek", now);
        }
        // Nobody far away sees it move.
        if near < 48. || now % 20 == 0 {
            let to = place(den, self.out);
            if distance(to, e.position(h)?) > 0.01 {
                e.teleport_to(h, to, None);
            }
            e.set_velocity(h, [0.; 3]);
            swim::turn_to(h, e, [f64::from(den.out[0]), 0., f64::from(den.out[1])]);
        }
        Some(())
    }
    fn roam(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, pos: Point) {
        if (now + i64::from(e.id())) % 8 == 0 {
            if self.bites.is_none() {
                animate(h, e, "swim", 0);
            }
            let spot = [pos[0] / 15., pos[1] / 11., pos[2] / 15. + now as f64 / 180.].map(|v| v as f32);
            let way = [e.id(), e.id() + 1, e.id() + 2].map(|salt| f64::from(swirl(salt, spot)) * 2.);
            let against = pull::flow(pos).map(|flow| flow.map(|v| -f64::from(v) * 0.5)).unwrap_or_default();
            let way = swim::add(way, against, 1.);
            let way = way.map(|v| v / swim::length(way).max(0.01));
            let free = swim::clear_way(h, l, pos, [way[0], way[1] * 0.5, way[2]], 2.4, e.id());
            self.goal = free.map_or([0.; 3], |way| way.map(|v| v * 0.1));
        }
        let goal = self.goal;
        swim::drive(h, l, e, pos, &mut self.v, goal, 0.09);
    }
}

#[test]
fn an_eel_remembers_its_crack() {
    let home = Den { at: [-12, 31, 400], out: [0, -1] };
    assert_eq!(den(&tag(home)), Some(home));
    assert_eq!(den("deepwild_den_1_2_3"), None);
    let [hidden, looks] = [IN, OUT].map(|out| place(home, out)[2]);
    assert!(looks < 400.5 && hidden > 401.);
}
