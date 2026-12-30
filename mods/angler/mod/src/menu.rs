use crate::{
    bench::{self, BASIC, NONE, Order, SLOTS, Slot},
    catalog::{POLES, STAGES},
    client::{icon, name, tr},
    gear,
    rules::{Album, PARTS, ground, legal},
    waters::{self, BASE, TOTAL},
    wire::*,
};
use mod_api::*;
pub enum Action {
    Close,
    Submit(Writer),
}
const LIST: usize = 6;
const SIDE: f32 = 132.;
const INK: u32 = 0xff363637;
fn label(d: &mut dyn DrawContext, text: &str, at: [f32; 2], width: f32, ink: u32, shadow: bool) {
    let scale = (width / d.text_width(text).max(1.)).min(1.);
    d.text_scaled(text, at, ink, shadow, scale);
}
const PAGE_SIZE: usize = 12;

pub struct Menu {
    kind: u8,
    stage: usize,
    inv: Box<[Slot; SLOTS]>,
    serial: u32,
    creative: bool,
    deepwild: bool,
    recipe: Option<usize>,
    selected: u8,
    parts: [u8; 3],
    status: &'static str,
    album: Album,
    records: Vec<(String, u16)>,
    page: usize,
    /// How many entries there are to turn through.
    pub total: usize,
}
fn corner([w, h]: [f32; 2], bench: bool) -> [f32; 2] {
    [
        (w * 0.5).floor() - if bench { 88. - SIDE / 2. } else { 125. },
        (h * 0.5).floor() - 100.,
    ]
}
fn slot(i: usize) -> [f32; 2] {
    [
        8. + (i % 9) as f32 * 18.,
        if i < 9 {
            176.
        } else {
            118. + (i / 9 - 1) as f32 * 18.
        },
    ]
}
fn inside([x, y]: [f32; 2], a: f32, b: f32, w: f32, h: f32) -> bool {
    x >= a && x < a + w && y >= b && y < b + h
}
impl Menu {
    pub fn read(kind: u8, r: &mut Reader) -> Option<Self> {
        let mut m = Self {
            kind,
            stage: 0,
            inv: Box::new(std::array::from_fn(|_| Slot::default())),
            serial: 0,
            creative: false,
            deepwild: false,
            recipe: None,
            selected: NONE,
            parts: [0; 3],
            status: "choose",
            album: Album::default(),
            records: Vec::new(),
            page: 0,
            total: TOTAL,
        };
        if kind == BENCH {
            m.stage = r.u8()? as usize;
            STAGES.get(m.stage)?;
            let status = match r.u8()? {
                0 => "choose",
                FIT => "saved",
                CRAFT => "built",
                REJECT => "changed",
                _ => return None,
            };
            let selected = r.u8()?;
            m.creative = r.u8()? != 0;
            m.deepwild = r.u8()? != 0;
            m.serial = r.u32()?;
            while !r.0.is_empty() {
                let i = r.u8()? as usize;
                if m.inv.get(i)?.n != 0 {
                    return None;
                }
                m.inv[i] = Slot {
                    id: r.text()?,
                    n: r.u8()?,
                    parts: r.three()?,
                    damage: r.u32()?,
                };
                if m.inv[i].n == 0 {
                    return None;
                }
            }
            if selected != NONE {
                m.select(selected as usize)?;
            }
            m.status = status;
        } else {
            m.album = r.album()?;
            m.stage = m.album.stage();
            for _ in 0..TOTAL {
                m.records.push((r.text()?, r.u16()?))
            }
        }
        Some(m)
    }
    fn choices(&self) -> Vec<usize> {
        if self.recipe.is_some() {
            bench::recipes(self.deepwild).collect()
        } else {
            self.inv
                .iter()
                .enumerate()
                .filter_map(|(i, slot)| gear::rod(&slot.id).map(|_| i))
                .collect()
        }
    }

