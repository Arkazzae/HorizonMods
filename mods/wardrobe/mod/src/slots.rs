//! The server owns the seven clothing places. The keys are live entity IDs,
//! while persistence follows the player's UUID across sessions and respawns.
use crate::{MOD_ID, model};
use mod_api::*;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Slot {
    Hat,
    Scarf,
    Sweater,
    Pants,
    Boots,
    Mittens,
    Ornament,
}

pub const COUNT: usize = 7;

impl Slot {
    // Indices in the saved stack list. Never reorder.
    pub const ALL: [Slot; COUNT] = [
        Self::Hat,
        Self::Scarf,
        Self::Sweater,
        Self::Pants,
        Self::Boots,
        Self::Mittens,
        Self::Ornament,
    ];
    pub fn provider(self) -> &'static str {
        [
            "wardrobe:hat",
            "wardrobe:scarf",
            "wardrobe:sweater",
            "wardrobe:pants",
            "wardrobe:boots",
            "wardrobe:mittens",
            "wardrobe:ornament",
        ][self as usize]
    }
    pub fn name(self) -> &'static str {
        self.provider().split_once(':').unwrap().1
    }
    fn survival(self, trailbound: bool) -> [i16; 2] {
        let chest = if trailbound { [152, 8] } else { [77, 44] };
        [
            [77, 8],
            [77, 26],
            chest,
            [134, 44],
            [134, 62],
            [152, 62],
            [134, 8],
        ][self as usize]
    }
    pub fn creative(self) -> [i16; 2] {
        [
            [127, 6],
            [145, 6],
            [163, 6],
            [127, 33],
            [145, 33],
            [163, 33],
            [17, 20],
        ][self as usize]
    }
    fn accepts(self, host: &dyn Host, stack: &ItemStack) -> bool {
        stack.count() == 1 && identify(host, stack) == Some(self)
    }
}

pub fn identify(host: &dyn Host, stack: &ItemStack) -> Option<Slot> {
    Some(model::find(&stack.item().id(host).to_string())?.slot)
}

pub fn register(r: &mut dyn Registrar, trailbound: bool) {
    for slot in Slot::ALL {
        let behavior = Arc::new(slot);
        r.place_provider(slot.provider(), behavior.clone());
        r.inventory_slot(
            slot.provider(),
            InventorySlotDefinition::new(behavior)
                .with_position(slot.survival(trailbound))
                .with_empty_sprite(format!("wardrobe:slot/{}", slot.name())),
        )
        .expect("register Wardrobe slot");
    }
}

pub static WORN: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "clothes",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: true,
    sync: false,
};

fn storage(player: PlayerRef) -> AttachedItems {
    AttachedItems::new(&WORN, Holder::Player(player.uuid()), COUNT, 1, |_| true).unwrap()
}

fn resolve(host: &mut dyn ServerHost, key: u64) -> Option<AttachedItems> {
    let entity = host.entity(u32::try_from(key).ok()?)?;
    let uuid = entity.uuid(host)?;
    let player = host.player(uuid)?;
    (player.entity() == entity).then(|| storage(player))
}

impl InventorySlot for Slot {
    fn place(&self, _: &mut dyn ServerHost, p: PlayerRef) -> Option<ModPlace> {
        Some(ModPlace::new(self.provider(), p.entity().id().into()))
    }
    fn may_place(&self, host: &dyn Host, _: PlayerRef, stack: &ItemStack) -> bool {
        self.accepts(host, stack)
    }
}

impl PlaceProvider for Slot {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        resolve(host, key)?
            .resource(host, *self as usize)?
            .to_stack(1)
    }
    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        what: &ItemResource,
        amount: u32,
    ) -> u32 {
        if amount == 0 || !what.to_stack(1).is_some_and(|s| self.accepts(host, &s)) {
            return 0;
        }
        resolve(host, key).map_or(0, |s| s.insert(host, tx, *self as usize, what, 1))
    }
    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        what: &ItemResource,
        amount: u32,
    ) -> u32 {
        resolve(host, key).map_or(0, |s| s.extract(host, tx, *self as usize, what, amount))
    }
}

