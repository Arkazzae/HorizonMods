//! Draws the keyboard with the game's own buttons, so that a resource pack changes it as well.
use super::{
    Filter, Fix, Kind, Open, Spot,
    binds::{FILTERS, NONE},
    board::{CAPS, Cap},
};
use mod_api::{text::TextStyle, *};

const WHITE: u32 = 0xffffffff;
const GREY: u32 = 0xffa0a0a0;
const DARK: u32 = 0xff707070;
const SHADE: u32 = 0xff303030;
/// The colour the game marks conflicts with.
const YELLOW: u32 = 0xffffff55;
const BUTTON: &str = "gui/sprites/widget/button";
const BRIGHT: &str = "gui/sprites/widget/button_highlighted";
const OFF: &str = "gui/sprites/widget/button_disabled";

// Small pictures, a letter per pixel. The dots are always dark.
const LEFT: &[&str] = &["  #  ", " ##  ", "#####", " ##  ", "  #  "];
const RIGHT: &[&str] = &["  #  ", "  ## ", "#####", "  ## ", "  #  "];
const UP: &[&str] = &["  #  ", " ### ", "#####", "  #  ", "  #  "];
const DOWN: &[&str] = &["  #  ", "  #  ", "#####", " ### ", "  #  "];
const RETURN: &[&str] = &["     #", "  #  #", " ##  #", "######", " ##   ", "  #   "];
const RESET: &[&str] = &[
    "  #    ", " ##### ", "  #   #", "      #", " #    #", "  ####  ",
];
const MOUSE_LEFT: &[&str] = &[
    " ## .. ", "### ...", "### ...", "### ...", "       ", ".......", ".......", " ..... ",
];
const MOUSE_MIDDLE: &[&str] = &[
    " .. .. ", "..   ..", ".. # ..", ".. # ..", "..   ..", ".......", ".......", " ..... ",
];
const MOUSE_RIGHT: &[&str] = &[
    " .. ## ", "... ###", "... ###", "... ###", "       ", ".......", ".......", " ..... ",
];

fn picture(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "key.keyboard.left" | "key.keyboard.backspace" => LEFT,
        "key.keyboard.right" => RIGHT,
        "key.keyboard.up" => UP,
        "key.keyboard.down" => DOWN,
        "key.keyboard.keypad.enter" => RETURN,
        "key.mouse.left" => MOUSE_LEFT,
        "key.mouse.middle" => MOUSE_MIDDLE,
        "key.mouse.right" => MOUSE_RIGHT,
        _ => return None,
    })
}
struct Pen<'a> {
    draw: &'a mut dyn DrawContext,
    /// Window pixels in one GUI pixel.
    pixel: f32,
}
impl Pen<'_> {
    fn stamp(&mut self, rows: &[&str], [x, y, w, h]: [f32; 4], color: u32) {
        let wide = rows.iter().map(|r| r.len()).max().unwrap_or(0) as f32;
        let left = (x + (w - wide) * 0.5).round();
        let top = (y + (h - rows.len() as f32) * 0.5).round();
        for (row, dy) in rows.iter().zip(0..) {
            for (c, dx) in row.chars().zip(0..) {
                let color = match c {
                    '#' => color,
                    '.' => SHADE,
                    _ => continue,
                };
                let at = [left + dx as f32, top + dy as f32, 1., 1.];
                self.draw.fill(at, color)
            }
        }
    }
    /// The largest size below the usual one that fits and keeps the letters sharp.
    fn scale(&self, width: f32, room: f32) -> f32 {
        let steps = (self.pixel * (room / width.max(1.)).min(1.)).floor();
        steps.max((self.pixel * 0.5).ceil()).max(1.) / self.pixel
    }
    fn centred(&mut self, text: &str, rect: [f32; 4], color: u32) {
        let scale = self.scale(self.draw.text_width(text) - 1., rect[2] - 2.);
        self.scaled(text, rect, color, scale)
    }
    fn scaled(&mut self, text: &str, [x, y, w, h]: [f32; 4], color: u32, scale: f32) {
        let width = self.draw.text_width(text);
        let snap = |v: f32| (v * self.pixel).round() / self.pixel;
        let at = [
            snap(x + (w - (width - 1.) * scale) * 0.5),
            snap(y + (h - 7. * scale) * 0.5),
        ];
        self.draw.text_scaled(text, at, color, true, scale)
    }
    /// As much of the text as fits. True when something is missing.
    fn line(&mut self, text: &str, at: [f32; 2], room: f32, color: u32) -> bool {
        if self.draw.text_width(text) <= room {
            self.draw.text(text, at, color, true);
            return false;
        }
        let mut text = text.to_owned();
        while !text.is_empty() && self.draw.text_width(&text) + 6. > room {
            text.pop();
        }
        self.draw
            .text(&format!("{}...", text.trim_end()), at, color, true);
        true
    }
    fn button(&mut self, text: &str, rect: [f32; 4], active: bool, over: bool) {
        let _ = (self.draw).widget_button(rect, &Text::literal(text), active, over && active);
    }
}

