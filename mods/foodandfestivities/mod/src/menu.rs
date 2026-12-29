use super::{ID, generated::RECIPES, kitchen::*, larder};
use mod_api::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Panel(pub &'static str);
static PICK: AtomicUsize = AtomicUsize::new(0);
fn choices<'a>(host: &'a dyn ClientHost, station: &'a str) -> impl Iterator<Item = usize> + 'a {
    RECIPES
        .iter()
        .enumerate()
        .filter(move |(_, r)| {
            r.station == station
                && r.slots
                    .iter()
                    .all(|ids| ids.is_empty() || ids.iter().any(|id| stack(host, id).is_some()))
        })
        .map(|(i, _)| i)
}
fn selected(host: &dyn ClientHost, station: &str) -> usize {
    let i = PICK.load(Ordering::Relaxed);
    choices(host, station)
        .find(|j| *j == i)
        .unwrap_or_else(|| choices(host, station).next().unwrap())
}
fn at([x, y]: [f32; 2], left: f32, top: f32, w: f32, h: f32) -> bool {
    x >= left && x < left + w && y >= top && y < top + h
}
fn cell(i: usize) -> [f32; 2] {
    [10. + (i % 3) as f32 * 18., 43. + (i / 3) as f32 * 18.]
}
fn text(host: &dyn ClientHost, id: &str) -> String {
    host.translate(&format!("container.{ID}.{id}"))
        .unwrap_or_else(|| id.to_string())
}
fn fuel(host: &dyn ClientHost) -> u8 {
    let Some(data) = host.screen_extra_data() else {
        return 0;
    };
    if data.len() != 12 {
        return 0;
    }
    let pos =
        std::array::from_fn(|i| i32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap()));
    host.local_player()
        .and_then(|p| p.entity().level(host))
        .and_then(|l| l.block_state(host, pos))
        .and_then(|s| host.block_state_string(s))
        .map_or(0, |s| heat(&s))
}
fn panel(
    d: &mut dyn DrawContext,
    [x, y]: [f32; 2],
    w: f32,
    h: f32,
    base: u32,
    bright: u32,
    dark: u32,
) {
    d.fill([x, y, w, h], dark);
    d.fill([x, y, w - 1., h - 1.], bright);
    d.fill([x + 1., y + 1., w - 2., h - 2.], base);
}
fn slot(d: &mut dyn DrawContext, x: f32, y: f32, color: u32) {
    panel(d, [x, y], 18., 18., color, 0xff373737, 0xffffffff);
}
/// Marks an ingredient that comes from a cupboard nearby.
fn shelf(d: &mut dyn DrawContext, x: f32, y: f32) {
    d.fill([x, y, 7., 6.], 0xff3a2411);
    for row in [1., 3.] {
        d.fill([x + 1., y + row, 5., 1.], 0xffb8945f);
    }
    d.fill([x + 1., y + 4., 5., 1.], 0xff82613a);
}
#[mod_api::horizon_part]
impl MenuPart for Panel {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 176.,
            height: 223.,
            inventory_x: 8.,
            inventory_y: 141.,
            slots: vec![Some([-10000., -10000.])],
            own_labels: true,
            own_background: true,
            ..Default::default()
        })
    }
    fn menu_screen_draw(&self, host: &dyn ClientHost, e: &mut MenuScreenDrawEvent<'_>) {
        let [x, y] = e.origin;
        let d = &mut *e.draw;
        let pick = selected(host, self.0);
        let recipe = &RECIPES[pick];
        let h = fuel(host);
        let bag = host.local_inventory().unwrap_or_default();
        let bag: Vec<_> = bag.into_iter().take(36).collect();
        let around = larder::seen();
        let all = at_hand(host, &bag, &around);
        let preview = plan(host, bag, around, recipe, h);
        let can = preview.status() == "cook";
        d.fill([x - 1., y - 1., 178., 225.], 0xff181818);
        panel(d, [x, y], 176., 223., 0xffc6c6c6, 0xffffffff, 0xff555555);
        let title = host
            .translate(&format!("block.{ID}.{}", self.0))
            .unwrap_or_default();
        d.text(&title, [x + 7., y + 6.], 0xff404040, false);
        let stars = host.setting_bool("stars").unwrap_or(true);
        for (i, index) in choices(host, self.0).enumerate() {
            let y = y + (i / 8) as f32 * 20.;
            let l = x + 8. + (i % 8) as f32 * 20.;
            slot(
                d,
                l,
                y + 18.,
                if pick == index {
                    0xffd49b3e
                } else {
                    0xff767676
                },
            );
            if let Some(s) = stack(host, RECIPES[index].output) {
                // Dishes that are still missing something fade into their slot.
                let ready = covers(&all, &RECIPES[index], h);
                let tint = if ready { u32::MAX } else { 0x70ffffff };
                d.gui_draw_item_tinted(&s, [l + 1., y + 19.], Some(""), tint);
                if stars {
                    crate::journal::recipe_star(d, RECIPES[index].output, l + 13., y + 18.);
                }
            }
        }
        let y = y + 20.;
        for (i, ids) in recipe.slots.iter().enumerate() {
            let [u, v] = cell(i);
            let got = &preview.grid[i];
            let missing = got.is_none() && !ids.is_empty();
            slot(
                d,
                x + u,
                y + v,
                if missing { 0xffa55c54 } else { 0xff8b8b8b },
            );
            let shown = got.as_ref().map(|got| got.stack.clone());
            if let Some(mut s) = shown.or_else(|| ids.iter().find_map(|id| stack(host, id))) {
                let _ = s.set_count(1);
                d.item_stack(&s, [x + u + 1., y + v + 1.], 16.);
            }
            if got.as_ref().is_some_and(|got| got.nearby) {
                shelf(d, x + u + 10., y + v + 11.);
            }
        }
        d.text("->", [x + 71., y + 56.], 0xff474747, false);
        panel(
            d,
            [x + 100., y + 45.],
            28.,
            28.,
            0xff828282,
            0xff373737,
            0xffffffff,
        );
        if let Some(s) = stack(host, recipe.output) {
            d.item_stack(&s, [x + 102., y + 47.], 24.);
            if recipe.count > 1 {
                d.text(
                    &recipe.count.to_string(),
                    [x + 121., y + 64.],
                    0xffffffff,
                    true,
                );
            }
        }
        if uses_heat(self.0) {
            slot(
                d,
                x + 144.,
                y + 45.,
                if preview.has_fuel {
                    0xff8b8b8b
                } else {
                    0xffa55c54
                },
            );
            if let Some(s) = stack(host, "minecraft:coal") {
                d.item_stack(&s, [x + 145., y + 46.], 16.);
            }
            d.text(&format!("{h}/8"), [x + 144., y + 66.], 0xff404040, false);
        }
        panel(
            d,
            [x + 69., y + 79.],
            99.,
            18.,
            if can { 0xff456d35 } else { 0xff686868 },
            0xffaaaaaa,
            0xff333333,
        );
        let label = text(host, preview.status());
        let w = d.text_width(&label);
        d.text(&label, [x + 118. - w / 2., y + 84.], 0xffffffff, true);
        d.text(&text(host, "bag"), [x + 8., y + 108.], 0xff404040, false);
        for n in 0..36 {
            slot(
                d,
                x + 7. + (n % 9) as f32 * 18.,
                y + 120. + (n / 9) as f32 * 18. + if n >= 27 { 4. } else { 0. },
                0xff8b8b8b,
            );
        }
    }
    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        e: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        for (i, index) in choices(host, self.0).enumerate() {
            if at(
                e.at,
                8. + (i % 8) as f32 * 20.,
                18. + (i / 8) as f32 * 20.,
                18.,
                18.,
            ) {
                PICK.store(index, Ordering::Relaxed);
                return None;
            }
        }
        (at(e.at, 69., 99., 99., 18.) || at(e.at, 100., 65., 28., 28.))
            .then(|| selected(host, self.0) as i32)
    }
    fn menu_screen_tooltip(&self, host: &dyn ClientHost, e: &mut MenuScreenTooltipEvent<'_>) {
        let r = &RECIPES[selected(host, self.0)];
        let tip = |e: &mut MenuScreenTooltipEvent<'_>, id: &str| {
            if let Some(s) = stack(host, id) {
                e.lines.push(host.hover_name(&s))
            }
        };
        let around = larder::seen();
        let near = |e: &mut MenuScreenTooltipEvent<'_>, ids: &[&str]| {
            let count: u32 = ids.iter().filter_map(|id| around.get(*id)).sum();
            if count > 0 {
                let line = text(host, "near").replace("%s", &count.to_string());
                e.lines.push(line);
            }
        };
        for (i, index) in choices(host, self.0).enumerate() {
            if at(
                e.at,
                8. + (i % 8) as f32 * 20.,
                18. + (i / 8) as f32 * 20.,
                18.,
                18.,
            ) {
                tip(e, RECIPES[index].output);
            }
        }
        let mut extra = 0;
        for (i, ids) in r.slots.iter().enumerate() {
            let [x, y] = cell(i);
            if at(e.at, x, y + 20., 18., 18.) {
                for id in *ids {
                    tip(e, id);
                }
                near(e, ids);
                extra = ids.iter().filter(|id| id.starts_with("angler:")).count();
            }
        }
        if at(e.at, 100., 65., 28., 28.) {
            tip(e, r.output);
        }
        if uses_heat(self.0) && at(e.at, 144., 65., 18., 18.) {
            for id in FUEL {
                tip(e, id);
            }
            near(e, FUEL);
        }
        if extra > 0 && !host.is_loaded("angler") {
            e.lines
                .push(text(host, "angler").replace("%s", &extra.to_string()));
        }
    }
    fn menu_button_click(&self, host: &mut dyn ServerHost, e: &mut MenuButtonClickEvent<'_>) {
        let ctx = &e.context;
        if let Some(pos) = ctx.pos {
            if craft(host, ctx.player, pos, self.0, ctx.id).is_none() {
                host.close_menu(ctx.player);
            }
        }
    }
    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        e: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        if !e.pos.is_some_and(|pos| nearby(e.eye, pos)) {
            e.valid = false
        }
    }
}
