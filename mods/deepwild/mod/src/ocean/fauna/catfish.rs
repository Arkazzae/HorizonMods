//! The Giant Catfish, as big as a boat and gentle. Give it a small fish and it lets somebody hold on to its back, and
//! takes them where they look.
use super::{shoal, swim};
use crate::{
    mobs::{Player, Point, animate},
    ocean::noise::swirl,
    storm::herd::Beast,
};
use mod_api::*;

pub const ID: &str = "deepwild:catfish";
const FOOD: [&str; 4] = [shoal::BLIND, shoal::GLASS, "minecraft:cod", "minecraft:salmon"];
/// Ticks that it carries somebody for each fish, and the most it remembers.
const CARRIES: i64 = 800;
const MOST: i64 = 3200;
/// Blocks a tick, alone and with somebody on its back.
const SLOW: f64 = 0.055;
const FAST: f64 = 0.34;
const FLEES: i64 = 70;

#[derive(Clone, Copy, Default)]
pub struct Catfish {
    awake: bool,
    health: f32,
    v: Point,
    goal: Point,
    flees: i64,
    /// Until then it lets itself be ridden.
    friend: i64,
}
impl Beast for Catfish {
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
        }
        let hit = health < std::mem::replace(&mut self.health, health);
        let near = super::nearest(players, pos);
        let far = near.map_or(f64::MAX, |(_, far)| far);
        let thinks = (now + i64::from(e.id())) % 8 == 0;
        if far > 64. && !thinks {
            return None;
        }
        if !swim::is_afloat(h, e) {
            return Some(());
        }
        let middle = [pos[0], pos[1] + 0.5, pos[2]];
        let rider = e.passengers(h)?.first().copied();
        if let Some(rider) = rider {
            if now >= self.friend || hit {
                e.eject_passengers(h);
                e.play_sound(h, "deepwild:entity.catfish.ambient", 1., 0.8);
            } else if now % 2 == 0 {
                let look = rider.view_vector(h)?;
                let free = swim::clear_way(h, l, middle, look, 2.6, e.id());
                self.goal = free.map_or([0.; 3], |way| way.map(|v| v * FAST));
            }
        } else if hit {
            self.friend = 0;
            self.flees = now + FLEES;
            let way = near.map_or([0., 1., 0.], |(p, _)| swim::way(p.pos, pos));
            self.goal = swim::clear_way(h, l, middle, [way[0], way[1] * 0.4, way[2]], 3., e.id()).unwrap_or_default().map(|v| v * 0.3);
        } else if thinks && now >= self.flees {
            // It looks for the middle of wide water, and comes closer to somebody who has fed it.
            let spot = [pos[0] / 30., pos[1] / 22., pos[2] / 30. + now as f64 / 420.].map(|v| v as f32);
            let mut way = [e.id(), e.id() + 1, e.id() + 2].map(|salt| f64::from(swirl(salt, spot)) * 2.);
            way[1] *= 0.5;
            if let Some((p, far)) = near.filter(|_| now < self.friend) {
                way = if far > 4. { swim::way(pos, p.pos).map(|v| v * 1.6) } else { [0.; 3] };
            }
            let free = swim::clear_way(h, l, middle, way.map(|v| v / swim::length(way).max(1.)), 4., e.id());
            self.goal = free.map_or([0.; 3], |way| way.map(|v| v * SLOW));
        }
        if thinks && crate::mobs::mix(e, now).is_multiple_of(90) {
            e.play_sound(h, "deepwild:entity.catfish.ambient", 1., 1.);
        }
        let goal = self.goal;
        swim::drive(h, l, e, pos, &mut self.v, goal, if rider.is_some() { 0.14 } else { 0.05 });
        Some(())
    }
}

pub fn interact(h: &mut dyn ServerHost, e: EntityRef, who: PlayerRef, hand: Hand, held: Option<&str>) -> Option<InteractionResult> {
    let l = e.level(h)?;
    let now = l.game_time(h)?;
    let friend = super::CATFISH.with(e.id(), |own| own.friend)?;
    if held.is_some_and(|held| FOOD.contains(&held)) {
        if friend - now > MOST - CARRIES / 2 {
            return Some(InteractionResult::Consume);
        }
        if !who.is_creative(h)? {
            let living = LivingRef::new(who.entity());
            let rest = living.hand_item(h, hand)?.shrink(1);
            let _ = living.set_hand_item(h, hand, rest);
        }
        super::CATFISH.with(e.id(), |own| own.friend = (friend.max(now) + CARRIES).min(now + MOST));
        LivingRef::new(e).heal(h, 6.);
        animate(h, e, "eat", now);
        e.play_sound(h, "deepwild:entity.catfish.eat", 1., 1.);
        let [x, y, z] = e.position(h)?;
        super::show(h, l, |signs| signs.heart, [x, y + 1.3, z], 0.5, 5);
        return Some(InteractionResult::SuccessServer);
    }
    if hand != Hand::Main || now >= friend || !e.passengers(h)?.is_empty() {
        return None;
    }
    who.entity().start_riding(h, e, true).then(|| {
        crate::achievements::earn(h, who, "deepwild:catfish");
        InteractionResult::SuccessServer
    })
}
