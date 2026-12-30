//! The server owns the equipment. The keys are live entity IDs,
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
    pub fn equipped(self) -> Place {
        match self {
            Self::Hat => Place::Head,
            Self::Ornament => Place::Back,
            _ => Place::Outfit,
        }
    }
}

// Reuse the old hat, torso and accessory indices so saved items never change owners.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Place {
    Head = Slot::Hat as u8,
    Outfit = Slot::Sweater as u8,
    Back = Slot::Ornament as u8,
}

const PACK: &str = crate::back_slot::PACK;

impl Place {
    pub const ALL: [Self; 3] = [Self::Head, Self::Outfit, Self::Back];
    pub fn provider(self) -> &'static str {
        match self {
            Self::Head => "wardrobe:hat",
            Self::Outfit => "wardrobe:outfit",
            Self::Back => crate::back_slot::ACCESSORY,
        }
    }
    pub fn sprite(self) -> &'static str {
        Slot::ALL[self as usize]
            .provider()
            .split_once(':')
            .unwrap()
            .1
    }
    fn survival(self) -> [i16; 2] {
        match self {
            Self::Head => [77, 8],
            Self::Outfit => [77, 26],
            Self::Back => [77, 44],
        }
    }
    pub fn creative(self) -> [i16; 2] {
        match self {
            Self::Head => [127, 6],
            Self::Outfit => [145, 6],
            Self::Back => [163, 6],
        }
    }
    pub fn at(self, host: &dyn Host, p: PlayerRef) -> ItemPlace {
        let provider = if self == Self::Back && host.is_loaded("trailbound") {
            PACK
        } else {
            self.provider()
        };
        ItemPlace::Mod {
            provider,
            key: p.entity().id().into(),
        }
    }
    fn accepts(self, host: &dyn Host, stack: &ItemStack) -> bool {
        (stack.count() == 1 && identify(host, stack) == Some(self))
            || (self == Self::Back && crate::back_slot::glider(host, stack))
    }
}

pub fn identify(host: &dyn Host, stack: &ItemStack) -> Option<Place> {
    Some(
        model::find(&stack.item().id(host).to_string())?
            .slot
            .equipped(),
    )
}

