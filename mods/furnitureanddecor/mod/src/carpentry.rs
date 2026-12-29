//! The carpentry table. Tabs of recipes sit above a 3 × 3 grid that fills itself
//! from the inventory, so nothing has to be laid out by hand.
use crate::interactive::{RECIPES, Recipe, TABS};
use mod_api::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

const ID: &str = "furnitureanddecor:carpentry_table";
/// Added to a recipe's number to make as many as fit in one stack.
const BULK: i32 = 1 << 16;

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(ID);
    r.block_part(block, Table);
    r.menu_part(ID, Panel);
}

type Inventory = Vec<Option<ItemStack>>;

fn key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(id).ok()?)
}

/// Removes one item of the first kind that is there.
fn take(slots: &mut Inventory, kinds: &[ItemKey]) -> Option<ItemStack> {
    for kind in kinds {
        let found = |s: &&mut Option<ItemStack>| s.as_ref().is_some_and(|s| s.item() == *kind);
        let Some(slot) = slots.iter_mut().find(found) else {
            continue;
        };
        let stack = slot.as_mut()?;
        let mut one = stack.clone();
        one.set_count(1).ok()?;
        match stack.count() {
            1 => *slot = None,
            n => stack.set_count(n - 1).ok()?,
        }
        return Some(one);
    }
    None
}

fn insert(slots: &mut Inventory, made: &ItemStack, limit: u32) -> Option<()> {
    let mut left = made.count();
    for stack in slots.iter_mut().flatten() {
        if left > 0 && stack.is_stackable_with(made) {
            let n = left.min(limit.saturating_sub(stack.count()));
            stack.set_count(stack.count() + n).ok()?;
            left -= n;
        }
    }
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) {
        if left == 0 {
            break;
        }
        let mut stack = made.clone();
        stack.set_count(left.min(limit)).ok()?;
        left -= stack.count();
        *slot = Some(stack);
    }
    (left == 0).then_some(())
}

struct Plan {
    grid: [Option<ItemStack>; 9],
    enough: bool,
    after: Option<Inventory>,
}

fn plan(host: &dyn Host, mut slots: Inventory, recipe: &Recipe) -> Plan {
    let mut enough = true;
    let grid = recipe.slots.map(|ids| {
        let kinds: Vec<_> = ids.iter().filter_map(|id| key(host, id)).collect();
        let got = take(&mut slots, &kinds);
        enough &= ids.is_empty() || got.is_some();
        got
    });
    let after = enough
        .then(|| {
            let item = key(host, recipe.output)?;
            let mut made = ItemStack::of(item);
            made.set_count(recipe.count).ok()?;
            insert(&mut slots, &made, host.max_stack_size(item)?.max(1))?;
            Some(slots)
        })
        .flatten();
    Plan {
        grid,
        enough,
        after,
    }
}

/// Whether `stock` covers a recipe. Cheap enough to ask for a whole tab every frame.
fn covers(host: &dyn Host, mut stock: HashMap<ItemKey, u32>, recipe: &Recipe) -> bool {
    recipe.slots.iter().all(|ids| {
        ids.is_empty()
            || ids.iter().any(|id| {
                let left = key(host, id).and_then(|kind| stock.get_mut(&kind));
                left.filter(|n| **n > 0).map(|n| *n -= 1).is_some()
            })
    })
}

fn nearby(eye: [f64; 3], pos: [i32; 3]) -> bool {
    let far = |i: usize| (eye[i] - f64::from(pos[i]) - 0.5).powi(2);
    far(0) + far(1) + far(2) <= 64.0
}

