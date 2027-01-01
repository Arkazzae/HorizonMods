//! The stores of the pantry. Each one keeps a lot of a few kinds of things: bread,
//! spices, vegetables. Their contents are open to anything that moves items, so a
//! kitchen can cook from them.
use crate::bag::{self, Bag, of};
use crate::household::is_in;
use crate::pantry;
use crate::pantry_parts::{STORE_LIMIT, STORES};
use crate::workbench::{self, INK, Rect, Sheet, WIDTH, within};
use mod_api::*;
use std::sync::Mutex;

type Pos = [i32; 3];
/// One entry for each kind. Their counts go far beyond a stack of the game.
pub type Stock = Vec<Option<ItemStack>>;

const MENU: &str = "furnitureanddecor:store";
/// The saved contents, in the block as in its item.
const STOCK: &str = "stock";
const CUSTOM: &str = "minecraft:custom_data";

pub fn register(r: &mut dyn Registrar) {
    for &(name, kinds) in STORES {
        let id = format!("furnitureanddecor:{name}");
        let block = r.block_key(&id);
        let kind = r.block_entity_type(name).blocks(&[&id]).build();
        r.block_entity_part(&kind, Keeper { name, kinds })
            .expect("registered store");
        // A menu needs one slot of its own. This one is hidden and stays empty.
        r.block_container(
            &block,
            ModContainer {
                slots: 1,
                menu: Some(MENU.into()),
                ..Default::default()
            },
        );
        r.block_capability_offer_before_game(&ITEMS, &block, move |_, _, _, _, _, offer| {
            offer.offer(move |host, at| {
                let pos = home(host, at.level, at.pos).unwrap_or(at.pos);
                Box::new(Store {
                    name,
                    kinds,
                    level: at.level,
                    pos,
                })
            });
        });
        let item = r.item_key(&id);
        r.item_part(item, Packed(name));
    }
}

fn load(host: &dyn Host, data: &Compound, kinds: usize) -> Stock {
    let mut stock = vec![None; kinds];
    if let Some(Tag::List(saved)) = data.get(&STOCK.into()) {
        for (place, saved) in stock.iter_mut().zip(saved) {
            let Tag::Compound(saved) = saved else {
                continue;
            };
            let (Some(Tag::Compound(item)), Some(&Tag::Int(count))) =
                (saved.get(&"item".into()), saved.get(&"count".into()))
            else {
                continue;
            };
            *place = ItemStack::from_saved_nbt(host, item)
                .and_then(|stack| of(&stack, u32::try_from(count).ok()?));
        }
    }
    stock
}

/// An empty list stands for an empty store.
fn saved(host: &dyn Host, stock: &Stock) -> Option<Compound> {
    let entry = |stack: &Option<ItemStack>| {
        let Some(stack) = stack else {
            return Some(Tag::Compound(Compound::new()));
        };
        Some(Tag::Compound(Compound::from([
            (
                "item".into(),
                Tag::Compound(of(stack, 1)?.to_saved_nbt(host)?),
            ),
            ("count".into(), Tag::Int(stack.count() as i32)),
        ])))
    };
    let list = if stock.iter().all(Option::is_none) {
        vec![]
    } else {
        stock.iter().map(entry).collect::<Option<_>>()?
    };
    Some(Compound::from([(STOCK.into(), Tag::List(list))]))
}

/// The place for a thing: next to its own kind, else the first empty one.
fn place_for(stock: &Stock, stack: &ItemStack) -> Option<usize> {
    let same = |held: &Option<ItemStack>| held.as_ref().is_some_and(|h| h.is_stackable_with(stack));
    stock
        .iter()
        .position(same)
        .or_else(|| stock.iter().position(Option::is_none))
}

/// Puts up to `amount` of a thing in: how many went.
fn add(stock: &mut Stock, stack: &ItemStack, amount: u32) -> u32 {
    let Some(place) = place_for(stock, stack) else {
        return 0;
    };
    let held = stock[place].as_ref().map_or(0, ItemStack::count);
    let went = amount.min(STORE_LIMIT.saturating_sub(held));
    if went > 0 {
        stock[place] = of(stack, held + went);
    }
    went
}

/// Whether at least one more of a thing goes in.
fn room(stock: &Stock, stack: &ItemStack) -> bool {
    place_for(stock, stack).is_some_and(|place| {
        let held = stock[place].as_ref();
        held.is_none_or(|held| held.count() < STORE_LIMIT)
    })
}

