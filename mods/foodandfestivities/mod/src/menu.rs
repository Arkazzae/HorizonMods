//! The windows of the kitchen table and the stove.
use super::{
    ID,
    bag::nearby,
    generated::{JOBS, RECIPES},
    kitchen::*,
    larder,
    pot::{self, Inside},
    workbench::*,
};
use mod_api::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Panel(pub &'static str);
/// The open tab of the stove, and the recipe that somebody looked at last.
static JOB: AtomicUsize = AtomicUsize::new(0);
static PICK: AtomicUsize = AtomicUsize::new(0);

const CUPBOARD: &str = "foodandfestivities:sign/cupboard";
const FULL_HEAT: u8 = 8;

/// The stove opens at its soups when somebody clicks the pot on it.
pub fn show_soups() {
    if let Some(job) = JOBS.iter().position(|(name, _)| *name == "cooking") {
        JOB.store(job, Ordering::Relaxed);
    }
}

impl Panel {
    /// The table has no tabs.
    fn left(&self) -> f32 {
        if uses_heat(self.0) { EDGE } else { 0. }
    }
    fn job(&self) -> usize {
        if uses_heat(self.0) {
            JOB.load(Ordering::Relaxed)
        } else {
            0
        }
    }
    /// The recipes of the open tab, if this world has everything for them.
    fn choices(&self, host: &dyn ClientHost) -> Vec<usize> {
        let job = self.job();
        let known = |ids: &&[&str]| ids.is_empty() || ids.iter().any(|id| stack(host, id).is_some());
        let here = |r: &super::Recipe| {
            r.station == self.0 && r.job == job && r.slots.iter().all(|ids| known(ids))
        };
        let all = RECIPES.iter().enumerate();
        all.filter(|(_, r)| here(r)).map(|(i, _)| i).collect()
    }
    fn fuel(&self) -> Rect {
        [self.left() + 150., 82., CELL, CELL]
    }
}

fn selected(choices: &[usize]) -> Option<usize> {
    let picked = PICK.load(Ordering::Relaxed);
    let known = choices.iter().find(|&&i| i == picked);
    known.or(choices.first()).copied()
}
fn text(host: &dyn ClientHost, id: &str) -> String {
    host.translate(&format!("container.{ID}.{id}"))
        .unwrap_or_else(|| id.to_string())
}
/// Where the open station stands.
fn place(host: &dyn ClientHost) -> Option<(LevelRef, [i32; 3])> {
    let data = host.screen_extra_data()?;
    let pos = data.as_chunks::<4>().0.first_chunk::<3>()?;
    let level = host.local_player()?.entity().level(host)?;
    Some((level, pos.map(i32::from_le_bytes)))
}
/// The pot on the open station.
fn pot(host: &dyn ClientHost) -> Option<Inside> {
    let (level, pos) = place(host)?;
    pot::look(host, level, pot::above(pos))
}
/// How many servings the coals of the open station still last.
fn embers(host: &dyn ClientHost) -> Option<u8> {
    let (level, pos) = place(host)?;
    let state = host.block_state_string(level.block_state(host, pos)?)?;
    Some(heat(&state))
}

#[mod_api::horizon_part]
impl MenuPart for Panel {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(screen(self.left(), HEIGHT))
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, e: &mut MenuScreenDrawEvent<'_>) {
        let left = self.left();
        let mut sheet = Sheet::new(&mut *e.draw, e.origin, host.cursor());
        let title = if uses_heat(self.0) {
            let icons = JOBS.iter().map(|(_, icon)| stack(host, icon));
            sheet.tabs(&icons.collect::<Vec<_>>(), self.job(), HEIGHT);
            text(host, JOBS[self.job()].0)
        } else {
            sheet.panel([0., 0., WIDTH, HEIGHT]);
            host.translate(&format!("block.{ID}.{}", self.0))
                .unwrap_or_default()
        };
        sheet.text(&title, [left + 8., 6.], 160., INK);
        sheet.bag(host, left, HEIGHT);

        let choices = self.choices(host);
        let well = Well::new(left, choices.len(), 0);
        sheet.well(&well);
        let Some(pick) = selected(&choices) else {
            return;
        };
        let embers = embers(host).unwrap_or(0);
        let bag = host.local_inventory().unwrap_or_default();
        let bag: Vec<_> = bag.into_iter().take(36).collect();
        let around = larder::seen();
        let all = at_hand(host, &bag, &around);
        let stars = host.setting_bool("stars").unwrap_or(true);
        for (i, &index) in choices.iter().enumerate() {
            let recipe = &RECIPES[index];
            let Some(made) = stack(host, recipe.output) else {
                continue;
            };
            let ready = covers(&all, recipe, embers);
            let place = sheet.entry(&well, i, &made, index == pick, ready);
            if let Some([x, y, ..]) = place.filter(|_| stars && crate::journal::untried(recipe.output)) {
                sheet.sprite("foodandfestivities:sign/star", [x + 9., y + 1., 7., 7.]);
            }
        }

        let recipe = &RECIPES[pick];
        let preview = plan(host, bag, around, recipe, embers, pot(host).as_ref());
        for (i, ids) in recipe.slots.iter().enumerate() {
            let got = preview.grid[i].as_ref();
            let shown = got.map(|got| got.stack.clone());
            let need = Need {
                stack: shown.or_else(|| ids.iter().find_map(|id| stack(host, id))),
                missing: got.is_none() && !ids.is_empty(),
                sign: got.is_some_and(|got| got.nearby).then_some(CUPBOARD),
            };
            sheet.need(grid(left, i), &need);
        }
        sheet.arrow([left + 69., 83.]);
        let status = preview.status();
        let ready = status == "cook";
        let made = stack(host, recipe.output);
        sheet.result(output(left), made.as_ref(), recipe.count, ready);
        if uses_heat(self.0) {
            let place = self.fuel();
            let [x, y, ..] = place;
            let held = FUEL.iter().any(|id| all.contains_key(*id));
            sheet.need(
                place,
                &Need {
                    missing: !preview.has_fuel,
                    ..Need::default()
                },
            );
            if let Some(coal) = stack(host, FUEL[0]) {
                sheet.item(&coal, place, 1, held);
            }
            sheet.sprite("foodandfestivities:sign/flame_off", [x - 18., y + 2., 12., 12.]);
            let rows = (f32::from(embers) / f32::from(FULL_HEAT) * 14.).ceil();
            let flame = [x - 19., y + 1., 14., 14.];
            sheet.rising("container/furnace/lit_progress", flame, rows);
        }
        let label = Text::translate(format!("container.{ID}.{status}"), vec![]);
        sheet.button(button(left), &label, ready);
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        e: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let click = |sound| {
            host.play_local_sound(&SoundPlay::ui(sound), 0);
        };
        if uses_heat(self.0)
            && let Some(job) = tab_at(JOBS.len(), e.at)
        {
            if JOB.swap(job, Ordering::Relaxed) != job {
                click("minecraft:ui.button.click");
            }
            return None;
        }
        let left = self.left();
        let choices = self.choices(host);
        if let Some(i) = Well::new(left, choices.len(), 0).find(e.at) {
            PICK.store(choices[i], Ordering::Relaxed);
            click("minecraft:ui.stonecutter.select_recipe");
            return None;
        }
        (within(button(left), e.at) || within(output(left), e.at))
            .then(|| selected(&choices))?
            .map(|i| i as i32)
    }

    fn menu_screen_tooltip(&self, host: &dyn ClientHost, e: &mut MenuScreenTooltipEvent<'_>) {
        let name = |id: &str| Some(host.hover_name(&stack(host, id)?));
        if uses_heat(self.0)
            && let Some(job) = tab_at(JOBS.len(), e.at)
        {
            e.lines.push(text(host, JOBS[job].0));
            return;
        }
        let left = self.left();
        let choices = self.choices(host);
        if let Some(i) = Well::new(left, choices.len(), 0).find(e.at) {
            e.lines.extend(name(RECIPES[choices[i]].output));
            return;
        }
        let Some(pick) = selected(&choices) else {
            return;
        };
        let recipe = &RECIPES[pick];
        if within(output(left), e.at) {
            e.lines.extend(name(recipe.output));
            if let Some(inside) = pot(host).filter(|_| recipe.pot) {
                e.lines.push(text(host, "pot").replacen("%s", &inside.left.to_string(), 1));
            }
        }
        let around = larder::seen();
        let near = |ids: &[&str]| {
            let count: u32 = ids.iter().filter_map(|id| around.get(*id)).sum();
            (count > 0).then(|| text(host, "near").replace("%s", &count.to_string()))
        };
        if let Some(i) = (0..9).find(|&i| within(grid(left, i), e.at)) {
            let ids = recipe.slots[i];
            e.lines.extend(ids.iter().filter_map(|id| name(id)));
            e.lines.extend(near(ids));
            let extra = ids.iter().filter(|id| id.starts_with("angler:")).count();
            if extra > 0 && !host.is_loaded("angler") {
                let line = text(host, "angler").replace("%s", &extra.to_string());
                e.lines.push(line);
            }
        }
        let [x, y, w, h] = self.fuel();
        if uses_heat(self.0) && within([x - 19., y, w + 19., h], e.at) {
            let embers = embers(host).unwrap_or(0).to_string();
            e.lines.push(text(host, "fuel"));
            e.lines.push(text(host, "heat").replacen("%s", &embers, 1));
            e.lines.extend(near(FUEL));
        }
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, e: &mut MenuButtonClickEvent<'_>) {
        let click = &e.context;
        if let Some(pos) = click.pos
            && craft(host, click.player, pos, self.0, click.id).is_none()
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
    fn every_tab_fits_into_its_well() {
        let count = |station, job| {
            let here = |r: &&crate::Recipe| r.station == station && r.job == job;
            RECIPES.iter().filter(here).count()
        };
        assert!((1..=27).contains(&count("table", 0)));
        for job in 0..JOBS.len() {
            assert!((1..=27).contains(&count("stove", job)));
        }
        let all: usize = (0..JOBS.len()).map(|job| count("stove", job)).sum();
        assert_eq!(all + count("table", 0), RECIPES.len());
    }
}