pub fn page(draw: &mut dyn DrawContext, open: &Open, pixel: f32, millis: u64) {
    let over = open.spot(open.mouse);
    let mut pen = Pen { draw, pixel };
    let mut hint: Vec<(String, u32)> = vec![];
    head(&mut pen, open, over, millis);
    for (i, cap) in CAPS.iter().enumerate() {
        key(&mut pen, open, cap, over == Some(Spot::Cap(i)));
        if over == Some(Spot::Cap(i)) {
            hint = about(open, &cap.key)
        }
    }
    list(&mut pen, open, over, &mut hint);
    let p = &open.places;
    let changed = open.book.count(Filter::Changed) > 0;
    for (word, rect, spot, active) in [
        ("undo", p.undo, Spot::Undo, !open.undo.is_empty()),
        ("reset", p.reset, Spot::Defaults, changed),
        ("done", p.done, Spot::Done, true),
        ("list", p.stock, Spot::Stock, true),
    ] {
        pen.button(open.words.get(word), rect, active, over == Some(spot))
    }
    let shape = match over {
        None | Some(Spot::Bar) => None,
        Some(Spot::Search) => Some(CursorShape::Ibeam),
        Some(_) => Some(CursorShape::PointingHand),
    };
    if let Some(shape) = shape {
        pen.draw.request_cursor(shape)
    }
    if !hint.is_empty() {
        let lines: Vec<_> = hint.iter().map(|(t, c)| coloured(t, *c)).collect();
        let _ = pen.draw.gui_tooltip(&lines, open.mouse);
    }
}
fn coloured(text: &str, color: u32) -> Text {
    let mut style = TextStyle::default();
    style.color = Some(format!("#{:06x}", color & 0xffffff));
    Text::literal(text).with_style(style)
}

/// The filters and the search, or what the page waits for.
fn head(pen: &mut Pen, open: &Open, over: Option<Spot>, millis: u64) {
    let [x, y, w, _] = open.places.tabs;
    let [sx, sy, sw, sh] = open.places.search;
    let message = if let Some(i) = open.waiting() {
        let label = &open.book.binds[i].raw.label;
        Some((open.words.with("wait", &[label]), w + 6. + sw))
    } else if let Some(note) = &open.note {
        let room = if note.fix.is_some() {
            sw + 6. - 76.
        } else {
            sw + 6.
        };
        Some((note.text.clone(), w + room))
    } else if let (true, Some(key)) = (open.adding, &open.key) {
        Some((open.words.with("pick", &[open.name(key)]), w))
    } else {
        None
    };
    if let Some((text, room)) = &message {
        pen.line(text, [x + 1., y + 5.], *room, YELLOW);
    } else {
        for (i, filter) in FILTERS.into_iter().enumerate() {
            let rect @ [x, y, w, h] = open.tabs[i];
            let chosen = open.key.is_none() && open.filter == filter;
            let over = over == Some(Spot::Tab(filter));
            pen.draw
                .focus_target(rect, FocusKind::Tab { selected: chosen });
            let sprite = if chosen || over { BRIGHT } else { BUTTON };
            pen.draw.gui_nine_slice(sprite, rect, WHITE);
            let color = match filter {
                Filter::Clashes if open.book.count(filter) > 0 => YELLOW,
                _ if chosen || over => WHITE,
                _ => 0xffe0e0e0,
            };
            pen.centred(&open.tab_text(i), [x + 1., y, w - 2., h], color)
        }
    }
    if let Some((fix, _)) = open.note.as_ref().and_then(|n| n.fix.as_ref()) {
        let word = match fix {
            Fix::Swap => "swap",
            Fix::Free => "free",
        };
        pen.button(
            open.words.get(word),
            open.fix(),
            true,
            over == Some(Spot::Fix),
        );
        return;
    }
    if open.wait.is_some() || open.note.is_some() {
        return;
    }
    let sprite = if open.typing {
        "gui/sprites/widget/text_field_highlighted"
    } else {
        "gui/sprites/widget/text_field"
    };
    pen.draw.focus_target([sx, sy, sw, sh], FocusKind::Row);
    pen.draw.gui_nine_slice(sprite, [sx, sy, sw, sh], WHITE);
    let at = [sx + 4., sy + 5.];
    if open.query.is_empty() && !open.typing {
        pen.line(open.words.get("search"), at, sw - 8., DARK);
        return;
    }
    // The end of a long search stays in sight.
    let mut text = &*open.query;
    while pen.draw.text_width(text) > sw - 14. {
        text = &text[text.chars().next().map_or(0, char::len_utf8)..]
    }
    pen.draw.text(text, at, 0xffe0e0e0, true);
    if open.typing && (millis / 300).is_multiple_of(2) {
        let end = at[0] + pen.draw.text_width(text);
        pen.draw.text("_", [end, at[1]], 0xffe0e0e0, true)
    }
}