fn remove(stock: &mut Stock, place: usize, amount: u32) -> Option<ItemStack> {
    let held = stock.get(place)?.clone()?;
    let taken = of(&held, amount.min(held.count()))?;
    stock[place] = of(&held, held.count() - taken.count());
    Some(taken)
}

pub fn name_of(state: &str) -> Option<&'static (&'static str, usize)> {
    let name = state
        .strip_prefix("furnitureanddecor:")?
        .split('[')
        .next()?;
    STORES.iter().find(|s| s.0 == name)
}

struct Store {
    name: &'static str,
    kinds: usize,
    level: LevelRef,
    pos: Pos,
}

/// The block that keeps the contents. The upper half of an ice box leads to the lower.
fn home(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<Pos> {
    let state = host.block_state_string(level.block_state(host, pos)?)?;
    Some(pantry::foot(&state, pos))
}

fn store(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<Store> {
    let state = host.block_state_string(level.block_state(host, pos)?)?;
    let &(name, kinds) = name_of(&state)?;
    Some(Store {
        name,
        kinds,
        level,
        pos: home(host, level, pos).unwrap_or(pos),
    })
}

fn fits(host: &dyn Host, name: &str, stack: &ItemStack) -> bool {
    is_in(host, stack, &format!("furnitureanddecor:kept_in/{name}"))
}

impl Store {
    fn stock(&self, host: &dyn Host) -> Stock {
        let entity = host.block_entity(self.level, self.pos);
        let data = entity.and_then(|entity| entity.data(host));
        load(host, &data.unwrap_or_default(), self.kinds)
    }

    fn save(&self, host: &mut dyn ServerHost, stock: &Stock) -> Option<()> {
        let data = saved(host, stock)?;
        let entity = host.block_entity(self.level, self.pos)?;
        entity.merge_data_quiet(host, data).ok()?;
        host.block_entity_sync(self.pos);
        Some(())
    }

    /// Moves the things at a place into the store: how many went.
    fn collect(&self, host: &mut dyn ServerHost, from: &ItemPlace) -> Option<u32> {
        let stack = from.stack(host)?;
        if !fits(host, self.name, &stack) {
            return None;
        }
        let mut stock = self.stock(host);
        let went = add(&mut stock, &stack, stack.count());
        if went > 0 {
            host.transaction(|host, tx| {
                let left = from.extract(host, tx, &ItemResource::of(&stack), went);
                (left == went).then_some(()).ok_or(())?;
                self.save(host, &stock).ok_or(())
            })
            .ok()?;
        }
        Some(went)
    }

    fn play(&self, host: &mut dyn ServerHost, sound: &str) {
        let at = self.pos.map(|v| f64::from(v) + 0.5);
        self.level
            .play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.);
    }
}

/// What pipes, hoppers and kitchens see: one large slot for each kind.
impl ResourceHandler<ItemResource> for Store {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        self.kinds
    }
    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        let stock = self.stock(host);
        stock.get(index)?.as_ref().map(ItemResource::of)
    }
    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        let stock = self.stock(host);
        let held = stock.get(index).and_then(Option::as_ref);
        held.map_or(0, ItemStack::count)
    }
    fn capacity(&self, host: &mut dyn ServerHost, _: usize, resource: &ItemResource) -> u32 {
        if fits(host, self.name, resource.as_stack()) {
            STORE_LIMIT
        } else {
            0
        }
    }
    fn backing(&self, _: &mut dyn ServerHost, index: usize) -> Option<StorageSlot> {
        // Both halves of an ice box lead to the same contents.
        Some(StorageSlot::new(self.level, self.pos, index))
    }
    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let mut stock = self.stock(host);
        let stack = resource.as_stack();
        if !fits(host, self.name, stack) || place_for(&stock, stack) != Some(index) {
            return 0;
        }
        let went = add(&mut stock, stack, amount);
        if went == 0 || self.save(host, &stock).is_none() {
            return 0;
        }
        went
    }
    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let mut stock = self.stock(host);
        let held = stock.get(index).and_then(Option::as_ref);
        if amount == 0 || !held.is_some_and(|held| resource.matches(held)) {
            return 0;
        }
        let taken = remove(&mut stock, index, amount).map_or(0, |taken| taken.count());
        if self.save(host, &stock).is_none() {
            return 0;
        }
        taken
    }
}

/// The blocks act on the server alone. End the click here on the client, so
/// nobody eats or plants what goes into a store.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let click = event.click;
    let hit = || {
        let level = host.player(click.player)?.entity().level(host)?;
        let state = host.block_state_string(level.block_state(host, click.pos)?)?;
        Some(name_of(&state).is_some())
    };
    if event.phase != UsePhase::Block || hit() != Some(true) {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Consume;
    Flow::Cancel
}

