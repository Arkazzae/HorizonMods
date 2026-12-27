use super::*;
use std::collections::BTreeSet;
const ARROW: &str = "christmasfriends:poison_arrow";
static IN_FLIGHT: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

fn poisoned(nbt: &Compound) -> bool {
    let Some(Tag::Compound(item)) = nbt.get(&"item".into()) else {
        return false;
    };
    matches!(item.get(&"id".into()),Some(Tag::String(id)) if id.to_string().ok().as_deref()==Some(ARROW))
}
pub fn shot(h: World, id: u32) {
    if h.entity(id)
        .and_then(|e| e.nbt(h))
        .is_some_and(|data| poisoned(&data))
    {
        IN_FLIGHT.lock().unwrap().insert(id);
    }
}
pub fn hit(h: World, event: &ProjectileImpactEvent<'_>) {
    if event.kind != "minecraft:arrow" {
        return;
    }
    let Some(victim) = event.entity.and_then(|id| h.entity(id)) else {
        return;
    };
    let ours = IN_FLIGHT.lock().unwrap().contains(&event.projectile)
        || h.entity(event.projectile)
            .and_then(|e| e.nbt(h))
            .is_some_and(|data| poisoned(&data));
    let living = LivingRef::new(victim);
    if ours
        && living.is_blocking(h) != Some(true)
        && let Some(key) = h.effect_key("minecraft:poison")
    {
        living.add_effect(h, &ActiveEffect::new(key, 100, 0, false, true, true));
    }
}
pub fn dispense(h: World, event: &DispenserActsEvent<'_>) -> Option<Dispensed> {
    if event.stack.item().id(h).to_string() != ARROW {
        return None;
    }
    let dir = event.facing.normal().map(f64::from);
    let at = center(event.pos);
    let origin = std::array::from_fn(|i| at[i] + dir[i] * 0.72);
    let item = Compound::from([
        ("id".into(), Tag::String(ARROW.into())),
        ("count".into(), Tag::Int(1)),
    ]);
    let data = Compound::from([
        ("item".into(), Tag::Compound(item)),
        ("pickup".into(), Tag::Byte(1)),
    ]);
    let eid = h.summon(event.dimension, "minecraft:arrow", origin, data)?;
    if let Some(e) = h.entity(eid) {
        e.set_velocity(h, dir.map(|v| v * 1.1));
        IN_FLIGHT.lock().unwrap().insert(eid);
    }
    Some((event.stack.clone().shrink(1), 1000))
}
pub fn leave(id: u32) {
    IN_FLIGHT.lock().unwrap().remove(&id);
}
pub fn reset() {
    IN_FLIGHT.lock().unwrap().clear();
}
#[test]
fn only_stinger_ammunition_poisons() {
    for (name, expected) in [
        (ARROW, true),
        ("minecraft:arrow", false),
        ("minecraft:tipped_arrow", false),
    ] {
        let item = Compound::from([("id".into(), Tag::String(name.into()))]);
        assert_eq!(
            poisoned(&Compound::from([("item".into(), Tag::Compound(item))])),
            expected
        );
    }
}