pub fn register(r: &mut dyn Registrar, trailbound: bool) {
    for part in Slot::ALL.into_iter().skip(1) {
        r.place_provider(part.provider(), Arc::new(Layer(part)));
    }
    for slot in Place::ALL {
        if trailbound && slot == Place::Back {
            continue;
        }
        let behavior = Arc::new(slot);
        r.place_provider(slot.provider(), behavior.clone());
        r.inventory_slot(
            slot.provider(),
            InventorySlotDefinition::new(behavior)
                .with_position(slot.survival())
                .with_empty_sprite(format!("wardrobe:slot/{}", slot.sprite())),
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

impl InventorySlot for Place {
    fn place(&self, _: &mut dyn ServerHost, p: PlayerRef) -> Option<ModPlace> {
        Some(ModPlace::new(self.provider(), p.entity().id().into()))
    }
    fn may_place(&self, host: &dyn Host, _: PlayerRef, stack: &ItemStack) -> bool {
        self.accepts(host, stack)
    }
}

impl PlaceProvider for Place {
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

// Older consumers ask about individual parts. These views are read-only: taking a
// pair of boots from an outfit must never produce a second physical item.
struct Layer(Slot);
impl PlaceProvider for Layer {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        let body = resolve(host, key)?.resource(host, Place::Outfit as usize);
        if let Some(item) = body {
            let garment = model::find(&item.item().id(host).to_string())?;
            if let Some(id) = garment.layer(self.0) {
                if garment.layers.is_empty() {
                    return item.to_stack(1);
                }
                return Some(ItemStack::of(host.item_key(&Identifier::parse(id).ok()?)?));
            }
        }
        if self.0 != Slot::Ornament {
            return None;
        }
        let provider = if host.is_loaded("trailbound") {
            PACK
        } else {
            Place::Back.provider()
        };
        let accessory = ItemPlace::Mod { provider, key }.stack(host)?;
        (identify(host, &accessory) == Some(Place::Back)).then_some(accessory)
    }
    fn insert(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: u64,
        _: &ItemResource,
        _: u32,
    ) -> u32 {
        0
    }
    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: u64,
        _: &ItemResource,
        _: u32,
    ) -> u32 {
        0
    }
}

// A full inventory leaves an unmatched legacy piece in its original attachment.
// Never drop gear, strip custom components or replace a Trailbound pack on login.
fn return_to_inventory(
    h: &mut dyn ServerHost,
    tx: &Transaction,
    p: PlayerRef,
    what: &ItemResource,
) -> Result<(), ()> {
    for slot in 0..36 {
        let at = ItemPlace::Strict(Box::new(ItemPlace::PlayerSlot {
            player: p.uuid(),
            slot,
        }));
        if at.stack(h).is_none() && at.insert(h, tx, what, 1) == 1 {
            return Ok(());
        }
    }
    Err(())
}

fn matching_set(ids: &[Option<&str>; COUNT]) -> Option<&'static model::Garment> {
    model::all().iter().find(|g| {
        !g.layers.is_empty()
            && g.layers
                .iter()
                .all(|id| model::find(id).is_some_and(|part| ids[part.slot as usize] == Some(*id)))
    })
}

pub fn migrate(host: &mut dyn ServerHost, p: PlayerRef) {
    let list = storage(p);
    let ids = Slot::ALL.map(|s| {
        let item = list.resource(host, s as usize)?;
        if !item.matches(&ItemStack::of(item.item())) {
            return None;
        }
        Some(model::find(&item.item().id(host).to_string())?.id)
    });
    if let Some(set) = matching_set(&ids)
        && let Some(key) = Identifier::parse(set.id)
            .ok()
            .and_then(|id| host.item_key(&id))
    {
        let _ = host.transaction(|h, tx| {
            for id in set.layers {
                let index = model::find(id).ok_or(())?.slot as usize;
                let old = list.resource(h, index).ok_or(())?;
                if list.extract(h, tx, index, &old, 1) != 1 {
                    return Err(());
                }
            }
            let new = ItemResource::of(&ItemStack::of(key));
            (list.insert(h, tx, Place::Outfit as usize, &new, 1) == 1)
                .then_some(())
                .ok_or(())
        });
    }
    for part in Slot::ALL {
        let index = part as usize;
        let dest = part.equipped();
        if index == dest as usize && !(dest == Place::Back && host.is_loaded("trailbound")) {
            continue;
        }
        let Some(old) = list.resource(host, index) else {
            continue;
        };
        let target = dest.at(host, p);
        let _ = host.transaction(|h, tx| {
            if list.extract(h, tx, index, &old, 1) != 1 {
                return Err(());
            }
            if target.stack(h).is_none() && target.insert(h, tx, &old, 1) == 1 {
                return Ok(());
            }
            return_to_inventory(h, tx, p, &old)
        });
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
    let target = slot.at(host, p);
    let old = target.stack(host).as_ref().map(ItemResource::of);
    let _ = host.transaction(|h, tx| {
        if place.extract(h, tx, &new, 1) != 1 {
            return Err(());
        }
        if let Some(old) = old
            && (target.extract(h, tx, &old, 1) != 1 || place.insert(h, tx, &old, 1) != 1)
        {
            return Err(());
        }
        if target.insert(h, tx, &new, 1) != 1 {
            return Err(());
        }
        Ok(())
    });
}

// A Creative cursor is client-only. Only a verified Creative player may copy
// a catalog entry here. Never deserialize a client-supplied stack.
pub fn creative(host: &mut dyn ServerHost, p: PlayerRef, slot: Place, desired: Option<&str>) {
    if p.is_creative(host) != Some(true) {
        return;
    }
    let new = if let Some(id) = desired {
        if id == crate::back_slot::GLIDER {
            if slot != Place::Back || !host.is_loaded("toysandgadgets") {
                return;
            }
        } else if model::find(id).is_none_or(|g| g.slot.equipped() != slot) {
            return;
        }
        let Some(item) = Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else {
            return;
        };
        Some(ItemResource::of(&ItemStack::of(item)))
    } else {
        None
    };
    let target = slot.at(host, p);
    let old = target.stack(host);
    // Creative cannot replace a backpack and its contents with a copied item.
    if old.as_ref().is_some_and(|stack| !slot.accepts(host, stack)) {
        return;
    }
    let _ = host.transaction(|h, tx| {
        if let Some(old) = old.as_ref().map(ItemResource::of) {
            if target.extract(h, tx, &old, 1) != 1 {
                return Err(());
            }
            return_to_inventory(h, tx, p, &old)?;
        }
        if let Some(new) = new
            && target.insert(h, tx, &new, 1) != 1
        {
            return Err(());
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{
        prelude::{ItemsHost, PlayersHost},
        testing::{FakeHost, with_mods},
    };

    fn in_wardrobe(test: impl FnOnce(&mut FakeHost, PlayerRef)) {
        let mods = || vec![ModEntry::new(MOD_ID, Box::new(crate::Wardrobe))];
        with_mods(mods().into(), || {
            mod_api::__private::part_tests::install_parts_fixture(&mods()).unwrap();
            let mut h = FakeHost::new();
            h.registries.loaded(MOD_ID);
            h.registries
                .resolve_items(model::all().iter().map(|g| g.id)
                    .chain([crate::back_slot::GLIDER]).map(|id| Identifier::parse(id).unwrap()))
                .unwrap();
            h.join(7, 37);
            let player = h.player(7).unwrap();
            test(&mut h, player);
        });
    }

    fn stack(h: &FakeHost, id: &str) -> ItemStack {
        ItemStack::of(h.item_key(&Identifier::parse(id).unwrap()).unwrap())
    }

    fn dress(h: &mut FakeHost, p: PlayerRef, hat: &str, body: &str) {
        let mut clothes = vec![None; COUNT];
        for (place, id) in [(Place::Head, hat), (Place::Outfit, body)] {
            clothes[place as usize] = Some((ItemResource::of(&stack(h, id)), 1));
        }
        WORN.set(&mut h.attachments, Holder::Player(p.uuid()), clothes).unwrap();
    }

    #[test]
    fn only_the_back_accepts_the_glider_and_cosmetics_stay_after_death() {
        use crate::back_slot::{GLIDER, extract, place};
        in_wardrobe(|h, p| {
            let wing = stack(h, GLIDER);
            assert!(!Place::Back.accepts(h, &wing));
            h.registries.loaded("toysandgadgets");
            assert!(Place::Back.accepts(h, &wing));
            assert!(!Place::Outfit.accepts(h, &wing));
            assert!(!Place::Head.accepts(h, &wing));
            h.players.get_mut(p.uuid()).unwrap().creative = true;
            creative(h, p, Place::Back, Some(GLIDER));
            assert_eq!(place(h, p).stack(h), Some(wing.clone()));
            assert!(extract(h, p, [0.; 3], true).is_none());
            assert_eq!(extract(h, p, [0.; 3], false).unwrap().stack, wing);
            assert!(extract(h, p, [0.; 3], false).is_none());
            creative(h, p, Place::Back, Some("wardrobe:life_ring"));
            assert!(extract(h, p, [0.; 3], false).is_none());
            assert_eq!(place(h, p).stack(h), Some(stack(h, "wardrobe:life_ring")));
        });
    }

    #[test]
    fn angler_reads_the_belt_inside_the_outfit_without_a_separate_accessory() {
        in_wardrobe(|h, p| {
            h.registries.loaded("trailbound");
            dress(h, p, "wardrobe:fisher_hat", "wardrobe:fisher_outfit");
            assert!(crate::wardrobe::fisher(h, p));
            let belt = ItemPlace::Mod { provider: "wardrobe:ornament", key: p.entity().id().into() };
            let expected = stack(h, "wardrobe:fisher_ornament");
            assert_eq!(belt.stack(h), Some(expected.clone()));
            let server: &mut dyn ServerHost = h;
            server.transaction(|host, tx| {
                assert_eq!(belt.extract(host, tx, &ItemResource::of(&expected), 1), 0);
                Ok::<_, ()>(())
            }).unwrap();
            assert!(crate::wardrobe::fisher(h, p));
            dress(h, p, "wardrobe:miner_hat", "wardrobe:fisher_outfit");
            assert!(!crate::wardrobe::fisher(h, p));
            dress(h, p, "wardrobe:fisher_hat", "wardrobe:fisher_sweater");
            assert!(!crate::wardrobe::fisher(h, p));
        });
    }

    #[test]
    fn sloths_recognise_every_hood_and_coat_combination_without_the_baby() {
        in_wardrobe(|h, p| {
            for hood in ["", "_rose", "_honey"] {
                let hat = format!("wardrobe:sloth_hat{hood}");
                for coat in ["", "_rose", "_honey"] {
                    dress(h, p, &hat, &format!("wardrobe:sloth_outfit{coat}"));
                    assert!(crate::wardrobe::sloth(h, p), "{hat} with coat {coat}");
                    assert!(!crate::wardrobe::fisher(h, p));
                }
            }
            dress(h, p, "wardrobe:sloth_hat", "wardrobe:sloth_sweater_rose");
            assert!(!crate::wardrobe::sloth(h, p));
            dress(h, p, "wardrobe:fisher_hat", "wardrobe:sloth_outfit");
            assert!(!crate::wardrobe::sloth(h, p));
        });
    }

    #[test]
    fn mixed_clothes_wait_for_free_space_and_return_only_once() {
        in_wardrobe(|h, p| {
            let mut old = [
                "wardrobe:fisher_hat",
                "wardrobe:striped_scarf",
                "wardrobe:miner_sweater",
                "wardrobe:elf_pants",
                "wardrobe:gardener_boots",
                "wardrobe:larva_mittens",
                "wardrobe:end_wings",
            ].map(|id| Some((ItemResource::of(&stack(h, id)), 1)));
            let mut boots = stack(h, "wardrobe:gardener_boots");
            boots.set_components(Compound::from([(
                "minecraft:custom_name".into(), Tag::String("Lucky boots".into()),
            )])).unwrap();
            old[Slot::Boots as usize] = Some((ItemResource::of(&boots), 1));
            let holder = Holder::Player(p.uuid());
            WORN.set(&mut h.attachments, holder, old.to_vec()).unwrap();
            let filler = stack(h, "wardrobe:earmuffs");
            let player = h.players.get_mut(p.uuid()).unwrap();
            player.slots.extend((0..36).map(|i| (i, filler.clone())));

            migrate(h, p);
            assert_eq!(WORN.get_existing(&mut h.attachments, holder).unwrap().unwrap(), old);
            // Free one slot per login. The entity changes while the UUID stays the same.
            let mut expected = old;
            for (slot, part) in [(0, Slot::Scarf), (9, Slot::Pants), (18, Slot::Boots), (35, Slot::Mittens)] {
                let player = h.players.get_mut(p.uuid()).unwrap();
                player.entity += 1;
                player.slots.remove(&slot);
                let joined = h.player(p.uuid()).unwrap();
                migrate(h, joined);
                let (item, _) = expected[part as usize].take().unwrap();
                let player = h.players.get(p.uuid()).unwrap();
                assert!(player.given.is_empty());
                assert_eq!(player.slots[&slot], item.to_stack(1).unwrap());
                assert_eq!(WORN.get_existing(&mut h.attachments, holder).unwrap().unwrap(), expected);
            }
            h.players.get_mut(p.uuid()).unwrap().slots.clear();
            let joined = h.player(p.uuid()).unwrap();
            migrate(h, joined);
            let player = h.players.get(p.uuid()).unwrap();
            assert!(player.given.is_empty() && player.slots.is_empty());
            assert_eq!(WORN.get_existing(&mut h.attachments, holder).unwrap().unwrap(), expected);
        });
    }

    #[test]
    fn migration_only_combines_matching_parts() {
        for set in model::all().iter().filter(|g| !g.layers.is_empty()) {
            let mut ids = Slot::ALL.map(|slot| set.layer(slot));
            assert_eq!(matching_set(&ids).unwrap().id, set.id);
            ids[Slot::Boots as usize] = None;
            assert!(matching_set(&ids).is_none());
        }
    }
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
                    [97, 4, 168, 16], // Crafting label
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
            for s in Place::ALL {
                if pack && s == Place::Back {
                    continue;
                }
                let [x, y] = if creative { s.creative() } else { s.survival() };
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
