//! Ingredients in the kitchen furniture around a station.
use super::generated::RECIPES;
use super::kitchen::{FUEL, known_as};
use mod_api::*;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

/// The blocks that a kitchen cooks from. Any mod may add its own storage.
const STORAGE: &str = "c:kitchen_storage";
/// How far from the station they stand, along each axis.
const REACH: [i32; 3] = [8, 4, 8];

/// How many of each ingredient there are, by its name in the recipes.
pub type Larder = HashMap<String, u32>;

#[derive(PayloadCodec)]
struct Good {
    id: String,
    count: i32,
}
#[derive(PayloadCodec)]
struct Goods {
    list: Vec<Good>,
}
static DOWN: OnceLock<ToClient<Goods>> = OnceLock::new();
static SEEN: Mutex<Option<Larder>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel = view.play_to_client_typed::<Goods>(
        PayloadId("foodandfestivities:larder".into()),
        |goods, _| {
            let goods = goods.list.into_iter();
            let larder = goods.map(|g| (g.id, g.count.max(0) as u32)).collect();
            *SEEN.lock().map_err(|e| e.to_string())? = Some(larder);
            Ok(())
        },
    );
    let _ = DOWN.set(channel);
}

/// What the client was told about the furniture around the open station.
pub fn seen() -> Larder {
    let seen = SEEN.lock().ok().and_then(|seen| seen.clone());
    seen.unwrap_or_default()
}
pub fn reset() {
    if let Ok(mut seen) = SEEN.lock() {
        *seen = None;
    }
}

type Storage = Capability<dyn ResourceHandler<ItemResource>>;

/// The storage around a station, the nearest first.
fn storage(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Vec<Storage> {
    let min = std::array::from_fn(|i| pos[i] - REACH[i]);
    let max = std::array::from_fn(|i| pos[i] + REACH[i] + 1);
    let mut found = level.block_entities(host, min, max).unwrap_or_default();
    found.sort_by_key(|b| (0..3).map(|i| (b.pos[i] - pos[i]).pow(2)).sum::<i32>());
    let mut storage = Vec::new();
    for at in found {
        let state = level.block_state(host, at.pos);
        if state.is_some_and(|s| host.block_in_tag(s.block(), STORAGE) == Some(true)) {
            storage.extend(level.capability(host, &ITEMS, at.pos, None));
        }
    }
    storage
}

pub fn look(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Larder {
    let used = RECIPES.iter().flat_map(|r| r.slots).chain([FUEL]);
    let used: HashSet<_> = used.flatten().copied().collect();
    let mut larder = Larder::new();
    // Two blocks may lead to the same slots, such as the halves of a tall piece.
    let mut counted = HashSet::new();
    for storage in storage(host, level, pos) {
        for i in 0..storage.size(host) {
            let Some(resource) = storage.resource(host, i) else {
                continue;
            };
            let name = known_as(host, resource.as_stack());
            let slot = storage.backing(host, i);
            if used.contains(name.as_str()) && slot.is_none_or(|slot| counted.insert(slot)) {
                *larder.entry(name).or_default() += storage.amount(host, i);
            }
        }
    }
    larder
}

/// Takes one of each named ingredient out of the furniture, or nothing at all.
pub fn fetch(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    level: LevelRef,
    pos: [i32; 3],
    names: &[&str],
) -> Option<()> {
    if names.is_empty() {
        return Some(());
    }
    let storage = storage(host, level, pos);
    for name in names {
        let mut taken = false;
        for storage in &storage {
            for i in 0..storage.size(host) {
                let what = storage.resource(host, i);
                taken = taken
                    || what.is_some_and(|what| {
                        known_as(host, what.as_stack()) == *name
                            && storage.extract(host, tx, i, &what, 1) == 1
                    });
            }
        }
        taken.then_some(())?;
    }
    Some(())
}

pub fn send(host: &mut dyn ServerHost, player: PlayerRef, larder: Larder) {
    if let Some(channel) = DOWN.get() {
        let goods = larder.into_iter().map(|(id, count)| Good {
            id,
            count: count.min(i32::MAX as u32) as i32,
        });
        let list = goods.collect();
        let _ = channel.send(host, player, &Goods { list });
    }
}
