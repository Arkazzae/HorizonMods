//! What sets the Springback apart. In the hot springs of Deepwild it is at home: it basks, floats in the pools and
//! leaves everybody alone until it is hurt. Elsewhere it guards its rocks. A bottle can be filled from its back.
use super::*;
use crate::field::{read, write};

pub const NAME: &str = "sulfur_salamander";
pub const HOME: &str = "deepwild:hot_springs";
/// Until when its basins are empty.
const EMPTY: &str = "cff_empty_";
const REFILL: i64 = 2400;
/// In the water they fill much sooner.
const DIP: i64 = 100;
/// How long it remembers who hurt it.
const GRUDGE: i64 = 400;
/// How deep it lies in the water: up to its lowest basin.
const DRAFT: f64 = 0.42;

#[derive(Default, Clone, Copy)]
pub struct Mood {
    pub home: bool,
    health: f32,
    angry_until: i64,
}

impl Mood {
    pub fn calm(&self, now: i64) -> bool {
        self.home && now >= self.angry_until
    }
    /// A loss of health is a hit. The first look only takes notes.
    fn feel(&mut self, health: f32, now: i64) {
        if health < self.health {
            self.angry_until = now + GRUDGE;
        }
        self.health = health;
    }
}

fn block(pos: Point) -> [i32; 3] {
    pos.map(|v| v.floor() as i32)
}
fn water(h: &dyn ServerHost, l: LevelRef, at: [i32; 3]) -> bool {
    l.fluid_state(h, at).is_some_and(|f| f.fluid.id(h) == "minecraft:water")
}

pub fn skin(h: &dyn ServerHost, l: LevelRef, pos: Point, uuid: u128) -> &'static str {
    let at = block(pos);
    let home = l.biome_at(h, at).as_deref() == Some(HOME);
    if !home && l.temperature_at(h, at).is_some_and(|t| t < 0.15) {
        "cold"
    } else if uuid % 4 == 0 {
        "dusk"
    } else {
        "default"
    }
}

/// Keeps it afloat and its basins filled.
pub fn tend(h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, mood: &mut Mood, pos: Point, wet: bool, now: i64) {
    mood.home = l.biome_at(h, block(pos)).as_deref() == Some(HOME);
    mood.feel(LivingRef::new(e).health(h).unwrap_or_default(), now);
    e.set_no_gravity(h, wet);
    if wet && let Some([x, _, z]) = e.velocity(h) {
        let under = |depth: f64| water(h, l, block([pos[0], pos[1] + depth, pos[2]]));
        let rise = if under(1.2) {
            0.12
        } else if under(DRAFT) {
            0.03
        } else {
            -0.02
        };
        e.set_velocity(h, [x, rise, z]);
    }
    let full = e.tags(h).map_or(0, |tags| read(&tags, EMPTY));
    if full != 0 && refilled(full, wet, now) {
        write(h, e, EMPTY, 0);
        let _ = mob_models::look(h, e, |look| look.wears = None);
    }
}

fn refilled(full: i64, wet: bool, now: i64) -> bool {
    now >= if wet { full - REFILL + DIP } else { full }
}

/// What it does while it stays where it is.
pub fn pastime(h: &dyn ServerHost, l: LevelRef, home: bool, pos: Point) -> &'static str {
    let ground = l.block(h, block([pos[0], pos[1] - 0.2, pos[2]])).map(|b| b.id(h).to_string());
    if ground.as_deref() == Some("minecraft:magma_block") {
        "dance"
    } else if !home && l.temperature_at(h, block(pos)).is_some_and(|t| t < 0.15) {
        "curl"
    } else {
        "bask"
    }
}

/// The surface of a pool nearby, from the nearest one outwards.
pub fn pool(h: &dyn ServerHost, l: LevelRef, pos: Point, rng: &mut Rng) -> Option<Point> {
    let [x, y, z] = block(pos);
    let far = 2 + rng.below(4) as i32;
    for d in far..=8 {
        for (dx, dz) in (-d..=d).flat_map(|a| [(a, -d), (a, d), (-d, a), (d, a)]) {
            for dy in [0, -1, 1, -2] {
                let at = [x + dx, y + dy, z + dz];
                if l.is_loaded(h, at) && water(h, l, at) && !water(h, l, [at[0], at[1] + 1, at[2]]) {
                    return Some([f64::from(at[0]) + 0.5, f64::from(at[1]) + 0.5, f64::from(at[2]) + 0.5]);
                }
            }
        }
    }
    None
}

const BOTTLE: &str = "deepwild:hot_water_bottle";
/// Whether a click is about its water. Without Deepwild there is no bottle for it.
pub fn takes(h: &dyn Host, event: &EntityInteractEvent<'_>) -> bool {
    Kind::from(event.kind).is_some_and(|k| k.name() == NAME)
        && event.stack.is_some_and(|s| s.item().id(h) == "minecraft:glass_bottle")
        && Identifier::parse(BOTTLE).is_ok_and(|id| h.item_key(&id).is_some())
}

/// Fills a glass bottle with hot water from its back.
pub fn fill(h: &mut dyn ServerHost, e: EntityRef, p: PlayerRef, hand: Hand, now: i64) -> Option<()> {
    if read(&e.tags(h)?, EMPTY) > now {
        return None;
    }
    let full = stack(h, BOTTLE)?;
    let held = LivingRef::new(p.entity()).hand_item(h, hand)?;
    crate::field::take(h, p, hand, &held)?;
    let _ = p.give_stack(h, full);
    write(h, e, EMPTY, now + REFILL);
    animate(h, e, "scoop", now);
    let _ = mob_models::look(h, e, |look| look.wears = Some(Vec::new()));
    if let Some((_, brain)) = MOBS.lock().unwrap().get_mut(&e.id()) {
        brain.acting_until = now + 24;
    }
    e.play_sound(h, "minecraft:item.bottle.fill", 1., 1.);
    Some(())
}

#[test]
fn it_is_calm_at_home_until_it_is_hurt() {
    let mut mood = Mood { home: true, ..Mood::default() };
    mood.feel(22., 100);
    assert!(mood.calm(100));
    mood.feel(18., 105);
    assert!(!mood.calm(105) && !mood.calm(504) && mood.calm(505));
    // Healing is no reason to be angry, and away from home it always is.
    mood.feel(20., 600);
    assert!(mood.calm(600));
    mood.home = false;
    assert!(!mood.calm(600));
}

#[test]
fn a_dip_fills_the_basins_sooner() {
    let full = 1000 + REFILL;
    assert!(!refilled(full, true, 1001) && refilled(full, true, 1000 + DIP));
    assert!(!refilled(full, false, 1000 + DIP) && refilled(full, false, full));
}
