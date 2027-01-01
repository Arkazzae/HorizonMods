//! The carpentry table. Tabs of recipes sit above a 3 × 3 grid that fills itself
//! from the inventory, so nothing has to be laid out by hand.
use crate::bag::{self, Bag, nearby};
use crate::interactive::{RECIPES, Recipe, TABS};
use crate::workbench::*;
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

fn key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(id).ok()?)
}

/// Removes one item of the first kind that is there.
fn take(slots: &mut Bag, kinds: &[ItemKey]) -> Option<ItemStack> {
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

struct Plan {
    grid: [Option<ItemStack>; 9],
    enough: bool,
    after: Option<Bag>,
}

fn plan(host: &dyn Host, mut slots: Bag, recipe: &Recipe) -> Plan {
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
            let made = bag::of(&ItemStack::of(item), recipe.count)?;
            bag::insert(&mut slots, &made, host.max_stack_size(item)?.max(1))?;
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

/// Answers a press of the button. None means that the table is gone or out of reach.
fn craft(host: &mut dyn ServerHost, who: u128, pos: [i32; 3], button: i32) -> Option<()> {
    let recipe = RECIPES.get(usize::try_from(button % BULK).ok()?)?;
    let player = bag::worker(host, who, pos)?;
    let level = player.entity().level(host)?;
    let state = host.block_state_string(level.block_state(host, pos)?)?;
    if !state.starts_with(ID) {
        return None;
    }
    let before = bag::read(host, player)?;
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
    host.transaction(|host, _| bag::write(host, player, &before, after))
        .ok()?;
    let at = pos.map(|v| f64::from(v) + 0.5);
    let sound = "minecraft:block.wood.place";
    level.play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.1);
    Some(())
}

struct Table;

impl Table {
    fn open(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        if player.is_secondary_use_active(host) == Some(true) {
            return None;
        }
        let menu = bag::menu(host, ID)?;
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

/// The recipes on the open tab, numbered as in `RECIPES`.
fn listed() -> impl Iterator<Item = (usize, &'static Recipe)> {
    let open = TAB.load(Ordering::Relaxed);
    RECIPES
        .iter()
        .enumerate()
        .filter(move |(_, r)| r.tab == open)
}
fn well() -> Well {
    Well::new(EDGE, listed().count(), 0)
}
fn label(id: &str) -> Text {
    Text::translate(format!("furnitureanddecor.carpentry.{id}"), vec![])
}
struct Panel;

#[mod_api::horizon_part]
impl MenuPart for Panel {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(screen(EDGE, HEIGHT))
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, e: &mut MenuScreenDrawEvent<'_>) {
        let slots = host.local_inventory().unwrap_or_default();
        let mut stock = HashMap::new();
        for stack in slots.iter().flatten() {
            *stock.entry(stack.item()).or_insert(0) += stack.count();
        }
        let icon = |id: &str| Some(ItemStack::of(key(host, id)?));
        let open = TAB.load(Ordering::Relaxed);
        let picked = PICK.load(Ordering::Relaxed);
        let recipe = &RECIPES[picked];
        let preview = plan(host, slots, recipe);

        let mut sheet = Sheet::new(&mut *e.draw, e.origin, host.cursor());
        let icons: Vec<_> = TABS.iter().map(|(_, id)| icon(id)).collect();
        sheet.tabs(&icons, open, HEIGHT);
        let title = host.translate(&format!("furnitureanddecor.carpentry.{}", TABS[open].0));
        sheet.text(&title.unwrap_or_default(), [EDGE + 8., 6.], 160., INK);
        sheet.bag(host, EDGE, HEIGHT);

        let well = well();
        sheet.well(&well);
        for (i, (index, listed)) in listed().enumerate() {
            if let Some(made) = icon(listed.output) {
                // Recipes that are still missing something fade.
                let ready = covers(host, stock.clone(), listed);
                sheet.entry(&well, i, &made, index == picked, ready);
            }
        }
        for (i, ids) in recipe.slots.iter().enumerate() {
            let got = preview.grid[i].clone();
            let need = Need {
                missing: got.is_none() && !ids.is_empty(),
                stack: got.or_else(|| icon(ids.first()?)),
                sign: None,
            };
            sheet.need(grid(EDGE, i), &need);
        }
        sheet.arrow([EDGE + 69., 83.]);
        let (status, ready) = match (&preview.after, preview.enough) {
            (Some(_), _) => ("craft", true),
            (None, true) => ("full", false),
            (None, false) => ("missing", false),
        };
        let made = icon(recipe.output);
        sheet.result(output(EDGE), made.as_ref(), recipe.count, ready);
        sheet.button(button(EDGE), &label(status), ready);
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        e: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let click = |sound| {
            host.play_local_sound(&SoundPlay::ui(sound), 0);
        };
        if let Some(i) = tab_at(TABS.len(), e.at) {
            if TAB.swap(i, Ordering::Relaxed) != i
                && let Some((first, _)) = listed().next()
            {
                PICK.store(first, Ordering::Relaxed);
                click("minecraft:ui.button.click");
            }
            return None;
        }
        if let Some((index, _)) = well().find(e.at).and_then(|i| listed().nth(i)) {
            PICK.store(index, Ordering::Relaxed);
            click("minecraft:ui.stonecutter.select_recipe");
            return None;
        }
        if !within(button(EDGE), e.at) && !within(output(EDGE), e.at) {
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
        if let Some(i) = tab_at(TABS.len(), e.at) {
            let name = format!("furnitureanddecor.carpentry.{}", TABS[i].0);
            e.lines.extend(host.translate(&name));
        }
        if let Some((_, recipe)) = well().find(e.at).and_then(|i| listed().nth(i)) {
            e.lines.extend(name(recipe.output));
        }
        let recipe = &RECIPES[PICK.load(Ordering::Relaxed)];
        for (i, ids) in recipe.slots.iter().enumerate() {
            if within(grid(EDGE, i), e.at) {
                e.lines.extend(ids.iter().filter_map(|id| name(id)));
            }
        }
        if within(output(EDGE), e.at) {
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
        // Every tab has its place beside the panel.
        assert_eq!(tab_at(TABS.len(), [5., 27. * TABS.len() as f32]), Some(TABS.len() - 1));
        assert!(4. + 27. * TABS.len() as f32 <= HEIGHT);
    }
}
