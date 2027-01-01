//! What hot water does. It dries and warms whoever lies in it, cooks food that floats in it, and fills bottles.
use super::geyser;
use crate::{
    Pos,
    achievements::earn,
    mobs::{Point, stack},
};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

/// Keeps the cold away. Weatherfront reads it too.
const WARMED: &str = "deepwild:warmed";
const BOTTLE: &str = "deepwild:hot_water_bottle";
const EGG: &str = "deepwild:spring_egg";
/// A bath of five seconds warms for three minutes, a bottle or an egg for one.
const SOAKS: i64 = 100;
const WARMTH: i32 = 3600;
const SNACK: i32 = 1200;
/// Ticks between two half hearts that a bath heals.
const HEALS: i64 = 80;
/// Ticks for a helping, and how many things are in one: a campfire's worth.
const COOKS: i64 = 200;
const HELPING: u32 = 4;
const EGGS: [&str; 3] = ["minecraft:egg", "minecraft:brown_egg", "minecraft:blue_egg"];
/// Campfire food that needs dry heat.
const DRY: [&str; 1] = ["minecraft:kelp"];

/// Since when a player lies in hot water, and an item cooks in it. Items also keep when they were last seen.
static BATHS: Mutex<BTreeMap<u128, i64>> = Mutex::new(BTreeMap::new());
static POTS: Mutex<BTreeMap<u32, [i64; 2]>> = Mutex::new(BTreeMap::new());

pub fn clear() {
    BATHS.lock().unwrap().clear();
    POTS.lock().unwrap().clear();
}

/// Water in the springs is hot, and so is water near a geyser anywhere else.
fn hot(h: &dyn ServerHost, l: LevelRef, pos: Pos, now: i64) -> bool {
    l.fluid_state(h, pos).is_some_and(|f| f.fluid.id(h) == "minecraft:water")
        && (l.biome_at(h, pos).as_deref() == Some(super::ID) || geyser::heats(l, pos, now))
}
fn block(pos: Point) -> Pos {
    pos.map(|v| v.floor() as i32)
}
fn warm(h: &mut dyn ServerHost, e: EntityRef, ticks: i32) {
    if let Some(key) = h.effect_key(WARMED) {
        LivingRef::new(e).add_effect(h, &ActiveEffect::new(key, ticks, 0, true, false, true));
    }
    e.set_ticks_frozen(h, 0);
}

pub fn bathe(h: &mut dyn ServerHost, p: PlayerRef) -> Option<()> {
    let e = p.entity();
    let l = e.level(h)?;
    let now = l.game_time(h)?;
    if now % 10 != 0 {
        return None;
    }
    let pos = e.position(h)?;
    let living = LivingRef::new(e);
    if e.is_in_water(h) == Some(true) && e.is_alive(h) == Some(true) && hot(h, l, block(pos), now) {
        let since = *BATHS.lock().unwrap().entry(p.uuid()).or_insert(now);
        let soaked = now - since;
        e.set_ticks_frozen(h, 0);
        if soaked >= SOAKS {
            if soaked < SOAKS + 10 {
                earn(h, p, "deepwild:bath");
            }
            if soaked % 20 < 10 {
                warm(h, e, WARMTH);
            }
            if soaked % HEALS < 10 {
                living.heal(h, 1.);
            }
        }
    } else {
        BATHS.lock().unwrap().remove(&p.uuid());
        if e.ticks_frozen(h).is_some_and(|ticks| ticks > 0)
            && let Some(key) = h.effect_key(WARMED)
            && living.effects(h).is_some_and(|all| all.iter().any(|a| a.id == key))
        {
            e.set_ticks_frozen(h, 0);
        }
    }
    if now % 20 == 0 {
        cook(h, l, pos, now);
    }
    Some(())
}