/// A shift-click in the bag, waiting for the end of the tick: the click itself
/// may not empty the slot.
struct Sent {
    who: u128,
    slot: i32,
    dimension: &'static str,
    pos: Pos,
}
static SENT: Mutex<Vec<Sent>> = Mutex::new(Vec::new());

pub fn close() {
    if let Ok(mut sent) = SENT.lock() {
        sent.clear();
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Ok(mut sent) = SENT.lock() else {
        return;
    };
    let batch: Vec<_> = sent
        .extract_if(.., |s| s.dimension == level.dimension_id())
        .collect();
    drop(sent);
    for s in batch {
        let from = ItemPlace::PlayerSlot {
            player: s.who,
            slot: s.slot,
        };
        if let Some(store) = store(host, level, s.pos) {
            store.collect(host, &from);
        }
    }
}

/// The number of a slot in the bag, by its place in a menu after `own` slots.
fn bag_slot(slot: usize, own: usize) -> Option<i32> {
    match slot.checked_sub(own)? {
        n @ 0..27 => Some(n as i32 + 9),
        n @ 27..36 => Some(n as i32 - 27),
        _ => None,
    }
}

struct Keeper {
    name: &'static str,
    kinds: usize,
}

impl Keeper {
    fn act(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.entity().level(host)?;
        let store = store(host, level, click.pos)?;
        let hand = ItemPlace::PlayerHand {
            player: click.player,
            hand: click.hand,
        };
        let done = Some(InteractionResult::SuccessServer);
        let Some(stack) = click.stack.filter(|stack| fits(host, store.name, stack)) else {
            if click.hand == Hand::Main {
                let entity = host.block_entity(level, store.pos)?;
                let _ = player.open_menu(host, entity);
            }
            return done;
        };
        if store.collect(host, &hand)? == 0 {
            let full = Text::translate("furnitureanddecor.store.full", vec![]);
            let _ = player.action_bar(host, full);
            return done;
        }
        store.play(host, "minecraft:block.shelf.place_item");
        let stock = store.stock(host);
        let held = place_for(&stock, stack).and_then(|place| stock[place].as_ref());
        let count = held.map_or(0, ItemStack::count);
        let numbers = [count, STORE_LIMIT].map(|n| Text::literal(n.to_string()));
        let name = host.hover_name_text(stack).ok()?;
        let line = Text::translate(
            "furnitureanddecor.store.count",
            [name].into_iter().chain(numbers).collect(),
        );
        let _ = player.action_bar(host, line);
        done
    }
}

#[mod_api::horizon_part]
impl BlockPart for Keeper {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::act(host, event.click)
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some() {
            return None;
        }
        Self::act(host, event.click)
    }

    // The contents come back out of the item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(stock) = event.stack.and_then(packed)
            && let Some(entity) = host.block_entity(event.level, event.pos)
            && let Some(data) = entity.data(host)
        {
            let _ = entity.replace_data_quiet(host, unpacked(data, stock.clone()));
            host.block_entity_sync(event.pos);
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Keeper {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let stock = load(host, &event.entity.nbt, self.kinds);
        pantry::draw(host, event, self.name, &stock);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        pantry::bounds(self.name, event.bounds);
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = pantry::ticks(self.name);
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        pantry::live(host, self.name, event);
    }

    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        // A new chunk is no reason to sway.
        if matches!(event.source, BlockEntityDataSource::UpdatePacket)
            && let Some(pos) = event.entity.position(host)
        {
            pantry::touched(self.name, pos);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let stock = event.entity.nbt.get(&STOCK.into()).cloned();
        let stock = stock.unwrap_or(Tag::List(vec![]));
        Some(Compound::from([(STOCK.into(), stock)]))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(workbench::screen(0., HEIGHT))
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, e: &mut ScreenDrawV2Event<'_>) {
        let stock = seen(host, e.pos).unwrap_or_else(|| vec![None; self.kinds]);
        let word = |key: String| host.translate(&key).unwrap_or_default();
        let mut sheet = Sheet::new(&mut *e.draw, e.origin, host.cursor());
        sheet.panel([0., 0., WIDTH, HEIGHT]);
        let title = word(format!("block.furnitureanddecor.{}", self.name));
        sheet.text(&title, [8., 6.], 160., INK);
        let what = word(format!("furnitureanddecor.store.{}", self.name));
        sheet.text(&what, [8., 18.], 160., 0xff6a6a6a);
        for (place, held) in stock.iter().enumerate() {
            let rect = place_at(self.kinds, place);
            let [x, _, w, _] = rect;
            sheet.hollow(rect);
            sheet.fill([x, SHELF + 2., w, 3.], 0xff373737);
            sheet.fill([x, SHELF + 2., w, 2.], 0xff8b8b8b);
            if let Some(stack) = held {
                let part = stack.count() as f32 / STORE_LIMIT as f32;
                let colour = if part > 0.9 { ALMOST_FULL } else { LOW };
                sheet.item(stack, rect, 1, true);
                sheet.fill([x, SHELF + 2., (w * part).round().max(1.), 2.], colour);
                let count = stack.count().to_string();
                sheet.centred(&count, [x + w / 2., SHELF + 7.], w, INK);
            }
            sheet.shine(rect);
        }
        let bagged = host.local_inventory().unwrap_or_default();
        let ready = bagged
            .iter()
            .flatten()
            .any(|stack| fits(host, self.name, stack) && room(&stock, stack));
        let label = Text::translate("furnitureanddecor.store.put", vec![]);
        sheet.button(BUTTON, &label, ready);
        sheet.bag(host, 0., HEIGHT);
    }

    fn screen_click(&self, host: &dyn ClientHost, e: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if within(BUTTON, e.at) {
            host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
            return Some(Press::All.id());
        }
        let place = place_under(self.kinds, e.at)?;
        let press = if host.modifiers().shift() {
            Press::Quick(place)
        } else if e.right {
            Press::Right(place)
        } else {
            Press::Left(place)
        };
        Some(press.id())
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, e: &mut ScreenTooltipEvent<'_>) {
        let stock = seen(host, host.screen_pos()).unwrap_or_default();
        if let Some(Some(stack)) = place_under(self.kinds, e.at).and_then(|place| stock.get(place)) {
            e.lines.push(host.hover_name(stack));
            e.lines.push(format!("{} / {STORE_LIMIT}", stack.count()));
        }
    }

    // The block entity is out of the world while its menu acts on it.
    fn menu_button(&self, host: &mut dyn ServerHost, e: &mut MenuButtonEvent<'_>) {
        let mut stock = load(host, &e.entity.nbt, self.kinds);
        let Some(player) = host.player(e.context.player) else {
            return;
        };
        let done = match Press::from(e.context.id) {
            Some(Press::Left(place)) => hold(host, self.name, &mut stock, place, false, e.carried),
            Some(Press::Right(place)) => hold(host, self.name, &mut stock, place, true, e.carried),
            Some(Press::Quick(place)) => take(host, player, &mut stock, place),
            Some(Press::All) => fill(host, player, self.name, &mut stock),
            None => None,
        };
        if done.is_some()
            && let Some(data) = saved(host, &stock)
        {
            e.entity.nbt.extend(data);
            host.block_entity_sync(e.context.pos);
        }
    }

    /// A shift-click on something in the bag sends it to the store.
    fn menu_quick_move(&self, host: &mut dyn ServerHost, e: &mut MenuQuickMoveEvent<'_>) -> Flow {
        let stock = load(host, &e.entity.nbt, self.kinds);
        if !fits(host, self.name, e.stack) || !room(&stock, e.stack) {
            return Flow::Continue;
        }
        let sent = || {
            let player = host.acting_player()?;
            Some(Sent {
                who: player.uuid(),
                slot: bag_slot(e.slot, e.container_slots)?,
                dimension: player.entity().level(host)?.dimension_id(),
                pos: e.pos,
            })
        };
        if let (Some(sent), Ok(mut list)) = (sent(), SENT.lock()) {
            list.push(sent);
        }
        Flow::Cancel
    }

    /// A store that is moved keeps what is inside, like a shulker box.
    fn block_entity_collect_components(
        &self,
        event: &mut BlockEntityCollectComponentsEvent<'_>,
    ) -> Option<Compound> {
        let stock = event.entity.nbt.get(&STOCK.into())?;
        if matches!(stock, Tag::List(list) if list.is_empty()) {
            return None;
        }
        let data = Compound::from([(STOCK.into(), stock.clone())]);
        Some(Compound::from([(CUSTOM.into(), Tag::Compound(data))]))
    }
}

/// A player breaks a store. Its other half leads to the one that keeps the
/// contents, and in creative a full one still drops, like a shulker box.
pub fn breaks(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) -> Option<Flow> {
    let player = host.acting_player()?;
    let level = player.entity().level(host)?;
    let store = store(host, level, event.pos)?;
    if store.pos != event.pos {
        player.destroy_block(host, store.pos, false);
        return Some(Flow::Cancel);
    }
    let stock = store.stock(host);
    if player.is_creative(host)? && stock.iter().any(Option::is_some) {
        let id = format!("furnitureanddecor:{}", store.name);
        let item = host.item_key(&Identifier::parse(&id).ok()?)?;
        let mut stack = ItemStack::new(item, 1)?;
        let data = Compound::from([(CUSTOM.into(), Tag::Compound(saved(host, &stock)?))]);
        stack.set_components(data).ok()?;
        level.pop_resource(host, store.pos, stack).ok()?;
    }
    None
}

/// The data of a store that was put down again. The game also keeps the components of the item
/// in the block. The contents have to leave them, or an emptied store would drop them once more.
fn unpacked(mut data: Compound, stock: Tag) -> Compound {
    if let Some(Tag::Compound(components)) = data.get_mut(&"components".into()) {
        components.remove(&CUSTOM.into());
    }
    data.insert(STOCK.into(), stock);
    data
}

/// The contents of a store that was picked up.
fn packed(stack: &ItemStack) -> Option<&Tag> {
    let Tag::Compound(data) = stack.components()?.as_nbt().get(&CUSTOM.into())? else {
        return None;
    };
    data.get(&STOCK.into())
}

struct Packed(&'static str);

#[mod_api::horizon_part]
impl ItemPart for Packed {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        const GREY: u32 = 0xffaaaaaa;
        let what = Text::translate(format!("furnitureanddecor.store.{}", self.0), vec![]);
        event.lines.push((what, GREY));
        let Some(stock) = packed(event.stack) else {
            return;
        };
        let data = Compound::from([(STOCK.into(), stock.clone())]);
        let kinds = STORES.iter().find(|s| s.0 == self.0).map_or(0, |s| s.1);
        for stack in load(host, &data, kinds).iter().flatten() {
            let line = format!("{} ×{}", host.hover_name(stack), stack.count());
            event.lines.push((Text::literal(line), GREY));
        }
    }
}

/// What a press in the menu does, next to the number of the place.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    /// Takes a stack on the cursor, or puts all of it in.
    Left(usize),
    /// Half a stack, or a single thing.
    Right(usize),
    /// A stack straight into the bag.
    Quick(usize),
    /// Everything in the bag that belongs here.
    All,
}

