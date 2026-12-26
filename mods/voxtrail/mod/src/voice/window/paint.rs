//! Voice mixer. The page selector moves to the top when the window is too narrow for a sidebar.

use crate::MOD_ID;
use mod_api::{ClientHost, CursorShape, DrawContext, Text};
use voxtrail_audio::packet::Effort;
use voxtrail_audio::screen::Needle;

use super::super::{hud, keys, mic};
use super::pages::{parts, status, wrap};
use super::{Button, Drag, GREY, HIGH, Page, Part, Placed, Ui, WHITE, YELLOW, inside, say};

const WIDE: f32 = 326.0;
const RAIL: f32 = 84.0;
const ACCENT: u32 = 0xFF82_E5CF;
const PANEL: u32 = 0xF41A_2934;
const CONTROL: u32 = 0xFF31_4553;
const HOVER: u32 = 0xFF46_6575;
const SCROLLER: f32 = 6.0;
const TIP: f32 = 180.0;

pub(super) fn paint(host: &dyn ClientHost, draw: &mut dyn DrawContext, ui: &mut Ui, mouse: [f32; 2]) {
    let [w, h] = draw.size();
    let sidebar = w >= 420.0 && h >= 190.0;
    let rail = if sidebar { RAIL } else { 0.0 };
    let wide = WIDE.min(w - rail - 20.0);
    let left = ((w - wide - rail) / 2.0).floor() + rail;
    let edge = left - rail;
    let top = ((h - 220.0) / 2.0).floor().max(4.0);
    let first = top + if sidebar { 30.0 } else { 52.0 };
    let end = h - top - if sidebar { 6.0 } else { 30.0 };
    ui.list = [left, first, wide + SCROLLER + 3.0, end - first];
    let (mut all, long) = parts(host, draw, ui, [left, wide]);
    ui.longest = (long - ui.list[3]).max(0.0);
    ui.scroll = ui.scroll.clamp(0.0, ui.longest).round();

    draw.blur_behind();
    draw.fill([0.0, 0.0, w, h], 0x5506_101A);
    let width = wide + rail;
    draw.fill([edge - 7.0, top, width + 16.0, h - top * 2.0], PANEL);
    draw.fill([edge - 7.0, top, width + 16.0, 26.0], 0xFF10_1E29);
    // A small waveform marks the input strip.
    for (i, high) in [4.0, 10.0, 16.0, 6.0, 10.0, 4.0].into_iter().enumerate() {
        draw.fill([edge + 2.0 + 3.0 * i as f32, top + 13.0 - high / 2.0, 2.0, high], ACCENT);
    }
    let title = say(host, "title", &[]);
    draw.text(&title, [edge + 25.0, top + 9.0], WHITE, true);
    let (status, color) = status(host);
    let short = hud::cut(draw, &status, width - 36.0 - draw.text_width(&title));
    let status_x = edge + width - draw.text_width(&short);
    draw.text(&short, [status_x, top + 9.0], color, false);

    let _ = draw.push_clip(ui.list);
    for placed in &mut all {
        placed.rect[1] += first - ui.scroll;
    }
    all.retain(|p| p.rect[1] + p.rect[3] > first && p.rect[1] < end);
    let (held, list) = (ui.drag, ui.list);
    let over = |p: &Placed| match held {
        Some(Drag::Slider(slider, _)) => matches!(p.part, Part::Slider(s, ..) if s == slider),
        Some(Drag::Scroller(_)) => false,
        None => inside(p.rect, mouse) && inside(list, mouse),
    };
    let header = [edge, top, width, 26.0];
    let mut tip = (short != status && inside(header, mouse)).then_some((status, header));
    for placed in &all {
        let over = over(placed);
        piece(host, draw, placed, over, ui.needle);
        if over && held.is_none() {
            let clipped = match &placed.part {
                Part::Button(_, label) if draw.text_width(label) > placed.rect[2] - 8.0 => Some(label.clone()),
                _ => None,
            };
            tip = clipped.or_else(|| placed.tip.clone()).map(|tip| (tip, placed.rect));
        }
    }
    ui.scroller = (ui.longest > 0.0).then(|| {
        let high = (ui.list[3] * ui.list[3] / long).max(16.0).floor();
        let x = left + wide + 3.0;
        let y = first + ((ui.list[3] - high) * ui.scroll / ui.longest).floor();
        draw.fill([x, first, SCROLLER, ui.list[3]], 0xFF10_1E29);
        draw.fill([x + 1.0, y, SCROLLER - 2.0, high], GREY);
        [x, y, SCROLLER, high]
    });
    let _ = draw.pop_clip();

    for (i, page) in Page::ALL.into_iter().enumerate() {
        let start = |n: usize| (wide * n as f32 / Page::ALL.len() as f32).round();
        let rect = if sidebar {
            [edge, first + 4.0 + i as f32 * 23.0, RAIL - 9.0, HIGH]
        } else {
            [edge + start(i), top + 29.0, start(i + 1) - start(i), HIGH]
        };
        let label = say(host, &format!("page.{}", page.id()), &[]);
        let over = held.is_none() && inside(rect, mouse);
        tab(draw, rect, &label, page == ui.page, over, sidebar);
        all.push(Placed { rect, part: Part::Tab(page), active: true, tip: None });
    }

    let label = host.translate("gui.done").unwrap_or_else(|| "Done".into());
    let done = Placed {
        rect: if sidebar {
            [edge, end - HIGH, RAIL - 9.0, HIGH]
        } else {
            [(w / 2.0).floor() - 60.0, end + 4.0, 120.0, HIGH]
        },
        part: Part::Button(Button::Done, label),
        active: true,
        tip: None,
    };
    let over = held.is_none() && inside(done.rect, mouse);
    piece(host, draw, &done, over, ui.needle);
    all.push(done);
    ui.parts = all;

    if let Some((tip, [x, y, _, high])) = tip {
        let lines: Vec<Text> = wrap(draw, &tip, TIP).into_iter().map(Text::literal).collect();
        // Under what it is about, or over it, but never on it. The game puts it 12 to the right of here and 12 up.
        let tall = lines.len() as f32 * 10.0 + 8.0;
        let below = y + high + tall < h;
        let _ = draw.gui_tooltip(&lines, [x - 8.0, if below { y + high + 17.0 } else { y - tall + 13.0 }]);
    }
}

