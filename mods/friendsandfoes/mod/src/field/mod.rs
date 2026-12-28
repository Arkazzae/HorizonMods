//! Field equipment and wildlife interactions outside the breeding system.
pub mod arrows;
mod cold;
mod encounters;
mod gear;
use crate::{
    species::Kind,
    wildlife::{animate, stack},
};
pub use cold::{dispense, impact};
pub use encounters::{blocked, interact, jelly_color, shed, step, stinger};
pub use gear::{block, item, jump, loud, player, quiet, repair, vibration, wearing_boots};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

type World<'a> = &'a mut dyn ServerHost;
type Pos = [i32; 3];
type Point = [f64; 3];
fn pos(p: Point) -> Pos {
    p.map(|v| v.floor() as i32)
}
fn center(p: Pos) -> Point {
    p.map(|v| v as f64 + 0.5)
}
fn offset(a: Pos, b: Pos) -> Pos {
    std::array::from_fn(|i| a[i] + b[i])
}
fn id(h: &dyn Host, l: LevelRef, p: Pos) -> String {
    l.block(h, p)
        .map(|k| k.id(h).to_string())
        .unwrap_or_default()
}
fn change(h: World, l: LevelRef, p: Pos, name: &str) -> bool {
    let Some(state) = h.block_state_id(name) else {
        return false;
    };
    l.set_block(
        h,
        p,
        state,
        BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
    ) == Ok(true)
}
fn grief(h: &dyn Host, l: LevelRef) -> bool {
    l.game_rule(h, "minecraft:mob_griefing") != Ok(Some(GameRuleValue::Bool(false)))
}
fn near(h: &dyn Host, l: LevelRef, at: Point, r: f64) -> Vec<EntityRef> {
    l.entities_in(h, at.map(|n| n - r), at.map(|n| n + r))
        .unwrap_or_default()
}
fn read(tags: &[String], key: &str) -> i64 {
    tags.iter()
        .find_map(|s| s.strip_prefix(key)?.parse().ok())
        .unwrap_or(0)
}
fn write(h: World, e: EntityRef, key: &str, n: i64) {
    for s in e
        .tags(h)
        .unwrap_or_default()
        .iter()
        .filter(|s| s.starts_with(key))
    {
        e.remove_tag(h, s);
    }
    if n > 0 {
        e.add_tag(h, &format!("{key}{n}"));
    }
}
fn take(h: World, p: PlayerRef, hand: Hand, held: &ItemStack) -> Option<()> {
    if !p.is_creative(h)? {
        LivingRef::new(p.entity())
            .set_hand_item(h, hand, held.clone().shrink(1))
            .ok()?
            .then_some(())?;
    }
    Some(())
}
fn give(h: World, e: EntityRef, name: &str, count: u32) -> Option<()> {
    let s = ItemStack::new(h.item_key(&Identifier::parse(name).ok()?)?, count)?;
    let [x, y, z] = e.position(h)?;
    e.level(h)?.spawn_item(h, x, y + 0.25, z, s, 5).ok()??;
    Some(())
}
pub fn grab_until(h: World, e: EntityRef, deadline: i64) {
    write(h, e, "cff_grab_", deadline);
}
pub fn reset() {
    cold::reset();
    arrows::reset();
    gear::reset();
}
pub fn leave(id: u32) {
    cold::leave(id);
    arrows::leave(id);
    gear::leave(id);
}
pub fn tick(h: World, l: LevelRef) {
    if let Some(now) = l.game_time(h) {
        cold::tick(h, l, now);
        gear::tick(h, l, now);
    }
}
