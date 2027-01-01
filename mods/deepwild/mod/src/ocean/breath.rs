//! Air under water. Deep in the Underground Ocean the water weighs on a chest and the air runs out faster, which shows as
//! an effect. An Abyssal Helmet holds against it.
use super::{plants, realm};
use mod_api::*;

pub const PRESSURE: &str = "deepwild:pressure";
const HELMET: &str = "deepwild:abyssal_helmet";
/// Below the first height air runs out twice as fast, below the second three times.
const HEIGHTS: [f64; 2] = [20., -30.];
/// Ticks between two looks, and how long the effect stays after the last.
const LOOKS: i64 = 10;
const STAYS: i32 = 30;
/// Ticks of air in one breath.
const BREATH: i32 = 100;

/// Gives somebody a breath of air. `false` if their lungs are full.
pub fn take(h: &mut dyn ServerHost, who: PlayerRef) -> bool {
    let body = who.entity();
    let (Some(air), Some(most)) = (body.air_supply(h), body.max_air_supply(h)) else { return false };
    air < most && body.set_air_supply(h, (air.max(0) + BREATH).min(most))
}
fn level(y: f64) -> Option<i32> {
    HEIGHTS.iter().rposition(|height| y < *height).map(|n| n as i32)
}

/// Belongs to the tick of a player on the server.
pub fn tick(h: &mut dyn ServerHost, who: PlayerRef) -> Option<()> {
    let body = who.entity();
    let l = body.level(h)?;
    if (l.game_time(h)? + i64::from(body.id())) % LOOKS != 0 {
        return None;
    }
    let eye = body.eye_position(h)?;
    let amplifier = level(eye[1])?;
    let at = eye.map(|v| v.floor() as i32);
    let sinks = body.is_in_water(h)? && !who.is_creative(h)? && !who.is_spectator(h)?;
    if !sinks || !l.biome_at(h, at).is_some_and(|biome| biome == realm::SEA || biome == realm::FLOODED) {
        return None;
    }
    let helmet = LivingRef::new(body).equipment(h, EquipmentSlot::Head).is_some_and(|stack| stack.item().id(h).to_string() == HELMET);
    if !helmet && let Some(key) = h.effect_key(PRESSURE) {
        LivingRef::new(body).add_effect(h, &ActiveEffect::new(key, STAYS, amplifier, true, false, true));
    }
    Some(())
}
/// Belongs to `living_breathe`.
pub fn breathe(h: &dyn ServerHost, e: &mut LivingBreatheEvent) {
    if !e.can_breathe
        && e.consume > 0
        && let Some(key) = h.effect_key(PRESSURE)
        && let Some(effect) = e.entity.effect(h, key)
    {
        e.consume *= 2 + effect.amplifier;
    }
}
/// Belongs to `living_entity_use_item_finish`: a bud that is eaten under water gives its breath.
pub fn finish(h: &mut dyn ServerHost, e: &LivingEntityUseItemFinishEvent<'_>) {
    if e.entity.is_none()
        && e.stack.item().id(h).to_string() == plants::BUD
        && let Some(who) = h.players().acting_player()
        && who.entity().is_in_water(h) == Some(true)
    {
        take(h, who);
    }
}

#[test]
fn pressure_grows_with_depth() {
    assert_eq!([40., 19., -29., -31., -60.].map(level), [None, Some(0), Some(0), Some(1), Some(1)]);
}
