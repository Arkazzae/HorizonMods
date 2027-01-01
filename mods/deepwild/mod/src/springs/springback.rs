//! The Springback: a lizard that carries a hot spring. In the Hot Springs it is at home: it basks, floats in the pools and
//! leaves everybody alone until it is hurt. Near lava in other caves and in the Nether it guards its rocks. A bottle can be
//! filled from its back.
use super::bath::pour;
use crate::{
    Pos, mob_models,
    mob_rates::Rates,
    mobs::{self, Home, Player, Point, Settler, animate, distance, face},
    place::Dice,
    storm::herd::{Beast, Crowd, Herd},
};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:springback";
const HOME: &str = super::ID;
const SIZE: [f64; 2] = [0.9, 0.75];
const NETHER: &str = "minecraft:the_nether";
/// Where it lives, in which dimension, and how many looks for a place pass between two for this one.
const HOMES: [(&str, &str, i64); 4] = [
    (HOME, "minecraft:overworld", 1),
    ("minecraft:dripstone_caves", "minecraft:overworld", 2),
    ("minecraft:nether_wastes", NETHER, 1),
    ("minecraft:basalt_deltas", NETHER, 1),
];
/// Ticks between two looks for a place.
const EVERY: i64 = 300;

/// How much a bite or a splash of boiling water hurts, and how long it burns.
const DAMAGE: f32 = 4.;
const BURNS: i32 = 50;
/// How far it notices somebody, spits and hits what it aimed at.
const SEES: f64 = 18.;
const SPITS: f64 = 14.;
const HITS: f64 = 16.;
const BITES: f64 = SIZE[0] * 0.5 + 1.55;
/// Fuel that a splash puts into a furnace.
const FUEL: i16 = 200;

/// Until when its basins are empty.
const EMPTY: &str = "deepwild_empty_";
const REFILL: i64 = 2400;
/// In the water they fill much sooner.
const DIP: i64 = 100;
/// How long it remembers who hurt it.
const GRUDGE: i64 = 400;
/// How deep it lies in the water: up to its lowest basin.
const DRAFT: f64 = 0.42;

static LIZARDS: Herd<Lizard> = Herd::new();
/// Boiling water on its way, and who spat it.
static SHOTS: Mutex<BTreeMap<u32, u32>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    LIZARDS.join(id, kind);
}
pub fn leave(id: u32) {
    LIZARDS.leave(id);
    SHOTS.lock().unwrap().remove(&id);
}
pub fn clear() {
    LIZARDS.clear();
    SHOTS.lock().unwrap().clear();
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let mut crowd = Crowd::new(l);
    LIZARDS.tick(h, l, now, &mut crowd);
    if now % EVERY == 0 {
        let players = crowd.get(h);
        settle(h, l, now, players);
    }
}

