mod deeds;
mod ground;
mod layers;
pub mod meals;
pub mod sky;
mod wardrobe;
pub use wardrobe::clothing_tooltip;

use crate::exposure::{self, body::Body};
use mod_api::{
    AttachmentCodec, AttachmentError, ClientHost, Compound, ConfigFileError, ConfigPath, Dist,
    Heightmap, LevelRef, LivingRef, OwnerAttachmentType, PlayerRef, ServerHost, Tag,
};
use std::collections::HashSet;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError};

pub use ground::placed;

const OVERWORLD: &str = "minecraft:overworld";
const ID: &str = "weatherfront";
const PHYSICAL: u8 = 1;
const COLD: u8 = 2;
const READY: u8 = 4;
const HEAT: u8 = 8;
// Only the integrated server shares a process with its owner's settings.
static HOST: AtomicU8 = AtomicU8::new(0);
// Players whom Lifeline keeps on the ground.
static DOWN: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);

/// True once, when a friend has helped the player up.
fn helped_up(host: &mut dyn ServerHost, player: u128) -> bool {
    let fallen = crate::server_activity::fallen(host, player);
    let mut down = DOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if fallen {
        down.insert(player);
        false
    } else {
        down.remove(&player)
    }
}

pub fn local_settings(host: &dyn ClientHost) {
    let physical = host.setting_bool("physical_snow").unwrap_or(true);
    let cold = host.setting_bool("cold_damage").unwrap_or(true);
    let heat = host.setting_bool("heat_damage").unwrap_or(true);
    HOST.store(
        READY | (physical as u8) * PHYSICAL | (cold as u8) * COLD | (heat as u8) * HEAT,
        Ordering::Relaxed,
    );
}

/// The player left the world.
pub fn left(player: u128) {
    deeds::forget(player);
    sky::left(player);
}

pub fn stop() {
    deeds::stop();
    sky::stop();
    DOWN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
    HOST.store(0, Ordering::Relaxed);
}

