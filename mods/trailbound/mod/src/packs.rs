//! Item-backed menus use the same transaction for the pack and its contents.
use crate::{MOD_ID, achievements::earn, lock, ours, say, sound};
use mod_api::*;
use std::sync::{Arc, Mutex};
pub(crate) mod ground;
mod model;
mod shapes;

// Opposite corners, then the atlas tile and UV window of top, side, front and back.
struct Piece([f32; 3], [f32; 3], [[u16; 5]; 4]);

/// What the game says about a thing, as far as a pack cares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Goods {
    /// It can be eaten or drunk.
    pub food: bool,
    /// It burns in a furnace.
    pub fuel: bool,
    /// Rock, ore or crystal, and what comes out of them.
    pub mined: bool,
    /// Something that holds things itself. Such a thing never goes into a pack: that would be room without end.
    pub holder: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pack {
    Sack,
    Caver,
    Miner,
    Rescue,
    Stove,
    Diver,
    Traveler,
}

impl Pack {
    pub const ALL: [Self; 7] = [
        Self::Sack,
        Self::Caver,
        Self::Miner,
        Self::Rescue,
        Self::Stove,
        Self::Diver,
        Self::Traveler,
    ];

    /// The item's id without the namespace.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Sack => "sailcloth_sack",
            Self::Caver => "caver_backpack",
            Self::Miner => "miner_pack_frame",
            Self::Rescue => "rescue_backpack",
            Self::Stove => "stove_backpack",
            Self::Diver => "diver_pack",
            Self::Traveler => "traveler_backpack",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pack| pack.id() == id)
    }

    pub const fn slots(self) -> u32 {
        match self {
            Self::Sack | Self::Rescue | Self::Stove => 9,
            Self::Caver | Self::Diver => 18,
            Self::Miner | Self::Traveler => 27,
        }
    }

    pub const fn rows(self) -> u8 {
        (self.slots() / 9) as u8
    }

    /// Whether such a thing goes in.
    pub const fn takes(self, goods: Goods) -> bool {
        !goods.holder
            && match self {
                Self::Miner => goods.mined,
                Self::Stove => goods.food || goods.fuel,
                _ => true,
            }
    }
}

static WORN: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "worn_pack",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: true,
    sync: false,
};

const BACK: &str = crate::back_slot::PACK;
const GROUND: &str = "trailbound:placed_pack";
const HELD: &str = "trailbound:held_pack";
struct Back;
impl InventorySlot for Back {
    fn place(&self, _: &mut dyn ServerHost, player: PlayerRef) -> Option<ModPlace> {
        Some(ModPlace::new(BACK, player.entity().id().into()))
    }
    fn may_place(&self, host: &dyn Host, _: PlayerRef, stack: &ItemStack) -> bool {
        Storage::Worn.accepts(host, stack)
    }
}

fn slot(holder: Holder) -> AttachedItems {
    AttachedItems::single(&WORN, holder, 1, |_| true)
}

// Resolve each click again, including changes to the selected hotbar slot.
enum Storage {
    Worn,
    Ground,
    Held,
}
enum Target {
    Attached(Holder),
    InHand(ItemPlace),
}
impl Storage {
    fn accepts(&self, host: &dyn Host, stack: &ItemStack) -> bool {
        stack.count() == 1
            && (holds_only_its_own(host, stack)
                || (matches!(self, Self::Worn) && accessory(host, stack)))
    }

    fn target(&self, host: &dyn ServerHost, key: u64) -> Option<Target> {
        if !matches!(self, Self::Held) && key > u64::from(u32::MAX) {
            return None;
        }
        let player = host
            .players()
            .server_players()
            .into_iter()
            .find(|p| u64::from(p.entity().id()) == key & 0xffff_ffff)?;
        Some(match self {
            Self::Worn => Target::Attached(Holder::Player(player.uuid())),
            Self::Ground => Target::Attached(ground::holder(host, player)?),
            Self::Held => {
                let slot = (key >> 32) as i32;
                if slot != -106 && player.selected_slot(host)? != slot as usize {
                    return None;
                }
                Target::InHand(ItemPlace::PlayerSlot {
                    player: player.uuid(),
                    slot,
                })
            }
        })
    }
}

