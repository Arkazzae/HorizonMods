use crate::achievements::earn;
use crate::server_activity::fallen;
use crate::{Gun, client, gear, heading_of, hook, lock, maths, ray_box, trips};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

pub const MUSKET: u8 = 1;
pub const SNOW: u8 = 2;
pub const SONAR: u8 = 3;
pub const GLIDE: u8 = 4;
pub const FOLD: u8 = 5;
pub const EQUIP: u8 = 6;
pub const RECHARGE: u32 = 1200;
pub fn delay(g: Gun) -> u32 {
    crate::tuning::stages(g).iter().map(|(_, n)| n).sum::<u32>() + 2
}
#[derive(PayloadCodec, Default, Debug, Clone, Copy)]
struct Action {
    kind: u8,
}
#[derive(PayloadCodec, Default, Debug, Clone, Copy)]
struct Wing {
    who: i32,
    open: bool,
}
static SEEN: OnceLock<ToClient<Wing>> = OnceLock::new();
static REQUEST: OnceLock<ToServer<Action>> = OnceLock::new();
static ACK: OnceLock<ToClient<Action>> = OnceLock::new();
#[derive(Default)]
struct State {
    next: HashMap<(u128, u8), i64>,
    flight: HashMap<u128, i64>,
    snow: HashMap<u32, (u128, i64)>,
    /// What snowballs took from a body, by the body and the player.
    wounds: HashMap<(u32, u128), f32>,
}
static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
pub fn register(view: &mut PayloadRegistrar<'_>) {
    let _ = SEEN.set(view.play_to_client_typed::<Wing>(
        PayloadId("toysandgadgets:wing".into()),
        |a, _| {
            gear::seen(a.who as u32, a.open);
            Ok(())
        },
    ));
    let _ = REQUEST.set(view.play_to_server_typed::<Action>(
        PayloadId("toysandgadgets:trigger".into()),
        |a, cx| {
            let p = cx.player().map_err(|e| format!("{e:?}"))?;
            let h = cx.server_host().map_err(|e| format!("{e:?}"))?;
            trigger(h, p, a.kind);
            Ok(())
        },
    ));
    let _ = ACK.set(view.play_to_client_typed::<Action>(
        PayloadId("toysandgadgets:accepted".into()),
        |a, _| {
            client::accepted(a.kind);
            Ok(())
        },
    ));
}
pub fn send(h: &mut dyn ClientHost, kind: u8) {
    if let Some(up) = REQUEST.get() {
        let _ = up.send(h, &Action { kind });
    }
}
pub fn reset() {
    *lock(&STATE) = State::default()
}
pub fn leave(id: u128) {
    let mut s = lock(&STATE);
    s.next.retain(|(owner, _), _| *owner != id);
    s.flight.remove(&id);
    s.snow.retain(|_, (owner, _)| *owner != id);
    s.wounds.retain(|(_, owner), _| *owner != id);
}
fn charge(h: &mut dyn ServerHost, p: PlayerRef, items: &[&str]) -> bool {
    if p.is_creative(h) == Some(true) {
        return true;
    }
    let Some(inv) = p.inventory_slots(h) else {
        return false;
    };
    let slots = items
        .iter()
        .map(|id| inv.iter().find(|(_, s)| s.item().id(h).to_string() == *id))
        .collect::<Option<Vec<_>>>();
    let Some(slots) = slots else { return false };
    for (i, (slot, stack)) in slots.iter().copied().enumerate() {
        if p.set_inventory_slot(h, *slot, stack.clone().shrink(1))
            .is_err()
        {
            for (old, prev) in &slots[..i] {
                let _ = p.set_inventory_slot(h, *old, Some(prev.clone()));
            }
            return false;
        }
    }
    true
}
fn fold(h: &mut dyn ServerHost, p: PlayerRef, level: LevelRef) {
    let was_flying = lock(&STATE).flight.remove(&p.uuid()).is_some();
    if was_flying
        && let Some(down) = SEEN.get()
        && let Some(at) = p.entity().position(h)
    {
        let _ = down.send_near(
            h,
            level,
            at,
            96.,
            Some(p),
            &Wing {
                who: p.entity().id() as i32,
                open: false,
            },
        );
    }
}
fn trigger(h: &mut dyn ServerHost, p: PlayerRef, kind: u8) -> Option<()> {
    let e = p.entity();
    let id = p.uuid();

    if e.is_alive(h) != Some(true) || e.spectator(h) == Some(true) {
        return None;
    }
    let level = e.level(h)?;
    let now = level.game_time(h)?;
    let at = e.eye_position(h)?;
    if kind == FOLD {
        fold(h, p, level);
        return None;
    }
    if fallen(h, id) {
        return None;
    }
    if kind == EQUIP {
        if e.on_ground(h) == Some(true) {
            crate::outfit::equip(h, p);
        }
        return None;
    }
    let item = if kind == GLIDE && crate::outfit::worn(h, p) {
        "glider".to_owned()
    } else {
        gear::held(h, p, Hand::Main)?
    };
    if p.has_item_cooldown(h, &crate::full(&item)) == Some(true)
        || lock(&STATE).next.get(&(id, kind)).is_some_and(|t| *t > now)
    {
        return None;
    }
    let (ticks, sound) = match (kind, item.as_str()) {
        (GLIDE, "glider")
            if e.on_ground(h) == Some(false)
                && e.is_passenger(h) != Some(true)
                && e.is_in_water(h) != Some(true) =>
        {
            let _ = SEEN.get()?.send_near(
                h,
                level,
                at,
                96.,
                Some(p),
                &Wing {
                    who: e.id() as i32,
                    open: true,
                },
            );
            if lock(&STATE).flight.insert(id, now + 8).is_none() {
                level.play_sound(
                    h,
                    "toysandgadgets:glider.open",
                    at,
                    SoundSource::Players,
                    0.8,
                    1.,
                );
            }
            return None;
        }
        (SONAR, "hand_sonar") => (RECHARGE, "minecraft:block.amethyst_block.chime"),
        (MUSKET, "musket") | (SNOW, "snow_launcher") => {
            let snow = kind == SNOW;
            let needs: &[&str] = if snow {
                &["minecraft:snowball"]
            } else {
                &["minecraft:gunpowder", "minecraft:iron_nugget"]
            };
            if !charge(h, p, needs) {
                let key = if snow { "snow" } else { "ammo" };
                let _ = p.action_bar(
                    h,
                    Text::translate(format!("message.toysandgadgets.{key}"), Vec::new()),
                );
                lock(&STATE).next.insert((id, kind), now + 5);
                return None;
            }
            if snow {
                let key = Identifier::parse("minecraft:snowball").ok()?;
                let stack = ItemStack::of(h.item_key(&key)?);
                let ball = h.spawn_projectile_from_rotation(
                    LivingRef::new(e),
                    &key,
                    &stack,
                    0.,
                    2.2,
                    0.5,
                )?;
                let mut state = lock(&STATE);
                state.snow.retain(|_, (_, t)| *t + 200 > now);
                state.snow.insert(ball.entity().id(), (id, now));
                (delay(Gun::SnowLauncher), "toysandgadgets:gun.snow")
            } else {
                let turn = e.rotation(h)?;
                musket(h, level, e, at, turn);
                (delay(Gun::Musket), "toysandgadgets:gun.musket")
            }
        }
        _ => return None,
    };
    lock(&STATE).next.insert((id, kind), now + i64::from(ticks));
    p.set_item_cooldown(h, &crate::full(&item), ticks as i32);
    level.play_sound(h, sound, at, SoundSource::Players, 1., 1.);
    let _ = ACK.get()?.send(h, p, &Action { kind });
    if kind == SONAR && finds_hidden(h, level, e, at) {
        earn(h, p, "toysandgadgets:sonar");
    }
    Some(())
}
/// Whether the sonar shows somebody whom the eyes can't see.
fn finds_hidden(h: &dyn ServerHost, l: LevelRef, e: EntityRef, at: [f64; 3]) -> bool {
    l.entities_in(
        h,
        at.map(|v| v - client::SONAR_REACH),
        at.map(|v| v + client::SONAR_REACH),
    )
    .unwrap_or_default()
    .into_iter()
    .any(|body| {
        body != e
            && crate::lives(h, body)
            && body.spectator(h) != Some(true)
            && body
                .position(h)
                .is_some_and(|to| hook::distance(at, to) <= client::SONAR_REACH)
            && LivingRef::new(e).has_line_of_sight(h, body) == Some(false)
    })
}
fn particles(h: &mut dyn ServerHost, l: LevelRef, name: &str, at: [f64; 3], radius: f64, n: i32) {
    if let Some(&k) = FX.get().and_then(|fx| fx.get(name)) {
        l.send_particles(
            h,
            &ParticleOptions::simple(k),
            None,
            at,
            [radius; 3],
            0.025,
            n,
        );
    }
}
fn musket(h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, from: [f64; 3], turn: [f32; 2]) {
    let way = maths::direction(heading_of(turn[0]), f64::from(turn[1]).to_radians());
    let along = |dist: f64| [0, 1, 2].map(|i| from[i] + way[i] * dist);
    let Some(hit) = l.clip(h, from, along(80.), ClipBlock::Collider, ClipFluid::None) else {
        return;
    };
    let mut far = if hit.miss {
        80.
    } else {
        hook::distance(from, hit.location)
    };
    let to = along(far);
    let low = [0, 1, 2].map(|i| from[i].min(to[i]) - 1.);
    let high = [0, 1, 2].map(|i| from[i].max(to[i]) + 1.);
    let mut target = None;
    for body in l.entities_in(h, low, high).unwrap_or_default() {
        if body == e
            || body.spectator(h) == Some(true)
            || body.is_alive(h) != Some(true)
            || h.living(body).is_none()
        {
            continue;
        }
        if let Some([a, b]) = body.bounding_box(h)
            && let Some(t) = ray_box(from, way, a, b)
            && t < far
        {
            target = Some(body);
            far = t;
        }
    }
    if let Some(body) = target {
        body.hurt(h, "minecraft:mob_projectile", 14., Some(e), Some(e));
    }
    particles(h, l, "minecraft:smoke", along(1.7), 0.13, 7);
    particles(h, l, "minecraft:crit", along(far), 0.07, 5);
}
pub fn impact(h: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    let Some((id, _)) = lock(&STATE).snow.remove(&event.projectile) else {
        return;
    };
    let Some(l) = h.level(event.dimension) else {
        return;
    };
    let player = h
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.uuid() == id);
    let by = player.map(|p| p.entity());
    let at = event.at;
    for body in l
        .entities_in(h, at.map(|v| v - 2.), at.map(|v| v + 2.))
        .unwrap_or_default()
    {
        let Some(on) = h.living(body) else { continue };
        if Some(body) == by || body.spectator(h) == Some(true) {
            continue;
        }
        if event.entity == Some(body.id()) {
            let before = on.health(h).unwrap_or_default();
            body.hurt(h, "minecraft:mob_projectile", 3., by, by);
            if let Some(p) = player
                && buried(h, body, on, before, id)
            {
                earn(h, p, "toysandgadgets:snowball");
            }
        } else if body
            .kind(h)
            .is_some_and(|k| k.id(h).to_string() == "minecraft:player")
        {
            continue;
        }
        if let Some(key) = h.effect_key("minecraft:slowness") {
            on.add_effect(h, &ActiveEffect::new(key, 60, 1, false, true, true));
        }
    }
    particles(h, l, "minecraft:snowflake", at, 0.65, 20);
    l.play_sound(
        h,
        "minecraft:block.snow.break",
        at,
        SoundSource::Players,
        1.,
        1.1,
    );
}
/// Counts a hit. True when it killed a monster whose whole health this player's snow took.
fn buried(h: &dyn ServerHost, body: EntityRef, on: LivingRef, before: f32, by: u128) -> bool {
    let (Some(left), Some(whole)) = (on.health(h), on.max_health(h)) else {
        return false;
    };
    let mut state = lock(&STATE);
    state.wounds.retain(|(id, _), _| h.entity(*id).is_some());
    let taken = state.wounds.entry((body.id(), by)).or_default();
    *taken += (before - left).max(0.);
    left <= 0. && *taken >= whole - 0.01 && body.classification(h) == Some(MobCategory::Monster)
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    for p in h.players().server_players() {
        let e = p.entity();
        if e.level(h) != Some(l) {
            continue;
        }
        let (worn, skates) = crate::outfit::refresh(h, p);
        if let Some(end) = {
            let s = lock(&STATE);
            s.flight.get(&p.uuid()).copied()
        } {
            if end >= now
                && !fallen(h, p.uuid())
                && e.on_ground(h) == Some(false)
                && (worn || gear::held(h, p, Hand::Main).as_deref() == Some("glider"))
            {
                p.hold_up(h);
            } else {
                fold(h, p, l);
            }
        }
        let wing = lock(&STATE).flight.contains_key(&p.uuid());
        trips::tick(h, p, wing);
        skate(h, l, p, skates);
    }
}
fn skate(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, wears: bool) {
    let Ok(id) = Identifier::parse("toysandgadgets:ice_skates") else {
        return;
    };
    let entity = player.entity();
    let living = LivingRef::new(entity);
    let flies = player.abilities(host).is_none_or(|a| a.flying);
    let at = entity
        .position(host)
        .filter(|_| wears && !flies && entity.is_passenger(host) != Some(true));
    let Some(at) = at else {
        living.remove_attribute_modifier(host, "minecraft:movement_speed", &id);
        return;
    };
    if entity.on_ground(host) != Some(true) {
        return;
    }
    if crate::footwear::on_ice(host, level, at) {
        living.remove_attribute_modifier(host, "minecraft:movement_speed", &id);
        return;
    }
    let modifier = AttributeModifier::new(id, -0.25, AttributeOperation::AddMultipliedTotal);
    living.replace_attribute_modifier(
        host,
        "minecraft:movement_speed",
        modifier,
        ModifierLifetime::Transient,
    );
}
static FX: OnceLock<HashMap<&'static str, ParticleKey>> = OnceLock::new();
pub fn fx(r: &mut dyn Registrar) {
    let _ = FX.set(
        ["minecraft:snowflake", "minecraft:smoke", "minecraft:crit"]
            .into_iter()
            .map(|name| (name, r.particle_key(name)))
            .collect(),
    );
}