fn key(pen: &mut Pen, open: &Open, cap: &Cap, over: bool) {
    let rect = open.places.cap(cap);
    // Keys that only act with the debug key held leave it free.
    let used: Vec<_> = (open.book.on(&cap.key))
        .map(|i| &open.book.binds[i])
        .filter(|b| !b.debug)
        .collect();
    let clash = used.iter().any(|b| !b.clashes.is_empty());
    let waits = open
        .waiting()
        .is_some_and(|i| open.book.binds[i].raw.key == cap.key);
    let chosen = waits || open.key.as_ref() == Some(&cap.key);
    let (sprite, color) = match () {
        _ if over => (BRIGHT, WHITE),
        _ if used.is_empty() => (OFF, GREY),
        _ => (BUTTON, WHITE),
    };
    pen.draw.focus_target(rect, FocusKind::Row);
    let tint = if clash { 0xffffe680 } else { WHITE };
    pen.draw.gui_nine_slice(sprite, rect, tint);
    if chosen {
        let [x, y, w, h] = rect;
        for edge in [
            [x, y, w, 1.],
            [x, y + h - 1., w, 1.],
            [x, y, 1., h],
            [x + w - 1., y, 1., h],
        ] {
            pen.draw.fill(edge, WHITE)
        }
    }
    let color = if clash { YELLOW } else { color };
    match (picture(&cap.key), cap.text) {
        (Some(rows), _) => pen.stamp(rows, rect, color),
        (_, Some("")) => {}
        // Words on keys are small and all of one size, as on a real keyboard.
        (_, Some(text)) if text.len() > 1 => {
            let scale = pen.scale(17., open.places.unit - 5.);
            pen.scaled(text, rect, color, scale)
        }
        (_, text) => pen.centred(text.unwrap_or_else(|| open.name(&cap.key)), rect, color),
    }
}
/// What a key does, for the tooltip.
fn about(open: &Open, key: &str) -> Vec<(String, u32)> {
    let mut lines = vec![(open.name(key).to_owned(), WHITE)];
    for i in open.book.on(key) {
        let bind = &open.book.binds[i];
        let color = match () {
            _ if !bind.clashes.is_empty() => YELLOW,
            _ if bind.debug => DARK,
            _ => GREY,
        };
        let text = if bind.debug || bind.raw.modifiers != 0 {
            let chord = open.chord(key, bind.raw.modifiers, bind.debug);
            format!("{} ({chord})", bind.raw.label)
        } else {
            bind.raw.label.clone()
        };
        lines.push((text, color))
    }
    if lines.len() == 1 {
        lines.push((open.words.get("unused").to_owned(), GREY))
    }
    lines
}

