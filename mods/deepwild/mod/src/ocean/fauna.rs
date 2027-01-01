//! The animals of the sea. They only live in its water, and all of them swim in the same way, see `swim`.
mod catfish;
mod eel;
mod lantern;
mod leviathan;
mod places;
mod shoal;
mod swim;

use crate::{
    mobs::{self, Player, stack},
    storm::herd::Herd,
};
use mod_api::*;
use std::sync::OnceLock;

pub use leviathan::{damage, dies};
pub use places::found;

const KINDS: [&str; 6] = [shoal::BLIND, shoal::GLASS, eel::ID, catfish::ID, lantern::ID, leviathan::ID];
/// A released fish stays, however far away everybody is.
const KEPT: &str = "deepwild_kept";

static EELS: Herd<eel::Eel> = Herd::new();
static CATFISH: Herd<catfish::Catfish> = Herd::new();
static LANTERNS: Herd<lantern::Lantern> = Herd::new();
static LEVIATHANS: Herd<leviathan::Leviathan> = Herd::new();

struct Signs {
    heart: ParticleKey,
    bubble: ParticleKey,
    shine: ParticleKey,
    spark: ParticleKey,
    dust: ParticleKey,
}
static SIGNS: OnceLock<Signs> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let mut key = |id: &str| r.particle_key(&format!("minecraft:{id}"));
    let _ = SIGNS.set(Signs { heart: key("heart"), bubble: key("bubble"), shine: key("end_rod"), spark: key("crit"), dust: key("campfire_cosy_smoke") });
}
fn show(h: &mut dyn ServerHost, l: LevelRef, key: impl Fn(&Signs) -> ParticleKey, at: mobs::Point, spread: f64, count: i32) {
    if let Some(signs) = SIGNS.get() {
        l.send_particles(h, &ParticleOptions::simple(key(signs)), None, at, [spread; 3], 0.05, count);
    }
}

/// Whether this mod alone places a mob and says what it does.
pub fn is_own(kind: &str) -> bool {
    KINDS.contains(&kind) || kind == leviathan::PLATE
}
/// Belongs to `register_entity_renderers`.
pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(leviathan::PLATE.to_owned(), std::sync::Arc::new(leviathan::Unseen));
}
pub fn join(id: u32, kind: &str) {
    shoal::join(id, kind);
    EELS.join(id, kind);
    CATFISH.join(id, kind);
    LANTERNS.join(id, kind);
    LEVIATHANS.join(id, kind);
    leviathan::dropped(id, kind);
}
pub fn leave(id: u32) {
    shoal::leave(id);
    EELS.leave(id);
    CATFISH.leave(id);
    LANTERNS.leave(id);
    LEVIATHANS.leave(id);
    leviathan::taken(id);
}
pub fn clear() {
    shoal::clear();
    places::clear();
    EELS.clear();
    CATFISH.clear();
    LANTERNS.clear();
    LEVIATHANS.clear();
    leviathan::clear();
}
/// Belongs to the tick of the overworld and of every other level that holds one of them.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef, now: i64) {
    let mut crowd = crate::storm::herd::Crowd::new(l);
    shoal::tick(h, l, now, &mut crowd);
    EELS.tick(h, l, now, &mut crowd);
    CATFISH.tick(h, l, now, &mut crowd);
    LANTERNS.tick(h, l, now, &mut crowd);
    LEVIATHANS.tick(h, l, now, &mut crowd);
    leviathan::tick_bodies(h, l);
    leviathan::sink(h, l, now);
    if now % places::EVERY == 0 && l.dimension().id(h).is_some_and(|id| id == "minecraft:overworld") {
        let players = crowd.get(h);
        places::settle(h, l, now, players);
        leviathan::settle(h, l, players);
        leviathan::tidy_bars(h);
    }
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if !is_own(event.kind) {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let table = format!("deepwild:entities/{}", event.kind.trim_start_matches("deepwild:"));
    let mut loot = level.roll_loot(h, &table, pos, None, Some(e)).ok().flatten().unwrap_or_default();
    more(h, event.player, &mut loot, pos);
    event.drops.extend(loot.into_iter().map(|stack| ItemDrop::new(stack, pos, [0., 0.1, 0.], 10)));
}
/// Looting gives up to one more of everything for each level, and a light from a Lanternfish that had none.
pub fn more(h: &dyn ServerHost, player: Option<u128>, loot: &mut [ItemStack], pos: mobs::Point) {
    let weapon = player.and_then(|who| h.player(who)).and_then(|who| LivingRef::new(who.entity()).hand_item(h, Hand::Main));
    let level = weapon.map_or(0, |stack| stack.enchantments().into_iter().filter(|(id, _)| id == "minecraft:looting").map(|(_, level)| level).sum());
    for (i, stack) in loot.iter_mut().enumerate() {
        let luck = crate::place::mix([pos[0].to_bits() as i32, i as i32, pos[2].to_bits() as i32]);
        if let Some(grown) = ItemStack::new(stack.item(), stack.count() + luck % (level + 1)) {
            *stack = grown;
        }
    }
}