impl Press {
    fn id(self) -> i32 {
        let (kind, place) = match self {
            Press::Left(place) => (0, place),
            Press::Right(place) => (1, place),
            Press::Quick(place) => (2, place),
            Press::All => (3, 0),
        };
        place as i32 * 4 + kind
    }
    fn from(id: i32) -> Option<Self> {
        let place = usize::try_from(id / 4).ok()?;
        match id % 4 {
            0 => Some(Press::Left(place)),
            1 => Some(Press::Right(place)),
            2 => Some(Press::Quick(place)),
            3 => Some(Press::All),
            _ => None,
        }
    }
}

/// Puts down what the cursor holds, or picks up a stack.
fn hold(
    host: &dyn Host,
    name: &str,
    stock: &mut Stock,
    place: usize,
    right: bool,
    cursor: &mut Option<ItemStack>,
) -> Option<()> {
    *cursor = if let Some(stack) = cursor {
        if !fits(host, name, stack) {
            return None;
        }
        let amount = if right { 1 } else { stack.count() };
        let went = add(stock, stack, amount);
        of(stack, stack.count() - went)
    } else {
        let stack = stack_in(host, stock, place)?;
        let amount = if right { stack.div_ceil(2) } else { stack };
        Some(remove(stock, place, amount)?)
    };
    Some(())
}

