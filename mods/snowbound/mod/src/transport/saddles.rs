//! Sled storage, saddlebags and the damage reduction of the bone saddle.

use std::{
    collections::HashSet,
    sync::{Mutex, PoisonError},
};

use crate::MOD_ID;
use crate::physics::Saddle;
use mod_api::{
    AttachedItems, AttachmentType, ENTITY_ITEMS, EntityRef, Holder, ITEM_STACKS, ItemResource,
    ItemStack, LevelRef, LivingDropsEvent, LivingIncomingDamageEvent, MenuReplace, MenuSlotPlace,
    PlayerRef, Registrar, ServerHost, StackList, Text,
};

use super::SADDLE;

/// Two chests on a reindeer, one on a sled and in the stern of a submarine.
const ROWS: u8 = 6;
const SLED_ROWS: u8 = 3;
const SLOTS: usize = 54;
static BAGS: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "saddlebags",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: false,
    sync: false,
};

/// The reindeer near players that wear the bone saddle.
static BONE: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

pub fn register(registrar: &mut dyn Registrar) {
    for kind in ["reindeer", "sled", "dog_sled"] {
        registrar.entity_capability_before_game(
            &ENTITY_ITEMS,
            &format!("{MOD_ID}:{kind}"),
            |_, carrier: EntityRef, ()| {
                let bags =
                    AttachedItems::new(&BAGS, Holder::Entity(carrier.id()), SLOTS, 99, |_| true)?;
                Some(Box::new(bags) as Box<dyn mod_api::ResourceHandler<ItemResource>>)
            },
        );
    }
}

pub fn closed() {
    *BONE.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

pub fn is(worn: u8, saddle: Saddle) -> bool {
    Saddle::ALL.get(usize::from(worn)) == Some(&saddle)
}

/// A strap is pulled through its buckle.
pub fn fastened(host: &mut dyn ServerHost, by: EntityRef) {
    by.play_sound(host, &format!("{MOD_ID}:ride.saddle"), 0.8, 1.0);
}

/// What a player who has just saddled should know.
pub fn told(host: &mut dyn ServerHost, player: PlayerRef, saddle: u8) {
    fastened(host, player.entity());
    let key = if is(saddle, Saddle::Pack) {
        "pack"
    } else {
        "take_off"
    };
    let text = Text::translate(format!("message.{MOD_ID}.saddle.{key}"), Vec::new());
    let _ = player.action_bar(host, text);
}

/// The window of the two chests.
pub fn open(host: &mut dyn ServerHost, player: PlayerRef, reindeer: EntityRef) {
    show(
        host,
        player,
        reindeer,
        ROWS,
        format!("item.{MOD_ID}.pack_saddle"),
    );
}

/// The window of the chest on a sled.
pub fn open_sled(host: &mut dyn ServerHost, player: PlayerRef, sled: EntityRef) {
    show(host, player, sled, SLED_ROWS, format!("item.{MOD_ID}.sled"));
}

fn show(host: &mut dyn ServerHost, player: PlayerRef, carrier: EntityRef, rows: u8, title: String) {
    let title = Text::translate(title, Vec::new());
    let Ok(Some(window)) = host.open_menu(
        player.uuid(),
        rows,
        title,
        Vec::new(),
        MenuReplace::CloseFirst,
    ) else {
        return;
    };
    let slots = usize::from(rows) * 9;
    let places = (0..slots)
        .map(|slot| MenuSlotPlace::EntityItems {
            entity: carrier,
            slot,
        })
        .collect();
    if let Err(why) = player.back_mod_menu_slots(host, window, places) {
        eprintln!("{MOD_ID}: the saddlebags don't open: {why:?}");
        host.close_menu(player.uuid());
    }
}

/// Everything in the bags, emptied out of them.
fn empty(host: &mut dyn ServerHost, reindeer: u32) -> Vec<ItemStack> {
    let holder = Holder::Entity(reindeer);
    let Ok(Some(bags)) = BAGS.get_existing(host, holder) else {
        return Vec::new();
    };
    let stacks = bags
        .into_iter()
        .flatten()
        .filter_map(|(item, count)| item.to_stack(count))
        .collect();
    match BAGS.set(host, holder, Vec::new()) {
        Ok(()) => stacks,
        // Better to keep them on the animal than to have them twice.
        Err(_) => Vec::new(),
    }
}

/// Puts the bags down beside the reindeer, when its saddle is taken off or it dies.
pub fn spill_at(host: &mut dyn ServerHost, level: LevelRef, reindeer: u32, [x, y, z]: [f64; 3]) {
    for stack in empty(host, reindeer) {
        let _ = level.spawn_item(host, x, y + 0.6, z, stack, 10);
    }
}

/// Belongs to `living_drops`.
pub fn spill(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind.strip_prefix(MOD_ID) != Some(":reindeer") && !super::parked::is_sled(event.kind) {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    spill_at(host, level, event.entity, at);
}

/// Whether this reindeer wears the bone saddle.
pub fn bone_saddled(reindeer: u32) -> bool {
    BONE.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .is_some_and(|all| all.contains(&reindeer))
}

/// A reindeer in the bone saddle takes less harm. Belongs to `living_incoming_damage`.
pub fn tough(event: &mut LivingIncomingDamageEvent<'_>) {
    if u32::try_from(event.entity).is_ok_and(bone_saddled) {
        let hurt = event.container.new_damage() * 0.5;
        event.container.set_new_damage(hurt);
    }
}

/// Belongs to `level_tick_post`.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(now) = level.game_time(host) else {
        return;
    };
    if now % 40 == 3 {
        look_for_bones(host, level);
    }
}

fn look_for_bones(host: &mut dyn ServerHost, level: LevelRef) {
    let mut found = HashSet::new();
    for player in level.online_players(host).unwrap_or_default() {
        let Some(at) = player.entity().position(host) else {
            continue;
        };
        for entity in level
            .entities_in(host, at.map(|v| v - 48.0), at.map(|v| v + 48.0))
            .unwrap_or_default()
        {
            let worn = SADDLE
                .get_existing(host, Holder::Entity(entity.id()))
                .ok()
                .flatten()
                .flatten();
            if worn.is_some_and(|worn| is(worn, Saddle::Bone)) {
                found.insert(entity.id());
            }
        }
    }
    *BONE.lock().unwrap_or_else(PoisonError::into_inner) = Some(found);
}