#[derive(Default, Clone, Copy)]
struct Mood {
    home: bool,
    health: f32,
    angry_until: i64,
}
impl Mood {
    fn calm(&self, now: i64) -> bool {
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

/// A bite or a spit that has begun. It lands halfway through its clip.
#[derive(Clone, Copy, Debug)]
struct Strike {
    target: u32,
    due: i64,
    spits: bool,
}
#[derive(Default, Clone, Copy)]
pub struct Lizard {
    awake: bool,
    mood: Mood,
    strike: Option<Strike>,
    /// When the clip of a strike or of a bottle ends, and that of a rest.
    busy: i64,
    rests: i64,
    next_hit: i64,
    next_move: i64,
}

/// Ticks from the start of a clip to the contact in its middle.
fn contact(clip: &str) -> i64 {
    let model = crate::models::MODELS.iter().find(|m| ID.ends_with(m.id)).unwrap();
    (model.clips[model.clip(clip).unwrap()].seconds * 10.).round() as i64
}
fn block(pos: Point) -> Pos {
    pos.map(|v| v.floor() as i32)
}
fn water(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    l.fluid_state(h, at).is_some_and(|f| f.fluid.id(h) == "minecraft:water")
}
fn is_home(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    l.biome_at(h, at).as_deref() == Some(HOME)
}
fn is_cold(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    l.temperature_at(h, at).is_some_and(|t| t < 0.15)
}
fn skin(h: &dyn ServerHost, l: LevelRef, at: Pos, who: u128) -> &'static str {
    if l.dimension().id(h).is_some_and(|id| id == NETHER) {
        "dusk"
    } else if !is_home(h, l, at) && is_cold(h, l, at) {
        "cold"
    } else if who % 4 == 0 {
        "dusk"
    } else {
        "default"
    }
}

impl Beast for Lizard {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        !self.awake || self.strike.is_some()
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        if !self.awake {
            let mob = h.mob(e)?;
            mob.set_no_ai(h, true);
            mob.set_navigation_ticks(h, true);
            let who = e.uuid(h)?;
            let skin = skin(h, l, block(pos), who);
            let _ = mob_models::look(h, e, |look| {
                look.skin = skin.into();
                look.clip.clear();
            });
            self.awake = true;
        }
        let wet = e.is_in_water(h) == Some(true);
        self.tend(h, l, e, pos, wet, now);
        if let Some(strike) = self.strike {
            if now < strike.due {
                return Some(());
            }
            self.strike = None;
            self.land(h, e, pos, strike, players);
        }
        if now < self.busy {
            return Some(());
        }
        if self.busy != 0 {
            self.busy = 0;
            animate(h, e, "", now);
        }
        if !self.mood.calm(now)
            && let Some((prey, far)) = nearest(pos, players)
            && LivingRef::new(e).has_line_of_sight(h, prey.entity) == Some(true)
        {
            self.fight(h, e, pos, prey, far, now)
        } else {
            self.idle(h, l, e, pos, wet, now)
        }
    }
}

fn nearest(pos: Point, players: &[Player]) -> Option<(&Player, f64)> {
    let near = players.iter().filter(|p| p.prey).map(|p| (p, distance(p.pos, pos)));
    near.filter(|(_, far)| *far < SEES).min_by(|a, b| a.1.total_cmp(&b.1))
}

impl Lizard {
    /// Keeps it afloat and its basins filled.
    fn tend(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, wet: bool, now: i64) {
        self.mood.home = is_home(h, l, block(pos));
        self.mood.feel(LivingRef::new(e).health(h).unwrap_or_default(), now);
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
        let full = e.tags(h).map_or(0, |tags| mobs::read(&tags, EMPTY));
        if full != 0 && refilled(full, wet, now) {
            mobs::write(h, e, EMPTY, 0);
            let _ = mob_models::look(h, e, |look| look.wears = None);
        }
    }

    fn begin(&mut self, h: &mut dyn ServerHost, e: EntityRef, target: u32, spits: bool, now: i64) {
        let clip = if spits { "throw" } else { "attack" };
        let half = contact(clip);
        animate(h, e, clip, now);
        self.strike = Some(Strike { target, due: now + half, spits });
        self.busy = now + half * 2;
        self.next_hit = now + if spits { 55 } else { 32 };
    }
    /// Whoever stepped aside in time is not followed.
    fn land(&self, h: &mut dyn ServerHost, e: EntityRef, pos: Point, strike: Strike, players: &[Player]) {
        let reach = if strike.spits { HITS } else { BITES + 0.35 };
        let target = players.iter().find(|p| p.entity.id() == strike.target && p.prey && distance(pos, p.pos) <= reach);
        let Some(target) = target else { return };
        if LivingRef::new(e).has_line_of_sight(h, target.entity) != Some(true) {
            return;
        }
        if strike.spits {
            spit(h, e, pos, target.pos);
        } else {
            scald(h, e, target.entity);
        }
    }
    fn fight(&mut self, h: &mut dyn ServerHost, e: EntityRef, pos: Point, prey: &Player, far: f64, now: i64) -> Option<()> {
        let mob = h.mob(e)?;
        if far <= BITES {
            if now >= self.next_hit {
                mob.stop(h);
                face(h, e, pos, prey.pos);
                if let Some([_, fall, _]) = e.velocity(h) {
                    e.set_velocity(h, [0., fall, 0.]);
                }
                self.begin(h, e, prey.entity.id(), false, now);
            }
        } else if far < SPITS {
            mob.stop(h);
            mob.look_at(h, prey.pos);
            if now >= self.next_hit {
                face(h, e, pos, prey.pos);
                self.begin(h, e, prey.entity.id(), true, now);
            } else {
                animate(h, e, "", now);
            }
        } else if now + 19 >= self.next_hit {
            animate(h, e, "", now);
            if now >= self.next_move {
                mob.move_to(h, prey.pos, 1.05);
                self.next_move = now + 10;
            }
        }
        Some(())
    }