impl PlaceProvider for Storage {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        match self.target(host, key)? {
            Target::Attached(holder) => slot(holder).resource(host, 0)?.to_stack(1),
            Target::InHand(at) => at.stack(host),
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        what: &ItemResource,
        amount: u32,
    ) -> u32 {
        // Enforce restrictions on the entire replacement stack for every menu.
        if amount == 0 || !self.accepts(host, what.as_stack()) {
            return 0;
        }
        match self.target(host, key) {
            Some(Target::Attached(holder)) => {
                let moved = slot(holder).insert(host, tx, 0, what, amount);
                if moved > 0 && matches!(self, Self::Ground) {
                    ground::changed(key);
                }
                moved
            }
            Some(Target::InHand(at)) => at.insert(host, tx, what, amount),
            None => 0,
        }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        what: &ItemResource,
        amount: u32,
    ) -> u32 {
        match self.target(host, key) {
            Some(Target::Attached(holder)) => slot(holder).extract(host, tx, 0, what, amount),
            Some(Target::InHand(at)) => at.extract(host, tx, what, amount),
            None => 0,
        }
    }
}

/// Only the player's back is shared. An accessory cannot become a container
/// through a component patch, even while a pack menu is still bound.
fn accessory(host: &dyn Host, stack: &ItemStack) -> bool {
    if crate::back_slot::glider(host, stack) {
        return true;
    }
    host.is_loaded("wardrobe")
        && stack.item().id(host).starts_with("wardrobe:")
        && tagged(host, stack, "wardrobe:back_accessories")
        && !stack.components().is_some_and(|patch| {
            ["minecraft:container", "minecraft:bundle_contents"]
                .iter()
                .any(|id| patch.as_nbt().contains_key(&(*id).into()))
        })
}

/// Whether a stack is a pack with nothing in it that doesn't belong there.
fn holds_only_its_own(host: &dyn Host, stack: &ItemStack) -> bool {
    let Some(pack) = ours(host, stack).and_then(|id| Pack::from_id(&id)) else {
        return false;
    };
    stack
        .contained_stacks(host)
        .iter()
        .all(|inside| pack.takes(goods(host, inside)))
}

/// No pack goes into a pack, or into a shulker box: room without end.
struct Holds;

#[mod_api::horizon_part]
impl ItemPart for Holds {
    fn use_on(&self, side: HostSide, e: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let (host, server): (&dyn Host, bool) = match side {
            HostSide::Client(h) => (h, false),
            HostSide::Server(h) => (h, true),
        };
        let player = host.entity(e.player_entity_id as u32)?;
        if player.is_shift_key_down(host) == Some(true) {
            if e.face != [0, 1, 0]
                || player.level(host)?.block_face_sturdy(
                    host,
                    e.pos,
                    BlockFace::Up,
                    SupportType::Full,
                ) != Some(true)
            {
                return Some(InteractionResult::Fail);
            }
            return None;
        }
        if server {
            crate::queue(e.player, crate::Deed::HeldPack(e.hand));
        }
        Some(InteractionResult::Success)
    }

    fn on_block_placed_by(&self, host: &mut dyn ServerHost, e: &mut OnBlockPlacedByEvent<'_>) {
        if !set_worn(host, Holder::BlockEntity(e.pos), Some(e.stack.clone())) {
            eprintln!("{MOD_ID}: failed to attach placed pack at {:?}", e.pos);
        }
    }

