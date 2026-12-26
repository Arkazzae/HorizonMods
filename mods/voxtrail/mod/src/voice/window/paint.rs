//! The mixer uses Horizon's menu controls. The page row and footer stay fixed while the settings scroll.

use crate::MOD_ID;
use mod_api::{ClientHost, CursorShape, DrawContext, Text};
use voxtrail_audio::packet::Effort;
use voxtrail_audio::screen::Needle;

use super::super::{hud, keys, mic};
use super::pages::{parts, status, wrap};
use super::{Button, Drag, GREY, HIGH, Page, Part, Placed, Ui, WHITE, YELLOW, inside, say};

const WIDE: f32 = 310.0;
const AMBER: u32 = 0xFFFF_C34A;
const SCROLLER: f32 = 6.0;
const TIP: f32 = 180.0;

pub(super) fn paint(host: &dyn ClientHost, draw: &mut dyn DrawContext, ui: &mut Ui, mouse: [f32; 2]) {
    let [w, h] = draw.size();
    let wide = WIDE.min(w - 20.0);
    let left = ((w - wide) / 2.0).floor();
    let first = 49.0;
    let end = h - 32.0;
    ui.list = [left, first, wide + SCROLLER + 3.0, end - first];
    let (mut all, long) = parts(host, draw, ui, [left, wide]);
    ui.longest = (long - ui.list[3]).max(0.0);
    ui.scroll = ui.scroll.clamp(0.0, ui.longest).round();

    draw.blur_behind();
    draw.draw_menu_background([0.0, 0.0, w, h], true);
    draw.fill([0.0, first, w, end - first], 0x5000_0000);
    draw.tiled_sprite("gui/inworld_header_separator", [0.0, first - 2.0, w, 2.0], 32.0, WHITE);
    draw.tiled_sprite("gui/inworld_footer_separator", [0.0, end, w, 2.0], 32.0, WHITE);

    let title = say(host, "title", &[]);
    let (status, color) = status(host);
    let title_width = draw.text_width(&title);
    let short = hud::cut(draw, &status, wide - 38.0 - title_width);
    let x = ((w - 36.0 - title_width - draw.text_width(&short)) / 2.0).floor();
    draw.sprite("voxtrail:voice/voxtrail", [0.0, 0.0, 16.0, 16.0], [x, 5.0, 16.0, 16.0], None);
    draw.text(&title, [x + 21.0, 9.0], WHITE, true);
    draw.fill([x + 27.0 + title_width, 9.0, 1.0, 8.0], 0xFF80_8080);
    draw.text(&short, [x + 35.0 + title_width, 9.0], color, true);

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
    let header = [left, 0.0, wide, 26.0];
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
        draw.gui_nine_slice("gui/sprites/widget/scroller_background", [x, first, SCROLLER, ui.list[3]], WHITE);
        draw.gui_nine_slice("gui/sprites/widget/scroller", [x, y, SCROLLER, high], WHITE);
        [x, y, SCROLLER, high]
    });
    let _ = draw.pop_clip();

    for (i, page) in Page::ALL.into_iter().enumerate() {
        let start =
            |n: usize| if n == 0 { 0.0 } else { 8.0 + ((wide - 8.0) * n as f32 / Page::ALL.len() as f32).round() };
        let rect = [left + start(i), 24.0, start(i + 1) - start(i) - 1.0, HIGH];
        let label = say(host, &format!("page.{}", page.id()), &[]);
        let over = held.is_none() && inside(rect, mouse);
        let short = hud::cut(draw, &label, rect[2] - 4.0);
        if over && short != label {
            tip = Some((label, rect));
        }
        let current = page == ui.page;
        let _ = draw.widget_button(rect, &Text::literal(""), !current, over && !current);
        centred(draw, &short, rect[0] + rect[2] / 2.0, rect[1] + 6.0, if current { AMBER } else { WHITE });
        if current {
            draw.fill([rect[0], rect[1] + HIGH, rect[2], 2.0], AMBER);
        } else if over {
            draw.request_cursor(CursorShape::PointingHand);
        }
        all.push(Placed { rect, part: Part::Tab(page), active: true, tip: None });
    }

    let label = host.translate("gui.done").unwrap_or_else(|| "Done".into());
    let done = Placed {
        rect: [((w - 200.0) / 2.0).floor(), end + 7.0, 200.0, HIGH],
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

fn centred(draw: &mut dyn DrawContext, text: &str, x: f32, y: f32, color: u32) {
    let x = (x - draw.text_width(text) / 2.0).floor();
    draw.text(text, [x, y], color, true);
}

fn piece(host: &dyn ClientHost, draw: &mut dyn DrawContext, placed: &Placed, over: bool, needle: Needle) {
    let Placed { rect, part, active, .. } = placed;
    let [x, y, w, h] = *rect;
    let bright = over && *active;
    match part {
        Part::Heading(text) => centred(draw, text, x + w / 2.0, y, WHITE),
        Part::Note(text, color) => centred(draw, text, x + w / 2.0, y, *color),
        Part::Button(_, label) => {
            let shown = hud::cut(draw, label, w - 8.0);
            let _ = draw.widget_button(*rect, &Text::literal(shown), *active, bright);
        }
        Part::Icon(_, icon) => {
            let _ = draw.widget_button(*rect, &Text::literal(""), *active, bright);
            draw.sprite(
                &format!("{MOD_ID}:voice/{icon}"),
                [0.0, 0.0, 16.0, 16.0],
                [x + 2.0, y + 3.0, 16.0, 16.0],
                None,
            );
        }
        Part::Slider(_, label, value) => {
            let ends = if bright { "_highlighted" } else { "" };
            draw.gui_nine_slice(&format!("gui/sprites/widget/slider{ends}"), *rect, WHITE);
            let handle = [x + (value * (w - 8.0)).floor(), y, 8.0, h];
            draw.gui_nine_slice(&format!("gui/sprites/widget/slider_handle{ends}"), handle, WHITE);
            let shown = hud::cut(draw, label, w - 8.0);
            centred(draw, &shown, x + w / 2.0, y + 6.0, if *active { WHITE } else { GREY });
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
    draw.gui_nine_slice("gui/sprites/widget/slider", rect, WHITE);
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
