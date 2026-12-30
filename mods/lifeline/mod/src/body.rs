use crate::achievements::earn;
use crate::server_activity::RECOVERY;
use crate::{
    MOD_ID,
    config::rules,
    decay::Stage,
    distance, downed, lock, message, nbt,
    pose::{self, Pose},
};
use mod_api::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

pub const BODY: &str = "lifeline:body";
const ROWS: u8 = 6;
const SLOTS: usize = 54;
/// How far below the place of a death the ground is looked for, in blocks.
const DEEP: f64 = 64.0;
/// How often the last firm ground under everybody is written down, in ticks.
const FEELS: i64 = 10;

static THINGS: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "fallen_things",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: false,
    sync: false,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Whose {
    pub owner: u128,
    pub name: String,
    pub pose: Pose,
    pub stage: Stage,
    since: i64,
}

pub static WHOSE: AttachmentType<Whose> = AttachmentType {
    namespace: MOD_ID,
    name: "owner",
    default: Whose::default,
    codec: Some(AttachmentCodec {
        encode: |w| {
            Ok(Compound::from([
                (
                    "owner".into(),
                    Tag::String(w.owner.to_string().as_str().into()),
                ),
                ("name".into(), Tag::String(w.name.as_str().into())),
                ("pose".into(), Tag::String(w.pose.id().into())),
                ("since".into(), Tag::Long(w.since)),
                ("stage".into(), Tag::Long(w.stage as i64)),
            ]))
        },
        decode: |data| {
            Ok(Whose {
                owner: nbt::text(data, "owner")?
                    .parse()
                    .map_err(|_| AttachmentError::Decode)?,
                name: nbt::text(data, "name")?,
                since: nbt::long(data, "since").unwrap_or(0),
                stage: Stage::from_code(nbt::long(data, "stage").unwrap_or(0))
                    .ok_or(AttachmentError::Decode)?,
                pose: Pose::from_id(&nbt::text(data, "pose")?).unwrap_or_default(),
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

type Location = (LevelRef, [f64; 3]);
static FIRM: LazyLock<Mutex<HashMap<u128, Location>>> = LazyLock::new(Default::default);
// The runtime ID lasts only until unload. The marker uses the body's saved UUID.
static KNOWN: LazyLock<Mutex<HashMap<u32, Option<PathBuf>>>> = LazyLock::new(Default::default);
/// How much lay in a body when its owner looked into it.
static SEEN: LazyLock<Mutex<HashMap<u32, u32>>> = LazyLock::new(Default::default);

pub fn register(registrar: &mut dyn Registrar) {
    registrar.entity_capability_before_game(&ENTITY_ITEMS, BODY, |_, body: EntityRef, ()| {
        // Extraction only. An open window cannot refill an emptied body.
        let items = AttachedItems::new(&THINGS, Holder::Entity(body.id()), SLOTS, 99, |_| false)?;
        Some(Box::new(items) as Box<dyn ResourceHandler<ItemResource>>)
    });
}
pub fn joins(host: &mut dyn ServerHost, id: u32) {
    lock(&KNOWN).entry(id).or_default();
    // Older saves have no markers. A fresh summon gets its owner later in drops().
    if let Ok(Some(owner)) = WHOSE.get_existing(host, Holder::Entity(id)) {
        track(host, id, owner.owner);
    }
}

fn track(host: &mut dyn ServerHost, id: u32, owner: u128) {
    let holder = Holder::Entity(id);
    if RECOVERY.has(host, holder) == Ok(false) {
        let _ = RECOVERY.set(host, holder, owner);
    }
    if lock(&KNOWN).entry(id).or_default().is_some() {
        return;
    }
    let Some(uuid) = host.entity(id).and_then(|body| body.uuid(host)) else { return };
    let Some(world) = host.world_dir() else { return };
    // One file per body so taking one cache cannot release another. Essentials
    // checks this directory even while the owner's original dimension is closed.
    let dir = world.join(format!("lifeline/recovery/{owner:032x}"));
    let file = dir.join(format!("{uuid:032x}"));
    let saved = std::fs::create_dir_all(&dir).and_then(|_| match std::fs::File::create_new(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        result => result.map(drop),
    });
    if let Err(e) = saved {
        // Keep the gear in the body and retry on its next maintenance tick.
        eprintln!("{MOD_ID}: cannot mark body {uuid:032x} for inventory recovery: {e}");
        return;
    }
    lock(&KNOWN).insert(id, Some(file));
}

pub fn leaves(id: u32, reason: LeaveReason) {
    let marker = lock(&KNOWN).remove(&id).flatten();
    if reason.should_destroy()
        && let Some(file) = marker
        && let Err(e) = std::fs::remove_file(&file)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        eprintln!("{MOD_ID}: cannot clear recovery marker {}: {e}", file.display());
    }
    lock(&SEEN).remove(&id);
}
pub fn left(who: u128) {
    lock(&FIRM).remove(&who);
}
pub fn closed() {
    lock(&KNOWN).clear();
    lock(&SEEN).clear();
    lock(&FIRM).clear();
}

fn spill(host: &mut dyn ServerHost, id: u32, at: [f64; 3], drops: &mut Vec<ItemDrop>) {
    let holder = Holder::Entity(id);
    // A window can still reference this body until the engine removes it.
    // Decode before clearing so a failed read leaves the stored data alone.
    if let Ok(Some(items)) = THINGS.get_existing(host, holder)
        && THINGS.set(host, holder, Vec::new()).is_ok()
    {
        for (resource, n) in items.into_iter().flatten() {
            if let Some(stack) = resource.to_stack(n) {
                drops.push(ItemDrop::new(stack, at, [0.; 3], 10));
            }
        }
    }
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind == BODY {
        if let Some(at) = host.entity(event.entity).and_then(|e| e.position(host)) {
            spill(host, event.entity, at, event.drops);
        }
        return;
    }
    let Some(who) = event.player.filter(|_| event.kind == "minecraft:player") else {
        return;
    };
    let r = rules();
    if !r.bodies
        || event.drops.is_empty()
        || matches!(
            host.game_rule("minecraft:keep_inventory"),
            Ok(GameRuleValue::Bool(true))
        )
    {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let cause = event.source.damage_type;
    let (level, at) = resting_place(host, who, level, at, cause);
    let wall = wall_beside(host, level, at);
    let roll = (level.game_time(host).unwrap_or_default() as u64 ^ who as u64)
        .wrapping_mul(0x9E3779B97F4A7C15)
        .rotate_right(32);
    let pose = if r.poses {
        Pose::of(cause, wall.is_some(), roll)
    } else {
        Pose::Back
    };
    let (at, yaw) = match wall.filter(|_| pose == Pose::Seated) {
        Some(wall) => pose::against(at, wall),
        None => (at, entity.rotation(host).map_or(0., |r| r[0])),
    };
    let Some(body) = place(host, level, at, yaw) else {
        return;
    };
    let holder = Holder::Entity(body.id());
    let owner = Whose {
        owner: who,
        name: host
            .player(who)
            .and_then(|p| p.name(host))
            .unwrap_or_default(),
        pose,
        since: level.game_time(host).unwrap_or_default(),
        stage: Stage::Fresh,
    };
    let count = event.drops.len().min(SLOTS);
    let items = event.drops[..count]
        .iter()
        .map(|d| Some((ItemResource::of(&d.stack), d.stack.count())))
        .collect();
    // Only take drops that made it into persistent storage. Overflow retains its vanilla drop data.
    if WHOSE.set(host, holder, owner).is_err() || THINGS.set(host, holder, items).is_err() {
        body.discard(host);
        return;
    }
    track(host, body.id(), who);
    event.drops.drain(..count);
    if let Some(p) = host.player(who) {
        let [x, y, z] = at.map(|n| Text::literal(format!("{}", n.floor() as i64)));
        let dim = level
            .dimension()
            .id(host)
            .map(|id| id.to_string())
            .unwrap_or_default();
        let _ = p.tell(host, message("body", vec![x, y, z, Text::literal(dim)]));
    }
}

fn place(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], yaw: f32) -> Option<EntityRef> {
    let dimension = level.dimension().id(host)?.to_string();
    let still = [
        "NoAI",
        "Silent",
        "PersistenceRequired",
        "Invulnerable",
        "NoGravity",
    ]
    .map(|k| (k.into(), Tag::Byte(1)));
    let id = host.summon(&dimension, BODY, at, Compound::from(still))?;
    let entity = host.entity(id)?;
    entity.set_rotation(host, yaw, 0.);
    entity.set_head_yaw(host, yaw);
    let _ = entity.set_body_yaw(host, yaw);
    Some(entity)
}

fn ground(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<[f64; 3]> {
    let [x, y, z] = at;
    let hit = level.clip(
        host,
        [x, y + 0.4, z],
        [x, y - DEEP, z],
        ClipBlock::Collider,
        ClipFluid::None,
    )?;
    (!hit.miss && !hit.inside).then_some(hit.location)
}
fn resting_place(
    host: &dyn ServerHost,
    who: u128,
    level: LevelRef,
    at: [f64; 3],
    cause: &str,
) -> (LevelRef, [f64; 3]) {
    if let Some(floor) = ground(host, level, at) {
        return (level, floor);
    }
    let firm = lock(&FIRM).get(&who).copied();
    match firm {
        Some(firm) if cause.ends_with("out_of_world") => firm,
        // over a pit deeper than that it waits in the air until the next check finds the bottom
        _ => (level, at),
    }
}

/// The nearest wall in the next block, as a step along x or z: two blocks high and flat, with room to sit in front.
fn wall_beside(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<[i32; 2]> {
    let [x, y, z] = at.map(|v| v.floor() as i32);
    let far = |[dx, dz]: [i32; 2]| {
        let part = |v: f64, step: i32| match step {
            0 => 0.0,
            1.. => 1.0 - v.rem_euclid(1.0),
            _ => v.rem_euclid(1.0),
        };
        part(at[0], dx) + part(at[2], dz)
    };
    let sides = [
        ([0, -1], BlockFace::South),
        ([0, 1], BlockFace::North),
        ([-1, 0], BlockFace::East),
        ([1, 0], BlockFace::West),
    ];
    let stands = |([dx, dz], face): &([i32; 2], BlockFace)| {
        let flat = |up| {
            level.block_face_sturdy(host, [x + dx, y + up, z + dz], *face, SupportType::Full)
                == Some(true)
        };
        flat(0) && flat(1)
    };
    let walls = sides.into_iter().filter(stands).map(|(side, _)| side);
    walls.min_by(|a, b| far(*a).total_cmp(&far(*b)))
}

/// Belongs to the level's tick, for the players in it.
fn feel_ground(host: &dyn ServerHost, level: LevelRef, now: i64, here: &[PlayerRef]) {
    if now % FEELS != 0 {
        return;
    }
    for player in here {
        let entity = player.entity();
        if entity.on_ground(host) == Some(true)
            && let Some(at) = entity.position(host)
        {
            lock(&FIRM).insert(player.uuid(), (level, at));
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef, now: i64, here: &[PlayerRef]) {
    if rules().bodies {
        feel_ground(host, level, now, here);
    }
    let ids: Vec<_> = lock(&KNOWN)
        .keys()
        .copied()
        .filter(|id| (now + i64::from(*id)) % 20 == 0)
        .collect();
    for id in ids {
        let Some(body) = host.entity(id).filter(|e| e.level(host) == Some(level)) else {
            continue;
        };
        let holder = Holder::Entity(id);
        let Ok(Some(mut owner)) = WHOSE.get_existing(host, holder) else {
            continue;
        };
        track(host, id, owner.owner);
        // Decode errors must never be treated as an empty inventory.
        let Ok(items) = THINGS.get_existing(host, holder) else {
            continue;
        };
        let left = count(items.as_deref());
        if lock(&SEEN).get(&id).is_some_and(|seen| left < *seen) {
            lock(&SEEN).remove(&id);
            if let Some(player) = host.player(owner.owner) {
                earn(host, player, "lifeline:recover");
            }
        }
        if left == 0 {
            let _ = RECOVERY.remove(host, holder);
            body.discard(host);
            continue;
        }
        let next = owner
            .stage
            .advance(now.saturating_sub(owner.since), rules());
        if next != owner.stage {
            owner.stage = next;
            let _ = WHOSE.set(host, holder, owner);
        }
        if let Some(at) = body.position(host)
            && let Some(floor) = ground(host, level, at)
            && at[1] - floor[1] > 0.06
        {
            body.teleport_to(host, floor, None);
        }
    }
}

fn count(items: Option<&[Option<(ItemResource, u32)>]>) -> u32 {
    items.into_iter().flatten().flatten().map(|(_, n)| n).sum()
}

fn allowed(owner: u128, player: u128, private: bool) -> bool {
    !private || owner == player
}

pub fn use_body(host: &mut dyn ServerHost, player: PlayerRef, id: u32) {
    let Some(body) = host.entity(id) else { return };
    let (Some(a), Some(b)) = (player.entity().position(host), body.position(host)) else {
        return;
    };
    if distance(a, b) > 6.
        || body.level(host) != player.entity().level(host)
        || downed::lies(player.uuid())
        || player.is_spectator(host) != Some(false)
        || player.entity().is_alive(host) != Some(true)
    {
        return;
    }
    let Ok(Some(mut whose)) = WHOSE.get_existing(host, Holder::Entity(id)) else {
        return;
    };
    if !allowed(whose.owner, player.uuid(), rules().owner_only) {
        let _ = player.action_bar(host, message("private", vec![Text::literal(whose.name)]));
        return;
    }
    if whose.stage == Stage::Buried {
        let shovel = LivingRef::new(player.entity())
            .hand_item(host, Hand::Main)
            .is_some_and(|stack| {
                let key = Identifier::parse("minecraft:shovels")
                    .ok()
                    .and_then(|id| host.tags().key(&id));
                key.and_then(|key| host.tags().is_in_tag(stack.item(), key)) == Some(true)
            });
        if !shovel {
            let _ = player.action_bar(host, message("dig", vec![]));
            return;
        }
        whose.stage = Stage::DugUp;
        let own = whose.owner == player.uuid();
        if WHOSE.set(host, Holder::Entity(id), whose).is_ok()
            && let Some(level) = body.level(host)
        {
            if own {
                earn(host, player, "lifeline:dig");
            }
            level.play_sound(
                host,
                "minecraft:block.gravel.break",
                b,
                SoundSource::Blocks,
                1.,
                0.9,
            );
        }
        return;
    }
    if player.entity().is_shift_key_down(host) == Some(true) {
        let Some(from) = body.capability(host, &ENTITY_ITEMS, ()) else {
            return;
        };
        let Some(to) = player.entity().capability(host, &ENTITY_ITEMS, ()) else {
            return;
        };
        let result =
            host.transaction(|host, tx| move_resources(host, &from, &to, |_| true, u32::MAX, tx));
        if matches!(result, Ok(1..))
            && let Some(level) = body.level(host)
        {
            if whose.owner == player.uuid() {
                earn(host, player, "lifeline:recover");
            }
            level.play_sound(
                host,
                "minecraft:entity.item.pickup",
                b,
                SoundSource::Players,
                0.8,
                1.,
            );
        }
        return;
    }
    let entity = body;
    let own = whose.owner == player.uuid();
    let title = Text::translate(
        format!("container.{MOD_ID}.body"),
        vec![Text::literal(whose.name)],
    );
    let opened = host.open_menu(
        player.uuid(),
        ROWS,
        title,
        Vec::new(),
        MenuReplace::CloseFirst,
    );
    let Ok(Some(window)) = opened else { return };
    let places = (0..SLOTS)
        .map(|slot| MenuSlotPlace::EntityItems { entity, slot })
        .collect();
    if let Err(why) = player.back_mod_menu_slots(host, window, places) {
        eprintln!("{MOD_ID}: a body doesn't open: {why:?}");
        host.close_menu(player.uuid());
        return;
    }
    if own && let Ok(items) = THINGS.get_existing(host, Holder::Entity(id)) {
        lock(&SEEN).insert(id, count(items.as_deref()));
    }
    let _ = player.action_bar(host, message("take_all", vec![]));
}

#[test]
fn destroying_a_body_leaves_no_second_pack_for_an_open_menu() {
    use mod_api::{prelude::ItemsHost, testing::FakeHost};

    let mut host = FakeHost::new();
    let id = Identifier::parse("trailbound:rescue_backpack").unwrap();
    host.registries.resolve_items([id.clone()]).unwrap();
    let mut pack = ItemStack::of(host.item_key(&id).unwrap());
    pack.set_components(Compound::from([(
        "minecraft:custom_name".into(),
        Tag::String("Scout".into()),
    )]))
    .unwrap();
    let item = ItemResource::of(&pack);
    let holder = Holder::Entity(63);
    THINGS
        .set(&mut host.attachments, holder, vec![Some((item.clone(), 1))])
        .unwrap();
    let menu = AttachedItems::new(&THINGS, holder, SLOTS, 99, |_| false).unwrap();
    assert_eq!(menu.resource(&mut host, 0), Some(item.clone()));
    let mut drops = Vec::new();
    spill(&mut host, 63, [0.; 3], &mut drops);
    assert_eq!(drops.len(), 1);
    assert_eq!(drops[0].stack, pack);
    let server = &mut host as &mut dyn ServerHost;
    let taken = server.transaction(|host, tx| Ok::<_, ()>(menu.extract(host, tx, 0, &item, 1)));
    assert_eq!(taken, Ok(0));
}

#[test]
fn each_body_blocks_recovery_until_removed_even_across_reloads() {
    let world = std::env::temp_dir().join(format!("lifeline-graves-{}", std::process::id()));
    let mut host = mod_api::testing::FakeHost::new();
    host.world_dir = Some(world.clone());
    let owner = u128::MAX;
    let marker = |uuid: u128| world.join(format!("lifeline/recovery/{owner:032x}/{uuid:032x}"));
    let mut load = |id, uuid| {
        host.level.entity(id, BODY).uuid = uuid;
        WHOSE.set(&mut host as &mut dyn ServerHost, Holder::Entity(id), Whose { owner, ..Default::default() }).unwrap();
        joins(&mut host, id);
    };
    load(7, 1000);
    load(9, 1001);
    leaves(7, LeaveReason::UnloadedToChunk);
    leaves(9, LeaveReason::ChangedDimension);
    closed();
    assert!(marker(1000).exists() && marker(1001).exists());
    load(11, 1000);
    leaves(11, LeaveReason::Discarded);
    assert!(!marker(1000).exists() && marker(1001).exists());
    load(12, 1001);
    leaves(12, LeaveReason::Killed);
    assert!(!marker(1001).exists());
    std::fs::remove_dir_all(world).unwrap();
}

#[test]
fn access_uses_uuid() {
    assert!(allowed(12, 12, true));
    assert!(!allowed(12, 13, true));
    assert!(allowed(12, 13, false));
}

#[test]
fn saves_the_owner_pose_age_and_excavation_together() {
    let codec = WHOSE.codec.as_ref().unwrap();
    for stage in [Stage::Fresh, Stage::Bones, Stage::Buried, Stage::DugUp] {
        let body = Whose {
            owner: u128::MAX,
            name: "Scout".into(),
            pose: Pose::Seated,
            stage,
            since: 9876543210,
        };
        let saved = (codec.encode)(&body).unwrap();
        assert_eq!((codec.decode)(&saved).unwrap(), body);
    }
}
