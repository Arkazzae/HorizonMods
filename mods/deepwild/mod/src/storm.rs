//! Storm Caves: a network of narrow passages under deserts and badlands. Lightning melted the sand above into glass, and
//! the glass brings daylight down through the roof. `plan` draws the network from the seed of the world, `caves` carves it
//! chunk by chunk, and `light` is what the glass does. `sky` has the lightning, which flashes through the glass (`flash`),
//! fills bottles and makes new glass, and `lamps` are the lights that one can make out of it. `mirrors` carry the daylight
//! on, as a `beam`, and make a redstone signal of it. Three mobs live there, each kept in a `herd`: the `frizzle`, the
//! `hermit` and the `sandman`. `plants` has what grows there.
mod beam;
mod caves;
mod flash;
mod frizzle;
pub mod herd;
mod hermit;
mod lamps;
mod light;
mod mirrors;
mod plan;
mod plants;
mod sandman;
mod sky;
pub use sky::{is_throwing, land, throw};

use crate::{Pos, achievements, halls::flag, mobs};
use mod_api::*;
use std::{collections::BTreeSet, sync::Mutex};

type Property = (&'static str, &'static str);
const DIMENSION: &str = "minecraft:overworld";

pub fn register(r: &mut dyn Registrar) {
    light::register(r);
    lamps::register(r);
    beam::register(r);
    mirrors::register(r);
    sky::register(r);
    plants::register(r);
    frizzle::register(r);
    hermit::register(r);
    sandman::register(r);
    caves::register(r);
}
pub fn clear() {
    light::clear();
    beam::clear();
    sky::clear();
    plan::clear();
    frizzle::HERD.clear();
    hermit::HERD.clear();
    sandman::HERD.clear();
    FOUND.lock().unwrap().clear();
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    sky::tick(h, l);
    light::tick(h, l);
    beam::tick(h, l);
    let Some(now) = l.game_time(h) else { return };
    let mut crowd = herd::Crowd::new(l);
    frizzle::HERD.tick(h, l, now, &mut crowd);
    hermit::HERD.tick(h, l, now, &mut crowd);
    sandman::HERD.tick(h, l, now, &mut crowd);
    if now % SETTLES != 20 || h.level(DIMENSION) != Some(l) {
        return;
    }
    let (rain, thunder) = l.weather(h).unwrap_or_default();
    plants::weather(rain, thunder);
    let players = crowd.get(h);
    discover(h, l, players);
    settle(h, l, now, &mut crowd);
}
/// Ticks between two looks for a place where a mob could live.
const SETTLES: i64 = 80;
fn settle(h: &mut dyn ServerHost, l: LevelRef, now: i64, crowd: &mut herd::Crowd) {
    // One kind at a time.
    let (settler, fits): (_, fn(&dyn ServerHost, LevelRef, Pos) -> bool) = match now / SETTLES % 3 {
        0 => (&frizzle::SETTLER, is_sandy),
        1 => (&hermit::SETTLER, is_sandy),
        _ => (&sandman::SETTLER, sandman::suits),
    };
    // Only who is near a passage has any around.
    let near: Vec<_> = crowd.get(h).iter().filter(|p| runs_under(h, l, p.pos.map(|v| v.floor() as i32))).collect();
    mobs::settle(h, l, now, &near, settler, |h, at @ [x, y, z], _| {
        let fits = fits(h, l, at) && is_inside(h, l, at);
        fits.then(|| [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
    });
}
fn is_sandy(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) -> bool {
    matches!(mobs::name(h, l, [x, y - 1, z]).as_deref(), Some("minecraft:sand" | "minecraft:red_sand"))
}

fn passages(h: &dyn ServerHost, l: LevelRef, [x, _, z]: Pos) -> Vec<(std::sync::Arc<plan::Passage>, plan::Near)> {
    let Some(seed) = l.seed(h) else { return Vec::new() };
    let all = plan::passages(seed, [x >> 4, z >> 4]).into_iter();
    all.filter_map(|p| p.near(x, z).map(|near| (p, near))).collect()
}
/// Whether a passage of the caves lies over or under a place, or close beside it.
pub fn runs_under(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    !passages(h, l, at).is_empty()
}
/// Whether a place lies in a passage.
fn is_inside(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    passages(h, l, at).into_iter().any(|(p, near)| p.depth(at, near, 1., None) > 0.)
}
/// Who has already been told that they found the caves. Without a biome the game can't tell them.
static FOUND: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());
fn discover(h: &mut dyn ServerHost, l: LevelRef, players: &[mobs::Player]) {
    for p in players {
        let (who, [x, y, z]) = (p.who, p.pos.map(|v| v.floor() as i32));
        let is_new = !FOUND.lock().unwrap().contains(&who.uuid());
        // The plan also goes on where no desert is, and there the rock was never carved.
        let is_there = || is_inside(h, l, [x, y, z]) && l.brightness(h, LightLayer::Sky, [x, y + 1, z]).is_some_and(|sky| sky < 15);
        let is_desert = || l.biome_at(h, [x, y, z]).is_some_and(|id| id == caves::DESERT || caves::BADLANDS.contains(&id.as_str()));
        if is_new && is_there() && is_desert() {
            FOUND.lock().unwrap().insert(who.uuid());
            achievements::step(h, who, "deepwild:enter", "place");
        }
    }
}

/// Whether this mod alone places a mob and says what it does.
pub fn is_own(kind: &str) -> bool {
    [frizzle::ID, hermit::ID, sandman::ID].contains(&kind)
}
pub fn join(id: u32, kind: &str) {
    frizzle::HERD.join(id, kind);
    hermit::HERD.join(id, kind);
    sandman::HERD.join(id, kind);
}
pub fn leave(id: u32) {
    frizzle::HERD.leave(id);
    hermit::HERD.leave(id);
    sandman::HERD.leave(id);
}
pub fn interact(h: &mut dyn ServerHost, e: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    frizzle::interact(h, e).or_else(|| hermit::interact(h, e))
}
/// Whether a blow does nothing.
pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) -> bool {
    hermit::damage(e);
    sandman::unharmed(e)
}
pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if !is_own(event.kind) {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let red = event.kind == sandman::ID && sandman::is_red(h, level, pos.map(|v| v.floor() as i32));
    let table = format!("deepwild:entities/{}{}", event.kind.trim_start_matches("deepwild:"), if red { "_red" } else { "" });
    let loot = level.roll_loot(h, &table, pos, None, None);
    let drop = |stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10);
    event.drops.extend(loot.ok().flatten().unwrap_or_default().into_iter().map(drop));
}
pub fn strike(h: &mut dyn ServerHost, e: &LightningStrikeEvent<'_>) {
    sky::strike(h, e);
    if let Some(l) = h.level(DIMENSION) {
        sandman::strike(h, l, e.pos);
    }
}
/// The glass of a chunk that was loaded has to learn what time it is.
pub fn found(h: &dyn ServerHost, l: LevelRef, chunk: [i32; 2]) {
    let (Some(seed), Some(now)) = (l.seed(h), l.game_time(h)) else { return };
    light::loaded(caves::tips(seed, chunk).into_iter(), now);
}
