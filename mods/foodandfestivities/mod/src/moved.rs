//! Blocks of older versions. The oven and the griddle became one stove, and the storage of the
//! kitchen went to Furniture & Decor. A world that still has them gets the new ones.
use super::{ID, generated::MOVED};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

type Pos = [i32; 3];

/// What a store keeps, in the block as in its item.
const STOCK: &str = "stock";
const CUSTOM: &str = "minecraft:custom_data";

static OLD: OnceLock<Vec<BlockKey>> = OnceLock::new();

/// A chunk from the save, or one block that somebody just put down.
enum Place {
    Chunk([i32; 2]),
    Block(Pos),
}
static QUEUE: Mutex<Vec<(String, Place)>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let mut old = Vec::new();
    for (id, _) in MOVED {
        let block = r.block_key(id);
        old.push(block);
        if stores(id) {
            let name = id.split_once(':').map_or(*id, |(_, name)| name);
            let kind = r.block_entity_type(name).blocks(&[id]).build();
            r.block_entity_part(&kind, Old)
                .expect("registered old store");
        } else {
            r.block_part(block, Old);
        }
    }
    let _ = OLD.set(old);
}

/// Whether an old block keeps things.
fn stores(id: &str) -> bool {
    MOVED
        .iter()
        .any(|(old, new)| *old == id && !new.starts_with(ID))
}

fn queue(dimension: &str, place: Place) {
    if let Ok(mut queue) = QUEUE.lock() {
        queue.push((dimension.to_string(), place));
    }
}

pub fn close() {
    if let Ok(mut queue) = QUEUE.lock() {
        queue.clear();
    }
}

/// The blocks of a chunk may only change in a later tick.
pub fn loaded(event: &ChunkLoadEvent<'_>) {
    if !event.new {
        queue(event.dimension, Place::Chunk(event.chunk));
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Ok(mut queue) = QUEUE.lock() else {
        return;
    };
    let here = level.dimension_id();
    let batch: Vec<_> = queue.extract_if(.., |(at, _)| at == here).collect();
    drop(queue);
    for (_, place) in batch {
        match place {
            Place::Chunk(chunk) => {
                for pos in find(host, level, chunk) {
                    replace(host, level, pos);
                }
            }
            Place::Block(pos) => {
                replace(host, level, pos);
            }
        }
    }
}

/// The old blocks of a chunk. Most chunks have none, and their palettes already tell.
fn find(host: &dyn Host, level: LevelRef, chunk: [i32; 2]) -> Vec<Pos> {
    let (Some(old), Some(here)) = (OLD.get(), level.chunk_ref(host, chunk)) else {
        return vec![];
    };
    let mut sections: Vec<i32> = old
        .iter()
        .filter_map(|&block| here.sections_with_block(host, block))
        .flatten()
        .collect();
    sections.sort_unstable();
    sections.dedup();
    let corner = |section: i32| [chunk[0] * 16, section * 16, chunk[1] * 16];
    let all = sections.into_iter().flat_map(|section| {
        let [x, y, z] = corner(section);
        (0..4096).map(move |i| [x + i % 16, y + i / 256, z + i / 16 % 16])
    });
    all.filter(|&pos| {
        let state = level.block_state(host, pos);
        state.is_some_and(|state| old.contains(&state.block()))
    })
    .collect()
}

/// The state of the new block, with everything that both of them know.
fn successor(state: &str) -> Option<String> {
    let (id, properties) = state.split_once('[').unwrap_or((state, "]"));
    let (_, new) = MOVED.iter().find(|(old, _)| *old == id)?;
    let pot = if stores(id) { "" } else { ",dish=borscht" };
    let properties = properties.strip_suffix(']')?;
    Some(format!("{new}[{properties}{pot}]"))
}

/// Puts the new block in the place of an old one, along with everything inside.
/// Without Furniture & Decor its storage has to wait.
fn replace(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> Option<()> {
    let current = host.block_state_string(level.block_state(host, pos)?)?;
    let next = host.block_state_id(&successor(&current)?)?;
    let stock = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .and_then(|data| data.get(&STOCK.into()).cloned());
    host.transaction(|host, _| {
        if level.set_block(host, pos, next, BlockUpdateFlags::CLIENTS) != Ok(true) {
            return Err(());
        }
        if let Some(stock) = stock {
            let entity = host.block_entity(level, pos).ok_or(())?;
            let data = Compound::from([(STOCK.into(), stock)]);
            entity.merge_data_quiet(host, data).map_err(|_| ())?;
            host.block_entity_sync(pos);
        }
        Ok(())
    })
    .ok()
}

/// An old block that somebody uses or puts down.
struct Old;

impl Old {
    fn tell(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let why = Text::translate(format!("container.{ID}.moved"), vec![]);
        let _ = player.action_bar(host, why);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Old {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::tell(host, event.click)
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::tell(host, event.click)
    }
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(stock) = event.stack.and_then(packed)
            && let Some(entity) = host.block_entity(event.level, event.pos)
        {
            let data = Compound::from([(STOCK.into(), stock.clone())]);
            let _ = entity.merge_data_quiet(host, data);
        }
        queue(event.level.dimension_id(), Place::Block(event.pos));
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Old {
    /// An old store that is moved keeps what is inside.
    fn block_entity_collect_components(
        &self,
        event: &mut BlockEntityCollectComponentsEvent<'_>,
    ) -> Option<Compound> {
        let stock = event.entity.nbt.get(&STOCK.into())?;
        if matches!(stock, Tag::List(list) if list.is_empty()) {
            return None;
        }
        let data = Compound::from([(STOCK.into(), stock.clone())]);
        Some(Compound::from([(CUSTOM.into(), Tag::Compound(data))]))
    }
}

/// The contents of an old store that was picked up.
fn packed(stack: &ItemStack) -> Option<&Tag> {
    let Tag::Compound(data) = stack.components()?.as_nbt().get(&CUSTOM.into())? else {
        return None;
    };
    data.get(&STOCK.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_block_keeps_the_state_of_the_old_one() {
        let new = |state: &str| successor(state).unwrap_or_default();
        assert_eq!(
            new("foodandfestivities:oven[facing=east,heat=h3,warm=hot]"),
            "foodandfestivities:stove[facing=east,heat=h3,warm=hot,dish=borscht]"
        );
        assert_eq!(
            new("foodandfestivities:ice_box[alternate=false,facing=west,half=upper]"),
            "furnitureanddecor:ice_box[alternate=false,facing=west,half=upper]"
        );
        assert_eq!(successor("foodandfestivities:stove[dish=jam]"), None);
        assert_eq!(successor("minecraft:barrel"), None);
    }

    #[test]
    fn only_the_storage_keeps_things() {
        assert!(stores("foodandfestivities:bread_box"));
        assert!(!stores("foodandfestivities:oven") && !stores("foodandfestivities:table"));
    }
}
