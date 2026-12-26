//! What is put on the animals: the reindeer's saddle and the harnesses of the four dogs in front of a sled.

use crate::MOD_ID;
use crate::physics::{Saddle, Vehicle, game_yaw, heading_of};
use mod_api::{
    AttachmentCodec, AttachmentType, Compound, EntityRef, EntityUuid, Holder, Identifier,
    ItemStack, LeashHolder, LevelRef, PlayerRef, ServerHost, Tag,
};

use super::{super::mob_models, SADDLE, animals, parked};

pub const DOGS: usize = 4;
/// How near the sled a husky must stand to be harnessed to it.
const HARNESS_REACH: f64 = 8.0;
/// How far from the sled a reindeer on a lead may be to be put in front of it.
const LEAD_REACH: f64 = 8.0;
/// An animal in harness that is further from its place than this has been moved.
const STRAYED: f64 = 0.3;
/// Where the dogs run, from the middle of the team: left and front.
pub const PLACES: [[f64; 2]; DOGS] = [[7.0, 8.0], [-7.0, 8.0], [7.0, 33.0], [-7.0, 33.0]];

/// Where a reindeer runs in front of a sled, from the middle of the two.
const REINDEER_PLACE: [[f64; 2]; 1] = [[0.0, 22.0]];

/// The animals in front of a sled, by the UUIDs they are saved with.
static TEAM: AttachmentType<Vec<u128>> = AttachmentType {
    namespace: MOD_ID,
    name: "team",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |dogs| {
            let longs = dogs
                .iter()
                .flat_map(|&d| [Tag::Long((d >> 64) as i64), Tag::Long(d as i64)]);
            Ok(Compound::from([(
                "dogs".into(),
                Tag::List(longs.collect()),
            )]))
        },
        decode: |data| {
            let Some(Tag::List(longs)) = data.get(&"dogs".into()) else {
                return Ok(Vec::new());
            };
            let longs: Vec<u128> = longs
                .iter()
                .filter_map(|t| {
                    if let Tag::Long(v) = t {
                        Some(u128::from(*v as u64))
                    } else {
                        None
                    }
                })
                .collect();
            Ok(longs
                .chunks_exact(2)
                .map(|pair| pair[0] << 64 | pair[1])
                .collect())
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Where the animals of a team run.
pub fn places(vehicle: Vehicle) -> &'static [[f64; 2]] {
    match vehicle {
        Vehicle::DogSled => &PLACES,
        Vehicle::ReindeerSleigh => &REINDEER_PLACE,
        _ => &[],
    }
}

/// The middle of a team whose sled is at `sled`. A ride without a team is its own middle.
pub fn middle(vehicle: Vehicle, sled: [f64; 3], heading: f64) -> [f64; 3] {
    let ahead = if vehicle.team() {
        parked::ahead(vehicle)
    } else {
        0.0
    };
    [
        sled[0] + heading.sin() * ahead,
        sled[1],
        sled[2] + heading.cos() * ahead,
    ]
}

/// The sled of a team whose middle is at `middle`.
pub fn back(vehicle: Vehicle, middle: [f64; 3], heading: f64) -> [f64; 3] {
    let ahead = if vehicle.team() {
        parked::ahead(vehicle)
    } else {
        0.0
    };
    [
        middle[0] - heading.sin() * ahead,
        middle[1],
        middle[2] - heading.cos() * ahead,
    ]
}

fn animals_of(host: &mut dyn ServerHost, sled: EntityRef) -> Vec<u128> {
    TEAM.get_existing(host, Holder::Entity(sled.id()))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Whether anything is in front of this sled.
pub fn harnessed(host: &mut dyn ServerHost, sled: EntityRef) -> bool {
    !animals_of(host, sled).is_empty()
}

/// The animals of a sled the game holds now, and where each belongs.
fn spots(
    host: &mut dyn ServerHost,
    sled: EntityRef,
    at: [f64; 3],
    heading: f64,
) -> Vec<(EntityRef, [f64; 3])> {
    let team = animals_of(host, sled);
    if team.is_empty() {
        return Vec::new();
    }
    let vehicle = parked::vehicle(host, sled);
    let (sin, cos) = heading.sin_cos();
    let [x, y, z] = middle(vehicle, at, heading);
    let spots = team
        .into_iter()
        .zip(places(vehicle))
        .filter_map(|(animal, &[left, front])| {
            let (left, front) = (left / 16.0, front / 16.0);
            let to = [
                x + sin * front + cos * left,
                y,
                z + cos * front - sin * left,
            ];
            Some((host.entity_by_uuid(EntityUuid(animal))?, to))
        });
    spots.collect()
}

/// Puts the animals of a sled in their places. Those the game doesn't hold now stay where they are.
pub fn place(host: &mut dyn ServerHost, sled: EntityRef, at: [f64; 3], heading: f64) {
    let spots = spots(host, sled, at, heading);
    if spots.is_empty() {
        return;
    }
    link(host, sled, &spots);
    for (animal, to) in spots {
        if let Some(mob) = host.mob(animal) {
            mob.stop(host);
        }
        animal.teleport_to(host, to, Some([game_yaw(heading), 0.0]));
    }
}

/// Animals in front of a sled that stands wait there. Whatever moved them, they go back to their places.
pub fn line_up(host: &mut dyn ServerHost, sled: EntityRef, at: [f64; 3], heading: f64) {
    let spots = spots(host, sled, at, heading);
    link(host, sled, &spots);
    for (animal, to) in spots {
        let strays = animal
            .position(host)
            .is_some_and(|at| (at[0] - to[0]).hypot(at[2] - to[2]) > STRAYED);
        if strays && animal.is_alive(host) == Some(true) {
            animal.teleport_to(host, to, Some([game_yaw(heading), 0.0]));
        }
    }
}

/// The entities of the animals in front of a sled that are alive and here.
fn here(host: &mut dyn ServerHost, sled: EntityRef) -> Vec<u32> {
    let team = animals_of(host, sled);
    team.into_iter()
        .filter_map(|animal| host.entity_by_uuid(EntityUuid(animal)))
        .filter(|animal| animal.is_alive(host) == Some(true))
        .map(EntityRef::id)
        .collect()
}

/// The entities of a full team of dogs, or `None` while one is missing.
pub fn ready(host: &mut dyn ServerHost, sled: EntityRef) -> Option<[u32; DOGS]> {
    here(host, sled).try_into().ok()
}

/// The reindeer in front of a sled.
pub fn reindeer(host: &mut dyn ServerHost, sled: EntityRef) -> Option<EntityRef> {
    let animal = here(host, sled).first().copied()?;
    host.entity(animal)
}

/// The sled this animal is harnessed to.
pub fn sled_of(host: &mut dyn ServerHost, animal: EntityRef) -> Option<EntityRef> {
    let uuid = animal.uuid(host)?;
    let sleds: Vec<EntityRef> = parked::all()
        .into_iter()
        .filter_map(|sled| host.entity(sled))
        .collect();
    sleds
        .into_iter()
        .find(|&sled| animals_of(host, sled).contains(&uuid))
}

/// Animals that died leave their harness beside the sled, and their place in the team is free again. Ask only while a
/// player stands there: far from everybody a missing animal may just not be loaded.
pub fn tidy(host: &mut dyn ServerHost, level: LevelRef, sled: EntityRef) {
    let team = animals_of(host, sled);
    let (left, lost): (Vec<u128>, Vec<u128>) = team.into_iter().partition(|&animal| {
        host.entity_by_uuid(EntityUuid(animal))
            .is_some_and(|animal| animal.is_alive(host) == Some(true))
    });
    let (false, Some(at)) = (lost.is_empty(), sled.position(host)) else {
        return;
    };
    let harness = harness_of(parked::is_dog_sled(host, sled));
    if TEAM.set(host, Holder::Entity(sled.id()), left).is_ok() {
        for _ in lost {
            drop_item(host, level, at, &harness);
        }
    }
}

/// What holds an animal in front of a sled: a reindeer runs on the lead it was brought on.
fn harness_of(dogs: bool) -> String {
    if dogs {
        format!("{MOD_ID}:dog_harness")
    } else {
        "minecraft:lead".to_owned()
    }
}

/// Shows an animal in its harness, or without it.
fn dress(host: &mut dyn ServerHost, animal: EntityRef, harnessed: bool) {
    let saddle = SADDLE
        .get_existing(host, Holder::Entity(animal.id()))
        .ok()
        .flatten()
        .flatten();
    let saddle = saddle
        .and_then(|s| saddle_name(*Saddle::ALL.get(usize::from(s))?))
        .map(|s| format!("saddle_{s}"));
    let mut wears: Vec<String> = saddle
        .into_iter()
        .chain(harnessed.then(|| "harness".to_owned()))
        .collect();
    let _ = mob_models::look(host, animal, |look| {
        if look
            .wears
            .as_ref()
            .is_some_and(|w| w.iter().any(|name| name == "glowing_nose"))
        {
            wears.push("glowing_nose".into());
        }
        look.wears = (!wears.is_empty()).then_some(wears)
    });
}

/// Harnesses the reindeer this player leads to a sled. `None`: they lead none.
pub fn hitch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    sled: EntityRef,
) -> Option<()> {
    let at = sled.position(host)?;
    let kind = format!("{MOD_ID}:reindeer");
    let near = level.entities_in(host, at.map(|v| v - LEAD_REACH), at.map(|v| v + LEAD_REACH))?;
    let led = near.into_iter().find(|e| {
        e.kind(host).is_some_and(|k| k.id(host).to_string() == kind)
            && e.leash_holder(host) == Some(LeashHolder::Entity(player.entity()))
    })?;
    if !animals::rideable(host, led, player)
        || sled_of(host, led).is_some()
        || super::server::is_driven(led.id())
    {
        return Some(());
    }
    let uuid = led.uuid(host)?;
    TEAM.set(host, Holder::Entity(sled.id()), vec![uuid]).ok()?;
    // the lead becomes the traces, and comes back with the animal
    led.detach_leash(host, false);
    dress(host, led, true);
    let turn = sled.rotation(host)?;
    place(host, sled, at, heading_of(turn[0]));
    level.play_sound(
        host,
        &format!("{MOD_ID}:ride.saddle"),
        at,
        mod_api::SoundSource::Neutral,
        0.7,
        1.0,
    );
    Some(())
}

/// Harnesses a husky to the nearest dog sled with room. Returns the sled.
pub fn harness(host: &mut dyn ServerHost, level: LevelRef, dog: EntityRef) -> Option<u32> {
    if sled_of(host, dog).is_some() {
        return None;
    }
    let at = dog.position(host)?;
    let uuid = dog.uuid(host)?;
    let kind = format!("{MOD_ID}:dog_sled");
    let mut sleds = level.entities_in(
        host,
        at.map(|v| v - HARNESS_REACH),
        at.map(|v| v + HARNESS_REACH),
    )?;
    sleds.retain(|e| e.kind(host).is_some_and(|k| k.id(host).to_string() == kind));
    let away = |host: &dyn ServerHost, e: EntityRef| {
        e.position(host)
            .map_or(f64::MAX, |p| (0..3).map(|i| (p[i] - at[i]).powi(2)).sum())
    };
    sleds.sort_by(|a, b| away(host, *a).total_cmp(&away(host, *b)));
    for sled in sleds {
        tidy(host, level, sled);
        let mut dogs = animals_of(host, sled);
        if dogs.len() >= DOGS {
            continue;
        }
        dogs.push(uuid);
        TEAM.set(host, Holder::Entity(sled.id()), dogs).ok()?;
        dress(host, dog, true);
        let (from, turn) = (sled.position(host)?, sled.rotation(host)?);
        place(host, sled, from, heading_of(turn[0]));
        return Some(sled.id());
    }
    None
}

/// Lets the animals go, and drops what held them at `drop`. `false`: there were none.
pub fn unharness(
    host: &mut dyn ServerHost,
    level: LevelRef,
    sled: EntityRef,
    drop: Option<[f64; 3]>,
) -> bool {
    let team = animals_of(host, sled);
    let harness = harness_of(parked::is_dog_sled(host, sled));
    if team.is_empty()
        || TEAM
            .set(host, Holder::Entity(sled.id()), Vec::new())
            .is_err()
    {
        return false;
    }
    link(host, sled, &[]);
    for animal in team {
        if let Some(animal) = host.entity_by_uuid(EntityUuid(animal)) {
            dress(host, animal, false);
        }
        if let Some(at) = drop {
            drop_item(host, level, at, &harness);
        }
    }
    true
}

pub fn drop_item(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], item: &str) {
    if let Some(item) = Identifier::parse(item)
        .ok()
        .and_then(|id| host.item_key(&id))
    {
        let _ = level.spawn_item(host, at[0], at[1], at[2], ItemStack::of(item), 0);
    }
}