/// How many of the things at a place make an ordinary stack.
fn stack_in(host: &dyn Host, stock: &Stock, place: usize) -> Option<u32> {
    let held = stock.get(place)?.as_ref()?;
    Some(held.count().min(host.max_stack_size(held.item())?.max(1)))
}

fn write(host: &mut dyn ServerHost, player: PlayerRef, old: &Bag, new: Bag) -> Option<()> {
    host.transaction(|host, _| bag::write(host, player, old, new))
        .ok()
}

/// Takes a stack straight into the bag, if it fits.
fn take(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    stock: &mut Stock,
    place: usize,
) -> Option<()> {
    let amount = stack_in(host, stock, place)?;
    let taken = remove(stock, place, amount)?;
    let limit = host.max_stack_size(taken.item())?.max(1);
    let before = bag::read(host, player)?;
    let mut after = before.clone();
    bag::insert(&mut after, &taken, limit)?;
    write(host, player, &before, after)
}

/// Puts everything in the bag that belongs here into the store.
fn fill(host: &mut dyn ServerHost, player: PlayerRef, name: &str, stock: &mut Stock) -> Option<()> {
    let before = bag::read(host, player)?;
    let mut after = before.clone();
    for slot in &mut after {
        if let Some(stack) = slot.take_if(|stack| fits(host, name, stack)) {
            let went = add(stock, &stack, stack.count());
            *slot = of(&stack, stack.count() - went);
        }
    }
    write(host, player, &before, after)
}

