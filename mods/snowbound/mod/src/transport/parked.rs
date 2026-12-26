//! Sleds nobody drives. They stand where they were left, fall when the ground under them is gone, come along on a
//! lead, carry a chest, and break like a boat when somebody hits them.

use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
};

use crate::MOD_ID;
use crate::physics::{Load, Patch, Ride, Saddle, Seat, Terrain, Vehicle, heading_of};
use mod_api::{
    AttachmentCodec, AttachmentType, AttackEntityEvent, Compound, EntityRef, Flow, Hand, Holder,
    LeashHolder, LevelRef, PlayerRef, ServerHost, SoundSource, Tag,
};

use super::{ground::Ground, nbt, saddles, server, team};
use crate::mob_models;

/// How often a parked sled looks at the ground under it, in ticks.
const LOOKS: i64 = 8;
/// Hits that break a sled, and the ticks after which they are forgotten.
const HITS: u32 = 3;
const FORGIVEN: i64 = 60;
/// A lead tightens at this length and pulls no faster than this.
const LEAD: f64 = 3.0;
const LEAD_SPEED: f64 = 9.0;

/// Whether a chest is strapped onto a sled.
static CHEST: AttachmentType<bool> = AttachmentType {
    namespace: MOD_ID,
    name: "sled_chest",
    default: || false,
    codec: Some(AttachmentCodec {
        encode: |on| Ok(Compound::from([("chest".into(), Tag::Long((*on).into()))])),
        decode: |data| Ok(nbt::long(data, "chest").unwrap_or(0) != 0),
    }),
    copy_on_death: false,
    sync: false,
};

#[derive(Default)]
struct Sled {
    level: Option<LevelRef>,
    hits: u32,
    last_hit: i64,
    /// The entities of the animals in front of it.
    team: Vec<u32>,
}

/// Every sled the game holds now, by its entity.
static SLEDS: LazyLock<Mutex<HashMap<u32, Sled>>> = LazyLock::new(Mutex::default);

fn sleds() -> MutexGuard<'static, HashMap<u32, Sled>> {
    SLEDS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn closed() {
    sleds().clear();
}

/// Whether an entity's kind is a sled of ours.
pub(super) fn is_sled(kind: &str) -> bool {
    matches!(kind.strip_prefix(MOD_ID), Some(":sled" | ":dog_sled"))
}

pub(super) fn all() -> Vec<u32> {
    sleds().keys().copied().collect()
}

pub(super) fn set_team(sled: u32, team: Vec<u32>) {
    if let Some(sled) = sleds().get_mut(&sled) {
        sled.team = team;
    }
}

/// Whether this animal is harnessed to a sled.
pub(super) fn pulls(animal: u32) -> bool {
    sleds().values().any(|sled| sled.team.contains(&animal))
}

/// Belongs to `entity_join_level`.
pub fn sled_joins(entity: u32, kind: &str) {
    if is_sled(kind) {
        sleds().insert(entity, Sled::default());
    }
}

/// Belongs to `entity_leave_level`.
pub fn sled_leaves(entity: u32) {
    sleds().remove(&entity);
}

fn kind_of(host: &dyn ServerHost, entity: EntityRef) -> String {
    entity
        .kind(host)
        .map(|kind| kind.id(host).to_string())
        .unwrap_or_default()
}

pub(super) fn is_sled_entity(host: &dyn ServerHost, entity: EntityRef) -> bool {
    is_sled(&kind_of(host, entity))
}

pub(super) fn is_dog_sled(host: &dyn ServerHost, entity: EntityRef) -> bool {
    kind_of(host, entity).ends_with(":dog_sled")
}

/// What this sled is with what is harnessed to it.
pub(super) fn vehicle(host: &mut dyn ServerHost, sled: EntityRef) -> Vehicle {
    match is_dog_sled(host, sled) {
        true => Vehicle::DogSled,
        false if team::harnessed(host, sled) => Vehicle::ReindeerSleigh,
        false => Vehicle::Sled,
    }
}

/// Whether it is on a lead.
pub(super) fn is_led(host: &dyn ServerHost, mount: EntityRef) -> bool {
    !matches!(
        mount.leash_holder(host),
        None | Some(LeashHolder::Unleashed)
    )
}

/// Lava takes a sled as it takes a boat, and frees whoever sat on it.
pub(super) fn burn(host: &mut dyn ServerHost, level: LevelRef, sled: EntityRef) {
    sound(host, level, sled, "minecraft:entity.generic.burn");
    take_apart(host, level, sled, false);
}

