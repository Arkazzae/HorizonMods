//! Name one bookmark without changing its destination or the world block.
use super::*;
use mod_api::client::widgets::{Button, Outcome, TextField, WidgetId, Widgets};

pub(super) struct Rename {
    sign: Waypoint,
    widgets: Widgets,
    field: WidgetId,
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
            sign,
            widgets,
            field,
            save,
            cancel,
        }
    }

    pub(super) fn draw(&mut self, h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: Point) {
        let [sw, sh] = d.size();
        let height = 106.;
        let x = ((sw - WIDTH) / 2.).floor();
        let y = ((sh - height) / 2.).floor();
        d.blur_behind();
        d.fill([0., 0., sw, sh], 0x8308060b);
        frame(d, [x, y, WIDTH, height]);
        if let Ok(id) = Identifier::parse(signs::icon(&self.sign.block))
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
        for (id, left) in [(self.save, x + 9.), (self.cancel, x + 136.)] {
            if let Some(b) = self.widgets.button_mut(id) {
                b.rect = [left, y + 77., 123., 20.];
            }
        }
        let _ = self.widgets.draw(d, h, mouse);
    }
}

impl Panel {
    pub(super) fn begin_rename(&mut self, h: &dyn ClientHost, index: usize) {
        if let Some(sign) = self.book.as_ref().and_then(|b| b.signs.get(index)) {
            self.rename = Some(Rename::new(h, sign.clone()));
        }
    }

    pub(super) fn input(&mut self, event: impl FnOnce(&mut Widgets) -> Outcome) -> bool {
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
                        change: SignChange::Rename(field.value().into()),
                    }));
                }
                self.rename = None;
            }
            Outcome::Pressed(id) if id == form.cancel => self.rename = None,
            _ => {}
        }
        true
    }
}

pub fn character(h: &dyn ClientHost, c: char) -> bool {
    lock(&PANEL)
        .as_mut()
        .is_some_and(|p| p.input(|w| w.char_typed(h, c)))
}

pub fn drag(h: &dyn ClientHost, mouse: Point, button: i32) -> bool {
    lock(&PANEL)
        .as_mut()
        .is_some_and(|p| p.input(|w| w.mouse_dragged(h, mouse, button)))
}

pub fn release(button: i32) -> bool {
    lock(&PANEL)
        .as_mut()
        .is_some_and(|p| p.input(|w| w.mouse_released(button)))
}
