//! A penguin stands on the bow, not in a passenger slot. Follow the
//! boat's current UUID, not a recycled entity index after a reload.
use super::*;
use std::collections::BTreeMap;
use std::sync::Mutex;
static PILOTS: Mutex<BTreeMap<u32, u32>> = Mutex::new(BTreeMap::new());
fn boat(h: &dyn Host, e: EntityRef) -> bool {
    let id = kind(h, e);
    id.starts_with("minecraft:") && (id.ends_with("_boat") || id.ends_with("_raft"))
}
fn afloat(h: &dyn Host, l: LevelRef, e: EntityRef) -> bool {
    let Some([x, y, z]) = e.block_position(h) else {
        return false;
    };
    e.is_in_water(h) == Some(true) || block_id(h, l, [x, y - 1, z]) == "minecraft:water"
}
pub(super) fn board(h: World, l: LevelRef, e: EntityRef, now: i64) -> Option<()> {
    let pos = e.position(h)?;
    let b = near(h, l, pos, 4.).into_iter().find(|&b| {
        boat(h, b) && afloat(h, l, b) && !b.tags(h).is_some_and(|t| active(&t, "cff_pilot_", now))
    })?;
    let uuid = b.uuid(h)?;
    write(h, b, "cff_pilot_", now + 2 * MINUTE);
    write(h, e, "cff_boat_", uuid);
    write(h, e, "cff_trip_", now + 2 * MINUTE);
    PILOTS.lock().unwrap().insert(e.id(), b.id());
    h.mob(e)?.stop(h);
    animate(h, e, "idle", now);
    e.set_no_gravity(h, true);
    Some(())
}
fn land(h: World, e: EntityRef) {
    PILOTS.lock().unwrap().remove(&e.id());
    write(h, e, "cff_trip_", 0);
    e.set_no_gravity(h, false);
    animate(h, e, "", 0);
}
pub(super) fn aboard(h: World, l: LevelRef, e: EntityRef, tags: &[String], now: i64) -> bool {
    if !active(tags, "cff_trip_", now) {
        return false;
    }
    if !PILOTS.lock().unwrap().contains_key(&e.id()) {
        let Some(pos) = e.position(h) else {
            return false;
        };
        let uuid = read::<u128>(tags, "cff_boat_");
        let Some(b) = near(h, l, pos, 5.)
            .into_iter()
            .find(|&b| boat(h, b) && b.uuid(h) == uuid)
        else {
            land(h, e);
            return false;
        };
        PILOTS.lock().unwrap().insert(e.id(), b.id());
        e.set_no_gravity(h, true);
    }
    true
}
fn adjust([vx, vy, vz]: Point) -> Point {
    // Vanilla water drag retains 90% of velocity at each tick. Raising
    // this to 92% changes the steady paddling speed by .10/.08 = 1.25.
    if !(0.02..0.51).contains(&vx.hypot(vz)) {
        return [vx, vy, vz];
    }
    let gain = 0.92 / 0.90;
    [vx * gain, vy, vz * gain]
}
pub(super) fn tick(h: World, l: LevelRef, now: i64) {
    let pairs = PILOTS.lock().unwrap().clone();
    for (bird, id) in pairs {
        let Some(e) = h.entity(bird) else {
            PILOTS.lock().unwrap().remove(&bird);
            continue;
        };
        if e.level(h) != Some(l) {
            continue;
        }
        let Some(t) = e.tags(h) else { continue };
        if kind(h, e) != "christmasfriends:penguin" || !active(&t, "cff_trip_", now) {
            if kind(h, e) == "christmasfriends:penguin" {
                land(h, e)
            } else {
                PILOTS.lock().unwrap().remove(&bird);
            }
            continue;
        }
        let Some(b) = h
            .entity(id)
            .filter(|b| b.level(h) == Some(l) && boat(h, *b))
        else {
            land(h, e);
            continue;
        };
        if b.uuid(h) != read(&t, "cff_boat_") || !afloat(h, l, b) {
            land(h, e);
            continue;
        }
        if let (Some([x, y, z]), Some([yaw, _])) = (b.position(h), b.rotation(h)) {
            let rad = (yaw as f64).to_radians();
            let at = [x - 0.8 * rad.sin(), y + 0.52, z + 0.8 * rad.cos()];
            if e.distance_to_sqr(h, at).is_none_or(|d| d > 25.) {
                land(h, e);
                continue;
            }
            e.teleport_to(h, at, Some([yaw, 0.]));
            let _ = e.set_body_yaw(h, yaw);
            if b.is_vehicle(h) == Some(true)
                && let Some(v) = b.velocity(h)
            {
                b.set_velocity(h, adjust(v));
            }
        }
    }
}
pub(super) fn reset() {
    PILOTS.lock().unwrap().clear();
}
#[test]
fn paddling_assist_reaches_a_quarter_more_speed_without_starting_an_idle_boat() {
    assert_eq!(adjust([0.; 3]), [0.; 3]);
    let mut v = 0.;
    let mut boosted = 0.;
    for _ in 0..250 {
        v = 0.9 * v + 0.03;
        boosted = 0.9 * adjust([boosted, 0., 0.])[0] + 0.03;
    }
    assert!((boosted / v - 1.25).abs() < 0.0001);
}