pub(super) fn has_chest(host: &mut dyn ServerHost, sled: u32) -> bool {
    CHEST
        .get_existing(host, Holder::Entity(sled))
        .ok()
        .flatten()
        == Some(true)
}

fn set_chest(host: &mut dyn ServerHost, sled: EntityRef, on: bool) -> bool {
    if CHEST.set(host, Holder::Entity(sled.id()), on).is_err() {
        return false;
    }
    let wears = if on {
        Some(vec!["red".to_owned(), "cargo".to_owned()])
    } else {
        None
    };
    let _ = mob_models::look(host, sled, |look| look.wears = wears);
    true
}

/// Straps a chest on, unless there is one or somebody sits in its place. Says whether it did.
pub(super) fn add_chest(host: &mut dyn ServerHost, level: LevelRef, sled: EntityRef) -> bool {
    let load = Load {
        passenger: sled.passengers(host).is_some_and(|p| !p.is_empty()),
        cargo: true,
    };
    if has_chest(host, sled.id())
        || !vehicle(host, sled).carries(load)
        || !set_chest(host, sled, true)
    {
        return false;
    }
    sound(host, level, sled, "minecraft:entity.donkey.chest");
    true
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, sled: EntityRef, sound: &str) {
    if let Some(at) = sled.position(host) {
        level.play_sound(host, sound, at, SoundSource::Neutral, 0.8, 1.0);
    }
}

/// A blow against a sled. The game itself does nothing to one. Belongs to `attack_entity`.
pub fn hit_sled(host: &mut dyn ServerHost, event: &AttackEntityEvent<'_>) -> Flow {
    if !is_sled(event.kind) {
        return Flow::Continue;
    }
    let (Some(player), Some(sled)) = (
        host.players().acting_player(),
        host.entity(event.entity as u32),
    ) else {
        return Flow::Cancel;
    };
    let body = player.entity();
    let Some(level) = sled.level(host) else {
        return Flow::Cancel;
    };
    // a driver and a passenger don't break what they sit on
    if server::drives(player.uuid()) == Some(sled.id()) || body.vehicle(host) == Some(sled) {
        return Flow::Cancel;
    }
    let now = level.game_time(host).unwrap_or(0);
    let creative = player.is_creative(host) == Some(true);
    let broken = {
        let mut sleds = sleds();
        let known = sleds.entry(sled.id()).or_default();
        if now - known.last_hit > FORGIVEN {
            known.hits = 0;
        }
        known.hits += 1;
        known.last_hit = now;
        known.hits >= HITS || creative
    };
    sound(
        host,
        level,
        sled,
        if broken {
            "minecraft:block.wood.break"
        } else {
            "minecraft:block.wood.hit"
        },
    );
    if broken {
        take_apart(host, level, sled, !creative);
    }
    Flow::Cancel
}

/// A sled comes apart: the animals go free, the chest spills, and with `whole` the sled itself drops as an item.
pub(super) fn take_apart(host: &mut dyn ServerHost, level: LevelRef, sled: EntityRef, whole: bool) {
    let (kind, Some(at)) = (kind_of(host, sled), sled.position(host)) else {
        return;
    };
    server::leave(host, sled.id());
    team::unharness(host, level, sled, whole.then_some(at));
    saddles::spill_at(host, level, sled.id(), at);
    let up = [at[0], at[1] + 0.4, at[2]];
    if has_chest(host, sled.id()) && whole {
        team::drop_item(host, level, up, "minecraft:chest");
    }
    if is_led(host, sled) {
        sled.detach_leash(host, whole);
    }
    sled.eject_passengers(host);
    sled.discard(host);
    if whole {
        team::drop_item(host, level, up, &kind);
    }
}

