//! Edit a saved sign's name and icon without changing its destination or the world.
use super::*;
use mod_api::client::widgets::{Button, Outcome, TextField, WidgetId, Widgets};

pub(super) struct Rename {
    sign: Waypoint,
    widgets: Widgets,
    field: WidgetId,
    choices: Vec<(WidgetId, Option<&'static str>)>,
    icon: Option<String>,
    save: WidgetId,
    cancel: WidgetId,
}

impl Rename {
    fn new(h: &dyn ClientHost, sign: Waypoint) -> Self {
        let mut widgets = Widgets::new();
        let mut input = TextField::new([0.; 4], Waypoint::NAME_LIMIT);
        input.message = label(h, "rename_title");
        if let Some(name) = &sign.label {
            input.set_value(name);
            input.edit.select_all();
        }
        let field = widgets.add_text_field(input);
        let choices = std::iter::once(None)
            .chain(Waypoint::ICONS.into_iter().map(Some))
            .map(|item| {
                let id = widgets.add_button(Button::new([0.; 4], Text::literal("")));
                (id, item)
            })
            .collect();
        let button = |key| {
            Button::new(
                [0.; 4],
                Text::translate(format!("gui.trailbound.{key}"), vec![]),
            )
        };
        let save = widgets.add_button(button("rename_save"));
        let cancel = widgets.add_button(button("sign_cancel"));
        widgets.set_focus(h, Some(field));
        Self {
            icon: sign.icon.clone(),
            choices,
            sign,
            widgets,
            field,
            save,
            cancel,
        }
    }

    pub(super) fn draw(&mut self, h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: Point) {
        let [sw, sh] = d.size();
        let height = 147.;
        let x = ((sw - WIDTH) / 2.).floor();
        let y = ((sh - height) / 2.).floor();
        d.blur_behind();
        d.fill([0., 0., sw, sh], 0x8308060b);
        frame(d, [x, y, WIDTH, height]);
        let default_icon = signs::icon(&self.sign.block);
        if let Ok(id) = Identifier::parse(self.icon.as_deref().unwrap_or(default_icon))
            && let Some(item) = h.item_key(&id)
        {
            d.item(item, [x + 9., y + 8.], 20.);
        }
        let [a, b, c] = self.sign.pos();
        let default = signs::default_name(h, &self.sign);
        let caption = format!("{default} • {a}, {b}, {c}");
        d.text(
            &label(h, "rename_title"),
            [x + 35., y + 8.],
            0xff303030,
            false,
        );
        d.text(
            &fit(d, &caption, WIDTH - 44.),
            [x + 35., y + 19.],
            0xff545454,
            false,
        );
        d.text(
            &label(h, "rename_hint"),
            [x + 10., y + 60.],
            0xff454545,
            false,
        );
        if let Some(input) = self.widgets.text_field_mut(self.field) {
            input.rect = [x + 9., y + 33., WIDTH - 18., 20.];
            input.suggestion = input.value().is_empty().then_some(default);
        }
        d.text(
            &label(h, "sign_icon"),
            [x + 10., y + 75.],
            0xff303030,
            false,
        );
        for (i, &(id, _)) in self.choices.iter().enumerate() {
            if let Some(b) = self.widgets.button_mut(id) {
                b.rect = [x + 9. + 23. * i as f32, y + 89., 20., 20.];
            }
        }
        for (id, left) in [(self.save, x + 9.), (self.cancel, x + 136.)] {
            if let Some(b) = self.widgets.button_mut(id) {
                b.rect = [left, y + height - 29., 123., 20.];
            }
        }
        let _ = self.widgets.draw(d, h, mouse);
        // Keep the entire row visible when inspecting neighboring items.
        let mut preview = self.icon.as_deref();
        for &(id, choice) in &self.choices {
            let Some(b) = self.widgets.button(id) else {
                continue;
            };
            let [left, top, width, height] = b.rect;
            if choice == self.icon.as_deref() {
                d.fill([left + 1., top + 1., width - 2., height - 2.], 0xff75d8bb);
                d.fill([left + 2., top + 2., width - 4., height - 4.], 0xff314b48);
            }
            if let Ok(item) = Identifier::parse(choice.unwrap_or(default_icon))
                && let Some(key) = h.item_key(&item)
            {
                d.item(key, [left + 2., top + 2.], 16.);
            }
            if inside(b.rect, mouse) {
                d.request_cursor(CursorShape::PointingHand);
                preview = choice;
            }
        }
        let key = preview
            .and_then(|id| id.strip_prefix("minecraft:"))
            .unwrap_or("default");
        let name = label(h, &format!("sign_icon_{key}"));
        d.text(
            &name,
            [x + WIDTH - 10. - d.text_width(&name), y + 75.],
            0xff454545,
            false,
        );
    }
}

impl Panel {
    pub(super) fn begin_rename(&mut self, h: &dyn ClientHost, index: usize) {
        if let Some(sign) = self.book.as_ref().and_then(|b| b.signs.get(index)) {
            self.rename = Some(Rename::new(h, sign.clone()));
        }
    }

    pub(super) fn input(
        &mut self,
        h: &dyn ClientHost,
        event: impl FnOnce(&mut Widgets) -> Outcome,
    ) -> bool {
        let Some(form) = &mut self.rename else {
            return false;
        };
        match event(&mut form.widgets) {
            Outcome::Submitted(id) | Outcome::Pressed(id)
                if id == form.save || id == form.field =>
            {
                if let Some(field) = form.widgets.text_field(form.field) {
                    self.pending = Some(Click::Decide(Decision::Sign {
                        slot: self.slot,
                        sign: form.sign.clone(),
                        change: SignChange::Edit {
                            name: field.value().into(),
                            icon: form.icon.take(),
                        },
                    }));
                }
                self.rename = None;
            }
            Outcome::Pressed(id) if id == form.cancel => self.rename = None,
            Outcome::Pressed(id) => {
                if let Some((_, choice)) = form.choices.iter().find(|(button, _)| *button == id) {
                    form.icon = choice.map(str::to_owned);
                    form.widgets.set_focus(h, Some(form.field));
                }
            }
            _ => {}
        }
        true
    }
}

pub fn character(h: &dyn ClientHost, c: char) -> bool {
    lock(&PANEL)
        .as_mut()
        .is_some_and(|p| p.input(h, |w| w.char_typed(h, c)))
}

pub fn drag(h: &dyn ClientHost, mouse: Point, button: i32) -> bool {
    lock(&PANEL)
        .as_mut()
        .is_some_and(|p| p.input(h, |w| w.mouse_dragged(h, mouse, button)))
}

pub fn release(h: &dyn ClientHost, button: i32) -> bool {
    lock(&PANEL)
        .as_mut()
        .is_some_and(|p| p.input(h, |w| w.mouse_released(button)))
}
