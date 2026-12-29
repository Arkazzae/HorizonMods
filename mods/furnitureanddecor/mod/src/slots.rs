//! Storage that everybody can see: one thing to a slot.
pub use crate::household::is_in;
use mod_api::*;

type Pos = [i32; 3];

/// What changes the look of a thing. The players get no other details of it.
const LOOK: [&str; 13] = [
    "minecraft:banner_patterns",
    "minecraft:base_color",
    "minecraft:charged_projectiles",
    "minecraft:custom_model_data",
    "minecraft:custom_name",
    "minecraft:dyed_color",
    "minecraft:enchantment_glint_override",
    "minecraft:enchantments",
    "minecraft:item_model",
    "minecraft:potion_contents",
    "minecraft:pot_decorations",
    "minecraft:profile",
    "minecraft:trim",
];

fn key(slot: usize) -> String {
    format!("place_{slot}")
}

/// What the clients learn about the storage. An empty name empties a slot.
pub fn tag(items: &[Option<ItemStack>]) -> Compound {
    let mut tag = Compound::new();
    for (slot, stack) in items.iter().enumerate() {
        let name = stack.as_ref().and_then(crate::furniture::public_id);
        let mut thing = Compound::from([("id".into(), Tag::String(name.unwrap_or("").into()))]);
        if let Some(components) = stack.as_ref().and_then(ItemStack::components) {
            let seen = LOOK.iter().filter_map(|&id| {
                let value = components.as_nbt().get(&id.into())?;
                Some((id.into(), value.clone()))
            });
            thing.insert("look".into(), Tag::Compound(seen.collect()));
        }
        tag.insert(key(slot).as_str().into(), Tag::Compound(thing));
    }
    tag
}

/// The thing in a slot, as the clients know it.
pub fn shown(host: &dyn Host, data: &Compound, slot: usize) -> Option<ItemStack> {
    let Tag::Compound(thing) = data.get(&key(slot).as_str().into())? else {
        return None;
    };
    let Tag::String(id) = thing.get(&"id".into())? else {
        return None;
    };
    let mut stack = ItemStack::of(host.item_key(&Identifier::parse(&id.to_string_lossy()).ok()?)?);
    if let Some(Tag::Compound(look)) = thing.get(&"look".into()) {
        let _ = stack.set_components(look.clone());
    }
    Some(stack)
}

pub fn is_taken(host: &dyn Host, level: LevelRef, pos: Pos, slot: usize) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    matches!(entity.item_slot(host, slot as u32), Ok(Some(_)))
        || entity
            .data(host)
            .is_some_and(|data| shown(host, &data, slot).is_some())
}

/// Whoever clicks may change what lies there.
pub fn may_touch(host: &dyn Host, player: PlayerRef) -> bool {
    player.is_spectator(host) == Some(false) && player.may_build(host) == Some(true)
}

/// Moves one thing from the clicking hand to a slot and saves `more` next to it.
pub fn put(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    entity: BlockEntityRef,
    slot: usize,
    more: Compound,
) -> Option<()> {
    let player = host.player(click.player)?;
    let split = click.stack?.clone().split(1);
    let left = if player.has_infinite_materials(host)? {
        click.stack.cloned()
    } else {
        split.remainder
    };
    host.transaction(|host, tx| {
        entity
            .set_item_slot(host, tx, slot as u32, split.taken)
            .map_err(|_| ())?;
        entity.merge_data_quiet(host, more).map_err(|_| ())?;
        LivingRef::new(player.entity())
            .set_hand_item(host, click.hand, left)
            .map_err(|_| ())
    })
    .ok()?;
    changed(host, entity, "minecraft:block.shelf.place_item")
}

/// Gives the thing in a slot to the player.
pub fn take(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    entity: BlockEntityRef,
    slot: usize,
) -> Option<()> {
    let stack = entity.item_slot(host, slot as u32).ok()??;
    host.transaction(|host, tx| {
        entity
            .set_item_slot(host, tx, slot as u32, None)
            .map_err(|_| ())?;
        player.give_stack(host, stack).map_err(|_| ())
    })
    .ok()?;
    changed(host, entity, "minecraft:block.shelf.take_item")
}

fn changed(host: &mut dyn ServerHost, entity: BlockEntityRef, sound: &str) -> Option<()> {
    let _ = entity.set_changed(host);
    let (level, pos) = (entity.level(host)?, entity.position(host)?);
    host.block_entity_sync(pos);
    let at = pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, sound, at, SoundSource::Blocks, 1., 1.);
    Some(())
}
