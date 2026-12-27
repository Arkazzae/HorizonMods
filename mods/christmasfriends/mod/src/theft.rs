//! What a thieving monkey carries: one trifle out of somebody's pockets. It is saved with the monkey until a fruit or a
//! blow brings it back.

use crate::{MOD_ID, rng::Rng};
use mod_api::{
    AttachmentType, EntityRef, Holder, ITEM_STACKS, ItemRarity, ItemResource, ItemStack, LevelRef,
    PlayerRef, ServerHost, StackList, Text,
};

use crate::mob_models;

static LOOT: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "stolen",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: false,
    sync: false,
};

pub fn has(host: &mut dyn ServerHost, monkey: u32) -> bool {
    LOOT.get_existing(host, Holder::Entity(monkey))
        .ok()
        .flatten()
        .is_some_and(|loot| !loot.is_empty())
}

/// The bauble in its hand is there as long as the loot is.
fn show(host: &mut dyn ServerHost, monkey: EntityRef, loot: bool) {
    let _ = mob_models::look(host, monkey, |look| {
        look.wears = loot.then(|| vec!["loot".to_owned()])
    });
}

/// Takes one thing out of a random pocket. Nothing rare and nothing that doesn't stack: those are tools and keepsakes.
pub fn steal(host: &mut dyn ServerHost, monkey: EntityRef, from: PlayerRef, rng: &mut Rng) -> bool {
    let trifles: Vec<_> = from
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .filter(|(slot, stack)| {
            *slot < 36
                && host.max_stack_size(stack.item()).is_some_and(|s| s >= 16)
                && stack.count() > 1
        })
        .filter(|(_, stack)| ItemResource::of(stack).rarity(host) == ItemRarity::Common)
        .collect();
    if trifles.is_empty() {
        return false;
    }
    let (slot, stack) = trifles[rng.below(trifles.len())].clone();
    let name = host.hover_name_text(&stack);
    let holder = Holder::Entity(monkey.id());
    // First into its hand: better twice for a moment than gone.
    if LOOT
        .set(host, holder, vec![Some((ItemResource::of(&stack), 1))])
        .is_err()
    {
        return false;
    }
    if from
        .set_inventory_slot(host, slot, stack.shrink(1))
        .is_err()
    {
        let _ = LOOT.set(host, holder, Vec::new());
        return false;
    }
    if let Some(mob) = host.mob(monkey) {
        mob.set_persistence_required(host);
    }
    show(host, monkey, true);
    if let Ok(name) = name {
        let _ = from.action_bar(
            host,
            Text::translate(format!("message.{MOD_ID}.mob_steals"), vec![name]),
        );
    }
    true
}

/// Its loot, out of its hand.
pub fn empty(host: &mut dyn ServerHost, monkey: u32) -> Vec<ItemStack> {
    let holder = Holder::Entity(monkey);
    let Ok(Some(loot)) = LOOT.get_existing(host, holder) else {
        return Vec::new();
    };
    let stacks = loot
        .into_iter()
        .flatten()
        .filter_map(|(item, count)| item.to_stack(count))
        .collect();
    // Better to keep it than to have it twice.
    if LOOT.set(host, holder, Vec::new()).is_ok() {
        stacks
    } else {
        Vec::new()
    }
}

/// Throws what it has to whoever paid with a fruit.
pub fn give_back(host: &mut dyn ServerHost, level: LevelRef, monkey: EntityRef, to: PlayerRef) {
    let (Some(at), Some(there)) = (monkey.position(host), to.entity().position(host)) else {
        return;
    };
    for stack in empty(host, monkey.id()) {
        let throw = [(there[0] - at[0]) * 0.06, 0.25, (there[2] - at[2]) * 0.06];
        let _ = level.spawn_item_with_motion(host, at[0], at[1] + 0.8, at[2], stack, throw, 10);
    }
    show(host, monkey, false);
}
