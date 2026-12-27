//! Item-backed menus use the same transaction for the pack and its contents.
use crate::{MOD_ID, lock, ours, say, sound};
use mod_api::*;
use std::sync::{Arc, Mutex};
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

const BACK: &str = "trailbound:worn_pack";
/// The holder behind a key of the provider: the entity's id.
fn holder_of(host: &dyn ServerHost, key: u64) -> Option<Holder> {
    let id = u32::try_from(key).ok()?;
    let player = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == id);
    player.map(|p| Holder::Player(p.uuid()))
}

fn slot(holder: Holder) -> AttachedItems {
    AttachedItems::single(&WORN, holder, 1, |_| true)
}

struct Back;

impl PlaceProvider for Back {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        let slot = slot(holder_of(host, key)?);
        slot.resource(host, 0)?.to_stack(1)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        what: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some(holder) = holder_of(host, key) else {
            return 0;
        };
        // Every change inside a pack comes back here as the whole pack. The window's own rules can't stop a click on
        // the server: the game asks them there without saying whose window it is.
        if !what
            .to_stack(1)
            .is_some_and(|pack| holds_only_its_own(host, &pack))
        {
            return 0;
        }
        slot(holder).insert(host, tx, 0, what, amount)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        key: u64,
        what: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some(holder) = holder_of(host, key) else {
            return 0;
        };
        slot(holder).extract(host, tx, 0, what, amount)
    }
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
    registrar.place_provider(BACK, Arc::new(Back));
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
        food: edible(host, stack),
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
    let living = LivingRef::new(player.entity());
    let Some(stack) = living.hand_item(host, hand) else {
        return;
    };
    if ours(host, &stack)
        .and_then(|id| Pack::from_id(&id))
        .is_none()
    {
        return;
    }
    let holder = Holder::Player(player.uuid());
    if worn(host, holder).is_some() {
        say(host, player, "already", Vec::new());
        return;
    }
    let result = host.transaction(|host, _| {
        if living.set_hand_item(host, hand, None) != Ok(true)
            || !set_worn(host, holder, Some(stack))
        {
            return Err(());
        }
        Ok(())
    });
    if result.is_err() {
        return;
    }
    if let Some(at) = player.entity().position(host) {
        sound(host, level, at, "minecraft:item.armor.equip_leather");
    }
}

pub fn access(host: &mut dyn ServerHost, player: PlayerRef) {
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
    let entity = player.entity().id();
    let opened = host.open_menu(
        player.uuid(),
        pack.rows(),
        name(pack),
        Vec::new(),
        MenuReplace::CloseFirst,
    );
    let Ok(Some(window)) = opened else { return };

    let places = (0..pack.slots() as usize)
        .map(|slot| MenuSlotPlace::ModItem {
            provider: BACK,
            key: entity.into(),
            slot,
        })
        .collect();
    if let Err(why) = player.back_mod_menu_slots(host, window, places) {
        eprintln!("{MOD_ID}: a pack doesn't open: {why:?}");
        host.close_menu(player.uuid());
        return;
    }
    match pack {
        Pack::Miner => say(host, player, "miner", Vec::new()),
        Pack::Stove => say(host, player, "stove", Vec::new()),
        _ => {}
    }
}

// Sync only the style. Inventory contents remain private on the server.
static LOOK: AttachmentType<u8> = AttachmentType {
    namespace: MOD_ID,
    name: "back_style",
    default: || 0,
    copy_on_death: true,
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
    }
}
static DISPLAY: Mutex<Vec<(u32, Pack)>> = Mutex::new(Vec::new());
pub fn client(host: &dyn ClientHost) {
    let mut next = Vec::new();
    if let Ok(rows) = host.query(&LOOK) {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Player(p) = row.holder
                && let Some(n) = row.value.checked_sub(1)
                && let Some(pack) = Pack::ALL.get(n as usize)
            {
                next.push((p.entity().id(), *pack));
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
        let Some((_, pack)) = lock(&DISPLAY).iter().copied().find(|(id, _)| *id == e.id) else {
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
        let drawn = d.model_part(model::model(pack), "trailbound:entity/packs", 0xffffff);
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