fn tab(draw: &mut dyn DrawContext, rect: [f32; 4], label: &str, open: bool, over: bool, sidebar: bool) {
    let [x, y, w, h] = rect;
    if open || over {
        draw.fill(rect, if open { 0xFF28_5558 } else { CONTROL });
    }
    if open {
        draw.fill(if sidebar { [x, y, 2.0, h] } else { [x, y + h - 2.0, w, 2.0] }, ACCENT);
    }
    let color = if open {
        ACCENT
    } else if over {
        WHITE
    } else {
        GREY
    };
    if sidebar {
        draw.text(label, [x + 7.0, y + 6.0], color, true);
    } else {
        let text = hud::cut(draw, label, w - 2.0);
        centred(draw, &text, x + w / 2.0, y + 6.0, color);
    }
    if over {
        draw.request_cursor(CursorShape::PointingHand);
    }
}

fn centred(draw: &mut dyn DrawContext, text: &str, x: f32, y: f32, color: u32) {
    let x = (x - draw.text_width(text) / 2.0).floor();
    draw.text(text, [x, y], color, true);
}

fn piece(host: &dyn ClientHost, draw: &mut dyn DrawContext, placed: &Placed, over: bool, needle: Needle) {
    let Placed { rect, part, active, .. } = placed;
    let [x, y, w, h] = *rect;
    let bright = over && *active;
    if matches!(part, Part::Button(..) | Part::Icon(..) | Part::Slider(..)) {
        draw.fill(
            *rect,
            if bright {
                HOVER
            } else if *active {
                CONTROL
            } else {
                0xFF23_3540
            },
        );
    }
    match part {
        Part::Heading(text) => {
            draw.text(text, [x, y], ACCENT, true);
            let start = draw.text_width(text) + 7.0;
            draw.fill([x + start, y + 4.0, w - start, 1.0], CONTROL);
        }
        Part::Note(text, color) => centred(draw, text, x + w / 2.0, y, *color),
        Part::Button(button, label) => {
            let color = if !*active {
                GREY
            } else if matches!(button, Button::Done | Button::Listen) {
                ACCENT
            } else {
                WHITE
            };
            let shown = hud::cut(draw, label, w - 8.0);
            centred(draw, &shown, x + w / 2.0, y + 6.0, color);
        }
        Part::Icon(_, icon) => {
            draw.sprite(
                &format!("{MOD_ID}:voice/{icon}"),
                [0.0, 0.0, 16.0, 16.0],
                [x + 2.0, y + 3.0, 16.0, 16.0],
                None,
            );
        }
        Part::Slider(_, label, value) => {
            let position = (value * (w - 8.0)).round();
            let color = if *active { ACCENT } else { GREY };
            draw.fill([x + 4.0, y + h - 4.0, w - 8.0, 2.0], 0xFF10_1E29);
            draw.fill([x + 4.0, y + h - 4.0, position, 2.0], color);
            draw.fill([x + 2.0 + position, y + h - 5.0, 4.0, 4.0], color);
            let shown = hud::cut(draw, label, w - 8.0);
            centred(draw, &shown, x + w / 2.0, y + 3.0, if *active { WHITE } else { GREY });
        }
        Part::Meter => meter(host, draw, *rect, needle),
        Part::Player { player, name, step } => {
            hud::bar(draw, [x, y + 6.0], *step);
            hud::head(draw, *player, [x + 4.0, y + 6.0]);
            let name = hud::cut(draw, name, w - 16.0);
            draw.text(&name, [x + 16.0, y + 6.0], WHITE, true);
        }
        Part::Tab(..) => {}
    }
    if bright && matches!(part, Part::Button(..) | Part::Icon(..) | Part::Slider(..)) {
        draw.request_cursor(CursorShape::PointingHand);
    }
}

