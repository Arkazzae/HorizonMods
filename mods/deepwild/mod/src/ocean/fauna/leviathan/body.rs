//! The mob itself is only the neck of the Leviathan. An empty display as big as all of it draws it, so that it is there
//! when its neck isn't in view, and boxes along its back take the hits that its plates turn away.
use super::{TIP, swim};
use crate::{
    mob_models,
    mobs::{Player, Point, distance},
    ocean::lair::ahead,
};
use mod_api::*;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

/// The room that all of it needs.
const ROOM: f64 = 96.;
/// Boxes: how far behind its middle, how wide and how high. The first is its head.
const PLATES: [(f64, f64); 4] = [(-(TIP - 4.5), 6.), (7., 7.), (14., 7.), (21., 6.)];
/// Nobody further away can hit it.
const NEAR: f64 = 34.;
const KEEPS: usize = 64;

#[derive(Clone, Copy, Default)]
pub struct Body {
    display: Option<EntityRef>,
    plates: [Option<EntityRef>; PLATES.len()],
}
/// What goes with which Leviathan.
static ALL: Mutex<Vec<(EntityRef, EntityRef)>> = Mutex::new(Vec::new());
/// Where each has been, the newest first.
static TRAILS: Mutex<BTreeMap<u32, VecDeque<Point>>> = Mutex::new(BTreeMap::new());
/// Whether the blow that is being struck hits a plate.
pub static BY_PLATE: AtomicBool = AtomicBool::new(false);

/// Takes away what belongs to one that is gone.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let gone = |(mob, part): &mut (EntityRef, EntityRef)| match part.level(h) {
        Some(level) => level == l && mob.kind(h).is_none(),
        None => true,
    };
    let gone: Vec<_> = ALL.lock().unwrap_or_else(PoisonError::into_inner).extract_if(.., gone).collect();
    for (mob, part) in gone {
        part.discard(h);
        TRAILS.lock().unwrap_or_else(PoisonError::into_inner).remove(&mob.id());
    }
}
pub fn clear() {
    ALL.lock().unwrap_or_else(PoisonError::into_inner).clear();
    TRAILS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}
/// Belongs to `attack_entity`: a blow at a box is one at the Leviathan. Tells whether it was one.
pub fn strike(h: &mut dyn ServerHost, e: &AttackEntityEvent<'_>) -> bool {
    if e.kind != "minecraft:interaction" {
        return false;
    }
    let mob = ALL.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|(_, part)| part.id() == e.entity as u32).map(|(mob, _)| *mob);
    let (Some(mob), Some(who)) = (mob, h.players().acting_player()) else { return false };
    BY_PLATE.store(true, Relaxed);
    let _ = who.attack(h, mob);
    BY_PLATE.store(false, Relaxed);
    true
}

fn behind(trail: &VecDeque<Point>, at: Point, far: f64) -> Point {
    let (mut from, mut left) = (at, far);
    for &to in trail {
        let long = distance(from, to);
        if long >= left && long > 0. {
            return swim::add(from, swim::way(from, to), left);
        }
        (from, left) = (to, left - long);
    }
    from
}

impl Body {
    pub fn carry(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, feet: Point, yaw: f32, players: &[Player], moves: bool) -> Option<()> {
        let [x, z] = ahead(yaw);
        let places = {
            let mut trails = TRAILS.lock().unwrap_or_else(PoisonError::into_inner);
            let trail = trails.entry(e.id()).or_default();
            if trail.front().is_none_or(|last| distance(*last, feet) > 12.) {
                *trail = VecDeque::from([feet, [feet[0] - x * 60., feet[1], feet[2] - z * 60.]]);
            } else if trail.front().is_some_and(|last| distance(*last, feet) > 1.) {
                trail.push_front(feet);
                trail.truncate(KEEPS);
            }
            PLATES.map(|(back, _)| if back < 0. { [feet[0] - x * back, feet[1], feet[2] - z * back] } else { behind(trail, feet, back) })
        };
        let middle = [feet[0], feet[1] + super::MIDDLE - ROOM / 2., feet[2]];
        let dimension = l.dimension().id(h)?.to_string();
        if !self.display.is_some_and(|display| display.teleport_to(h, middle, None)) {
            let display = h.summon(&dimension, "minecraft:item_display", middle, Compound::new()).and_then(|id| h.entity(id))?;
            let ready = display.set_saved(h, false)
                && h.display(display).is_some_and(|own| own.set_width(h, ROOM as f32) && own.set_height(h, ROOM as f32) && own.set_view_range(h, 4.) && own.set_teleport_duration(h, 3))
                && mob_models::look(h, display, |look| look.draws = Some(e.id())).is_ok();
            if !ready {
                display.discard(h);
                return None;
            }
            self.display = Some(display);
            ALL.lock().unwrap_or_else(PoisonError::into_inner).push((e, display));
        }
        if !players.iter().any(|p| distance(p.pos, feet) < NEAR) {
            return Some(());
        }
        for (i, place) in places.into_iter().enumerate() {
            let size = PLATES[i].1;
            let place = [place[0], place[1] + super::MIDDLE - size * 0.42, place[2]];
            match self.plates[i].filter(|plate| plate.kind(h).is_some()) {
                Some(plate) if moves => {
                    plate.teleport_to(h, place, None);
                }
                Some(_) => {}
                None => {
                    let size = |by: f64| Tag::Float(((size * by) as f32).to_bits());
                    let data = Compound::from([("width".into(), size(1.)), ("height".into(), size(0.84)), ("response".into(), Tag::Byte(1))]);
                    let plate = h.summon(&dimension, "minecraft:interaction", place, data).and_then(|id| h.entity(id))?;
                    plate.set_saved(h, false);
                    self.plates[i] = Some(plate);
                    ALL.lock().unwrap_or_else(PoisonError::into_inner).push((e, plate));
                }
            }
        }
        Some(())
    }
}

#[test]
fn the_body_lies_where_the_head_has_been() {
    let trail = VecDeque::from([[0., 0., 0.], [0., 0., -10.], [10., 0., -10.]]);
    assert_eq!(behind(&trail, [0., 0., 2.], 7.), [0., 0., -5.]);
    assert_eq!(behind(&trail, [0., 0., 2.], 15.), [3., 0., -10.]);
    assert_eq!(behind(&trail, [0., 0., 2.], 99.), [10., 0., -10.]);
}