const HEIGHT: f32 = 184.;
/// The bottom of the places. A gauge and a number stand below each one.
const SHELF: f32 = 55.;
const BUTTON: Rect = [65., 72., 104., 16.];
const LOW: u32 = 0xff5fbf4a;
const ALMOST_FULL: u32 = 0xffd9a441;

/// A place with its gauge. Many kinds stand closer together.
fn place_at(kinds: usize, place: usize) -> Rect {
    let (step, size) = if kinds > 6 { (20., 18.) } else { (27., 26.) };
    let left = (WIDTH - kinds as f32 * step) / 2. + place as f32 * step;
    let left = (left + (step - size) / 2.).round();
    [left, SHELF - size, size, size]
}
fn place_under(kinds: usize, at: [f32; 2]) -> Option<usize> {
    (0..kinds).find(|&place| {
        let [x, y, w, h] = place_at(kinds, place);
        within([x, y, w, h + 6.], at)
    })
}

/// The contents of the store behind an open menu, as the client knows them.
fn seen(host: &dyn ClientHost, pos: Option<Pos>) -> Option<Stock> {
    let level = host.local_player()?.entity().level(host)?;
    Some(store(host, level, pos?)?.stock(host))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_press_finds_its_way_back() {
        for place in 0..STORES.iter().map(|s| s.1).max().unwrap() {
            for press in [
                Press::Left(place),
                Press::Right(place),
                Press::Quick(place),
                Press::All,
            ] {
                assert_eq!(Press::from(press.id()), Some(press));
            }
        }
        assert_eq!(Press::from(-1), None);
    }

    #[test]
    fn the_bag_follows_the_slots_of_the_block() {
        let slots: Vec<_> = (0..38).filter_map(|slot| bag_slot(slot, 1)).collect();
        assert_eq!(slots, (9..36).chain(0..9).collect::<Vec<_>>());
    }

    #[test]
    fn the_places_of_every_store_fit_on_its_panel() {
        for &(name, kinds) in STORES {
            let mut last = 7.;
            for place in 0..kinds {
                let [x, y, w, h] = place_at(kinds, place);
                assert!(x >= last && x + w <= WIDTH - 7., "{name}");
                // The caption stays clear above, the button below the numbers.
                assert!(y >= 27. && y + h + 16. <= BUTTON[1], "{name}");
                assert_eq!(place_under(kinds, [x, y]), Some(place));
                last = x + w;
            }
            assert_eq!(place_under(kinds, [3., SHELF]), None);
        }
    }

    #[test]
    fn contents_move_out_of_the_components() {
        let stock = || Tag::List(vec![Tag::Compound(Compound::new())]);
        let old = Compound::from([(STOCK.into(), stock())]);
        let components = Compound::from([
            (CUSTOM.into(), Tag::Compound(old)),
            ("minecraft:custom_name".into(), Tag::String("Bread".into())),
        ]);
        let data = Compound::from([("components".into(), Tag::Compound(components))]);
        let data = unpacked(data, stock());
        assert_eq!(data.get(&STOCK.into()), Some(&stock()));
        let Some(Tag::Compound(left)) = data.get(&"components".into()) else {
            panic!("the name of the store is gone");
        };
        assert!(!left.contains_key(&CUSTOM.into()) && left.len() == 1);
    }

    #[test]
    fn a_store_is_known_by_its_block() {
        for store in STORES {
            let state = format!("furnitureanddecor:{}[facing=south]", store.0);
            assert_eq!(name_of(&state), Some(store));
        }
        assert!(name_of("furnitureanddecor:book_stack[facing=south]").is_none());
        assert!(name_of("minecraft:barrel[facing=up]").is_none());
    }
}
