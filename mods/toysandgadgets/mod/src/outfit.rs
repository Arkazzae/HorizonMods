//! Only the shape of the gear is public. Stacks stay in their owner's slot.
use crate::{MOD_ID, back_slot, gear_models::Part, lock};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

static BACK: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "back",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: true,
    sync: false,
};

struct Solo;

pub fn register(r: &mut dyn Registrar, cx: &RegistrationContext) {
    if cx.mods().get("trailbound").is_some() || cx.mods().get("wardrobe").is_some() {
        return;
    }
    let slot = Arc::new(Solo);
    r.place_provider(back_slot::SOLO, slot.clone());
    r.inventory_slot(
        back_slot::SOLO,
        InventorySlotDefinition::new(slot)
            .with_position([77, 44])
            .with_empty_sprite("toysandgadgets:slot/glider"),
    )
    .expect("register glider slot");
}

fn storage(h: &mut dyn ServerHost, key: u64) -> Option<AttachedItems> {
    let owner = h.entity(key.try_into().ok()?)?;
    let uuid = owner.uuid(h)?;
    if h.player(uuid)?.entity() != owner {
        return None;
    }
    AttachedItems::new(&BACK, Holder::Player(uuid), 1, 1, |_| true)
}

impl InventorySlot for Solo {
    fn place(&self, _: &mut dyn ServerHost, p: PlayerRef) -> Option<ModPlace> {
        Some(ModPlace::new(back_slot::SOLO, p.entity().id().into()))
    }
    fn may_place(&self, h: &dyn Host, _: PlayerRef, stack: &ItemStack) -> bool {
        back_slot::glider(h, stack)
    }
}

impl PlaceProvider for Solo {
    fn stack(&self, h: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        storage(h, key)?.resource(h, 0)?.to_stack(1)
    }
    fn insert(
        &self,
        h: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        item: &ItemResource,
        amount: u32,
    ) -> u32 {
        if amount == 0 || !item.to_stack(1).is_some_and(|s| back_slot::glider(h, &s)) {
            return 0;
        }
        storage(h, key).map_or(0, |s| s.insert(h, tx, 0, item, 1))
    }
    fn extract(
        &self,
        h: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        item: &ItemResource,
        amount: u32,
    ) -> u32 {
        storage(h, key).map_or(0, |s| s.extract(h, tx, 0, item, amount))
    }
}

// A world may gain a pack or wardrobe provider after a player wore a solo glider.
// Leave the original intact if neither the back nor any inventory slot is free.
pub fn migrate(h: &mut dyn ServerHost, p: PlayerRef) {
    if !h.is_loaded("trailbound") && !h.is_loaded("wardrobe") {
        return;
    }
    let Some(solo) = storage(h, p.entity().id().into()) else {
        return;
    };
    let Some(item) = solo.resource(h, 0) else {
        return;
    };
    let back = back_slot::place(h, p);
    let _ = h.transaction(|h, tx| {
        if solo.extract(h, tx, 0, &item, 1) != 1 {
            return Err(());
        }
        if back.stack(h).is_none() && back.insert(h, tx, &item, 1) == 1 {
            return Ok(());
        }
        for slot in 0..36 {
            let at = ItemPlace::Strict(Box::new(ItemPlace::PlayerSlot {
                player: p.uuid(),
                slot,
            }));
            if at.stack(h).is_none() && at.insert(h, tx, &item, 1) == 1 {
                return Ok(());
            }
        }
        Err(())
    });
}

// Never reconstruct a pack from its identifier. Move the entire resource,
// including any name and contents, into the vacated hand in the same commit.
pub fn equip(h: &mut dyn ServerHost, p: PlayerRef) {
    let hand = ItemPlace::PlayerHand {
        player: p.uuid(),
        hand: Hand::Main,
    };
    let Some(held) = hand.stack(h).filter(|s| back_slot::glider(h, s)) else {
        return;
    };
    let back = back_slot::place(h, p);
    let new = ItemResource::of(&held);
    let old = back.stack(h).as_ref().map(ItemResource::of);
    let _ = h.transaction(|h, tx| {
        if hand.extract(h, tx, &new, 1) != 1 {
            return Err(());
        }
        if let Some(old) = old
            && (back.extract(h, tx, &old, 1) != 1 || hand.insert(h, tx, &old, 1) != 1)
        {
            return Err(());
        }
        (back.insert(h, tx, &new, 1) == 1).then_some(()).ok_or(())
    });
}

pub fn worn(h: &mut dyn ServerHost, p: PlayerRef) -> bool {
    back_slot::place(h, p)
        .stack(h)
        .is_some_and(|s| back_slot::glider(h, &s))
}

const GLIDER: u8 = 1;
const SKATES: u8 = 2;
const SLIME: u8 = 4;
static LOOK: AttachmentType<u8> = AttachmentType {
    namespace: MOD_ID,
    name: "gear",
    default: || 0,
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |n| Ok(Compound::from([("gear".into(), Tag::Byte(*n as i8))])),
        decode: |data| match data.get(&"gear".into()) {
            Some(Tag::Byte(n @ 0..=5)) => Ok(*n as u8),
            _ => Err(AttachmentError::Decode),
        },
    }),
};

pub fn shoes(h: &dyn Host, who: EntityRef) -> Option<Part> {
    let feet = LivingRef::new(who).equipment(h, EquipmentSlot::Feet)?;
    match feet.item().id(h).to_string().as_str() {
        "toysandgadgets:slime_boots" => Some(Part::SlimeBoot),
        "toysandgadgets:ice_skates" => Some(Part::Skate),
        _ => None,
    }
}