    fn select(&mut self, i: usize) -> Option<()> {
        let rod = self.inv.get(i)?;
        gear::rod(&rod.id)?;
        if let Some(model) = self.recipe {
            if self.creative
                || rod.id != BASIC
                || !POLES[model].recipe.iter().any(|&(id, _)| id == BASIC)
            {
                return None;
            }
        } else {
            self.page = self.choices().iter().position(|&slot| slot == i)? / LIST;
        }
        self.selected = i as u8;
        self.parts = rod.parts;
        self.status = "choose";
        Some(())
    }

    fn model(&mut self, recipe: Option<usize>) {
        self.recipe = recipe;
        self.selected = NONE;
        self.parts = [0; 3];
        self.status = "choose";
    }

    fn plan(&self, recipe: usize) -> Result<bench::Craft, &'static str> {
        bench::plan(
            &self.inv,
            self.stage,
            self.creative,
            self.deepwild,
            recipe,
            self.selected,
        )
    }

    fn change(&mut self, part: usize, add: bool) {
        let Some(rod) = self.inv.get(self.selected as usize) else {
            return;
        };
        let Some(pole) = gear::rod(&rod.id) else {
            return;
        };
        let mut next = self.parts;
        next[part] = if add {
            next[part].saturating_add(1)
        } else {
            next[part].saturating_sub(1)
        };
        if legal(self.stage, pole, next) {
            self.parts = next;
            self.status = if next == rod.parts { "choose" } else { "apply" }
        } else {
            self.status = if self.stage == 0 { "locked" } else { "invalid" }
        }
    }
    fn pages(&self) -> usize {
        self.total.div_ceil(PAGE_SIZE)
    }
    pub fn click(&mut self, size: [f32; 2], mouse: [f32; 2]) -> Option<Action> {
        let [x, y] = corner(size, self.kind == BENCH);
        let at = [mouse[0] - x, mouse[1] - y];
        if self.kind != BENCH {
            if inside(at, 225., 4., 22., 17.) {
                return Some(Action::Close);
            }
            if inside(at, 5., 4., 215., 17.) {
                self.kind = if self.kind == BOARD { BOOK } else { BOARD }
            }
            if inside(at, 8., 169., 234., 26.) {
                self.page = (self.page + 1) % self.pages()
            }
            return None;
        }
        if inside(at, 154., 4., 15., 14.) {
            return Some(Action::Close);
        }
        if inside(at, 136., 4., 15., 14.) {
            self.status = ["gate1", "gate2", "gate3", "gate4", "unlocked"][self.stage];
            return None;
        }
        if at[0] < 0. {
            let at = [at[0] + SIDE, at[1]];
            if inside(at, 4., 4., 124., 16.) {
                let craft = at[0] >= 66.;
                if craft != self.recipe.is_some() {
                    self.page = 0;
                    self.model(if craft {
                        bench::recipes(self.deepwild).next()
                    } else {
                        None
                    });
                }
                return None;
            }
            let choices = self.choices();
            let pages = choices.len().div_ceil(LIST).max(1);
            if inside(at, 4., 171., 124., 14.) {
                self.page = (self.page + if at[0] < 66. { pages - 1 } else { 1 }) % pages;
            } else if inside(at, 4., 22., 124., 144.) {
                let i = self.page * LIST + ((at[1] - 22.) / 24.) as usize;
                let &id = choices.get(i)?;
                if self.recipe.is_some() {
                    self.model(Some(id));
                } else {
                    self.select(id)?;
                }
            }
            return None;
        }
        for (i, s) in self.inv.iter().enumerate() {
            let [u, v] = slot(i);
            if !inside(at, u - 1., v - 1., 18., 18.) {
                continue;
            }
            if gear::rod(&s.id).is_some() {
                self.select(i)?;
            } else if self.recipe.is_none()
                && let Some(part) = PARTS.iter().position(|&id| s.id == id)
            {
                self.change(part, true)
            }
            return None;
        }
        if self.recipe.is_none() {
            for i in 0..3 {
                if inside(at, 48. + 22. * i as f32, 70., 18., 18.) {
                    self.change(i, false);
                    return None;
                }
            }
        }
        if !inside(at, 141., 66., 26., 26.) {
            return None;
        }
        let (pole, fit) = if let Some(model) = self.recipe {
            self.plan(model).ok()?;
            (model, None)
        } else {
            let rod = self.inv.get(self.selected as usize)?;
            if self.parts == rod.parts {
                return None;
            }
            (gear::rod(&rod.id)?, Some(self.parts))
        };
        let order = Order {
            serial: self.serial,
            slot: self.selected,
            pole: pole as u8,
            fit,
        };
        Some(Action::Submit(order.write()))
    }
    pub fn draw(&self, h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: [f32; 2]) {
        let size = d.size();
        let [x, y] = corner(size, self.kind == BENCH);
        let at = [mouse[0] - x, mouse[1] - y];
        d.fill([0., 0., size[0], size[1]], 0x88000000);
        let ink = 0xff363637;
        if self.kind != BENCH {
            let board = self.kind == BOARD;
            d.fill([x, y, 250., 200.], 0xff382118);
            d.fill(
                [x + 3., y + 3., 244., 194.],
                if board { 0xff946336 } else { 0xffebcc8d },
            );
            d.fill([x + 4., y + 4., 242., 18.], 0xff5d351e);
            d.text(
                &format!(
                    "{}  /  {}",
                    name(
                        h,
                        if board {
                            "angler:board"
                        } else {
                            "angler:album"
                        }
                    ),
                    name(
                        h,
                        if board {
                            "angler:album"
                        } else {
                            "angler:board"
                        }
                    )
                ),
                [x + 9., y + 9.],
                0xffffeebb,
                true,
            );
            d.text("X", [x + 233., y + 9.], 0xffffffff, true);
            let total = self.total;
            for i in 0..PAGE_SIZE {
                let k = self.page * PAGE_SIZE + i;
                let left = x + 7. + (i % 2) as f32 * 119.;
                let top = y + 25. + (i / 2) as f32 * 24.;
                if k >= total {
                    break;
                }
                let species = waters::species(k);
                let (count, best) = self.album.entries[k];
                let (who, mm) = &self.records[k];
                let known = if board { *mm > 0 } else { count > 0 };
                d.fill(
                    [left, top, 116., 22.],
                    if board { 0xffdba463 } else { 0xfff8e2ae },
                );
                if known {
                    icon(h, d, species.id, [left + 2., top + 3.], 16.);
                } else {
                    d.text("?", [left + 7., top + 7.], ink, false)
                }
                let title = if known {
                    name(h, species.id)
                } else {
                    tr(h, "missing")
                };
                let scale = (92. / d.text_width(&title).max(1.)).min(1.0);
                d.text_scaled(&title, [left + 20., top + 2.], ink, false, scale);
                let details = if !known {
                    if k < BASE {
                        tr(h, &format!("spot{k}"))
                    } else {
                        h.translate(&format!(
                            "gui.angler.fishing.{}",
                            species.id.split_once(':').unwrap().1
                        ))
                        .unwrap_or_default()
                    }
                } else if board {
                    format!("{} · {:.1} cm", who, *mm as f32 / 10.)
                } else {
                    format!("{count} × · {:.1} cm", best as f32 / 10.)
                };
                let scale = (92. / d.text_width(&details).max(1.)).min(1.);
                d.text_scaled(&details, [left + 20., top + 12.], 0xff754322, false, scale);
            }
            let [a, b, c] = self.album.counts();
            let text = if self.page * PAGE_SIZE >= BASE {
                let found = self.album.entries[BASE..total]
                    .iter()
                    .filter(|(count, _)| *count > 0)
                    .count();
                format!("Angler · {found}/{}", total - BASE)
            } else {
                format!(
                    "{} · {a}/15 · {b}/5 · {c}/4",
                    tr(h, &format!("stage{}", self.stage))
                )
            };
            d.fill([x + 6., y + 172., 238., 21.], 0xff624228);
            d.text(&text, [x + 10., y + 178.], 0xfffff2cc, false);
            d.text(
                &format!("< {} / {} >", self.page + 1, self.pages()),
                [x + 191., y + 178.],
                0xffffffff,
                false,
            );
            return;
        }
        self.sidebar(h, d, [x - SIDE, y], [at[0] + SIDE, at[1]]);
        let mut tip = if let Some(model) = self.recipe {
            self.preview(h, d, [x, y], at, model)
        } else {
            self.upgrade(h, d, [x, y], at)
        };
        d.text(&tr(h, "inventory"), [x + 8., y + 105.], ink, false);
        for (i, s) in self.inv.iter().enumerate() {
            if s.n == 0 {
                continue;
            }
            let [u, v] = slot(i);
            if i == self.selected as usize {
                d.fill([x + u, y + v, 16., 16.], 0xffb2c19d)
            }
            icon(h, d, &s.id, [x + u, y + v], 16.);
            if s.n > 1 {
                let label = s.n.to_string();
                let w = d.text_width(&label);
                d.text(&label, [x + u + 17. - w, y + v + 9.], 0xffffffff, true)
            }
            if inside(at, u, v, 16., 16.) {
                let mut text = name(h, &s.id);
                if let Some(model) = gear::rod(&s.id) {
                    let max = POLES[model].durability;
                    text.push_str(&format!(" · {}/{}", max.saturating_sub(s.damage), max));
                }
                tip = Some(text);
                d.fill([x + u, y + v, 16., 16.], 0x55ffffff)
            }
        }
        if let Some(t) = tip {
            let w = d.text_width(&t);
            let tx = (mouse[0] + 8.).min(size[0] - w - 10.);
            let ty = mouse[1] - 17.;
            d.fill([tx - 3., ty - 3., w + 6., 15.], 0xf4191029);
            d.text(&t, [tx, ty], 0xffffffff, true)
        }
    }

    fn sidebar(&self, h: &dyn ClientHost, d: &mut dyn DrawContext, [x, y]: [f32; 2], at: [f32; 2]) {
        let crafting = self.recipe.is_some();
        d.fill([x, y, 130., 200.], 0xff191919);
        d.fill([x + 1., y + 1., 128., 198.], 0xfff8f8f8);
        d.fill([x + 3., y + 3., 126., 196.], 0xff747474);
        d.fill([x + 3., y + 3., 124., 194.], 0xffc6c6c6);
        for (i, key) in ["upgrade", "craft"].iter().enumerate() {
            let a = 4. + i as f32 * 62.;
            let active = crafting == (i == 1);
            let hover = inside(at, a, 4., 61., 16.);
            let color = if active {
                0xff315961
            } else if hover {
                0xff768697
            } else {
                0xff686868
            };
            d.fill([x + a, y + 4., 60., 16.], color);
            let title = tr(h, key);
            let w = d.text_width(&title).min(55.);
            label(
                d,
                &title,
                [x + a + 30. - (w / 2.).floor(), y + 8.],
                55.,
                0xffffffff,
                true,
            );
        }
        let choices = self.choices();
        if choices.is_empty() {
            label(d, &tr(h, "no_rods"), [x + 8., y + 31.], 113., INK, false);
        }
        for (row, &i) in choices.iter().skip(self.page * LIST).take(LIST).enumerate() {
            let v = 22. + row as f32 * 24.;
            let model = if crafting {
                i
            } else {
                let Some(model) = gear::rod(&self.inv[i].id) else {
                    continue;
                };
                model
            };
            let pole = &POLES[model];
            let selected = self
                .recipe
                .map_or(i == self.selected as usize, |k| k == model);
            let hover = inside(at, 4., v, 122., 23.);
            let bg = if selected {
                0xffb7d7bb
            } else if hover {
                0xfff3f3f3
            } else {
                0xffdcdcdc
            };
            d.fill([x + 4., y + v, 122., 23.], bg);
            if selected {
                d.fill([x + 4., y + v, 2., 23.], 0xff286450);
            }
            icon(h, d, pole.id, [x + 7., y + v + 3.], 16.);
            label(d, &name(h, pole.id), [x + 25., y + v + 2.], 99., INK, false);
            let max = pole.durability;
            if crafting {
                let stage = tr(h, &format!("stage{}", pole.stage));
                let color = if self.stage < pole.stage as usize {
                    0xff973834
                } else {
                    0xff256152
                };
                label(
                    d,
                    &format!("{stage} · {max}"),
                    [x + 25., y + v + 13.],
                    98.,
                    color,
                    false,
                );
            } else {
                let slot = &self.inv[i];
                let wear = format!("{}/{}", max.saturating_sub(slot.damage), max);
                label(d, &wear, [x + 25., y + v + 13.], 39., 0xff315961, false);
                for (j, id) in PARTS.iter().enumerate() {
                    let left = x + 67. + j as f32 * 19.;
                    icon(h, d, id, [left, y + v + 11.], 10.);
                    d.text(
                        &slot.parts[j].to_string(),
                        [left + 10., y + v + 13.],
                        INK,
                        false,
                    );
                }
            }
        }
        let pages = choices.len().div_ceil(LIST).max(1);
        if pages > 1 {
            d.fill([x + 4., y + 170., 122., 14.], 0xff777777);
            d.text("<", [x + 10., y + 173.], 0xffffffff, true);
            d.text(
                &format!("{} / {pages}", self.page + 1),
                [x + 52., y + 173.],
                0xffffffff,
                true,
            );
            d.text(">", [x + 114., y + 173.], 0xffffffff, true);
        }
        icon(h, d, "angler:album", [x + 7., y + 185.], 11.);
        label(
            d,
            &tr(h, &format!("stage{}", self.stage)),
            [x + 22., y + 187.],
            100.,
            INK,
            false,
        );
    }

    fn preview(
        &self,
        h: &dyn ClientHost,
        d: &mut dyn DrawContext,
        [x, y]: [f32; 2],
        at: [f32; 2],
        model: usize,
    ) -> Option<String> {
        let pole = &POLES[model];
        let scene = ground(pole.scene);
        d.sprite(
            &format!("angler:bench_{scene}"),
            [0., 0., 176., 200.],
            [x, y, 176., 200.],
            None,
        );
        label(d, &name(h, pole.id), [x + 8., y + 8.], 123., INK, false);
        icon(h, d, "angler:album", [x + 137., y + 5.], 12.);
        d.fill([x + 7., y + 19., 161., 43.], 0x8013222a);
        let white = 0xfffaf7e3;
        label(
            d,
            &format!("{} {}", tr(h, "wear"), pole.durability),
            [x + 10., y + 22.],
            77.,
            white,
            true,
        );
        let timing = if pole.wait != 0 {
            format!("{} {:+}%", tr(h, "delay"), pole.wait)
        } else {
            format!(
                "{} {:.2} s",
                tr(h, "reaction"),
                f32::from(crate::rules::BASE_STRIKE + pole.strike) / 20.
            )
        };
        label(d, &timing, [x + 90., y + 22.], 76., white, true);
        let mut tip = None;
        for (i, id) in PARTS.iter().enumerate() {
            let a = 9. + 52. * i as f32;
            icon(h, d, id, [x + a, y + 31.], 11.);
            let amount = pole.bonus[i];
            let color = if amount < 0 {
                0xffffb29f
            } else if amount > 0 {
                0xffb5ffbd
            } else {
                white
            };
            label(
                d,
                &format!("{amount:+}%"),
                [x + a + 13., y + 33.],
                35.,
                color,
                true,
            );
            if inside(at, a, 31., 48., 11.) {
                tip = Some(name(h, id));
            }
        }
        let gate = if pole.stage == 0 {
            "stage0".to_owned()
        } else {
            format!("gate{}", pole.stage)
        };
        let color = if pole.stage as usize > self.stage {
            0xffffb29f
        } else {
            0xffb5ffbd
        };
        label(d, &tr(h, &gate), [x + 10., y + 51.], 153., color, true);
        if pole.scope != u16::MAX {
            label(
                d,
                &tr(h, "local"),
                [x + 10., y + 42.],
                153.,
                0xffffdf93,
                true,
            );
        }
        let mut part = 0;
        for &(id, need) in pole.recipe {
            let (a, have) = if id == BASIC {
                (11., u32::from(self.selected != NONE))
            } else {
                let a = 49. + 22. * part as f32;
                part += 1;
                (
                    a,
                    self.inv
                        .iter()
                        .filter(|s| s.id == id)
                        .map(|s| u32::from(s.n))
                        .sum(),
                )
            };
            let enough = self.creative || have >= u32::from(need);
            let color = if enough { 0xff215c32 } else { 0xff922823 };
            icon(h, d, id, [x + a, y + 70.], 16.);
            if !enough {
                d.fill([x + a, y + 70., 16., 16.], 0x66af3333);
            }
            let amount = if self.creative {
                format!("×{need}")
            } else {
                format!("{}/{need}", have.min(99))
            };
            label(d, &amount, [x + a, y + 86.], 18., color, false);
            if inside(at, a, 70., 18., 24.) {
                tip = Some(if id == BASIC && !self.creative {
                    tr(h, "pick_base")
                } else {
                    format!("{} · {have}/{need}", name(h, id))
                });
            }
        }
        let plan = self.plan(model);
        icon(h, d, pole.id, [x + 144., y + 69.], 20.);
        if plan.is_ok() {
            d.fill([x + 115., y + 78., 16., 2.], 0xff418a3a);
        } else {
            d.fill([x + 141., y + 66., 25., 25.], 0x88757575);
        }
        let status = if self.status == "choose" {
            plan.err().unwrap_or("craft_now")
        } else {
            self.status
        };
        label(d, &tr(h, status), [x + 9., y + 95.], 156., INK, false);
        tip
    }

    fn upgrade(
        &self,
        h: &dyn ClientHost,
        d: &mut dyn DrawContext,
        [x, y]: [f32; 2],
        at: [f32; 2],
    ) -> Option<String> {
        let ink = INK;
        let rod = self.inv.get(self.selected as usize);
        let pole = rod.and_then(|s| gear::rod(&s.id));
        let scene = pole.map_or(0, |i| ground(POLES[i].scene));
        d.sprite(
            &format!("angler:bench_{scene}"),
            [0., 0., 176., 200.],
            [x, y, 176., 200.],
            None,
        );
        d.text(&name(h, "angler:bench"), [x + 8., y + 8.], ink, false);
        icon(h, d, "angler:album", [x + 137., y + 5.], 12.);
        let (_, cap, max) = STAGES[self.stage];
        if let Some(rod) = rod {
            for (u, v) in [(11., 71.), (146., 71.), (79., 24.)] {
                icon(
                    h,
                    d,
                    &rod.id,
                    [x + u, y + v],
                    if v == 24. { 26. } else { 16. },
                )
            }
            let title = name(h, &rod.id);
            let scale = (118. / d.text_width(&title).max(1.)).min(1.);
            d.text_scaled(&title, [x + 10., y + 52.], 0xffffedb9, true, scale);
        }
        let sum = self.parts.map(u16::from).into_iter().sum::<u16>();
        d.text(
            &format!("{sum} / {cap}"),
            [x + 138., y + 52.],
            0xffa4ffd7,
            true,
        );
        let mut tip = None;
        for (i, id) in PARTS.iter().enumerate() {
            let a = 49. + 22. * i as f32;
            icon(h, d, id, [x + a, y + 71.], 16.);
            if self.parts[i] == 0 {
                d.fill([x + a, y + 71., 16., 16.], 0xb58b8b8b)
            }
            for j in 0..3 {
                d.fill(
                    [x + a + 1. + 5. * j as f32, y + 89., 4., 2.],
                    if j < self.parts[i] {
                        0xff378944
                    } else if j < max {
                        0xff848484
                    } else {
                        0xffb1b1b1
                    },
                )
            }
            if inside(at, a, 71., 16., 16.) {
                tip = Some(format!("{} · {} / {max}", name(h, id), self.parts[i]))
            }
        }
        if rod.is_some_and(|r| self.parts != r.parts) {
            d.fill([x + 115., y + 78., 16., 2.], 0xff418a3a)
        }
        let status = tr(h, self.status);
        let scale = (156. / d.text_width(&status).max(1.)).min(1.);
        d.text_scaled(&status, [x + 9., y + 94.], ink, false, scale);
        tip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn album_and_board_share_the_bonus_page_and_wrap_to_the_first() {
        let mut packet = Writer::new();
        packet.album(&Album::default());
        for i in 0..TOTAL {
            packet.text("Fisher");
            packet.u16(i as u16);
        }
        let mut menu = Menu::read(BOOK, &mut Reader(&packet.0)).unwrap();
        let size = [250., 200.];
        for page in [1, 2] {
            menu.click(size, [100., 180.]);
            assert_eq!(menu.page, page);
        }
        menu.click(size, [80., 12.]);
        assert_eq!(menu.kind, BOARD);
        assert_eq!(menu.records[menu.page * PAGE_SIZE].1 as usize, BASE);
        menu.click(size, [100., 180.]);
        assert_eq!(menu.page, 3);
        // Without Deepwild there are three pages.
        menu.total = waters::LARVA;
        menu.page = 2;
        menu.click(size, [100., 180.]);
        assert_eq!(menu.page, 0);
        packet.0.pop();
        assert!(Menu::read(BOOK, &mut Reader(&packet.0)).is_none());
    }

    const SIZE: [f32; 2] = [176. + SIDE, 200.];

    fn inventory(i: usize) -> [f32; 2] {
        let [x, y] = slot(i);
        [x + SIDE, y]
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

    fn confirm(m: &mut Menu) -> Option<Order> {
        let Action::Submit(w) = m.click(SIZE, [SIDE + 150., 74.])? else {
            panic!()
        };
        Order::read(w.0[0], &mut Reader(&w.0[1..]))
    }

    #[test]
    fn changing_rods_cancels_the_preview_and_saving_keeps_the_chosen_copy() {
        let mut packet = snapshot(1, 0, NONE);
        add(&mut packet, 3, BASIC, 1, 0, [0; 3]);
        add(&mut packet, 19, BASIC, 1, 27, [0; 3]);
        add(&mut packet, 4, PARTS[0], 3, 0, [0; 3]);
        let mut menu = Menu::read(BENCH, &mut Reader(&packet.0)).unwrap();
        assert_eq!(menu.selected, NONE);
        assert!(menu.click(SIZE, [10., 32.]).is_none());
        assert_eq!(menu.selected, 3);
        assert!(menu.click(SIZE, inventory(4)).is_none());
        assert_eq!(menu.parts, [1, 0, 0]);
        assert!(menu.click(SIZE, inventory(19)).is_none());
        assert_eq!(menu.parts, [0; 3]);
        assert!(confirm(&mut menu).is_none());
        assert!(menu.click(SIZE, inventory(4)).is_none());
        assert!(menu.click(SIZE, inventory(4)).is_none());
        assert_eq!(
            confirm(&mut menu),
            Some(Order {
                serial: 42,
                slot: 19,
                pole: gear::rod(BASIC).unwrap() as u8,
                fit: Some([1, 0, 0])
            })
        );
        menu.click(SIZE, [SIDE + 50., 71.]);
        assert_eq!(menu.parts, [0; 3]);
        assert!(confirm(&mut menu).is_none());

        let mut saved = snapshot(1, FIT, 19);
        add(&mut saved, 3, BASIC, 1, 0, [0; 3]);
        add(&mut saved, 19, BASIC, 1, 27, [1, 0, 0]);
        let m = Menu::read(BENCH, &mut Reader(&saved.0)).unwrap();
        assert_eq!(m.selected, 19);
        assert_eq!(m.inv[19].damage, 27);
        assert_eq!(m.parts, [1, 0, 0]);
        assert_eq!(m.inv[3].parts, [0; 3]);
    }

    #[test]
    fn advanced_recipes_can_be_browsed_empty_handed_but_need_an_explicit_base() {
        let model = gear::rod("angler:cork_rod").unwrap();
        let mut packet = snapshot(1, 0, NONE);
        let mut menu = Menu::read(BENCH, &mut Reader(&packet.0)).unwrap();
        assert!(menu.click(SIZE, [90., 10.]).is_none());
        let index = menu.choices().iter().position(|&i| i == model).unwrap();
        let row = [10., 32. + index as f32 * 24.];
        assert!(menu.click(SIZE, row).is_none());
        assert_eq!(menu.recipe, Some(model));
        assert!(confirm(&mut menu).is_none());
        add(&mut packet, 0, BASIC, 1, 0, [0; 3]);
        add(&mut packet, 12, BASIC, 1, 10, [0; 3]);
        add(&mut packet, 9, "minecraft:leather", 1, 0, [0; 3]);
        add(&mut packet, 35, "minecraft:iron_ingot", 1, 0, [0; 3]);
        let mut m = Menu::read(BENCH, &mut Reader(&packet.0)).unwrap();
        m.click(SIZE, [90., 10.]);
        m.click(SIZE, row);
        assert!(confirm(&mut m).is_none());
        assert!(m.click(SIZE, inventory(12)).is_none());
        assert_eq!(
            confirm(&mut m),
            Some(Order {
                serial: 42,
                slot: 12,
                pole: model as u8,
                fit: None
            })
        );
        m.click(SIZE, [10., 32.]);
        m.click(SIZE, row);
        assert!(confirm(&mut m).is_none());
    }

    #[test]
    fn all_inventory_slots_are_reachable_in_the_rod_list() {
        let mut packet = snapshot(1, 0, NONE);
        for i in 0..SLOTS {
            add(&mut packet, i as u8, BASIC, 1, i as u32, [0; 3]);
        }
        let mut menu = Menu::read(BENCH, &mut Reader(&packet.0)).unwrap();
        for i in 0..SLOTS {
            if i > 0 && i % LIST == 0 {
                menu.click(SIZE, [115., 176.]);
            }
            menu.click(SIZE, [60., 32. + (i % LIST) as f32 * 24.]);
            assert_eq!(menu.selected, i as u8);
        }
    }

    #[test]
    fn invalid_bench_snapshots_are_rejected() {
        for packet in [snapshot(STAGES.len() as u8, 0, NONE), snapshot(0, FIT, 4)] {
            assert!(Menu::read(BENCH, &mut Reader(&packet.0)).is_none());
        }
        let mut packet = snapshot(1, FIT, 4);
        add(&mut packet, 4, BASIC, 1, 5, [0; 3]);
        for n in 0..packet.0.len() {
            assert!(Menu::read(BENCH, &mut Reader(&packet.0[..n])).is_none());
        }
        for i in [4, SLOTS as u8] {
            let mut duplicate = Writer(packet.0.clone());
            add(&mut duplicate, i, BASIC, 1, 5, [0; 3]);
            assert!(Menu::read(BENCH, &mut Reader(&duplicate.0)).is_none());
        }
    }
}