    /// It takes its time, in the sun and in the water.
    fn idle(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, wet: bool, now: i64) -> Option<()> {
        if now >= self.next_move {
            let mob = h.mob(e)?;
            let mut rng = Dice(now as u64 ^ u64::from(e.id()).rotate_left(29));
            if rng.unit() < 0.6 {
                let clip = if wet { "" } else { pastime(h, l, self.mood.home, pos) };
                mob.stop(h);
                animate(h, e, clip, now);
                self.rests = now + 240;
                self.next_move = now + 240;
                return Some(());
            }
            self.rests = 0;
            let swims = !wet && self.mood.home && rng.unit() < 0.6;
            if let Some(to) = swims.then(|| pool(h, l, pos, &mut rng)).flatten() {
                mob.move_to(h, to, 0.64);
                self.next_move = now + 120;
            } else {
                mob.move_to(h, [pos[0] + rng.range(-5., 5.), pos[1], pos[2] + rng.range(-5., 5.)], 0.64);
                self.next_move = now + 65;
            }
        }
        if now >= self.rests {
            animate(h, e, "", now);
        }
        Some(())
    }
}

fn refilled(full: i64, wet: bool, now: i64) -> bool {
    now >= if wet { full - REFILL + DIP } else { full }
}

/// What it does while it stays where it is.
fn pastime(h: &dyn ServerHost, l: LevelRef, home: bool, pos: Point) -> &'static str {
    let ground = mobs::name(h, l, block([pos[0], pos[1] - 0.2, pos[2]]));
    if ground.as_deref() == Some("minecraft:magma_block") {
        "dance"
    } else if !home && is_cold(h, l, block(pos)) {
        "curl"
    } else {
        "bask"
    }
}

/// The surface of a pool nearby, from the nearest one outwards.
fn pool(h: &dyn ServerHost, l: LevelRef, pos: Point, rng: &mut Dice) -> Option<Point> {
    let [x, y, z] = block(pos);
    for d in rng.roll(2, 5)..=8 {
        for (dx, dz) in (-d..=d).flat_map(|a| [(a, -d), (a, d), (-d, a), (d, a)]) {
            for dy in [0, -1, 1, -2] {
                let at = [x + dx, y + dy, z + dz];
                if l.is_loaded(h, at) && water(h, l, at) && !water(h, l, [at[0], at[1] + 1, at[2]]) {
                    return Some(at.map(|v| f64::from(v) + 0.5));
                }
            }
        }
    }
    None
}

