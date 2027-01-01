//! The window of the fishing table. One tab makes rods, the other puts better parts on them.
use crate::{
    bench::{self, BASIC, NONE, Order, SLOTS, Slot},
    catalog::{POLES, STAGES},
    client::{name, tr},
    gear,
    menu::Action,
    rules::{BASE_STRIKE, PARTS, legal},
    wire::*,
    workbench::*,
};
use mod_api::*;

const SIZE: [f32; 2] = [EDGE + WIDTH, HEIGHT];
const TABS: [(&str, &str); 2] = [("make", "angler:cork_rod"), ("upgrade", "angler:reel")];
const SCENES: [&str; 5] = ["water", "lava", "void", "water", "acid"];
const SIGNS: [&str; 3] = ["line", "hook", "reel"];
const BUTTON: Rect = [EDGE + 99., 112., 70., 20.];
const GREEN: u32 = 0xff1f6b2c;
const RED: u32 = 0xff9c2a20;
const QUIET: u32 = 0xff606060;
const MARKED: u32 = 0xffb2c19d;

fn output(fits: bool) -> Rect {
    [EDGE + if fits { 119. } else { 116. }, 74., 26., 26.]
}
fn need(i: usize) -> Rect {
    cell([EDGE + 7., 78.], 9, i)
}
fn part(i: usize) -> Rect {
    [EDGE + 29. + 20. * i as f32, 78., CELL, CELL]
}
fn corner(size: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|i| ((size[i] - SIZE[i]) / 2.).floor())
}
fn sign(name: &str) -> String {
    format!("angler:sign/{name}")
}
/// A translated line with its numbers filled in.
fn filled(h: &dyn ClientHost, key: &str, values: &[&str]) -> String {
    values
        .iter()
        .fold(tr(h, key), |text, value| text.replacen("%s", value, 1))
}
fn line(text: String, colour: &str) -> Text {
    let mut text = Text::literal(text);
    text.style.color = Some(colour.into());
    text
}

pub struct Workshop {
    stage: usize,
    inv: Box<[Slot; SLOTS]>,
    serial: u32,
    creative: bool,
    deepwild: bool,
    /// The second tab is open.
    fits: bool,
    /// The model to make.
    model: usize,
    /// The rod that gets new parts, or the one that a new model uses up.
    selected: u8,
    parts: [u8; 3],
    row: usize,
    /// What the server said last.
    status: Option<&'static str>,
}

impl Workshop {
    pub fn read(r: &mut Reader) -> Option<Self> {
        let stage = r.u8()? as usize;
        STAGES.get(stage)?;
        let status = r.u8()?;
        let selected = r.u8()?;
        let mut m = Self {
            stage,
            inv: Box::new(std::array::from_fn(|_| Slot::default())),
            creative: r.u8()? != 0,
            deepwild: r.u8()? != 0,
            serial: r.u32()?,
            fits: status == FIT,
            model: bench::recipes(false).next()?,
            selected: NONE,
            parts: [0; 3],
            row: 0,
            status: match status {
                0 => None,
                FIT => Some("saved"),
                CRAFT => Some("built"),
                REJECT => Some("changed"),
                _ => return None,
            },
        };
        while !r.0.is_empty() {
            let slot = m.inv.get_mut(r.u8()? as usize)?;
            if slot.n != 0 {
                return None;
            }
            *slot = Slot {
                id: r.text()?,
                n: r.u8()?,
                parts: r.three()?,
                damage: r.u32()?,
            };
            if slot.n == 0 {
                return None;
            }
        }
        if selected != NONE {
            let rod = m.inv.get(usize::from(selected))?;
            gear::rod(&rod.id)?;
            if m.fits {
                m.pick(selected.into());
            }
        }
        m.settle();
        Some(m)
    }

    /// An answer of the server leaves the window on the page where it was.
    pub fn follow(&mut self, old: &Self) {
        // Only an answer about parts names the rod.
        let named = self.fits;
        self.fits = old.fits;
        self.model = old.model;
        self.row = old.row;
        if !named {
            self.drop();
        }
    }

