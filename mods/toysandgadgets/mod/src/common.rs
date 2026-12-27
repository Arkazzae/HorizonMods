use crate::MOD_ID;
use mod_api::*;
type Point = [f64; 3];
/// How far along a ray (of length one) it enters the box. `None`: it misses or the box is behind.
pub fn ray_box(from: Point, way: Point, min: Point, max: Point) -> Option<f64> {
    let (mut near, mut far) = (0.0_f64, f64::INFINITY);
    for i in 0..3 {
        if way[i].abs() < 1e-9 {
            if from[i] < min[i] || from[i] > max[i] {
                return None;
            }
            continue;
        }
        let [a, b] = [(min[i] - from[i]) / way[i], (max[i] - from[i]) / way[i]];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}
/// Whether something lives, on either side: a client isn't told anybody's health but its own player's.
pub fn lives(host: &dyn mod_api::Host, entity: EntityRef) -> bool {
    let kind = entity
        .kind(host)
        .map(|k| k.id(host).to_string())
        .unwrap_or_default();
    match kind.as_str() {
        "minecraft:armor_stand" => false,
        "minecraft:player" => true,
        _ => entity.hurt_time(host).is_some(),
    }
}

pub fn slot_of(host: &dyn ServerHost, player: PlayerRef, item: &str) -> Option<u32> {
    let key = Identifier::parse(&full(item))
        .ok()
        .and_then(|id| host.item_key(&id))?;
    player
        .inventory_slots(host)?
        .into_iter()
        .find(|(_, s)| s.item() == key)
        .map(|(slot, _)| slot)
}
pub fn full(item: &str) -> String {
    if item.contains(':') {
        item.to_owned()
    } else {
        format!("{MOD_ID}:{item}")
    }
}
pub fn now(host: &dyn ClientHost) -> i64 {
    host.local_player()
        .and_then(|p| p.entity().level(host))
        .and_then(|l| l.game_time(host))
        .unwrap_or_default()
}
pub fn lock<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
pub fn heading_of(yaw: f32) -> f64 {
    -f64::from(yaw).to_radians()
}
pub fn game_yaw(heading: f64) -> f32 {
    -heading.to_degrees() as f32
}