fn scald(h: &mut dyn ServerHost, e: EntityRef, victim: EntityRef) {
    if victim.hurt(h, "minecraft:mob_attack", DAMAGE, Some(e), Some(e)) == Some(true) {
        victim.set_remaining_fire_ticks(h, BURNS);
    }
}
fn spit(h: &mut dyn ServerHost, e: EntityRef, from: Point, to: Point) -> Option<()> {
    let [x, y, z] = [to[0] - from[0], to[1] + 1. - from[1] - SIZE[1] * 0.8, to[2] - from[2]];
    let range = x.hypot(z);
    let yaw = (-x).atan2(z).to_degrees();
    let pitch = -(y + 0.013 * range * range).atan2(range).to_degrees();
    e.set_rotation(h, yaw as f32, pitch as f32);
    let ball = Identifier::parse("minecraft:snowball").ok()?;
    let look = mobs::stack(h, "minecraft:magma_cream", 1)?;
    let shot = h.spawn_projectile_from_rotation(LivingRef::new(e), &ball, &look, 0., 1.15, 0.6)?;
    SHOTS.lock().unwrap().insert(shot.entity().id(), e.id());
    e.play_sound(h, "deepwild:entity.springback.spit", 0.7, 1.);
    Some(())
}
pub fn is_spitting() -> bool {
    !SHOTS.lock().unwrap().is_empty()
}
/// Boiling water burns a player and heats a furnace.
pub fn impact(h: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) -> Option<()> {
    let by = SHOTS.lock().unwrap().remove(&event.projectile)?;
    if let Some(target) = event.entity {
        let (source, target) = (h.entity(by)?, h.entity(target)?);
        if target.kind(h)?.id(h) == "minecraft:player" {
            scald(h, source, target);
        }
        return Some(());
    }
    let l = h.level(event.dimension)?;
    if l.game_rule(h, "minecraft:mob_griefing") != Ok(Some(GameRuleValue::Bool(false))) {
        stoke(h, l, event.block, event.face);
    }
    Some(())
}
/// Lights a furnace that was hit from the front, unless it burns already.
fn stoke(h: &mut dyn ServerHost, l: LevelRef, at: Pos, face: Pos) -> Option<()> {
    let side = match face {
        [1, 0, 0] => "east",
        [-1, 0, 0] => "west",
        [0, 0, 1] => "south",
        [0, 0, -1] => "north",
        _ => return None,
    };
    if mobs::name(h, l, at)? != "minecraft:furnace" || l.block_property(h, at, "facing")? != side {
        return None;
    }
    let furnace = h.block_entity(l, at)?;
    let data = furnace.data(h)?;
    let key = if data.contains_key(&"BurnTime".into()) { "BurnTime" } else { "lit_time_remaining" };
    let burns = match data.get(&key.into()) {
        Some(Tag::Short(n)) => *n > 0,
        Some(Tag::Int(n)) => *n > 0,
        _ => false,
    };
    if !burns {
        let fuel = [key, "lit_total_time"].map(|key| (key.into(), Tag::Short(FUEL)));
        let _ = furnace.merge_data(h, Compound::from(fuel));
    }
    Some(())
}

/// Whether a click is about its water. The game must hear of it on both sides, or it goes on to use the bottle on the
/// water behind the lizard.
pub fn takes(h: &dyn Host, event: &EntityInteractEvent<'_>) -> bool {
    event.kind == ID && event.stack.is_some_and(|s| s.item().id(h) == "minecraft:glass_bottle")
}
/// Fills a glass bottle with hot water from its back.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if !takes(h, event) {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    if who.is_spectator(h)? || !e.is_alive(h)? || distance(e.position(h)?, who.entity().position(h)?) > 5. {
        return None;
    }
    let now = e.level(h)?.game_time(h)?;
    if mobs::read(&e.tags(h)?, EMPTY) > now {
        return None;
    }
    pour(h, who, event.hand)?;
    mobs::write(h, e, EMPTY, now + REFILL);
    animate(h, e, "scoop", now);
    let _ = mob_models::look(h, e, |look| look.wears = Some(Vec::new()));
    LIZARDS.with(e.id(), |own| own.busy = now + 24);
    Some(InteractionResult::Consume)
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    if let Some(at) = h.entity(event.entity).and_then(|e| e.position(h))
        && let Some(cream) = mobs::stack(h, "minecraft:magma_cream", 1)
    {
        event.drops.push(ItemDrop::new(cream, at, [0., 0.15, 0.], 10));
    }
}