/// The saddle an item is, by its id in our namespace.
pub fn saddle_of_item(item: &str) -> Option<u8> {
    let name = item.strip_suffix("_saddle")?;
    Saddle::ALL
        .iter()
        .position(|s| saddle_name(*s) == Some(name))
        .map(|i| i as u8)
}

/// As items and the model's options call it.
pub fn saddle_name(saddle: Saddle) -> Option<&'static str> {
    match saddle {
        Saddle::Bareback => None,
        Saddle::Trapper => Some("trapper"),
        Saddle::Festive => Some("festive"),
        Saddle::Pack => Some("pack"),
        Saddle::Night => Some("night"),
        Saddle::Bone => Some("bone"),
    }
}

/// Puts a saddle on a reindeer or takes it away, for the game and for the eyes.
pub fn wear(host: &mut dyn ServerHost, animal: EntityRef, saddle: Option<u8>) -> bool {
    if SADDLE
        .set(host, Holder::Entity(animal.id()), saddle)
        .is_err()
    {
        return false;
    }
    dress(host, animal, false);
    true
}

pub fn take_off(
    host: &mut dyn ServerHost,
    level: LevelRef,
    animal: EntityRef,
    player: PlayerRef,
    saddle: u8,
) {
    let name = Saddle::ALL
        .get(usize::from(saddle))
        .and_then(|s| saddle_name(*s));
    if let Some(at) = animal.position(host)
        && super::saddles::is(saddle, Saddle::Pack)
    {
        super::saddles::spill_at(host, level, animal.id(), at);
    }
    if wear(host, animal, None)
        && let (Some(name), Some(false), Some(at)) = (
            name,
            player.is_creative(host),
            player.entity().position(host),
        )
    {
        drop_item(host, level, at, &format!("{MOD_ID}:{name}_saddle"));
    }
}

fn link(host: &mut dyn ServerHost, sled: EntityRef, spots: &[(EntityRef, [f64; 3])]) {
    parked::set_team(sled.id(), spots.iter().map(|(e, _)| e.id()).collect());
    let count = if spots.is_empty() || parked::is_dog_sled(host, sled) {
        spots.len() as i8
    } else {
        -1
    };
    let _ = mob_models::look(host, sled, |look| look.team = count);
}
