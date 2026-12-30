//! One physical back slot. Older worlds keep their original pack and wardrobe attachments.
use mod_api::*;

pub const PACK: &str = "trailbound:worn_pack";
pub const ACCESSORY: &str = "wardrobe:back";
pub const SOLO: &str = "toysandgadgets:back";
pub const GLIDER: &str = "toysandgadgets:glider";

pub fn place(h: &dyn Host, p: PlayerRef) -> ItemPlace {
    let provider = if h.is_loaded("trailbound") {
        PACK
    } else if h.is_loaded("wardrobe") {
        ACCESSORY
    } else {
        SOLO
    };
    ItemPlace::Mod {
        provider,
        key: p.entity().id().into(),
    }
}

pub fn glider(h: &dyn Host, stack: &ItemStack) -> bool {
    h.is_loaded("toysandgadgets")
        && stack.count() == 1
        && stack.item().id(h).to_string() == GLIDER
        && !stack.components().is_some_and(|patch| {
            ["minecraft:container", "minecraft:bundle_contents"]
                .iter()
                .any(|id| patch.as_nbt().contains_key(&(*id).into()))
        })
}

// Lifeline also calls this before collecting drops, even for an otherwise empty
// inventory. The first hook to extract the item owns it, regardless of load order.
// Keep the original attachment on death if extraction fails or keepInventory is on.
pub fn drop_equipped(h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) {
    let Some(who) = e.player.filter(|_| e.kind == "minecraft:player") else {
        return;
    };
    let Some(p) = h.player(who).filter(|p| p.entity().id() == e.entity) else {
        return;
    };
    let Some(at) = p.entity().position(h) else {
        return;
    };
    let Ok(GameRuleValue::Bool(keep)) = h.game_rule("minecraft:keep_inventory") else {
        return;
    };
    if let Some(drop) = extract(h, p, at, keep) {
        e.drops.push(drop);
    }
}

pub(crate) fn extract(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    at: [f64; 3],
    keep: bool,
) -> Option<ItemDrop> {
    if keep {
        return None;
    }
    let back = place(h, p);
    let stack = back.stack(h)?;
    let id = stack.item().id(h);
    // Cosmetics retain Wardrobe's original persistence policy.
    if !id.starts_with("trailbound:") && id.to_string() != GLIDER {
        return None;
    }
    let item = ItemResource::of(&stack);
    let drop = ItemDrop::new(stack, at, [0.; 3], 10);
    h.transaction(|h, tx| {
        if back.extract(h, tx, &item, 1) != 1 {
            return Err(());
        }
        Ok(drop)
    })
    .ok()
}
