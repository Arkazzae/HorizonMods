//! The mob itself is only the neck of the Leviathan. An empty display as big as all of it draws it, so that it is there
//! when its neck isn't in view. Mobs that nobody sees lie along its back and take the blows there.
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
/// What lies along its back. The crosshair finds only mobs, it goes through every `minecraft:interaction`.
pub const PLATE: &str = "deepwild:leviathan_back";
/// How far behind its middle each of them is. The first is its head.
const PLATES: [f64; 4] = [-(TIP - 4.5), 6.5, 13., 19.5];
/// The height of a plate, as in its file.
const HIGH: f64 = 5.6;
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
/// Blows, arrows and blasts that have hit a plate: which one, how hard, how, and whose they were. They reach the Leviathan in the
/// next tick.
static BLOWS: Mutex<Vec<(u32, f32, String, Option<u32>)>> = Mutex::new(Vec::new());
/// Whether the blow that is being struck hits a plate.
pub static BY_PLATE: AtomicBool = AtomicBool::new(false);

/// The Leviathan that a plate belongs to.
fn owner(plate: u32) -> Option<EntityRef> {
    ALL.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|(_, part)| part.id() == plate).map(|(mob, _)| *mob)
}
/// Belongs to `living_incoming_damage` of a plate. The plate itself never comes to harm.
pub fn hit(plate: u32, e: &LivingIncomingDamageEvent<'_>) {
    let by = e.source.damage_type.to_string();
    if !super::is_harmless(&by) && owner(plate).is_some() {
        let causing = (e.source.causing > 0).then_some(e.source.causing as u32);
        BLOWS.lock().unwrap_or_else(PoisonError::into_inner).push((plate, e.container.new_damage(), by, causing));
    }
}
fn pass_on(h: &mut dyn ServerHost, l: LevelRef) {
    // Those of another dimension wait for its own tick.
    let here = |blow: &mut (u32, f32, String, Option<u32>)| owner(blow.0).is_none_or(|mob| mob.level(h).is_none_or(|level| level == l));
    let blows: Vec<_> = BLOWS.lock().unwrap_or_else(PoisonError::into_inner).extract_if(.., here).collect();
    for (plate, damage, by, causing) in blows {
        if let Some(mob) = owner(plate) {
            let whose = causing.and_then(|id| h.entity(id));
            BY_PLATE.store(true, Relaxed);
            mob.hurt(h, &by, damage, whose, whose);
            BY_PLATE.store(false, Relaxed);
        }
    }
}

/// Passes blows on, and takes away what belongs to one that is gone.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    pass_on(h, l);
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
    BLOWS.lock().unwrap_or_else(PoisonError::into_inner).clear();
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
            PLATES.map(|back| if back < 0. { [feet[0] - x * back, feet[1], feet[2] - z * back] } else { behind(trail, feet, back) })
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
            let place = [place[0], place[1] + super::MIDDLE - HIGH / 2., place[2]];
            match self.plates[i].filter(|plate| plate.kind(h).is_some()) {
                Some(plate) if moves => {
                    plate.teleport_to(h, place, None);
                }
                Some(_) => {}
                None => {
                    let set = |name: &str| (name.into(), Tag::Byte(1));
                    let data = Compound::from(["NoAI", "NoGravity", "Silent", "PersistenceRequired"].map(set));
                    let plate = h.summon(&dimension, PLATE, place, data).and_then(|id| h.entity(id))?;
                    plate.set_saved(h, false);
                    self.plates[i] = Some(plate);
                    ALL.lock().unwrap_or_else(PoisonError::into_inner).push((e, plate));
                }
            }
        }
        Some(())
    }
}

/// Nobody sees the plates, the Leviathan is drawn there.
pub struct Unseen;
impl EntityRenderer for Unseen {
    fn submit(&self, _: &EntityRenderState, _: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn the_body_lies_where_the_head_has_been() {
    let trail = VecDeque::from([[0., 0., 0.], [0., 0., -10.], [10., 0., -10.]]);
    assert_eq!(behind(&trail, [0., 0., 2.], 7.), [0., 0., -5.]);
    assert_eq!(behind(&trail, [0., 0., 2.], 15.), [3., 0., -10.]);
    assert_eq!(behind(&trail, [0., 0., 2.], 99.), [10., 0., -10.]);
}
#[test]
fn plates_are_as_high_as_their_file_says() {
    let file = include_str!("../../../../data/deepwild/horizon/entity_type/leviathan_back.json");
    assert!(file.contains(&format!("\"height\": {HIGH}")));
    assert!(PLATES.windows(2).all(|two| two[0] < two[1]));
}