/// Answers a press of the button. None means that the table is gone or out of reach.
fn craft(host: &mut dyn ServerHost, who: u128, pos: [i32; 3], button: i32) -> Option<()> {
    let recipe = RECIPES.get(usize::try_from(button % BULK).ok()?)?;
    let player = host.player(who)?;
    let entity = player.entity();
    let level = entity.level(host)?;
    let state = host.block_state_string(level.block_state(host, pos)?)?;
    if !state.starts_with(ID)
        || player.is_spectator(host)?
        || !entity.is_alive(host)?
        || !nearby(entity.eye_position(host)?, pos)
    {
        return None;
    }
    let mut before: Inventory = vec![None; 36];
    for (i, stack) in player.inventory_slots(host)? {
        if let Some(slot) = before.get_mut(i as usize) {
            *slot = Some(stack);
        }
    }
    let times = if button >= BULK {
        host.max_stack_size(key(host, recipe.output)?)? / recipe.count
    } else {
        1
    };
    let mut after = before.clone();
    for _ in 0..times.max(1) {
        match plan(host, after.clone(), recipe).after {
            Some(next) => after = next,
            None => break,
        }
    }
    if after == before {
        return Some(());
    }
    // All stacks are planned before the first one changes.
    host.transaction(|host, _| {
        for (i, (old, new)) in before.iter().zip(after).enumerate() {
            if *old != new {
                player
                    .set_inventory_slot(host, i as u32, new)
                    .map_err(|_| ())?;
            }
        }
        Ok::<_, ()>(())
    })
    .ok()?;
    let at = pos.map(|v| f64::from(v) + 0.5);
    let sound = "minecraft:block.wood.place";
    level.play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.1);
    Some(())
}

fn menu_key(host: &dyn Host, menu: &str) -> Option<MenuKey> {
    let id = |name| Identifier::parse(name).ok();
    let slot = host.registry_protocol_id(&id("minecraft:menu")?, &id(menu)?)?;
    host.menu_keys().get(usize::try_from(slot).ok()?).copied()
}

struct Table;

impl Table {
    fn open(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        if player.is_secondary_use_active(host) == Some(true) {
            return None;
        }
        let menu = menu_key(host, ID)?;
        let title = Text::translate("block.furnitureanddecor.carpentry_table", vec![]);
        let at = Some(click.pos);
        let _ = player.open_mod_menu(host, menu, title, vec![], at, MenuReplace::CloseFirst);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Table {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::open(host, event.click)
    }
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::open(host, event.click)
    }
}

static TAB: AtomicUsize = AtomicUsize::new(0);
static PICK: AtomicUsize = AtomicUsize::new(0);

/// The tabs hang off the left edge of the panel, as on the recipe book.
const EDGE: f32 = 31.;
const SIZE: [f32; 2] = [176., 223.];
const CELL: f32 = 18.;
const LIST: [f32; 2] = [EDGE + 7., 17.];
const GRID: [f32; 2] = [EDGE + 7., 74.];
const OUTPUT: [f32; 4] = [EDGE + 107., 76., 26., 26.];
const BUTTON: [f32; 4] = [EDGE + 71., 108., 98., 20.];
const INVENTORY: [f32; 2] = [EDGE + 8., 141.];

fn cell(from: [f32; 2], columns: usize, i: usize) -> [f32; 4] {
    let [x, y] = [i % columns, i / columns].map(|n| n as f32 * CELL);
    [from[0] + x, from[1] + y, CELL, CELL]
}
fn tab(i: usize) -> [f32; 4] {
    [0., 4. + i as f32 * 27., 35., 27.]
}
fn within([x, y, w, h]: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}
/// The recipes on the open tab, numbered as in `RECIPES`.
fn listed() -> impl Iterator<Item = (usize, &'static Recipe)> {
    let open = TAB.load(Ordering::Relaxed);
    RECIPES
        .iter()
        .enumerate()
        .filter(move |(_, r)| r.tab == open)
}
fn label(id: &str) -> Text {
    Text::translate(format!("furnitureanddecor.carpentry.{id}"), vec![])
}
/// The game's own container panel, drawn at any size.
fn panel(d: &mut dyn DrawContext, [x, y, w, h]: [f32; 4]) {
    const BLACK: u32 = 0xff000000;
    const LIGHT: u32 = 0xffffffff;
    const DARK: u32 = 0xff555555;
    const FACE: u32 = 0xffc6c6c6;
    for (rect, colour) in [
        ([x + 2., y, w - 4., h], BLACK),
        ([x + 1., y + 1., w - 2., h - 2.], BLACK),
        ([x, y + 2., w, h - 4.], BLACK),
        ([x + 2., y + 1., w - 5., h - 3.], LIGHT),
        ([x + 1., y + 2., w - 3., h - 5.], LIGHT),
        ([x + 3., y + 3., w - 4., h - 5.], DARK),
        ([x + 3., y + 3., w - 5., h - 4.], DARK),
        ([x + 3., y + 3., w - 6., h - 6.], FACE),
        ([x + w - 3., y + 2., 1., 1.], FACE),
        ([x + 2., y + h - 3., 1., 1.], FACE),
    ] {
        d.fill(rect, colour);
    }
}

struct Panel;