/// What the microphone hears, or why it hears nothing.
fn meter(host: &dyn ClientHost, draw: &mut dyn DrawContext, rect: [f32; 4], needle: Needle) {
    let [x, y, w, h] = rect;
    draw.fill(rect, 0xFF10_1E29);
    let now = mic::meter();
    let word = match mic::trouble() {
        _ if keys::muted() => Some(("meter.muted", YELLOW)),
        Some(trouble) => Some((trouble, YELLOW)),
        None if !now.running => Some(("meter.closed", GREY)),
        None => None,
    };
    if let Some((key, color)) = word {
        let text = host.translate(key).unwrap_or_else(|| say(host, key, &[]));
        return centred(draw, &text, x + w / 2.0, y + 6.0, color);
    }
    let color = match now.effort {
        _ if !now.open => 0xFF8A_929E,
        Effort::Whisper => 0xFF84_C4F4,
        Effort::Talk => hud::LIT,
        Effort::Shout => 0xFFFF_B834,
    };
    let (from, room) = (x + 4.0, w - 8.0);
    let steps = (room / 4.0).floor();
    let lit = (needle.level() * steps).round();
    for i in 0..steps as u32 {
        let i = i as f32;
        draw.fill([from + i * 4.0, y + 5.0, 3.0, h - 10.0], if i < lit { color } else { hud::UNLIT });
    }
    if now.threshold > 0.0 {
        let at = from + (now.threshold.min(1.0) * steps).round() * 4.0 - 1.0;
        draw.fill([at - 1.0, y + 2.0, 3.0, h - 4.0], 0xFF00_0000);
        draw.fill([at, y + 3.0, 1.0, h - 6.0], WHITE);
    }
}