    fn can_fit_inside_container_items(
        &self,
        _: &dyn LoopContext,
        event: &mut CanFitInsideContainerItemsEvent<'_>,
    ) {
        event.fits = false;
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    for pack in Pack::ALL {
        let item = registrar.item_key(&format!("{MOD_ID}:{}", pack.id()));
        registrar.item_container(&item, move |_: &dyn Host| Some(pack.slots()));
        registrar.item_part(item, Holds);
    }
    let kind = registrar
        .block_entity_type("backpack")
        .blocks(&Pack::ALL.map(Pack::id))
        .build();
    registrar
        .block_entity_part(&kind, ground::Placed)
        .expect("pack block entity");
    registrar.place_provider(BACK, Arc::new(Storage::Worn));
    registrar.place_provider(GROUND, Arc::new(Storage::Ground));
    registrar.place_provider(HELD, Arc::new(Storage::Held));
    registrar
        .inventory_slot(
            BACK,
            InventorySlotDefinition::new(Arc::new(Back))
                .with_position([77, 44])
                .with_empty_sprite("trailbound:slot/backpack"),
        )
        .expect("pack inventory slot");
}
fn tagged(host: &dyn Host, stack: &ItemStack, tag: &str) -> bool {
    let key = Identifier::parse(tag)
        .ok()
        .and_then(|id| host.tags().key(&id));
    key.and_then(|key| host.tags().is_in_tag(stack.item(), key)) == Some(true)
}

/// Whether somebody can eat or drink it.
fn edible(host: &dyn Host, stack: &ItemStack) -> bool {
    let food = ComponentId::new("minecraft:consumable");
    food.is_some_and(|food| ItemResource::of(stack).value(host, &food).is_some())
}

fn goods(host: &dyn Host, stack: &ItemStack) -> Goods {
    let id = ours(host, stack).unwrap_or_default();
    Goods {
        food: edible(host, stack)
            || matches!(
                stack.item().id(host).to_string().as_str(),
                "foodandfestivities:expedition_flask" | "foodandfestivities:insulated_flask"
            ),
        fuel: host.item_burn_time(stack.item()).is_some(),
        mined: mineral(&stack.item().id(host).to_string()),
        holder: Pack::from_id(&id).is_some()
            || !stack.contained_stacks(host).is_empty()
            || tagged(host, stack, "minecraft:shulker_boxes")
            || tagged(host, stack, "minecraft:bundles"),
    }
}

/// The pack a player wears or a standing pack is.
pub fn worn(host: &mut dyn ServerHost, holder: Holder) -> Option<(Pack, ItemStack)> {
    let (what, _) = WORN
        .get_existing(host, holder)
        .ok()??
        .into_iter()
        .next()??;
    let stack = what.to_stack(1)?;
    Some((Pack::from_id(&ours(host, &stack)?)?, stack))
}

pub fn set_worn(host: &mut dyn ServerHost, holder: Holder, stack: Option<ItemStack>) -> bool {
    match stack {
        Some(stack) => WORN
            .set(host, holder, vec![Some((ItemResource::of(&stack), 1))])
            .is_ok(),
        None => WORN.remove(host, holder).is_ok(),
    }
}

fn mineral(id: &str) -> bool {
    let Some(id) = id.strip_prefix("minecraft:") else {
        return false;
    };
    id.ends_with("_ore")
        || id.starts_with("raw_")
        || matches!(
            id,
            "cobblestone"
                | "stone"
                | "granite"
                | "andesite"
                | "diorite"
                | "tuff"
                | "calcite"
                | "deepslate"
                | "cobbled_deepslate"
                | "coal"
                | "diamond"
                | "emerald"
                | "lapis_lazuli"
                | "redstone"
                | "amethyst_shard"
                | "quartz"
                | "nether_gold_ore"
                | "gold_nugget"
                | "netherrack"
                | "ancient_debris"
                | "obsidian"
                | "blackstone"
        )
}
fn name(pack: Pack) -> Text {
    Text::translate(format!("item.{MOD_ID}.{}", pack.id()), Vec::new())
}

/// Puts the pack from this hand on the player's back.
pub fn put_on(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, hand: Hand) {
    let place = ItemPlace::PlayerHand { player: player.uuid(), hand };
    let Some(stack) = place.stack(host) else {
        return;
    };
    if stack.count() != 1 || !holds_only_its_own(host, &stack) {
        return;
    }
    let back = slot(Holder::Player(player.uuid()));
    let previous = back.resource(host, 0);
    if previous.as_ref().is_some_and(|old| !accessory(host, old.as_stack())) {
        say(host, player, "already", Vec::new());
        return;
    }
    if exchange(host, &place, back, previous, &ItemResource::of(&stack)).is_ok()
        && let Some(at) = player.entity().position(host)
    {
        sound(host, level, at, "minecraft:item.armor.equip_leather");
    }
}

// Free the hand before returning the accessory, even with no inventory space.
fn exchange(
    host: &mut dyn ServerHost,
    place: &ItemPlace,
    back: AttachedItems,
    previous: Option<ItemResource>,
    pack: &ItemResource,
) -> Result<(), ()> {
    host.transaction(|host, tx| {
        if place.extract(host, tx, pack, 1) != 1 {
            return Err(());
        }
        if let Some(old) = previous
            && (back.extract(host, tx, 0, &old, 1) != 1 || place.insert(host, tx, &old, 1) != 1)
        {
            return Err(());
        }
        if back.insert(host, tx, 0, pack, 1) != 1 {
            return Err(());
        }
        Ok(())
    })
}

pub fn shortcut_available(host: &mut dyn Host, player: u128) -> bool {
    !crate::server_activity::fallen(host, player)
}

pub fn access(host: &mut dyn ServerHost, player: PlayerRef) {
    // The player may have fallen since the client sent this request.
    if !shortcut_available(host, player.uuid()) {
        return;
    }
    let holder = Holder::Player(player.uuid());
    let Some((pack, stack)) = worn(host, holder) else {
        say(host, player, "no_pack", vec![]);
        return;
    };
    let living = LivingRef::new(player.entity());
    if player.entity().is_shift_key_down(host) == Some(true) {
        if living.hand_item(host, Hand::Main).is_some() {
            say(host, player, "empty", vec![]);
            return;
        }
        let _ = host.transaction(|host, _| {
            if !set_worn(host, holder, None)
                || living.set_hand_item(host, Hand::Main, Some(stack)) != Ok(true)
            {
                return Err(());
            }
            Ok(())
        });
        return;
    }
    open_at(host, player, pack, BACK, player.entity().id().into());
}

pub fn held(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let Some(pack) = LivingRef::new(player.entity())
        .hand_item(host, hand)
        .and_then(|s| ours(host, &s))
        .and_then(|id| Pack::from_id(&id))
    else {
        return;
    };
    let slot = if hand == Hand::Main {
        let Some(slot) = player.selected_slot(host) else {
            return;
        };
        slot as i32
    } else {
        -106
    };
    open_at(
        host,
        player,
        pack,
        HELD,
        (slot as u64) << 32 | u64::from(player.entity().id()),
    );
}
fn open_at(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    pack: Pack,
    provider: &'static str,
    key: u64,
) -> Option<i32> {
    let opened = host.open_menu(
        player.uuid(),
        pack.rows(),
        name(pack),
        Vec::new(),
        MenuReplace::CloseFirst,
    );
    let window = opened.ok()??;
    if !bind(host, player, window, pack, provider, key) {
        return None;
    }
    match pack {
        Pack::Miner => say(host, player, "miner", Vec::new()),
        Pack::Stove => say(host, player, "stove", Vec::new()),
        _ => {}
    }
    Some(window)
}

fn bind(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    window: i32,
    pack: Pack,
    provider: &'static str,
    key: u64,
) -> bool {
    let places = (0..pack.slots() as usize)
        .map(|slot| MenuSlotPlace::ModItem {
            provider,
            key,
            slot,
        })
        .collect();
    if let Err(why) = player.back_mod_menu_slots(host, window, places) {
        eprintln!("{MOD_ID}: a pack doesn't open: {why:?}");
        host.close_menu(player.uuid());
        return false;
    }
    true
}

// Sync only the style. Inventory contents remain private on the server.
static LOOK: AttachmentType<u8> = AttachmentType {
    namespace: MOD_ID,
    name: "back_style",
    default: || 0,
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |n| Ok(Compound::from([("style".into(), Tag::Int(*n as i32))])),
        decode: |data| match data.get(&"style".into()) {
            Some(Tag::Int(n)) if (0..=7).contains(n) => Ok(*n as u8),
            _ => Err(AttachmentError::Decode),
        },
    }),
};
pub fn refresh(host: &mut dyn ServerHost, p: PlayerRef) {
    let h = Holder::Player(p.uuid());
    let n = worn(host, h)
        .and_then(|(pack, _)| Pack::ALL.iter().position(|q| *q == pack))
        .map_or(0, |i| i as u8 + 1);
    if LOOK.get_existing(host, h).ok().flatten().unwrap_or(0) != n {
        let _ = LOOK.set(host, h, n);
        welcome(host, p);
    }
}