fn dedicated(host: &dyn ServerHost) -> Option<u8> {
    let path = ConfigPath::new("weatherfront/server.toml").ok()?;
    let files = host.config_files();
    let data = match files.read(&path) {
        Ok(data) => data,
        Err(ConfigFileError::NotFound) => {
            files
                .write(&path, b"physical_snow = true\ncold_damage = true\nheat_damage = true\n")
                .ok()?;
            return Some(PHYSICAL | COLD | HEAT);
        }
        Err(_) => return None,
    };
    let doc = std::str::from_utf8(&data)
        .ok()?
        .parse::<toml_edit::DocumentMut>()
        .ok()?;
    let mut flags = 0;
    for (name, flag) in [("physical_snow", PHYSICAL), ("cold_damage", COLD)] {
        if doc.get(name)?.as_bool()? {
            flags |= flag;
        }
    }
    // Files from before the heat have no such line.
    if doc.get("heat_damage").is_none_or(|v| v.as_bool() == Some(true)) {
        flags |= HEAT;
    }
    Some(flags)
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Report {
    pub body: Body,
    pub physical_snow: bool,
}

// A player carries the same body across reconnects. A death starts a new one.
static REPORT: OwnerAttachmentType<Report> = OwnerAttachmentType::new(
    ID,
    "exposure",
    Report::default,
    AttachmentCodec {
        encode: |r| {
            Ok(Compound::from([
                ("warmth".into(), Tag::Float(r.body.warmth.to_bits())),
                ("wetness".into(), Tag::Float(r.body.wetness.to_bits())),
                ("heat".into(), Tag::Float(r.body.heat.to_bits())),
                ("warming".into(), Tag::Int(i32::from(r.body.warming))),
                ("physical".into(), Tag::Int(i32::from(r.physical_snow))),
            ]))
        },
        decode: |data| {
            let unit = |key: &str| match data.get(&key.into()) {
                Some(Tag::Float(bits)) if (0.0..=1.0).contains(&f32::from_bits(*bits)) => {
                    Ok(f32::from_bits(*bits))
                }
                _ => Err(AttachmentError::Decode),
            };
            let on = |key: &str| matches!(data.get(&key.into()), Some(Tag::Int(1)));
            Ok(Report {
                body: Body {
                    warmth: unit("warmth")?,
                    wetness: unit("wetness")?,
                    // Saved by a version that knew only the cold.
                    heat: unit("heat").unwrap_or(0.),
                    warming: on("warming"),
                },
                physical_snow: on("physical"),
            })
        },
    },
);

pub fn report(host: &mut dyn ClientHost) -> Option<Report> {
    let uuid = host.local_player()?.uuid();
    REPORT.get_existing(host, uuid).ok().flatten()
}

fn step(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, tick: i64, rules: u8) {
    let entity = player.entity();
    let holder = player.uuid();
    if entity.is_alive(host) != Some(true) {
        deeds::forget(holder);
        return;
    }
    let Ok(previous) = REPORT.get_existing(host, holder) else {
        return;
    };
    let mut current = previous.unwrap_or_default();
    current.physical_snow = rules & PHYSICAL != 0;
    if player.is_spectator(host) != Some(false) {
        deeds::forget(holder);
        current.body = Body::default();
        if previous != Some(current) {
            let _ = REPORT.set(host, holder, current);
        }
        return;
    }
    let Some(eye) = entity
        .eye_position(host)
        .map(|p| p.map(|n| n.floor() as i32))
    else {
        return;
    };
    let Some((weather, climate)) = crate::conditions(host, level, eye, 0) else {
        return;
    };
    let weather = weather.with(climate, sky::warm(host, level, player, weather.rain));
    let [x, y, z] = eye;
    let Some(top) = host
        .surface_heights(OVERWORLD, &[(x, z)], Heightmap::MotionBlocking)
        .ok()
        .and_then(|v| v.into_iter().next().flatten())
    else {
        return;
    };
    let mut conditions = exposure::sample(host, level, player, climate, weather, eye, top > y);
    conditions.clothing = wardrobe::worn(host, player);
    conditions.meal = meals::insulation(host, player);
    if helped_up(host, holder) {
        current.body.helped_up();
    }
    current.body.step(conditions);
    deeds::step(host, player, current.body, conditions, weather.warm);
    if previous != Some(current) && REPORT.set(host, holder, current).is_err() {
        return;
    }
    if rules & (COLD | HEAT) == 0
        || level.difficulty(host) == Some("peaceful")
        || player.abilities(host).is_none_or(|a| a.invulnerable)
        || player.is_creative(host) != Some(false)
    {
        return;
    }
    if rules & HEAT != 0 {
        if current.body.overheated() {
            // Half a drumstick of food about every 40 seconds.
            player.add_exhaustion(host, 0.1);
        }
        if tick % 80 == 0
            && let Some(hp) = LivingRef::new(entity).health(host)
        {
            let damage = current.body.scorch(conditions, hp);
            if damage > 0. {
                entity.hurt(host, "minecraft:dry_out", damage, None, None);
            }
        }
    }
    if rules & COLD == 0 {
        return;
    }
    if current.body.warmth < 0.5 && conditions.cold {
        // Leave the last ticks to vanilla powder snow. Never lower a stronger freeze.
        let frost = ((1. - 2. * current.body.warmth) * 135.).round() as i32;
        if entity.ticks_frozen(host).is_some_and(|v| v < frost) {
            entity.set_ticks_frozen(host, frost);
        }
    }
    if tick % 80 == 0
        && let Some(hp) = LivingRef::new(entity).health(host)
    {
        let damage = current.body.damage(conditions, hp);
        if damage > 0. {
            entity.hurt(host, "minecraft:freeze", damage, None, None);
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    if host.tick_rate_is_frozen() == Some(true)
        || level.dimension().id(host).as_deref() != Some(OVERWORLD)
    {
        return;
    }
    let Some(tick) = level.game_time(host) else {
        return;
    };
    let mut rules = HOST.load(Ordering::Relaxed);
    if rules & READY == 0 {
        if host.dist() != Dist::DedicatedServer {
            return;
        }
        rules = READY | dedicated(host).unwrap_or_else(|| {
            eprintln!(
                "weatherfront: cannot read server.toml, disabling snow placement and cold damage"
            );
            0
        });
        HOST.store(rules, Ordering::Relaxed);
    }
    let Some(players) = level.online_players(host) else {
        return;
    };
    sky::tick(host, level, &players, tick);
    // Distribute heat-source scans across one second, including in crowded chunks.
    for &player in &players {
        let phase = tick - (player.uuid() % 20) as i64;
        if phase % 20 == 0 {
            step(host, level, player, phase, rules);
        }
    }
    ground::tick(host, level, &players, tick, rules & PHYSICAL != 0);
}