fn feet(h: &dyn Host, who: EntityRef) -> u8 {
    match shoes(h, who) {
        Some(Part::SlimeBoot) => SLIME,
        Some(Part::Skate) => SKATES,
        _ => 0,
    }
}

pub fn refresh(h: &mut dyn ServerHost, p: PlayerRef) -> (bool, bool) {
    let holder = Holder::Player(p.uuid());
    let back = worn(h, p);
    let feet = feet(h, p.entity());
    let look = feet | u8::from(back);
    if LOOK
        .get_existing(h, holder)
        .ok()
        .flatten()
        .unwrap_or_default()
        != look
    {
        if look == 0 {
            let _ = LOOK.remove(h, holder);
        } else {
            let _ = LOOK.set(h, holder, look);
        }
    }
    (back, feet == SKATES)
}

static SEEN: LazyLock<Mutex<HashMap<u32, u8>>> = LazyLock::new(Default::default);
pub fn reset() {
    lock(&SEEN).clear()
}

pub fn client(h: &dyn ClientHost) {
    let Ok(rows) = h.query(&LOOK) else { return };
    let mut next = HashMap::new();
    for row in rows.iter().flatten() {
        if let AttachmentHolder::Player(p) = row.holder
            && p.is_spectator(h) != Some(true)
        {
            next.insert(p.entity().id(), *row.value);
        }
    }
    if let Some(p) = h.local_player() {
        let id = p.entity().id();
        let local = feet(h, p.entity());
        if local != 0 {
            let back = next.get(&id).copied().unwrap_or_default() & GLIDER;
            next.insert(id, back | local);
        }
    }
    *lock(&SEEN) = next;
}

pub fn glider(id: u32) -> bool {
    lock(&SEEN).get(&id).is_some_and(|v| v & GLIDER != 0)
}
pub fn boots(id: u32) -> Option<Part> {
    match lock(&SEEN).get(&id).copied().unwrap_or_default() & (SLIME | SKATES) {
        SLIME => Some(Part::SlimeBoot),
        SKATES => Some(Part::Skate),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{
        prelude::{ItemsHost, PlayersHost},
        testing::{FakeHost, with_mods},
    };

    #[test]
    fn tracked_boot_shapes_are_independent_of_the_back_and_clear_on_removal() {
        let codec = LOOK.codec.as_ref().unwrap();
        for (bits, expected) in [
            (SLIME, Some(Part::SlimeBoot)),
            (SKATES, Some(Part::Skate)),
            (0, None),
        ] {
            let data = (codec.encode)(&(GLIDER | bits)).unwrap();
            let wire = (codec.decode)(&data).unwrap();
            lock(&SEEN).insert(99, wire);
            assert!(glider(99));
            assert_eq!(boots(99), expected);
        }
        reset();
        assert!(!glider(99));
        assert_eq!(boots(99), None);
    }
    #[test]
    fn solo_slot_equips_and_swaps_the_original_stack_even_with_full_inventory() {
        struct Gliders;
        #[mod_api::__subscriptions]
        impl Hooks for Gliders {
            fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
                register(r, cx)
            }
        }
        let mods = || vec![ModEntry::new(MOD_ID, Box::new(Gliders))];
        with_mods(mods().into(), || {
            mod_api::__private::part_tests::install_parts_fixture(&mods()).unwrap();
            let mut h = FakeHost::new();
            h.registries.loaded(MOD_ID);
            let id = Identifier::parse(back_slot::GLIDER).unwrap();
            let other = Identifier::parse("minecraft:feather").unwrap();
            h.registries
                .resolve_items([id.clone(), other.clone()])
                .unwrap();
            h.join(7, 37);
            let p = h.player(7).unwrap();
            let wing = ItemStack::of(h.item_key(&id).unwrap());
            let filler = ItemStack::of(h.item_key(&other).unwrap());
            assert!(Solo.may_place(&h, p, &wing));
            assert!(!Solo.may_place(&h, p, &filler));
            let mut named = wing.clone();
            named
                .set_components(Compound::from([(
                    "minecraft:custom_name".into(),
                    Tag::String("Swallow".into()),
                )]))
                .unwrap();
            let slots = &mut h.players.get_mut(7).unwrap().slots;
            slots.extend((1..36).map(|i| (i, filler.clone())));
            slots.insert(0, named.clone());
            let back = back_slot::place(&h, p);
            equip(&mut h, p);
            assert!(worn(&mut h, p));
            assert_eq!(back.stack(&mut h), Some(named.clone()));
            assert!(!h.players.get(7).unwrap().slots.contains_key(&0));
            h.players.get_mut(7).unwrap().slots.insert(0, wing.clone());
            equip(&mut h, p);
            assert_eq!(back.stack(&mut h), Some(wing.clone()));
            assert!(back_slot::extract(&mut h, p, [0.; 3], true).is_none());
            assert_eq!(
                back_slot::extract(&mut h, p, [0.; 3], false).unwrap().stack,
                wing
            );
            assert!(back_slot::extract(&mut h, p, [0.; 3], false).is_none());
            assert_eq!(h.players.get(7).unwrap().slots[&0], named);
            assert!(h.players.get(7).unwrap().given.is_empty());
        });
    }
}