#[mod_api::horizon_part]
impl MenuPart for Panel {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: EDGE + SIZE[0],
            height: SIZE[1],
            // A menu needs one slot of its own. This one stays out of sight.
            slots: vec![Some([-10_000.; 2])],
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, e: &mut MenuScreenDrawEvent<'_>) {
        let [x, y] = e.origin;
        let on = |[u, v, w, h]: [f32; 4]| [x + u, y + v, w, h];
        let cursor = host.cursor();
        let at = [cursor[0] - x, cursor[1] - y];
        let d = &mut *e.draw;
        let slots = host.local_inventory().unwrap_or_default();
        let mut stock = HashMap::new();
        for stack in slots.iter().flatten() {
            *stock.entry(stack.item()).or_insert(0) += stack.count();
        }
        let open = TAB.load(Ordering::Relaxed);
        let picked = PICK.load(Ordering::Relaxed);
        let recipe = &RECIPES[picked];
        let preview = plan(host, slots, recipe);
        let sprite = |d: &mut dyn DrawContext, name: &str, rect: [f32; 4]| {
            d.sprite(name, [0., 0., rect[2], rect[3]], on(rect), None);
        };
        let icon = |d: &mut dyn DrawContext, id: &str, rect: [f32; 4], tint: u32, count: u32| {
            if let Some(item) = key(host, id) {
                let [u, v, w, h] = on(rect);
                let at = [u + (w - 16.) / 2., v + (h - 16.) / 2.];
                let text = (count > 1).then(|| count.to_string());
                d.gui_draw_item_tinted(&ItemStack::of(item), at, text.as_deref(), tint);
            }
        };

        for i in (0..TABS.len()).filter(|i| *i != open) {
            sprite(d, "recipe_book/tab", tab(i));
        }
        panel(d, on([EDGE, 0., SIZE[0], SIZE[1]]));
        sprite(d, "recipe_book/tab_selected", tab(open));
        for (i, (_, id)) in TABS.iter().enumerate() {
            icon(d, id, tab(i), u32::MAX, 1);
        }
        let title = host
            .translate(&format!("furnitureanddecor.carpentry.{}", TABS[open].0))
            .unwrap_or_default();
        d.text(&title, [x + LIST[0] + 1., y + 6.], 0xff404040, false);

        for i in 0..27 {
            sprite(d, "container/slot", cell(LIST, 9, i));
        }
        for (i, (index, listed)) in listed().enumerate() {
            let rect = cell(LIST, 9, i);
            let [u, v, ..] = on(rect);
            if index == picked {
                d.fill([u + 1., v + 1., 16., 16.], 0xffe0c068);
            }
            // Recipes that are still missing something fade into the slot.
            let ready = covers(host, stock.clone(), listed);
            icon(
                d,
                listed.output,
                rect,
                if ready { u32::MAX } else { 0x60ffffff },
                1,
            );
            if within(rect, at) {
                d.fill([u + 1., v + 1., 16., 16.], 0x80ffffff);
            }
        }

        for (i, ids) in recipe.slots.iter().enumerate() {
            let rect = cell(GRID, 3, i);
            sprite(d, "container/slot", rect);
            let Some(first) = ids.first() else { continue };
            if preview.grid[i].is_none() {
                let [u, v, ..] = on(rect);
                d.fill([u + 1., v + 1., 16., 16.], 0x60e04030);
            }
            let used = preview.grid[i]
                .as_ref()
                .and_then(|got| ids.iter().find(|id| key(host, id) == Some(got.item())));
            icon(d, used.unwrap_or(first), rect, u32::MAX, 1);
        }
        // The arrow of a crafting grid, one column at a time.
        let [u, v] = [x + GRID[0] + 63., y + OUTPUT[1] + 5.];
        d.fill([u, v + 6., 14., 3.], 0xff8b8b8b);
        for i in 0..8 {
            let i = i as f32;
            d.fill([u + 14. + i, v + i, 1., 15. - 2. * i], 0xff8b8b8b);
        }
        let [u, v, w, h] = on(OUTPUT);
        d.fill([u, v, w, h], 0xffffffff);
        d.fill([u, v, w - 1., h - 1.], 0xff373737);
        d.fill([u + 1., v + 1., w - 2., h - 2.], 0xff8b8b8b);
        icon(d, recipe.output, OUTPUT, u32::MAX, recipe.count);
        let (status, ready) = match (&preview.after, preview.enough) {
            (Some(_), _) => ("craft", true),
            (None, true) => ("full", false),
            (None, false) => ("missing", false),
        };
        let hovered = ready && within(BUTTON, at);
        let _ = d.widget_button(on(BUTTON), &label(status), ready, hovered);