// One transaction for both ends of a swap. Re-read the hand after item use
// so a hotbar change cannot turn a queued click into a free item.
pub fn equip(host: &mut dyn ServerHost, p: PlayerRef, hand: Hand) {
    let place = ItemPlace::PlayerHand {
        player: p.uuid(),
        hand,
    };
    let Some(held) = place.stack(host) else {
        return;
    };
    let Some(slot) = identify(host, &held) else {
        return;
    };
    if held.count() != 1 {
        return;
    }
    let new = ItemResource::of(&held);
    let list = storage(p);
    let index = slot as usize;
    let _ = host.transaction(|h, tx| {
        let old = list.resource(h, index);
        if place.extract(h, tx, &new, 1) != 1 {
            return Err(());
        }
        if let Some(old) = old
            && (list.extract(h, tx, index, &old, 1) != 1 || place.insert(h, tx, &old, 1) != 1)
        {
            return Err(());
        }
        if list.insert(h, tx, index, &new, 1) != 1 {
            return Err(());
        }
        Ok(())
    });
}

// A Creative cursor is client-only. Only a verified Creative player may copy
// a catalog entry here. Never deserialize a client-supplied stack.
pub fn creative(host: &mut dyn ServerHost, p: PlayerRef, slot: Slot, desired: Option<&str>) {
    if p.is_creative(host) != Some(true) {
        return;
    }
    let new = if let Some(id) = desired {
        if model::find(id).is_none_or(|g| g.slot != slot) {
            return;
        }
        let Some(item) = Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else {
            return;
        };
        Some(ItemResource::of(&ItemStack::of(item)))
    } else {
        None
    };
    let list = storage(p);
    let index = slot as usize;
    let _ = host.transaction(|h, tx| {
        if let Some(old) = list.resource(h, index) {
            if list.extract(h, tx, index, &old, 1) != 1 {
                return Err(());
            }
            p.give_stack(h, old.to_stack(1).ok_or(())?)
                .map_err(|_| ())?;
        }
        if let Some(new) = new
            && list.insert(h, tx, index, &new, 1) != 1
        {
            return Err(());
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slots_fit_around_inventory_and_pack() {
        for (creative, pack) in [(false, false), (false, true), (true, false)] {
            let mut occupied = if creative {
                vec![
                    [53, 5, 71, 23],
                    [53, 32, 71, 50],
                    [107, 5, 125, 23],
                    [107, 32, 125, 50],
                    [34, 19, 52, 37],
                    [73, 6, 105, 49],
                    [8, 53, 171, 130],
                    [172, 111, 190, 129],
                ]
            } else {
                vec![
                    [7, 7, 25, 79],
                    [76, 61, 94, 79],
                    [153, 27, 171, 45],
                    [97, 17, 133, 53],
                    [104, 61, 124, 79],
                    [135, 29, 151, 42],
                    [26, 8, 75, 78],
                    [7, 83, 169, 160],
                ]
            };
            if pack {
                occupied.push([76, 43, 94, 61]);
            }
            for (i, s) in Slot::ALL.into_iter().enumerate() {
                assert_eq!(i, s as usize);
                let [x, y] = if creative {
                    s.creative()
                } else {
                    s.survival(pack)
                };
                let [w, h] = if creative { [195, 136] } else { [176, 166] };
                assert!(x >= 5 && y >= 5 && x + 17 <= w - 4 && y + 17 <= h - 4);
                for &[l, t, r, b] in &occupied {
                    assert!(
                        x + 17 <= l || y + 17 <= t || x > r || y > b,
                        "{s:?} {x} {y}"
                    );
                }
                occupied.push([x - 1, y - 1, x + 17, y + 17])
            }
        }
    }
}