    /// The only plain rod there is needs no choice, and neither does the first one to upgrade.
    fn settle(&mut self) {
        if self.selected != NONE {
            return;
        }
        if self.fits {
            if let Some(&i) = self.owned().first() {
                self.pick(i);
            }
        } else if self.uses_base() {
            let mut plain = self.inv.iter().enumerate().filter(|(_, s)| s.id == BASIC);
            if let (Some((i, rod)), None) = (plain.next(), plain.next())
                && rod.parts == [0; 3]
            {
                self.pick(i);
            }
        }
    }
    fn uses_base(&self) -> bool {
        !self.creative && POLES[self.model].recipe.iter().any(|&(id, _)| id == BASIC)
    }
    fn pick(&mut self, i: usize) {
        self.selected = i as u8;
        self.parts = self.inv[i].parts;
    }
    fn turn(&mut self, fits: bool) {
        self.fits = fits;
        self.row = 0;
        self.drop();
    }
    fn drop(&mut self) {
        self.selected = NONE;
        self.parts = [0; 3];
        self.settle();
    }

    fn owned(&self) -> Vec<usize> {
        let rod = |(i, slot): (usize, &Slot)| gear::rod(&slot.id).map(|_| i);
        self.inv.iter().enumerate().filter_map(rod).collect()
    }
    /// What lies in the well: models to make, or slots with rods.
    fn entries(&self) -> Vec<usize> {
        if self.fits {
            self.owned()
        } else {
            bench::recipes(self.deepwild).collect()
        }
    }
    fn well(&self) -> Well {
        Well::new(EDGE, self.entries().len(), self.row)
    }
    fn held(&self, id: &str) -> u32 {
        let slots = self.inv.iter().filter(|s| s.id == id);
        slots.map(|s| u32::from(s.n)).sum()
    }
    fn rod(&self) -> Option<&Slot> {
        self.inv.get(usize::from(self.selected))
    }
    fn plan(&self, model: usize) -> Result<bench::Craft, &'static str> {
        bench::plan(
            &self.inv,
            self.stage,
            self.creative,
            self.deepwild,
            model,
            self.selected,
        )
    }
    /// Whether a model is within reach, whichever rod it would use up.
    fn ready(&self, model: usize) -> bool {
        let bill = POLES[model].recipe;
        usize::from(POLES[model].stage) <= self.stage
            && (self.creative || bill.iter().all(|&(id, n)| self.held(id) >= n.into()))
    }
    fn changed(&self) -> bool {
        self.rod().is_some_and(|rod| rod.parts != self.parts)
    }

    /// Puts a part on the chosen rod or takes one off.
    fn change(&mut self, part: usize, add: bool) -> Option<()> {
        let rod = self.rod()?;
        let mut next = self.parts;
        next[part] = next[part].checked_add_signed(if add { 1 } else { -1 })?;
        let spent = u32::from(next[part].saturating_sub(rod.parts[part]));
        let fits = legal(self.stage, gear::rod(&rod.id)?, next);
        let stocked = self.creative || self.held(PARTS[part]) >= spent;
        (fits && (stocked || !add)).then(|| self.parts = next)
    }

    fn submit(&self) -> Option<Action> {
        let (pole, fit) = if self.fits {
            let pole = gear::rod(&self.rod().filter(|_| self.changed())?.id)?;
            (pole, Some(self.parts))
        } else {
            self.plan(self.model).ok()?;
            (self.model, None)
        };
        let order = Order {
            serial: self.serial,
            slot: self.selected,
            pole: pole as u8,
            fit,
        };
        Some(Action::Submit(order.write()))
    }

    pub fn scroll(&mut self, by: f32) {
        self.row = self.well().turned(if by > 0. { -1 } else { 1 });
    }

    pub fn click(&mut self, size: [f32; 2], mouse: [f32; 2]) -> Option<Action> {
        let [x, y] = corner(size);
        let at = [mouse[0] - x, mouse[1] - y];
        if let Some(i) = tab_at(TABS.len(), at) {
            if self.fits != (i == 1) {
                self.status = None;
                self.turn(i == 1);
                return Some(Action::Sound("minecraft:ui.button.click"));
            }
            return None;
        }
        let well = self.well();
        if let Some(row) = well.pulled(at) {
            self.row = row;
            return None;
        }
        let chosen = well.find(at).and_then(|i| self.entries().get(i).copied());
        if let Some(i) = chosen {
            self.status = None;
            if self.fits {
                self.pick(i);
            } else {
                self.model = i;
                self.drop();
            }
            return Some(Action::Sound("minecraft:ui.stonecutter.select_recipe"));
        }
        if let Some(i) = (0..SLOTS).find(|&i| within(bag_slot(EDGE, HEIGHT, i), at)) {
            let id = self.inv[i].id.clone();
            let done = if self.fits && gear::rod(&id).is_some()
                || !self.fits && self.uses_base() && id == BASIC
            {
                self.pick(i);
                true
            } else {
                let part = PARTS.iter().position(|&part| part == id);
                self.fits && part.is_some_and(|part| self.change(part, true).is_some())
            };
            if done {
                self.status = None;
            }
            return done.then_some(Action::Sound("minecraft:ui.button.click"));
        }
        if self.fits
            && let Some(i) = (0..3).find(|&i| within(part(i), at))
        {
            self.change(i, false)?;
            self.status = None;
            return Some(Action::Sound("minecraft:ui.button.click"));
        }
        if within(BUTTON, at) || within(output(self.fits), at) {
            return self.submit();
        }
        None
    }

    pub fn draw(&self, h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: [f32; 2]) {
        let size = d.size();
        // As dark as the game makes it behind its own windows.
        d.fill([0., 0., size[0], size[1]], 0xc8101010);
        let stack = |id: &str| gear::stack(h, id, 1);
        let mut tip = Vec::new();
        let mut sheet = Sheet::new(&mut *d, corner(size), mouse);

        sheet.tabs(&TABS.map(|(_, id)| stack(id)), self.fits.into(), HEIGHT);
        let title = tr(h, TABS[usize::from(self.fits)].0);
        sheet.text(&title, [EDGE + 8., 6.], 160., INK);
        if let Some(i) = sheet.hovered_tab(TABS.len()) {
            tip = vec![Text::literal(tr(h, TABS[i].0))];
        }

        let well = self.well();
        sheet.well(&well);
        for (at, i) in self.entries().into_iter().enumerate() {
            let (model, picked, ready) = if self.fits {
                let model = gear::rod(&self.inv[i].id).unwrap_or(0);
                (model, i == usize::from(self.selected), true)
            } else {
                (i, i == self.model, self.ready(i))
            };
            let pole = &POLES[model];
            let Some(icon) = stack(pole.id) else { continue };
            let Some(rect) = sheet.entry(&well, at, &icon, picked, ready) else {
                continue;
            };
            let closed = usize::from(pole.stage) > self.stage;
            if closed && !self.fits {
                sheet.sprite(&sign("lock"), [rect[0] + 9., rect[1] + 9., 7., 7.]);
            }
            if sheet.hovers(rect) {
                tip = if self.fits {
                    self.about(h, i)
                } else {
                    vec![Text::literal(name(h, pole.id)), line(scene(h, model), "gray")]
                };
                if closed && !self.fits {
                    tip.push(line(tr(h, &format!("gate{}", pole.stage)), "red"));
                }
            }
        }

        let told = if self.fits {
            self.upgrade(h, &mut sheet)
        } else {
            self.recipe(h, &mut sheet)
        };
        if !told.is_empty() {
            tip = told;
        }

        sheet.bag(h, EDGE, HEIGHT);
        // The game's own stacks also show their wear and their shine.
        let mut own = h.local_inventory().unwrap_or_default();
        own.resize(SLOTS, None);
        for (i, slot) in self.inv.iter().enumerate().filter(|(_, s)| s.n > 0) {
            let rect = bag_slot(EDGE, HEIGHT, i);
            if i == usize::from(self.selected) {
                let [x, y, w, h] = rect;
                sheet.fill([x + 1., y + 1., w - 2., h - 2.], MARKED);
            }
            let same = |s: &ItemStack| s.item().id(h).to_string() == slot.id;
            if let Some(stack) = own[i].take().filter(same).or_else(|| stack(&slot.id)) {
                sheet.item(&stack, rect, slot.n.into(), true);
            }
            sheet.shine(rect);
            if sheet.hovers(rect) {
                tip = self.about(h, i);
            }
        }
        if !tip.is_empty() {
            let _ = d.gui_tooltip(&tip, mouse);
        }
    }

    /// The tooltip of a slot in the bag.
    fn about(&self, h: &dyn ClientHost, i: usize) -> Vec<Text> {
        let slot = &self.inv[i];
        let mut lines = vec![Text::literal(name(h, &slot.id))];
        if let Some(model) = gear::rod(&slot.id) {
            let max = POLES[model].durability;
            let left = max.saturating_sub(slot.damage);
            lines.push(line(format!("{}: {left}/{max}", tr(h, "wear")), "gray"));
            for (id, n) in PARTS.iter().zip(slot.parts).filter(|(_, n)| *n > 0) {
                lines.push(line(format!("{}: {n}", name(h, id)), "gray"));
            }
        }
        lines
    }

    /// The page that makes a rod.
    fn recipe(&self, h: &dyn ClientHost, sheet: &mut Sheet) -> Vec<Text> {
        let mut tip = Vec::new();
        let pole = &POLES[self.model];
        let plan = self.plan(self.model);
        for i in 0..4 {
            let rect = need(i);
            let Some(&(id, n)) = pole.recipe.get(i) else {
                sheet.slot(rect);
                continue;
            };
            let base = id == BASIC && !self.creative;
            let have = if base && self.selected == NONE {
                0
            } else {
                self.held(id)
            };
            let missing = !self.creative && have < n.into();
            sheet.need(rect, &Need { missing, ..Need::default() });
            if let Some(stack) = gear::stack(h, id, 1) {
                sheet.item(&stack, rect, n.into(), true);
            }
            sheet.shine(rect);
            if sheet.hovers(rect) {
                tip.push(Text::literal(name(h, id)));
                let colour = if missing { "red" } else { "gray" };
                if base && missing && self.held(id) > 0 {
                    tip.push(line(tr(h, "pick_base"), colour));
                } else if !self.creative {
                    let count = [self.held(id).to_string(), n.to_string()];
                    tip.push(line(filled(h, "have", &[&count[0], &count[1]]), colour));
                }
            }
        }
        sheet.arrow([EDGE + 87., 79.]);
        let rect = output(false);
        sheet.result(rect, gear::stack(h, pole.id, 1).as_ref(), 1, plan.is_ok());
        if sheet.hovers(rect) {
            tip.push(Text::literal(name(h, pole.id)));
        }
        let place = [EDGE + 147., 76., 22., 22.];
        let water = SCENES[usize::from(pole.scene)];
        sheet.sprite(&sign(water), [EDGE + 153., 82., 7., 9.]);
        if sheet.hovers(place) {
            tip.push(Text::literal(scene(h, self.model)));
        }

        let timing = if pole.wait != 0 {
            ("time", format!("{:+}%", pole.wait), "delay", -i32::from(pole.wait))
        } else {
            let seconds = f32::from(BASE_STRIKE + pole.strike) / 20.;
            ("strike", format!("{seconds:.2}"), "reaction", pole.strike.into())
        };
        let bonus = |i: usize| {
            let n = pole.bonus[i];
            let value = if n == 0 { "0%".into() } else { format!("{n:+}%") };
            (SIGNS[i], value, PARTS[i], i32::from(n))
        };
        let wear = ("wear", pole.durability.to_string(), "wear", 0);
        let facts = [bonus(0), bonus(1), bonus(2), timing, wear];
        let wide = facts.each_ref().map(|(_, value, ..)| 10. + sheet.wide(value));
        // The row fills the window, with even gaps whatever the numbers are.
        let gap = ((WIDTH - 15. - wide.iter().sum::<f32>()) / 4.).floor();
        let mut x = EDGE + 8.;
        for ((picture, value, about, good), wide) in facts.into_iter().zip(wide) {
            sheet.sprite(&sign(picture), [x, 101., 9., 9.]);
            let colour = match good {
                0 => INK,
                1.. => GREEN,
                _ => RED,
            };
            sheet.text(&value, [x + 10., 101.], wide, colour);
            if sheet.hovers([x, 100., wide, 10.]) {
                let about = if about.contains(':') {
                    name(h, about)
                } else {
                    tr(h, about)
                };
                tip.push(Text::literal(about));
            }
            x += wide + gap;
        }

        let at = [EDGE + 9., 118.];
        if usize::from(pole.stage) > self.stage {
            sheet.sprite(&sign("lock"), [EDGE + 9., 117., 7., 9.]);
            let gate = tr(h, &format!("gate{}", pole.stage));
            note(sheet, &gate, [EDGE + 20., 118.], 76., RED);
        } else if let Some(status) = self.status {
            note(sheet, &tr(h, status), at, 87., QUIET);
        } else if plan == Err("pick_base") && self.held(BASIC) > 0 {
            note(sheet, &tr(h, "pick_base"), at, 87., RED);
        } else if pole.scope != u16::MAX {
            note(sheet, &tr(h, "local"), at, 87., INK);
        }
        let label = match plan {
            Ok(_) => "craft",
            Err("locked") => "closed",
            Err("full") => "full",
            Err(_) => "short",
        };
        let label = Text::literal(tr(h, label));
        sheet.button(BUTTON, &label, plan.is_ok());
        tip
    }

    /// The page that puts parts on a rod.
    fn upgrade(&self, h: &dyn ClientHost, sheet: &mut Sheet) -> Vec<Text> {
        let mut tip = Vec::new();
        let rod = self.rod().and_then(|rod| gear::stack(h, &rod.id, 1));
        sheet.slot(need(0));
        if let Some(rod) = &rod {
            sheet.item(rod, need(0), 1, true);
            sheet.shine(need(0));
            if sheet.hovers(need(0)) {
                tip = self.about(h, self.selected.into());
            }
        }
        let (_, cap, most) = STAGES[self.stage];
        for (i, id) in PARTS.iter().enumerate() {
            let rect = part(i);
            let level = self.parts[i];
            sheet.slot(rect);
            if let Some(stack) = gear::stack(h, id, 1) {
                sheet.item(&stack, rect, 1, level > 0);
            }
            sheet.shine(rect);
            for k in 0..3 {
                let x = rect[0] + 1. + 6. * f32::from(k);
                let colour = if k < level {
                    0xff5fbf4a
                } else if k < most {
                    0xff8b8b8b
                } else {
                    0xff6a6a6a
                };
                sheet.fill([x, 97., 4., 3.], 0xff373737);
                sheet.fill([x, 97., 4., 2.], colour);
            }
            if sheet.hovers(rect) {
                tip.push(Text::literal(name(h, id)));
                let levels = [level.to_string(), most.to_string()];
                tip.push(line(filled(h, "level", &[&levels[0], &levels[1]]), "gray"));
                if level > 0 {
                    tip.push(line(tr(h, "take_off"), "gray"));
                }
            }
        }
        sheet.arrow([EDGE + 91., 79.]);
        let changed = self.changed();
        sheet.result(output(true), rod.as_ref(), 1, changed);
        let sum = [self.parts.iter().sum::<u8>(), cap].map(|n| n.to_string());
        let sum = filled(h, "sum", &[&sum[0], &sum[1]]);
        sheet.text(&sum, [EDGE + 9., 105.], 87., INK);
        let hint = match self.status {
            _ if rod.is_none() => "no_rods",
            Some(status) => status,
            None if changed => "fits",
            None if self.stage == 0 => "parts_locked",
            None => "choose",
        };
        note(sheet, &tr(h, hint), [EDGE + 9., 118.], 87., QUIET);
        sheet.button(BUTTON, &Text::literal(tr(h, "fit")), changed);
        tip
    }
}