/// Also for players who wore one before this achievement existed.
pub fn welcome(host: &mut dyn ServerHost, p: PlayerRef) {
    if worn(host, Holder::Player(p.uuid())).is_some() {
        earn(host, p, "trailbound:pack");
    }
}
static DISPLAY: Mutex<Vec<(u32, Pack, bool)>> = Mutex::new(Vec::new());
pub fn client(host: &dyn ClientHost) {
    let mut next = Vec::new();
    if let Ok(rows) = host.query(&LOOK) {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Player(p) = row.holder
                && let Some(n) = row.value.checked_sub(1)
                && let Some(pack) = Pack::ALL.get(n as usize)
            {
                let armored = LivingRef::new(p.entity())
                    .equipment(host, EquipmentSlot::Chest)
                    .is_some();
                next.push((p.entity().id(), *pack, armored));
            }
        }
    }
    *lock(&DISPLAY) = next;
}
pub fn layers(e: &mut RegisterEntityLayersEvent<'_>) {
    for shape in [PlayerModel::Wide, PlayerModel::Slim] {
        let _ = e.layers.add(LayerTarget::Player(shape), Arc::new(Straps));
    }
}
struct Straps;
impl EntityRenderLayer for Straps {
    fn submit(
        &self,
        e: &EntityRenderState,
        parts: Option<&PosedParts>,
        d: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        if e.living
            .as_ref()
            .is_some_and(|s| s.bed_orientation.is_some())
        {
            return Ok(());
        }
        let Some((_, pack, armored)) = lock(&DISPLAY)
            .iter()
            .copied()
            .find(|(id, _, _)| *id == e.id)
        else {
            return Ok(());
        };
        let Some(pose) = parts
            .and_then(|ps| ps.get(HumanoidPart::Body))
            .map(|body| body.pose)
        else {
            return Ok(());
        };
        d.push();
        d.model_frame();
        d.translate([pose.x / 16., pose.y / 16., pose.z / 16.]);
        d.rotate_about([0., 0., 1.], pose.z_rot.to_degrees(), [0.; 3]);
        d.rotate_about([0., 1., 0.], pose.y_rot.to_degrees(), [0.; 3]);
        d.rotate_about([1., 0., 0.], pose.x_rot.to_degrees(), [0.; 3]);
        d.translate([0., 13. / 16., 6. / 16.]);
        d.rotate_about([0., 0., 1.], 180., [0.; 3]);
        let drawn = d.model_part(
            model::model(pack, armored, pose.x_rot > 0.25),
            "trailbound:entity/packs",
            0xffffff,
        );
        d.pop();
        if !drawn {
            return Err("Missing Trailbound pack texture".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server_activity::{RESCUE, mark};
    use mod_api::{prelude::{ItemsHost, PlayersHost}, testing::FakeHost};

    #[test]
    fn back_slot_keeps_accessories_out_of_pack_menus_and_swaps_without_spare_space() {
        let mut host = FakeHost::new();
        let pack = Identifier::parse("trailbound:traveler_backpack").unwrap();
        let ring = Identifier::parse("wardrobe:life_ring").unwrap();
        host.registries.resolve_items([pack.clone(), ring.clone()]).unwrap();
        let pack = ItemStack::of(host.item_key(&pack).unwrap());
        let ring = ItemStack::of(host.item_key(&ring).unwrap());
        let player = host.players.join(7, 37, host.level.level());
        for i in 0..36 {
            player.slots.insert(i, pack.clone());
        }
        let player = host.player(7).unwrap();
        assert!(Back.may_place(&host, player, &pack));
        let mut two = pack.clone();
        two.set_count(2).unwrap();
        assert!(!Back.may_place(&host, player, &two));
        assert!(!Back.may_place(&host, player, &ring));
        host.registries.loaded("wardrobe");
        assert!(!Storage::Ground.accepts(&host, &ring));
        assert!(!Storage::Held.accepts(&host, &ring));
        // The fake tag registry is empty. Restore a saved ring to exercise removal.
        assert!(!Storage::Worn.accepts(&host, &ring));
        let holder = Holder::Player(7);
        assert!(set_worn(&mut host, holder, Some(ring.clone())));
        assert_eq!(Storage::Worn.stack(&mut host, 37), Some(ring.clone()));
        assert!(worn(&mut host, holder).is_none());
        access(&mut host, player);
        assert_eq!(host.players.get(7).unwrap().action_bar.len(), 1);
        let hand = ItemPlace::PlayerHand { player: 7, hand: Hand::Main };
        let new = ItemResource::of(&pack);
        // A stale click must roll the hand back if the old item has changed.
        assert!(exchange(&mut host, &hand, slot(holder), None, &new).is_err());
        assert_eq!(hand.stack(&mut host), Some(pack.clone()));
        assert_eq!(Storage::Worn.stack(&mut host, 37), Some(ring.clone()));
        exchange(&mut host, &hand, slot(holder), Some(ItemResource::of(&ring)), &new).unwrap();
        assert_eq!(hand.stack(&mut host), Some(ring));
        assert_eq!(Storage::Worn.stack(&mut host, 37), Some(pack));
        assert!(host.players.get(7).unwrap().given.is_empty());
    }

    #[test]
    fn one_recoverable_stack_with_all_components_when_inventory_is_lost() {
        use crate::back_slot::{GLIDER, extract, place};
        struct Packs;
        #[mod_api::__subscriptions]
        impl Hooks for Packs {
            fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
                register(r);
            }
        }
        let mods = || vec![ModEntry::new(MOD_ID, Box::new(Packs))];
        mod_api::testing::with_mods(mods().into(), || {
            mod_api::__private::part_tests::install_parts_fixture(&mods()).unwrap();
            let mut h = FakeHost::new();
            h.registries.loaded(MOD_ID);
            h.registries.loaded("toysandgadgets");
            let ids = Pack::ALL.map(|pack| format!("trailbound:{}", pack.id()));
            h.registries
                .resolve_items(
                    ids.iter()
                        .map(String::as_str)
                        .chain([GLIDER, "minecraft:diamond"])
                        .map(|id| Identifier::parse(id).unwrap()),
                )
                .unwrap();
            h.join(7, 37);
            let player = h.player(7).unwrap();
            let stack = |id| ItemStack::of(h.item_key(&Identifier::parse(id).unwrap()).unwrap());
            let mut pack = stack("trailbound:traveler_backpack");
            let wing = stack(GLIDER);
            let valuables = Tag::Compound(Compound::from([
                ("slot".into(), Tag::Int(26)),
                (
                    "item".into(),
                    Tag::Compound(Compound::from([
                        ("id".into(), Tag::String("minecraft:diamond".into())),
                        ("count".into(), Tag::Int(27)),
                    ])),
                ),
            ]));
            pack.set_components(Compound::from([
                ("minecraft:custom_name".into(), Tag::String("Scout".into())),
                ("minecraft:container".into(), Tag::List(vec![valuables])),
            ]))
            .unwrap();
            assert!(Back.may_place(&h, player, &wing));
            assert!(!Storage::Ground.accepts(&h, &wing));
            assert!(!Storage::Held.accepts(&h, &wing));
            let holder = Holder::Player(7);
            assert!(set_worn(&mut h, holder, Some(wing.clone())));
            h.players.get_mut(7).unwrap().slots.insert(0, pack.clone());
            let hand = ItemPlace::PlayerHand {
                player: 7,
                hand: Hand::Main,
            };
            exchange(
                &mut h,
                &hand,
                slot(holder),
                Some(ItemResource::of(&wing)),
                &ItemResource::of(&pack),
            )
            .unwrap();
            assert_eq!(hand.stack(&mut h), Some(wing.clone()));
            let back = place(&h, player);
            LOOK.set(&mut h.attachments, holder, 1).unwrap();
            for equipped in [pack, wing] {
                assert!(extract(&mut h, player, [0.; 3], true).is_none());
                h.attachments = h.attachments.copy_on_death().unwrap();
                assert_eq!(back.stack(&mut h), Some(equipped.clone()));
                assert!(!LOOK.has(&mut h.attachments, holder).unwrap());
                LOOK.set(&mut h.attachments, holder, 1).unwrap();
                let drop = extract(&mut h, player, [0.; 3], false).unwrap();
                assert_eq!(drop.stack, equipped);
                assert!(back.stack(&mut h).is_none());
                assert!(extract(&mut h, player, [0.; 3], false).is_none());
                refresh(&mut h, player);
                assert_eq!(
                    LOOK.get_existing(&mut h.attachments, holder).unwrap(),
                    Some(0)
                );
                h.attachments = h.attachments.copy_on_death().unwrap();
                assert!(back.stack(&mut h).is_none());
                assert!(!LOOK.has(&mut h.attachments, holder).unwrap());
                if let Some(item) = h.players.get_mut(7).unwrap().slots.remove(&0) {
                    assert!(set_worn(&mut h, holder, Some(item)));
                }
            }
        });
    }

    #[test]
    fn pack_shortcut_yields_only_for_the_fallen_player() {
        let mut host = FakeHost::new();
        let status = AttachmentType {
            namespace: "lifeline",
            name: "status",
            default: || (),
            codec: None,
            sync: false,
            copy_on_death: false,
        };
        host.players.join(7, 37, host.level.level());
        let player = host.player(7).unwrap();
        assert!(shortcut_available(&mut host, 7));
        host.registries.loaded("lifeline");
        assert!(shortcut_available(&mut host, 7));
        // A helper shares the rescue marker and has no fallen status.
        mark(&mut host, &RESCUE, 7, true);
        assert!(shortcut_available(&mut host, 7));
        mark(&mut host, &status, 7, true);
        assert!(!shortcut_available(&mut host, 7));
        // A queued shortcut must not even send the missing-pack message.
        access(&mut host, player);
        assert!(host.players.get(7).unwrap().action_bar.is_empty());
        mark(&mut host, &status, 7, false);
        mark(&mut host, &RESCUE, 7, false);
        assert!(shortcut_available(&mut host, 7));
        access(&mut host, player);
        assert_eq!(host.players.get(7).unwrap().action_bar.len(), 1);
    }

    #[test]
    fn storage_limits() {
        for pack in Pack::ALL {
            assert!(!pack.takes(Goods {
                holder: true,
                mined: true,
                fuel: true,
                ..Default::default()
            }));
            assert_eq!(u32::from(pack.rows()) * 9, pack.slots());
        }
        assert!(mineral("minecraft:deepslate_iron_ore"));
        assert!(!mineral("minecraft:apple"));
        assert!(Pack::Stove.takes(Goods {
            fuel: true,
            ..Default::default()
        }));
        assert!(!Pack::Miner.takes(Goods {
            food: true,
            ..Default::default()
        }));
    }
}
