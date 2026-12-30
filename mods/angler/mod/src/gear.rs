use crate::{
    bench::{self, Order, SLOTS, Slot},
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

pub struct Snapshot {
    pub serial: u32,
    rods: Vec<(u32, ItemStack)>,
}

fn inventory(host: &dyn ServerHost, inv: &[(u32, ItemStack)]) -> [Slot; SLOTS] {
    let mut slots = std::array::from_fn(|_| Slot::default());
    for (index, item) in inv {
        if let Some(slot) = slots.get_mut(*index as usize) {
            *slot = Slot {
                id: item.item().id(host).to_string(),
                n: item.count().min(255) as u8,
                parts: levels(item),
                damage: item.damage(),
            };
        }
    }
    slots
}

fn deepwild(host: &dyn ServerHost) -> bool {
    crate::waters::shown(host) == crate::waters::TOTAL
}

pub fn menu(
    host: &dyn ServerHost,
    p: PlayerRef,
    stage: usize,
    serial: u32,
    status: u8,
    selected: u8,
) -> (Snapshot, Writer) {
    let mut w = Writer(vec![
        wire::BENCH,
        stage as u8,
        status,
        selected,
        u8::from(p.is_creative(host) == Some(true)),
        u8::from(deepwild(host)),
    ]);
    w.u32(serial);
    let inv = p.inventory_slots(host).unwrap_or_default();
    let slots = inventory(host, &inv);
    for (i, slot) in slots.iter().enumerate().filter(|(_, s)| s.n != 0) {
        w.u8(i as u8);
        w.text(&slot.id);
        w.u8(slot.n);
        w.0.extend(slot.parts);
        w.u32(slot.damage);
    }
    let rods = inv
        .into_iter()
        .filter(|(i, _)| slots.get(*i as usize).is_some_and(|s| rod(&s.id).is_some()))
        .collect();
    (Snapshot { serial, rods }, w)
}

// Check the actual item again, including wear, name, enchantments and fitted
// parts. Two rods of the same model can otherwise trade places before confirmation.
pub fn apply(
    host: &mut dyn ServerHost,
    p: PlayerRef,
    stage: usize,
    snapshot: &Snapshot,
    order: Order,
) -> Option<u8> {
    if order.serial != snapshot.serial {
        return None;
    }
    let inv = p.inventory_slots(host)?;
    let pole = usize::from(order.pole);
    let model = POLES.get(pole)?;
    let slot = u32::from(order.slot);
    let selected = || {
        let (_, before) = snapshot.rods.iter().find(|(i, _)| *i == slot)?;
        let (_, now) = inv.iter().find(|(i, _)| *i == slot)?;
        (before.count() == 1 && now.count() == 1 && before.is_stackable_with(now)).then_some(now)
    };

    let Some(next) = order.fit else {
        let creative = p.is_creative(host) == Some(true);
        let bill = bench::plan(
            &inventory(host, &inv),
            stage,
            creative,
            deepwild(host),
            pole,
            order.slot,
        )
        .ok()?;
        let mut result = stack(host, model.id, 1)?;
        if !creative && model.recipe.iter().any(|&(id, _)| id == bench::BASIC) {
            let base = selected()?;
            for key in [
                "custom_data",
                "enchantments",
                "custom_name",
                "lore",
                "repair_cost",
            ] {
                result.copy_component_from(base, &format!("minecraft:{key}"));
            }
        }
        let mut writes = vec![(bill.output as u32, Some(result))];
        for (i, item) in inv {
            let i = i as usize;
            if i < SLOTS && i != bill.output && bill.take[i] > 0 {
                writes.push((i as u32, item.shrink(u32::from(bill.take[i]))));
            }
        }
        commit(host, p, writes)?;
        return Some(bill.output as u8);
    };
    let item = selected()?;
    let old = levels(item);
    if stage == 0
        || item.item().id(host) != model.id
        || !rules::legal(stage, pole, next)
        || !rules::legal(STAGES.len() - 1, pole, old)
        || old == next
    {
        return None;
    }
    let changed = fitted(item.clone(), next)?;
    let mut writes = vec![(slot, Some(changed))];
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
    commit(host, p, writes)?;
    for stack in returns {
        give(host, p, stack)
    }
    if next.iter().zip(old).any(|(&new, old)| new > old) {
        crate::achievements::earn(host, p, "angler:workbench")
    }
    if rules::full(next) {
        crate::achievements::earn(host, p, "angler:full_rod")
    }
    Some(order.slot)
}

fn commit(
    host: &mut dyn ServerHost,
    p: PlayerRef,
    writes: Vec<(u32, Option<ItemStack>)>,
) -> Option<()> {
    host.transaction(|host, _| {
        for (i, stack) in writes {
            p.set_inventory_slot(host, i, stack).map_err(|_| ())?
        }
        Ok::<_, ()>(())
    })
    .ok()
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