/// Where a rod catches.
fn scene(h: &dyn ClientHost, model: usize) -> String {
    let place = tr(h, &format!("scene{}", POLES[model].scene));
    filled(h, "scene", &[&place])
}

/// The place to break a text that is too long for one line: the last space that still fits.
fn split(text: &str, width: f32, wide: impl Fn(&str) -> f32) -> Option<(&str, &str)> {
    if wide(text) <= width {
        return None;
    }
    let spaces = text.match_indices(' ').map(|(i, _)| (&text[..i], &text[i + 1..]));
    spaces.take_while(|(first, _)| wide(first) <= width).last()
}
/// A hint beside the button, on two lines if it needs them.
fn note(sheet: &mut Sheet, text: &str, [x, y]: [f32; 2], width: f32, colour: u32) {
    match split(text, width, |part| sheet.wide(part)) {
        None => sheet.text(text, [x, y], width, colour),
        Some((first, second)) => {
            sheet.text(first, [x, y - 4.], width, colour);
            sheet.text(second, [x, y + 5.], width, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAKE: [f32; 2] = [5., 10.];
    const UPGRADE: [f32; 2] = [5., 40.];

    fn bag(i: usize) -> [f32; 2] {
        let [x, y, ..] = bag_slot(EDGE, HEIGHT, i);
        [x + 5., y + 5.]
    }
    fn entry(i: usize) -> [f32; 2] {
        let [x, y] = [i % 9, i / 9].map(|n| n as f32);
        [EDGE + 10. + 16. * x, 20. + 18. * y]
    }
    fn snapshot(stage: u8, status: u8, selected: u8) -> Writer {
        let mut packet = Writer(vec![stage, status, selected, 0, 0]);
        packet.u32(42);
        packet
    }
    fn add(w: &mut Writer, slot: u8, id: &str, count: u8, damage: u32, parts: [u8; 3]) {
        w.u8(slot);
        w.text(id);
        w.u8(count);
        w.0.extend(parts);
        w.u32(damage);
    }
    fn read(w: &Writer) -> Option<Workshop> {
        Workshop::read(&mut Reader(&w.0))
    }
    fn confirm(m: &mut Workshop) -> Option<Order> {
        let Action::Submit(w) = m.click(SIZE, [BUTTON[0] + 5., BUTTON[1] + 5.])? else {
            panic!()
        };
        Order::read(w.0[0], &mut Reader(&w.0[1..]))
    }

    #[test]
    fn long_hints_break_at_the_last_space_that_fits() {
        let halves = |text, width| split(text, width, |part| part.chars().count() as f32);
        assert_eq!(halves("Gotowe do montażu", 17.), None);
        assert_eq!(halves("Kliknij część w ekwipunku", 16.), Some(("Kliknij część w", "ekwipunku")));
        // One long word has nowhere to break.
        assert_eq!(halves("Zamontowane", 4.), None);
    }

    #[test]
    fn places_stay_on_the_panel_and_apart() {
        for fits in [false, true] {
            let mut rects = vec![BUTTON, output(fits)];
            if fits {
                rects.push(need(0));
                rects.extend((0..3).map(part));
            } else {
                rects.extend((0..4).map(need));
            }
            for (i, a) in rects.iter().enumerate() {
                assert!(a[0] >= EDGE + 7. && a[0] + a[2] <= EDGE + WIDTH - 7.);
                assert!(a[1] >= 73. && a[1] + a[3] <= HEIGHT - 94.);
                let apart = |b: &Rect| (0..2).any(|k| a[k] + a[k + 2] <= b[k] || b[k] + b[k + 2] <= a[k]);
                assert!(rects[..i].iter().all(apart));
            }
        }
        // No bill is longer than its four slots.
        assert!(POLES.iter().all(|pole| pole.recipe.len() <= 4));
    }

    #[test]
    fn another_rod_drops_the_changes_and_an_answer_keeps_the_chosen_copy() {
        let mut packet = snapshot(1, 0, NONE);
        add(&mut packet, 3, BASIC, 1, 0, [0; 3]);
        add(&mut packet, 19, BASIC, 1, 27, [0; 3]);
        add(&mut packet, 4, PARTS[0], 3, 0, [0; 3]);
        let mut m = read(&packet).unwrap();
        m.click(SIZE, UPGRADE);
        assert_eq!(m.selected, 3);
        m.click(SIZE, bag(4));
        assert_eq!(m.parts, [1, 0, 0]);
        m.click(SIZE, entry(1));
        assert_eq!((m.selected, m.parts), (19, [0; 3]));
        assert!(confirm(&mut m).is_none());
        // The first stage of the album allows one level of each part.
        m.click(SIZE, bag(4));
        m.click(SIZE, bag(4));
        let fit = Order {
            serial: 42,
            slot: 19,
            pole: gear::rod(BASIC).unwrap() as u8,
            fit: Some([1, 0, 0]),
        };
        assert_eq!(confirm(&mut m), Some(fit));
        m.click(SIZE, [part(0)[0] + 5., part(0)[1] + 5.]);
        assert_eq!(m.parts, [0; 3]);
        assert!(confirm(&mut m).is_none());

        let mut saved = snapshot(1, FIT, 19);
        add(&mut saved, 3, BASIC, 1, 0, [0; 3]);
        add(&mut saved, 19, BASIC, 1, 27, [1, 0, 0]);
        let mut next = read(&saved).unwrap();
        next.follow(&m);
        assert!(next.fits);
        assert_eq!((next.selected, next.parts), (19, [1, 0, 0]));
    }

    #[test]
    fn parts_that_are_not_in_the_bag_do_not_go_on() {
        let mut packet = snapshot(1, 0, NONE);
        add(&mut packet, 0, BASIC, 1, 0, [1, 0, 0]);
        let mut m = read(&packet).unwrap();
        m.click(SIZE, UPGRADE);
        assert!(m.change(1, true).is_none());
        // One that was on the rod can come off and go back.
        assert!(m.change(0, false).is_some());
        assert!(m.change(0, true).is_some());
        assert_eq!(m.parts, [1, 0, 0]);
    }

    #[test]
    fn a_base_is_chosen_by_hand_unless_there_is_only_one() {
        let model = gear::rod("angler:cork_rod").unwrap();
        let index = bench::recipes(false).position(|i| i == model).unwrap();
        let other = bench::recipes(false).position(|i| i != model).unwrap();
        let mut packet = snapshot(1, 0, NONE);
        let mut m = read(&packet).unwrap();
        m.click(SIZE, entry(index));
        assert_eq!(m.model, model);
        assert!(confirm(&mut m).is_none());

        add(&mut packet, 12, BASIC, 1, 10, [0; 3]);
        add(&mut packet, 9, "minecraft:leather", 1, 0, [0; 3]);
        add(&mut packet, 35, "minecraft:iron_ingot", 1, 0, [0; 3]);
        let order = Order {
            serial: 42,
            slot: 12,
            pole: model as u8,
            fit: None,
        };
        let mut m = read(&packet).unwrap();
        m.click(SIZE, entry(index));
        assert_eq!(confirm(&mut m), Some(order));

        add(&mut packet, 0, BASIC, 1, 0, [0; 3]);
        let mut m = read(&packet).unwrap();
        m.click(SIZE, entry(index));
        assert!(confirm(&mut m).is_none());
        m.click(SIZE, bag(12));
        assert_eq!(confirm(&mut m), Some(order));
        m.click(SIZE, entry(other));
        m.click(SIZE, entry(index));
        assert!(confirm(&mut m).is_none());

        // After crafting the page stays open.
        let mut built = read(&snapshot(1, CRAFT, NONE)).unwrap();
        built.follow(&m);
        assert!(!built.fits && built.model == model);
    }

    #[test]
    fn every_rod_of_a_full_bag_is_reachable() {
        let mut packet = snapshot(1, 0, NONE);
        for i in 0..SLOTS {
            add(&mut packet, i as u8, BASIC, 1, i as u32, [0; 3]);
        }
        let mut m = read(&packet).unwrap();
        m.click(SIZE, UPGRADE);
        for i in 0..SLOTS {
            if i == 27 {
                m.scroll(-1.);
            }
            m.click(SIZE, entry(i - 9 * m.row));
            assert_eq!(m.selected, i as u8);
        }
        m.scroll(1.);
        assert_eq!(m.row, 0);
        m.click(SIZE, MAKE);
        assert_eq!((m.fits, m.selected), (false, NONE));
    }

    #[test]
    fn invalid_snapshots_are_rejected() {
        for packet in [snapshot(STAGES.len() as u8, 0, NONE), snapshot(0, FIT, 4)] {
            assert!(read(&packet).is_none());
        }
        let mut packet = snapshot(1, FIT, 4);
        add(&mut packet, 4, BASIC, 1, 5, [0; 3]);
        for n in 0..packet.0.len() {
            assert!(read(&Writer(packet.0[..n].to_vec())).is_none());
        }
        for i in [4, SLOTS as u8] {
            let mut duplicate = Writer(packet.0.clone());
            add(&mut duplicate, i, BASIC, 1, 5, [0; 3]);
            assert!(read(&duplicate).is_none());
        }
    }
}
