//! Who lives where. Eels move into the cracks as soon as they are made, everybody else comes when somebody is near, out of
//! their sight.
use super::{CATFISH, LANTERNS, catfish, eel, lantern, shoal, swim};
use crate::{
    Pos,
    mob_rates::Rates,
    mobs::{Player, Point, distance},
    ocean::{basin, pull, realm},
};
use mod_api::*;
use std::sync::{Mutex, PoisonError};

/// Ticks between two looks around the players, and how many places are looked at each time.
pub const EVERY: i64 = 20;
const TRIES: i32 = 10;
/// The cracks that wait for their eel.
static EMPTY: Mutex<Vec<([i32; 2], crate::ocean::carve::Den)>> = Mutex::new(Vec::new());

pub fn clear() {
    EMPTY.lock().unwrap_or_else(PoisonError::into_inner).clear();
}
fn spawns(h: &dyn ServerHost, l: LevelRef) -> bool {
    l.game_rule(h, "minecraft:spawn_mobs") != Ok(Some(GameRuleValue::Bool(false)))
}
/// A new chunk was loaded.
pub fn found(h: &dyn ServerHost, l: LevelRef, chunk: [i32; 2]) {
    if let Some(den) = basin::den(chunk)
        && spawns(h, l)
    {
        EMPTY.lock().unwrap_or_else(PoisonError::into_inner).push((chunk, den));
    }
}
fn move_in(h: &mut dyn ServerHost, l: LevelRef, rates: &Rates, now: i64) -> Option<()> {
    let dimension = l.dimension().id(h)?.to_string();
    let empty = std::mem::take(&mut *EMPTY.lock().unwrap_or_else(PoisonError::into_inner));
    for (chunk, den) in empty {
        let at = den.at.map(|v| f64::from(v) + 0.5);
        // The chunk may be gone again. Its crack stays empty then.
        if swim::is_wet(h, l, den.at) && rates.tries(eel::ID, (chunk, now)) > 0 {
            let tags = Tag::List(vec![Tag::String(eel::tag(den).as_str().into())]);
            h.summon(&dimension, eel::ID, [at[0], at[1] - 0.28, at[2]], Compound::from([("Tags".into(), tags)]));
        }
    }
    Some(())
}

pub fn settle(h: &mut dyn ServerHost, l: LevelRef, now: i64, players: &[Player]) {
    if !spawns(h, l) {
        return;
    }
    let rates = Rates::read(h, "deepwild");
    move_in(h, l, &rates, now);
    for player in players {
        for i in 0..TRIES {
            // The golden angle spreads the looks evenly, others every time.
            let luck = crate::place::mix([now as i32, player.entity.id() as i32, i]);
            let angle = f64::from(luck & 0xffff) / 10430.;
            let away = 24. + f64::from(luck >> 16 & 15);
            let up = f64::from(luck >> 20 & 31) - 15.5;
            let at = [player.pos[0] + angle.cos() * away, player.pos[1] + up, player.pos[2] + angle.sin() * away];
            if try_at(h, l, now, players, &rates, at, luck).is_some() {
                break;
            }
        }
    }
}

/// Puts somebody into the water there, if it is a good place.
fn try_at(h: &mut dyn ServerHost, l: LevelRef, now: i64, players: &[Player], rates: &Rates, at: Point, luck: u32) -> Option<()> {
    let block: Pos = swim::block(at);
    if !swim::is_wet(h, l, block) || players.iter().any(|p| distance(p.pos, at) < 20.) {
        return None;
    }
    let biome = l.biome_at(h, block)?;
    let sea = biome == realm::SEA;
    if !sea && biome != realm::FLOODED {
        return None;
    }
    let calm = l.difficulty(h) == Some("peaceful");
    let roll = (luck >> 7) % 100;
    let wide = || [[3., 0., 0.], [-3., 0., 0.], [0., 0., 3.], [0., 0., -3.], [0., 2., 0.]].iter().all(|by| swim::is_wet(h, l, swim::block(swim::add(at, *by, 1.))));
    let count = |far: f64, id: &str| {
        let near = l.entities_in(h, at.map(|v| v - far), at.map(|v| v + far)).unwrap_or_default();
        near.iter().filter(|e| e.kind(h).is_some_and(|kind| kind.id(h) == id)).count()
    };
    let flows = pull::flow(at).is_some();
    let y = at[1];
    let (kind, many) = match (sea, roll) {
        // In the open water of the shelf, near the buds.
        (true, 0..30) if y > 14. && !calm && LANTERNS.ids().len() < 24 && count(34., lantern::ID) == 0 && wide() => (lantern::ID, 1),
        (true, 0..12) if y <= 14. && !calm && LANTERNS.ids().len() < 24 && count(52., lantern::ID) == 0 && wide() => (lantern::ID, 1),
        (_, 30..42) if y > -24. && CATFISH.ids().len() < 16 && count(64., catfish::ID) == 0 && wide() => (catfish::ID, 1),
        (false, 42..75) if flows && shoal::count(at, 40.) < 14 => (shoal::GLASS, 6),
        (true, 42..60) if y > 0. && shoal::count(at, 40.) < 18 => (shoal::GLASS, 7),
        (_, 60..100) if !flows && shoal::count(at, 40.) < 16 => (shoal::BLIND, 5),
        _ => return None,
    };
    let dimension = l.dimension().id(h)?.to_string();
    let tries = rates.tries(kind, (now, luck));
    for n in 0..i32::from(tries) * (many + if many > 1 { (luck >> 27) as i32 % 4 } else { 0 }) {
        let off = crate::place::mix([luck as i32, n, 7]);
        let by = [off & 31, off >> 5 & 31, off >> 10 & 31].map(|v| (f64::from(v) - 15.5) / 9.);
        let spot = if n == 0 { at } else { swim::add(at, [by[0], by[1] * 0.6, by[2]], 1.) };
        if swim::is_wet(h, l, swim::block(spot)) {
            h.summon(&dimension, kind, spot, Compound::new());
        }
    }
    (tries > 0).then_some(())
}
