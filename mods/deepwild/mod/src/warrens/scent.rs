//! The scent of the nest. Whoever kills a bug or breaks an egg smells of it, and the more they smell the more of the nest
//! wakes: first larvae come, then the keeper leaves its gate, then the mother wakes. The scent is an effect that fades by
//! itself, and acid washes it off.
use super::bugs;
use crate::{meals, mobs};
use mod_api::*;

const EFFECT: &str = "deepwild:scent";
pub const MASK: &str = "deepwild:chitin_mask";
pub const EGGS: &str = "deepwild:brood_eggs";
/// Ticks of scent from which it is of the second and of the third stage, and the most there can be.
const STAGES: [i32; 2] = [1200, 2400];
const MOST: i32 = 3600;
/// What a hit, a broken clutch and a stone cut out of the wall leave, and what a second in acid takes.
pub const TOUCH: i32 = 160;
const YOLK: i32 = 400;
const STONE: i32 = 160;
const WASH: i32 = 600;

/// From 0, no scent, to 3.
fn stage(ticks: i32) -> u8 {
    u8::from(ticks > 0) + STAGES.iter().map(|&from| u8::from(ticks > from)).sum::<u8>()
}
fn left(h: &dyn ServerHost, who: EntityRef) -> i32 {
    let effect = h.effect_key(EFFECT).and_then(|key| LivingRef::new(who).effect(h, key));
    effect.map_or(0, |effect| effect.duration.max(0))
}
pub fn of(h: &dyn ServerHost, who: EntityRef) -> u8 {
    stage(left(h, who))
}
fn set(h: &mut dyn ServerHost, who: EntityRef, ticks: i32) {
    let Some(key) = h.effect_key(EFFECT) else { return };
    let living = LivingRef::new(who);
    living.remove_effect(h, key);
    if ticks > 0 {
        living.add_effect(h, &ActiveEffect::new(key, ticks, i32::from(stage(ticks)) - 1, false, false, true));
    }
}
/// Whether somebody has eaten what the nest smells of itself.
fn faint(h: &mut dyn ServerHost, who: EntityRef) -> bool {
    let players = who.level(h).and_then(|l| l.online_players(h)).unwrap_or_default();
    players.iter().any(|p| p.entity().id() == who.id() && p.has_item_cooldown(h, meals::FAINT) == Some(true))
}
pub fn add(h: &mut dyn ServerHost, who: EntityRef, ticks: i32) {
    let now = left(h, who);
    let ticks = if ticks > 0 && faint(h, who) { ticks / 2 } else { ticks };
    let next = (now + ticks).clamp(0, MOST);
    if next != now {
        set(h, who, next);
        if stage(next) > stage(now) {
            who.play_sound(h, "deepwild:entity.brood.scent", 0.8, 1.2 - 0.2 * f32::from(stage(next)));
        }
    }
}
/// Whoever hits a bug smells at least a little.
pub fn touch(h: &mut dyn ServerHost, who: EntityRef) {
    let missing = TOUCH - left(h, who);
    if missing > 20 {
        add(h, who, missing);
    }
}
pub fn wash(h: &mut dyn ServerHost, who: EntityRef) {
    add(h, who, -WASH);
}

pub fn masked(h: &dyn ServerHost, who: EntityRef) -> bool {
    LivingRef::new(who).equipment(h, EquipmentSlot::Head).is_some_and(|stack| stack.item().id(h) == MASK)
}

/// Lets the stage sink with the scent, and cracks eggs under somebody who runs or jumps.
pub fn follow(h: &mut dyn ServerHost, who: PlayerRef) -> Option<()> {
    let e = who.entity();
    let l = e.level(h)?;
    if l.game_time(h)? % 10 != 0 {
        return None;
    }
    if let Some(key) = h.effect_key(EFFECT)
        && let Some(effect) = LivingRef::new(e).effect(h, key)
        && i32::from(stage(effect.duration)) != effect.amplifier + 1
    {
        set(h, e, effect.duration);
    }
    let loud = e.is_sprinting(h)? || !e.on_ground(h)?;
    if !loud || who.is_spectator(h)? || who.is_creative(h)? || l.difficulty(h) == Some("peaceful") {
        return None;
    }
    let [x, y, z] = e.position(h)?.map(|v| v.floor() as i32);
    let key = h.block_key(EGGS)?;
    let near = (-1..=1).flat_map(|dx| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| [x + dx, y + dy, z + dz])));
    let clutch = near.into_iter().find(|&pos| {
        l.is_loaded(h, pos) && l.block(h, pos) == Some(key) && l.block_property(h, pos, "eggs").is_some_and(|n| n != "empty")
    })?;
    let count = l.block_property(h, clutch, "eggs")?;
    let empty = h.block_state_id("deepwild:brood_eggs[eggs=empty]")?;
    let _ = l.set_block(h, clutch, empty, BlockUpdateFlags::CLIENTS);
    hatch(h, l, clutch, &count);
    add(h, e, YOLK);
    Some(())
}

fn hatch(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: crate::Pos, count: &str) {
    let at = [f64::from(x) + 0.5, f64::from(y) + 0.1, f64::from(z) + 0.5];
    l.play_sound(h, "deepwild:block.brood_eggs.crack", at, SoundSource::Blocks, 1., 0.9);
    let larvae = match count {
        "4" => 2,
        "empty" => 0,
        _ => 1,
    };
    for i in 0..larvae {
        bugs::larva(h, l, [at[0] + 0.3 * f64::from(i), at[1], at[2]]);
    }
}

/// Somebody broke eggs or cut a stone out of the wall. Silk Touch keeps eggs whole.
pub fn broke(h: &mut dyn ServerHost, e: &PlayerDestroyedBlockEvent) -> Option<()> {
    let block = e.state.block();
    let eggs = Some(block) == h.block_key(EGGS);
    if !eggs && Some(block) != h.block_key(super::acid::STONE) {
        return None;
    }
    let who = h.players().acting_player()?;
    if who.is_creative(h)? {
        return None;
    }
    let body = who.entity();
    let l = body.level(h)?;
    if l.biome_at(h, e.pos).as_deref() != Some(super::ID) {
        return None;
    }
    if !eggs {
        add(h, body, STONE);
        return Some(());
    }
    let tool = LivingRef::new(body).hand_item(h, Hand::Main);
    if tool.is_some_and(|tool| tool.enchantments().iter().any(|(id, _)| id == "minecraft:silk_touch")) {
        return None;
    }
    let count = h.block_state_string(e.state)?;
    let count = count.split_once("eggs=")?.1.trim_end_matches(']').to_owned();
    if count != "empty" && l.difficulty(h) != Some("peaceful") {
        hatch(h, l, e.pos, &count);
        add(h, body, YOLK);
    }
    Some(())
}

pub fn players(h: &mut dyn ServerHost, l: LevelRef) -> Vec<bugs::Foe> {
    let players = mobs::players(h, l);
    players
        .into_iter()
        .map(|player| {
            let scent = of(h, player.entity);
            bugs::Foe { friend: scent == 0 && masked(h, player.entity), scent, player }
        })
        .collect()
}

#[test]
fn the_nest_wakes_in_three_stages() {
    assert_eq!([0, 1, TOUCH, 1200, 1201, 2400, 2401, MOST].map(stage), [0, 1, 1, 1, 2, 2, 3, 3]);
    // Six clutches wake the mother, one only calls larvae.
    assert_eq!([1, 3, 4, 6, 7].map(|n| stage((n * YOLK).min(MOST))), [1, 1, 2, 2, 3]);
}