/// What it stands on in the caves around a lava pool.
fn is_rock(home: &str, base: &str) -> bool {
    let Some(rock) = base.strip_prefix("minecraft:") else { return home == HOME && base.starts_with("deepwild:") };
    match home {
        "minecraft:nether_wastes" | "minecraft:basalt_deltas" => matches!(rock, "netherrack" | "basalt" | "blackstone" | "smooth_basalt"),
        _ => matches!(rock, "stone" | "deepslate" | "dripstone_block" | "tuff" | "andesite" | "granite" | "diorite"),
    }
}
/// Where one of them may stand.
fn seat(h: &dyn ServerHost, l: LevelRef, home: &str, [x, y, z]: Pos) -> Option<Point> {
    let fits = mobs::free(h, l, [x, y, z])
        && (home != "minecraft:dripstone_caves" || y < 0)
        // The roof of the Nether is no place for it.
        && y < 124
        && mobs::name(h, l, [x, y - 1, z]).is_some_and(|base| is_rock(home, &base))
        && l.biome_at(h, [x, y, z]).as_deref() == Some(home);
    fits.then(|| [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
}
/// It settles by the water of a hot spring, and elsewhere by lava.
fn is_warm(h: &dyn ServerHost, l: LevelRef, home: &str, [x, y, z]: Pos) -> bool {
    let what = if home == HOME { "minecraft:water" } else { "minecraft:lava" };
    (-4..=4).any(|i| (-4..=4).any(|j| (-2..=2).any(|k| mobs::name(h, l, [x + i, y + k, z + j]).as_deref() == Some(what))))
}
fn settle(h: &mut dyn ServerHost, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
    if !mobs::may_settle(h, l) || l.difficulty(h) == Some("peaceful") {
        return None;
    }
    let dimension = l.dimension().id(h)?.to_string();
    let tries = i32::from(Rates::read(h, crate::ID).tries(ID, now));
    for (home, _, _) in HOMES.into_iter().filter(|(_, place, every)| *place == dimension && now / EVERY % every == 0) {
        let settler = Settler { id: ID, home: Home::Biome(home), size: SIZE, apart: 48., most: 1, above: 16 };
        for round in 0..tries {
            let first = |h: &dyn ServerHost, at: Pos, _| seat(h, l, home, at).filter(|_| is_warm(h, l, home, at));
            let Some(at) = mobs::find(h, l, now, players, &settler, &first, round) else { continue };
            for at in family(h, l, home, at, players, &mut Dice(now as u64 ^ u64::from(at[0].to_bits() as u32))) {
                h.summon(&dimension, ID, at, Compound::from([("NoAI".into(), Tag::Byte(1))]));
            }
        }
    }
    Some(())
}
/// Two or three live together in the Hot Springs. Elsewhere each has its rocks for itself.
fn family(h: &dyn ServerHost, l: LevelRef, home: &str, first: Point, players: &[Player], rng: &mut Dice) -> Vec<Point> {
    let mut all = vec![first];
    if home != HOME {
        return all;
    }
    let size = rng.roll(2, 3) as usize;
    let around = [(2, 0), (-2, 0), (0, 2), (0, -2), (2, 2), (-2, 2), (-2, -2), (2, -2), (3, 1), (-3, -1), (1, -3), (-1, 3)];
    let start = rng.roll(0, around.len() as i32 - 1) as usize;
    let [x, y, z] = block(first);
    let fits = |at: &Point| {
        let [half, high] = [SIZE[0] / 2., SIZE[1] - 0.001];
        let body = [at[0] - half, at[1] + 0.001, at[2] - half, at[0] + half, at[1] + high, at[2] + half];
        l.has_collisions(h, body) == Some(false) && players.iter().all(|p| distance(p.pos, *at) > 22.)
    };
    for (dx, dz) in around.iter().cycle().skip(start).take(around.len()) {
        if all.len() == size {
            break;
        }
        all.extend((-2..=2).rev().find_map(|dy| seat(h, l, home, [x + dx, y + dy, z + dz]).filter(fits)));
    }
    if all.len() < 2 { Vec::new() } else { all }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn strikes_land_in_the_middle_of_their_clips() {
        assert!((6..=15).contains(&contact("attack")));
        assert!((12..=20).contains(&contact("throw")));
    }

    #[test]
    fn it_stands_on_the_rock_of_its_home() {
        assert!(is_rock(HOME, "deepwild:travertine") && is_rock(HOME, "minecraft:stone"));
        assert!(!is_rock("minecraft:dripstone_caves", "deepwild:travertine"));
        assert!(is_rock("minecraft:basalt_deltas", "minecraft:basalt"));
        assert!(!is_rock("minecraft:nether_wastes", "minecraft:stone"));
    }

    #[test]
    fn its_size_is_that_of_its_type() {
        let json = include_str!("../../data/deepwild/horizon/entity_type/springback.json");
        let [width, height] = SIZE;
        assert!(json.contains(&format!("\"width\": {width},")) && json.contains(&format!("\"height\": {height},")));
        assert!(json.contains(&format!("\"minecraft:attack_damage\": {DAMAGE}")));
    }

    #[test]
    fn its_clips_are_there() {
        let model = crate::models::MODELS.iter().find(|m| ID.ends_with(m.id)).unwrap();
        for clip in ["idle", "walk", "swim", "bask", "dance", "curl", "scoop", "attack", "throw"] {
            assert!(model.clip(clip).is_some(), "{clip}");
        }
        assert!(["dusk", "cold"].iter().all(|skin| model.skin(skin).is_some()));
    }
}