pub fn experience(e: &mut LivingExperienceDropEvent<'_>) {
    if is_own(e.kind) {
        e.amount = match e.kind {
            leviathan::ID => leviathan::WORTH,
            lantern::ID => 5,
            _ => e.amount.min(2),
        };
    }
}

/// What somebody does to one of them with what they hold.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if !is_own(event.kind) {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    if who.is_spectator(h)? || !e.is_alive(h)? || mobs::distance(e.position(h)?, who.entity().position(h)?) > 7. {
        return None;
    }
    let held = event.stack.map(|stack| stack.item().id(h).to_string());
    match event.kind {
        shoal::BLIND | shoal::GLASS if held.as_deref() == Some("minecraft:water_bucket") => {
            let full = stack(h, &format!("{}_bucket", event.kind), 1)?;
            let living = LivingRef::new(who.entity());
            let old = living.hand_item(h, event.hand);
            if !living.set_hand_item(h, event.hand, Some(full)).ok()? {
                return None;
            }
            if !e.discard(h) {
                let _ = living.set_hand_item(h, event.hand, old);
                return None;
            }
            who.entity().play_sound(h, "minecraft:item.bucket.fill_fish", 1., 1.);
            Some(InteractionResult::SuccessServer)
        }
        catfish::ID => catfish::interact(h, e, who, event.hand, held.as_deref()),
        // The game would treat them as what they are to it.
        _ => None,
    }
}
fn in_bucket(h: &dyn Host, click: &BlockClick<'_>) -> Option<&'static str> {
    let id = click.stack?.item().id(h).to_string();
    [shoal::BLIND, shoal::GLASS].into_iter().find(|kind| id.strip_suffix("_bucket") == Some(kind))
}
/// Belongs to `use_item_on_block`: lets a fish out of its bucket, into the place that was clicked. The player's own game has
/// to know that the click is used up. It would use the empty bucket in the same click otherwise, and fill it with water.
pub fn pour(side: HostSide<'_>, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let h = match side {
        HostSide::Client(h) => return in_bucket(h, click).map(|_| InteractionResult::Success),
        HostSide::Server(h) => h,
    };
    let kind = in_bucket(h, click)?;
    let who = h.player(click.player)?;
    let l = who.entity().level(h)?;
    let at: [i32; 3] = std::array::from_fn(|i| click.pos[i] + click.hit.face[i]);
    if who.is_spectator(h)? || !who.may_build(h)? || !who.may_interact(h, at)? || !l.is_loaded(h, at) {
        return None;
    }
    let old = l.block(h, at)?.id(h).to_string();
    if !swim::is_wet(h, l, at) {
        if !matches!(old.as_str(), "minecraft:air" | "minecraft:cave_air") || l.dimension().id(h).is_some_and(|id| id == "minecraft:the_nether") {
            return Some(InteractionResult::Fail);
        }
        let water = h.block_state_id("minecraft:water[level=0]")?;
        l.set_block(h, at, water, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS).ok()?;
    }
    let dimension = l.dimension().id(h)?.to_string();
    let middle = [f64::from(at[0]) + 0.5, f64::from(at[1]) + 0.3, f64::from(at[2]) + 0.5];
    let fish = h.summon(&dimension, kind, middle, Compound::new()).and_then(|id| h.entity(id))?;
    fish.add_tag(h, KEPT);
    who.entity().play_sound(h, "minecraft:item.bucket.empty_fish", 1., 1.);
    if !who.is_creative(h)? {
        let empty = stack(h, "minecraft:bucket", 1);
        let _ = LivingRef::new(who.entity()).set_hand_item(h, click.hand, empty);
    }
    Some(InteractionResult::SuccessServer)
}

fn nearest(players: &[Player], at: mobs::Point) -> Option<(&Player, f64)> {
    players.iter().map(|p| (p, mobs::distance(p.pos, at))).min_by(|a, b| a.1.total_cmp(&b.1))
}