/// Where somebody who gets off a slow ride stands: beside it, or behind, or where they are.
pub(super) fn beside(
    host: &dyn ServerHost,
    level: LevelRef,
    feet: [f64; 3],
    heading: f64,
) -> Option<[f64; 3]> {
    let terrain = Patch::read(&Ground::new(host, level, feet), feet, 3);
    let (sin, cos) = heading.sin_cos();
    let spots = [
        [1.1, 0.0],
        [-1.1, 0.0],
        [1.1, -0.8],
        [-1.1, -0.8],
        [0.0, -1.6],
    ];
    spots.into_iter().find_map(|[left, front]| {
        let [x, z] = [
            feet[0] + left * cos + front * sin,
            feet[2] - left * sin + front * cos,
        ];
        let y = terrain.floor(x, z);
        if !terrain.known(x, z) || (y - feet[1]).abs() > 1.2 {
            return None;
        }
        let body = [x - 0.3, y + 0.01, z - 0.3, x + 0.3, y + 1.8, z + 0.3];
        level
            .collision_boxes(host, body)?
            .is_empty()
            .then_some([x, y, z])
    })
}

/// Whether a sled can be set down there.
pub(super) fn room(host: &dyn ServerHost, level: LevelRef, [x, y, z]: [f64; 3]) -> bool {
    let body = [x - 0.5, y + 0.15, z - 0.5, x + 0.5, y + 0.8, z + 0.5];
    level
        .collision_boxes(host, body)
        .is_some_and(|boxes| boxes.is_empty())
}

/// What a lead pulls towards, if it is tight.
fn pulled(host: &dyn ServerHost, sled: EntityRef, at: [f64; 3]) -> Option<([f64; 2], f64)> {
    let end = match sled.leash_holder(host)? {
        LeashHolder::Entity(holder) => holder.position(host)?,
        LeashHolder::Knot(at) => at.map(|v| f64::from(v) + 0.5),
        _ => return None,
    };
    let away = (end[0] - at[0]).hypot(end[2] - at[2]);
    (away > LEAD).then(|| ([end[0], end[2]], ((away - LEAD) * 3.5).min(LEAD_SPEED)))
}

/// Belongs to `level_tick_post`, before the rides move.
pub(super) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let now = level.game_time(host).unwrap_or(0);
    for id in all() {
        let Some(sled) = host.entity(id) else {
            continue;
        };
        let known = sleds().get(&id).and_then(|s| s.level);
        let here = known.or_else(|| sled.level(host));
        if known.is_none()
            && let Some(sled) = sleds().get_mut(&id)
        {
            sled.level = here;
        }
        if here != Some(level) || server::is_driven(id) {
            continue;
        }
        let Some(at) = sled.position(host) else {
            continue;
        };
        if let Some((end, speed)) = pulled(host, sled, at) {
            let ride = ride_of(host, sled, at);
            server::pull(id, level, ride, end, speed);
            continue;
        }
        if (now + i64::from(id)) % LOOKS != 0 || server::holds(id) {
            continue;
        }
        if sled.is_in_lava(host) == Some(true) {
            burn(host, level, sled);
            continue;
        }
        let heading = sled.rotation(host).map_or(0.0, |turn| heading_of(turn[0]));
        team::line_up(host, sled, at, heading);
        let terrain = Patch::read(&Ground::new(host, level, at), at, 3);
        if terrain.known(at[0], at[2]) && (terrain.floor(at[0], at[2]) - at[1]).abs() > 0.06 {
            let ride = ride_of(host, sled, at);
            server::coast(id, level, ride);
        }
    }
}

/// A ride made of a sled that stands.
fn ride_of(host: &mut dyn ServerHost, sled: EntityRef, at: [f64; 3]) -> Ride {
    let vehicle = vehicle(host, sled);
    let heading = sled.rotation(host).map_or(0.0, |turn| heading_of(turn[0]));
    Ride::new(
        vehicle,
        Saddle::Trapper,
        team::middle(vehicle, at, heading),
        heading,
    )
}

/// A click with something in hand that a sled takes. `None`: the click means something else.
pub(super) fn load(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    sled: EntityRef,
    held: &str,
    sneaks: bool,
) -> Option<()> {
    if server::is_driven(sled.id()) {
        return None;
    }
    if held == "minecraft:chest" && !has_chest(host, sled.id()) {
        if add_chest(host, level, sled) {
            server::take_one(host, player, Hand::Main)?;
        }
        return Some(());
    }
    if sneaks && has_chest(host, sled.id()) {
        saddles::open_sled(host, player, sled);
        return Some(());
    }
    if !sneaks && vehicle(host, sled) == Vehicle::Sled {
        return team::hitch(host, level, player, sled);
    }
    None
}

/// How far in front of its sled the middle of a team is: the driver's seat is on the sled.
pub(super) fn ahead(vehicle: Vehicle) -> f64 {
    -vehicle.seat(Seat::Driver)[2]
}