fn list(pen: &mut Pen, open: &Open, over: Option<Spot>, hint: &mut Vec<(String, u32)>) {
    let area @ [x, y, w, h] = open.places.list;
    pen.draw.fill([x - 2., y - 1., w + 4., 1.], 0x33ffffff);
    if pen.draw.push_clip(area).is_err() {
        return;
    }
    if open.items.is_empty() {
        pen.centred(open.words.get("empty"), [x, y, w, h.min(40.)], GREY)
    }
    for item in &open.items {
        let rect @ [left, top, wide, tall] = open.place(item);
        if top + tall <= y || top >= y + h {
            continue;
        }
        match &item.kind {
            Kind::Head(title) => {
                pen.line(title, [left + 1., top + 5.], wide, GREY);
            }
            Kind::Add => {
                let rect = [left, top + 1., wide, 16.];
                pen.button(open.words.get("add"), rect, true, over == Some(Spot::Add))
            }
            Kind::Row(i) => row(pen, open, *i, rect, over, hint),
        }
    }
    let _ = pen.draw.pop_clip();
    if let Some([x, y, w, h]) = open.bar() {
        let most = open.tall - h;
        let grip = open.grip();
        let at = y + ((h - grip) * open.scroll / most).round();
        let (back, front) = (
            "gui/sprites/widget/scroller_background",
            "gui/sprites/widget/scroller",
        );
        pen.draw.gui_nine_slice(back, [x, y, w, h], WHITE);
        pen.draw.gui_nine_slice(front, [x, at, w, grip], WHITE);
        pen.draw.scroll_area(area, open.scroll, most);
    }
}
fn row(
    pen: &mut Pen,
    open: &Open,
    i: usize,
    rect @ [x, y, w, h]: [f32; 4],
    over: Option<Spot>,
    hint: &mut Vec<(String, u32)>,
) {
    let bind = &open.book.binds[i];
    let here = over == Some(Spot::Row(i));
    let waits = open.waiting() == Some(i);
    if here || waits {
        pen.draw.fill([x, y, w, h], 0x22ffffff)
    }
    let changed = bind.changed() && !open.adding;
    let wide = (w * 0.36).clamp(56., 96.).round();
    let button = [x + w - 18. - wide, y + 1., wide, 16.];
    let cut = pen.line(
        &bind.raw.label,
        [x + 2., y + 5.],
        w - wide - 24.,
        if here || waits { WHITE } else { 0xffe0e0e0 },
    );
    let chord = open.chord(&bind.raw.key, bind.raw.modifiers, bind.debug);
    let unbound = bind.raw.key == NONE;
    let (text, color) = match () {
        _ if waits => ("> ... <".to_owned(), YELLOW),
        _ if unbound => ("-".to_owned(), GREY),
        _ if !bind.clashes.is_empty() => (chord.clone(), YELLOW),
        _ => (chord.clone(), WHITE),
    };
    let sprite = if here || waits { BRIGHT } else { BUTTON };
    pen.draw.focus_target(button, FocusKind::Row);
    pen.draw.gui_nine_slice(sprite, button, WHITE);
    pen.centred(&text, [button[0] + 2., button[1], wide - 4., 16.], color);
    if changed {
        let reset = Open::reset(rect);
        let over = over == Some(Spot::Reset(i));
        pen.draw.focus_target(reset, FocusKind::Row);
        pen.draw
            .gui_nine_slice(if over { BRIGHT } else { BUTTON }, reset, WHITE);
        pen.stamp(RESET, reset, WHITE);
        if over {
            let old = open.chord(
                &bind.raw.default_key,
                bind.raw.default_modifiers,
                bind.debug,
            );
            *hint = vec![(open.words.with("default", &[&old]), WHITE)]
        }
    }
    let alone = open.key.is_some() && !open.adding;
    if here && (cut || alone || !bind.clashes.is_empty()) {
        *hint = vec![(bind.raw.label.clone(), WHITE)];
        if alone {
            hint.push((open.book.sections[bind.section].clone(), GREY))
        }
        for &other in &bind.clashes {
            let other = &open.book.binds[other].raw;
            hint.push((
                format!("{}: {} ({})", chord, other.label, other.owner_title),
                YELLOW,
            ))
        }
    }
}
