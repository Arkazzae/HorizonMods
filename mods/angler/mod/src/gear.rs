use crate::{
    catalog::{POLES, STAGES},
    rules::{self, Magic, PARTS},
    wire::{self, Writer},
};
use mod_api::*;

pub fn rod(id: &str) -> Option<usize> {
    POLES.iter().position(|p| p.id == id)
}
pub fn levels(stack: &ItemStack) -> [u8; 3] {
    let mut out = [0; 3];
    if let Some(Tag::Compound(data)) = stack
        .components()
        .and_then(|c| c.as_nbt().get(&"minecraft:custom_data".into()))
        && let Some(Tag::ByteArray(bytes)) = data.get(&"angler:parts".into())
        && bytes.len() == 3
    {
        out.copy_from_slice(bytes)
    }
    out
}
fn fitted(mut stack: ItemStack, next: [u8; 3]) -> Option<ItemStack> {
    let mut data = match stack
        .components()
        .and_then(|c| c.as_nbt().get(&"minecraft:custom_data".into()).cloned())
    {
        Some(Tag::Compound(data)) => data,
        _ => Compound::new(),
    };
    data.insert("angler:parts".into(), Tag::ByteArray(next.to_vec()));
    let mut patch = Compound::new();
    patch.insert("minecraft:custom_data".into(), Tag::Compound(data));
    stack.apply_components(&patch).ok()?;
    Some(stack)
}
pub fn magic(stack: &ItemStack) -> Magic {
    let levels = stack.enchantments();
    let get = |key: &str| {
        levels
            .iter()
            .find(|(k, _)| k == key)
            .map_or(0, |(_, n)| (*n).min(3) as u8)
    };
    Magic {
        lure: get("minecraft:lure"),
        luck: get("minecraft:luck_of_the_sea"),
        collector: get("angler:collector") > 0,
        trophy: get("angler:trophy") > 0,
    }
}
pub fn give(host: &mut dyn ServerHost, p: PlayerRef, stack: ItemStack) {
    if host
        .server_give_inventory_stack(p.uuid(), PlayerInventoryKind::Player, &stack)
        .is_err()
    {
        let _ = p.entity().spawn_at_location(host, stack, 0.5);
    }
}
pub fn stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(host.item_key(&Identifier::parse(id).ok()?)?, count)
}

pub fn menu(host: &dyn ServerHost, p: PlayerRef, stage: usize, saved: bool) -> Writer {
    let mut w = Writer(vec![
        wire::BENCH,
        stage as u8,
        u8::from(saved),
        p.selected_slot(host).unwrap_or(0) as u8,
    ]);
    for (slot, item) in p.inventory_slots(host).unwrap_or_default() {
        if slot >= 36 {
            continue;
        }
        w.u8(slot as u8);
        w.text(&item.item().id(host).to_string());
        w.u8(item.count().min(255) as u8);
        w.0.extend(levels(&item));
    }
    w
}

// Resolve the slot and the bill again on the server. An inventory change or
// a missing item aborts the whole operation, including the rod write.
pub fn fit(
    host: &mut dyn ServerHost,
    p: PlayerRef,
    stage: usize,
    slot: u8,
    pole: u8,
    old: [u8; 3],
    next: [u8; 3],
) -> Option<()> {
    if slot >= 36
        || stage == 0
        || !rules::legal(stage, pole as usize, next)
        || !rules::legal(STAGES.len() - 1, pole as usize, old)
        || old == next
    {
        return None;
    }
    let inv = p.inventory_slots(host)?;
    let (_, item) = inv.iter().find(|(i, _)| *i == u32::from(slot))?;
    if item.item().id(host) != POLES[pole as usize].id || levels(item) != old {
        return None;
    }
    let changed = fitted(item.clone(), next)?;
    let mut writes = vec![(slot as u32, Some(changed))];
    let mut returns = Vec::new();
    if p.is_creative(host) != Some(true) {
        for i in 0..3 {
            let mut need = u32::from(next[i].saturating_sub(old[i]));
            if next[i] < old[i] {
                returns.push(stack(host, PARTS[i], u32::from(old[i] - next[i]))?)
            }
            for (index, s) in &inv {
                if need == 0 {
                    break;
                }
                if *index >= 36 || s.item().id(host) != PARTS[i] {
                    continue;
                }
                let take = need.min(s.count());
                writes.push((*index, s.clone().shrink(take)));
                need -= take;
            }
            if need > 0 {
                return None;
            }
        }
    }
    host.transaction(|host, _| {
        for (i, stack) in writes {
            p.set_inventory_slot(host, i, stack).map_err(|_| ())?
        }
        Ok::<_, ()>(())
    })
    .ok()?;
    for stack in returns {
        give(host, p, stack)
    }
    Some(())
}

pub struct RodItem;
#[mod_api::horizon_part]
impl ItemPart for RodItem {
    fn is_primary_item_for(&self, _: &dyn Host, e: &mut IsPrimaryItemForEvent<'_>) {
        if matches!(
            e.enchantment,
            "minecraft:lure" | "minecraft:luck_of_the_sea" | "minecraft:unbreaking"
        ) {
            e.primary = true
        }
    }
    fn can_perform_action(&self, _: &dyn Host, e: &mut CanPerformActionEvent<'_>) {
        if e.ability == "fishing_rod_cast" {
            e.can_perform = true
        }
    }
    fn supports_enchantment(
        &self,
        _: &dyn Host,
        e: &mut SupportsEnchantmentEvent<'_>,
    ) -> Option<bool> {
        matches!(
            e.enchantment,
            "minecraft:lure"
                | "minecraft:luck_of_the_sea"
                | "minecraft:unbreaking"
                | "minecraft:mending"
                | "minecraft:vanishing_curse"
                | "angler:collector"
                | "angler:trophy"
        )
        .then_some(true)
    }
}