        let bag = host.translate("container.inventory").unwrap_or_default();
        let line = [x + INVENTORY[0], y + INVENTORY[1] - 10.];
        d.text(&bag, line, 0xff404040, false);
        for i in 0..36 {
            let [u, v] = [INVENTORY[0] - 1., INVENTORY[1] - 1.];
            let mut rect = cell([u, v], 9, i);
            rect[1] += if i >= 27 { 4. } else { 0. };
            sprite(d, "container/slot", rect);
        }
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        e: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let click = |sound| {
            host.play_local_sound(&SoundPlay::ui(sound), 0);
        };
        if let Some(i) = (0..TABS.len()).find(|&i| within(tab(i), e.at) && e.at[0] < EDGE) {
            if TAB.swap(i, Ordering::Relaxed) != i
                && let Some((first, _)) = listed().next()
            {
                PICK.store(first, Ordering::Relaxed);
                click("minecraft:ui.button.click");
            }
            return None;
        }
        for (i, (index, _)) in listed().enumerate() {
            if within(cell(LIST, 9, i), e.at) {
                PICK.store(index, Ordering::Relaxed);
                click("minecraft:ui.stonecutter.select_recipe");
                return None;
            }
        }
        if !within(BUTTON, e.at) && !within(OUTPUT, e.at) {
            return None;
        }
        let picked = PICK.load(Ordering::Relaxed);
        let slots = host.local_inventory()?;
        plan(host, slots, &RECIPES[picked]).after?;
        let bulk = if host.modifiers().shift() { BULK } else { 0 };
        Some(picked as i32 + bulk)
    }

    fn menu_screen_tooltip(&self, host: &dyn ClientHost, e: &mut MenuScreenTooltipEvent<'_>) {
        let name = |id: &str| Some(host.hover_name(&ItemStack::of(key(host, id)?)));
        if let Some(i) = (0..TABS.len()).find(|&i| within(tab(i), e.at) && e.at[0] < EDGE) {
            let name = format!("furnitureanddecor.carpentry.{}", TABS[i].0);
            e.lines.extend(host.translate(&name));
        }
        for (i, (_, recipe)) in listed().enumerate() {
            if within(cell(LIST, 9, i), e.at) {
                e.lines.extend(name(recipe.output));
            }
        }
        let recipe = &RECIPES[PICK.load(Ordering::Relaxed)];
        for (i, ids) in recipe.slots.iter().enumerate() {
            if within(cell(GRID, 3, i), e.at) {
                e.lines.extend(ids.iter().filter_map(|id| name(id)));
            }
        }
        if within(OUTPUT, e.at) {
            e.lines.extend(name(recipe.output));
        }
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, e: &mut MenuButtonClickEvent<'_>) {
        let click = &e.context;
        if let Some(pos) = click.pos
            && craft(host, click.player, pos, click.id).is_none()
        {
            host.close_menu(click.player);
        }
    }

    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        e: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        e.valid &= e.pos.is_some_and(|pos| nearby(e.eye, pos));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tab_opens_on_a_recipe_of_its_own() {
        for i in 0..TABS.len() {
            let shown = RECIPES.iter().filter(|r| r.tab == i).count();
            assert!((1..=27).contains(&shown));
        }
        assert!(RECIPES.len() < BULK as usize);
    }

    #[test]
    fn controls_stay_on_the_panel_and_apart() {
        let mut rects = vec![OUTPUT, BUTTON];
        rects.extend((0..27).map(|i| cell(LIST, 9, i)));
        rects.extend((0..9).map(|i| cell(GRID, 3, i)));
        for (i, a) in rects.iter().enumerate() {
            assert!(a[0] >= EDGE && a[0] + a[2] <= EDGE + SIZE[0]);
            assert!(a[1] + a[3] < INVENTORY[1] - 10.);
            for b in &rects[..i] {
                let apart = |k: usize| a[k] + a[k + 2] <= b[k] || b[k] + b[k + 2] <= a[k];
                assert!(apart(0) || apart(1));
            }
        }
        let last = tab(TABS.len() - 1);
        assert!(last[1] + last[3] <= SIZE[1]);
    }
}