/// Food that lies in hot water near a player.
fn cook(h: &mut dyn ServerHost, l: LevelRef, near: Point, now: i64) -> Option<()> {
    for e in l.entities_in(h, near.map(|n| n - 12.), near.map(|n| n + 12.))? {
        let Some(item) = h.item_entity(e) else { continue };
        let (Some(raw), Some(pos)) = (item.stack(h), e.position(h)) else { continue };
        // A thing that floats bobs a little over the water.
        let under = [pos[0], pos[1] - 0.3, pos[2]];
        if !hot(h, l, block(pos), now) && !hot(h, l, block(under), now) {
            continue;
        }
        let Some(mut done) = cooked(h, l, &raw) else { continue };
        let since = {
            let mut pots = POTS.lock().unwrap();
            let pot = pots.entry(e.id()).or_insert([now; 2]);
            pot[1] = now;
            pot[0]
        };
        if now - since < COOKS {
            continue;
        }
        let count = raw.count().min(HELPING);
        if done.set_count(done.count() * count).is_err() {
            continue;
        }
        let [x, y, z] = pos;
        if !matches!(l.spawn_item(h, x, y + 0.4, z, done, 10), Ok(Some(_))) {
            continue;
        }
        POTS.lock().unwrap().insert(e.id(), [now; 2]);
        match raw.shrink(count) {
            Some(rest) => {
                let _ = item.set_stack(h, rest);
            }
            None => {
                e.discard(h);
            }
        }
        l.play_sound(h, "minecraft:block.bubble_column.bubble_pop", pos, SoundSource::Blocks, 1., 0.9);
        if let Some(puff) = super::steam::puff() {
            l.send_particles(h, &puff, None, [x, y + 0.4, z], [0.2, 0.1, 0.2], 0.02, 5);
        }
    }
    POTS.lock().unwrap().retain(|_, [_, seen]| now - *seen < 60);
    Some(())
}
fn cooked(h: &dyn ServerHost, l: LevelRef, raw: &ItemStack) -> Option<ItemStack> {
    let id = raw.item().id(h).to_string();
    if EGGS.contains(&&*id) {
        return stack(h, EGG, 1);
    }
    if DRY.contains(&&*id) {
        return None;
    }
    let one = ItemStack::new(raw.item(), 1)?;
    let kind = Identifier::parse("minecraft:campfire_cooking").ok()?;
    Some(l.recipe_for(h, &kind, &RecipeInput::Single(one)).ok()??.output)
}

/// Fills a glass bottle from hot water.
pub fn fill(h: &mut dyn ServerHost, click: &ItemClick<'_>) -> Option<()> {
    if click.stack.item().id(h) != "minecraft:glass_bottle" {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = who.entity();
    let l = e.level(h)?;
    let now = l.game_time(h)?;
    let hit = e.pick_with_fluids(h, 4.5, true)?;
    if hit.miss || !hot(h, l, hit.block, now) {
        return None;
    }
    pour(h, who, click.hand)
}
/// Turns the glass bottle in a hand into one of hot water.
pub fn pour(h: &mut dyn ServerHost, who: PlayerRef, hand: Hand) -> Option<()> {
    let full = stack(h, BOTTLE, 1)?;
    let e = who.entity();
    let living = LivingRef::new(e);
    let held = living.hand_item(h, hand)?;
    if who.is_creative(h) == Some(true) {
        who.give_stack(h, full).ok()?;
    } else if let Some(rest) = held.shrink(1) {
        living.set_hand_item(h, hand, Some(rest)).ok()?;
        who.give_stack(h, full).ok()?;
    } else {
        living.set_hand_item(h, hand, Some(full)).ok()?;
    }
    e.play_sound(h, "minecraft:item.bottle.fill", 1., 1.);
    Some(())
}

/// A bottle or an egg warms from inside.
pub fn finish(h: &mut dyn ServerHost, event: &LivingEntityUseItemFinishEvent<'_>) {
    if event.entity.is_none()
        && [BOTTLE, EGG].contains(&event.stack.item().id(h).to_string().as_str())
        && let Some(who) = h.players().acting_player()
    {
        warm(h, who.entity(), SNACK);
    }
}
