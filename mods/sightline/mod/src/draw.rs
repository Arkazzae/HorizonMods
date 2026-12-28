use crate::{
    Style,
    look::{Client, client},
    plaque::Title,
    tuning,
};
use mod_api::{ClientHost, DrawContext, GuiLayer, GuiLayerPlacement};
use std::time::Instant;

const LAYER: &str = "sightline:plaque";
const UNKNOWN: &str = "???";

/// A name that nobody knows yet.
const GREY: u32 = 0xffb9_b6c6;
/// A name that has just been learned.
const GOLD: u32 = 0xffff_e08a;
const SECOND: u32 = 0xffcd_c6b8;
const BACKGROUND: u32 = 0x0010_131c;

/// Widths in GUI pixels: a letter of the bar that covers a name, and what is around the words.
const LETTER: f32 = 6.0;
const RIBBON_MARGIN: f32 = 10.0;
/// Time between letters on discovery, in seconds.
const SPELLING: f32 = 0.045;

/// What can stand between the plaque and the edge of the screen.
const ABOVE: [&str; 2] = ["minecraft:boss_overlay", "minecraft:effects"];
const BELOW: [&str; 15] = [
    "minecraft:hotbar",
    "minecraft:contextual_info_bar",
    "minecraft:chat",
    "minecraft:subtitle_overlay",
    "weatherfront:exposure",
    "voxtrail:voice",
    "lifeline:rescue",
    "snowbound:jump_bar",
    "minecraft:player_health",
    "minecraft:armor_level",
    "minecraft:food_level",
    "minecraft:vehicle_health",
    "minecraft:air_level",
    "minecraft:selected_item_name",
    "minecraft:overlay_message",
];
/// Half of the crosshair and a gap.
const AIM: f32 = 10.0;

pub fn layers(layers: &mut Vec<GuiLayer>) {
    layers.push(GuiLayer {
        id: LAYER.into(),
        placement: GuiLayerPlacement::Above("minecraft:boss_overlay".into()),
    });
}

/// What the three looks have in common.
struct Pen<'a> {
    draw: &'a mut dyn DrawContext,
    opacity: f32,
    alpha: f32,
    /// Screen pixels in a GUI pixel.
    scale: f32,
}

impl Pen<'_> {
    fn faded(&self, colour: u32) -> u32 {
        let alpha = (colour >> 24) as f32 * self.alpha;
        (alpha.round() as u32) << 24 | colour & 0x00ff_ffff
    }

    fn fill(&mut self, rect: [f32; 4], colour: u32) {
        let colour = self.faded(colour);
        self.draw.fill(rect, colour);
    }

    /// The background, this dark.
    fn dark(&mut self, rect: [f32; 4], alpha: f32) {
        self.fill(
            rect,
            ((alpha * self.opacity * 255.0) as u32) << 24 | BACKGROUND,
        );
    }

    /// Words around a middle, on whole pixels of the screen so that they stay sharp.
    fn write(&mut self, text: &str, [middle, y]: [f32; 2], colour: u32, size: f32, outlined: bool) {
        let x =
            ((middle - self.draw.text_width(text) * size / 2.0) * self.scale).round() / self.scale;
        let colour = self.faded(colour);
        if outlined {
            // On snow a shadow isn't enough.
            let dark = self.faded(0xf20d_1018);
            for [dx, dy] in [
                [-1.0, -1.0],
                [0.0, -1.0],
                [1.0, -1.0],
                [-1.0, 0.0],
                [1.0, 0.0],
                [-1.0, 1.0],
                [0.0, 1.0],
                [1.0, 1.0],
            ] {
                self.draw
                    .text_scaled(text, [x + dx * size, y + dy * size], dark, false, size);
            }
        }
        self.draw.text_scaled(text, [x, y], colour, !outlined, size);
    }

    /// The black bar over a name. A bit too wide, and it never lies still.
    fn censor(&mut self, [middle, y]: [f32; 2], wide: f32, age: f32) {
        let slip = if ((age * 9.0) as u32).is_multiple_of(7) {
            1.0
        } else {
            0.0
        };
        self.fill(
            [
                (middle - wide / 2.0).round() - 3.0 + slip,
                y - 1.0,
                wide + 7.0,
                10.0,
            ],
            0xff00_0000,
        );
    }
}

/// One plaque in one frame.
struct Sheet<'a> {
    name: &'a str,
    colour: u32,
    line: Option<&'a str>,
    bar: Option<f32>,
    age: f32,

    middle: f32,
    /// Width of the words, height of the second line and its size next to the first.
    wide: f32,
    more: f32,
    small: f32,
}

/// Belongs to `gui_layer_draw`.
pub fn draw(host: &dyn ClientHost, layer: &str, draw: &mut dyn DrawContext) {
    if layer != LAYER {
        return;
    }
    let mut client = client();
    let Some(Client {
        style,
        now,
        gaze,
        drawn,
        color,
        opacity,
        position,
        ..
    }) = client.as_mut()
    else {
        return;
    };
    let time = Instant::now();
    let passed = drawn
        .replace(time)
        .map_or(0.0, |last| (time - last).as_secs_f32());
    let Some(style) = *style else {
        gaze.clear();
        return;
    };
    let Some(shown) = gaze
        .step(passed, now.as_ref())
        .filter(|shown| shown.alpha > 0.03)
    else {
        return;
    };
    let words = shown.plaque;
    let (title, bar) = match &words.title {
        Title::Name(name) => (name.as_str(), None),
        Title::Unknown => (UNKNOWN, None),
        Title::Bar => (UNKNOWN, Some(7.0 * LETTER)),
    };
    let scale = host.gui_scale().unwrap_or(1).max(1) as f32;
    // One pixel of the screen smaller, so it stays sharp. At the scales 1 and 2 nobody could read that.
    let small = if scale > 2.0 {
        (scale - 1.0) / scale
    } else {
        1.0
    };
    let learned = shown.learned.filter(|since| *since < tuning::LEARNED);
    let spelled = learned.map(|since| spell(title, (since / SPELLING) as usize));
    let [width, height] = draw.size().map(f32::floor);
    let limit = (width - 32.).max(1.);
    let name = fit(draw, spelled.as_deref().unwrap_or(title), limit);
    let line = words
        .line
        .as_deref()
        .map(|line| fit(draw, line, limit / small));
    let widest = bar.unwrap_or_else(|| draw.text_width(&name));
    let below = line
        .as_deref()
        .map_or(0., |line| draw.text_width(line) * small);
    let wide = widest.max(below).ceil();
    let more = line.as_ref().map_or(0., |_| (9. * small).ceil() + 1.);
    let middle = align(width, wide + 20., position[0]);
    let sheet = Sheet {
        name: &name,
        colour: if bar.is_some() || words.title == Title::Unknown {
            GREY
        } else if learned.is_some() {
            GOLD
        } else {
            *color
        },
        line: line.as_deref(),
        bar,
        age: shown.age,
        middle,
        wide,
        more,
        small,
    };
    let h = 16. + more;
    let x = middle - wide / 2. - 10.;
    let right = x + wide + 20.;
    let [top, bottom] = free_span(x, right, height, |layer| host.hud_layer_bounds(layer));
    let Some(y) = vertical(
        height,
        h,
        position[1],
        top,
        bottom,
        x < width / 2. + AIM && right > width / 2. - AIM,
    ) else {
        return;
    };
    let mut pen = Pen {
        draw,
        opacity: *opacity,
        alpha: shown.alpha,
        scale,
    };
    match style {
        Style::Frame => frame(&mut pen, &sheet, y),
        Style::Ribbon => ribbon(&mut pen, &sheet, y),
        Style::Caption => caption(&mut pen, &sheet, y),
    }
}

// Horizon reports the last drawn rectangle for a layer, or none if it is absent.
fn free_span(
    left: f32,
    right: f32,
    height: f32,
    bounds: impl Fn(&str) -> Option<[f32; 4]>,
) -> [f32; 2] {
    let overlaps = |[x, _, w, _]: &[f32; 4]| *x < right && x + w > left;
    let top = ABOVE
        .into_iter()
        .filter_map(&bounds)
        .filter(overlaps)
        .map(|[_, y, _, h]| y + h)
        .fold(0., f32::max);
    let bottom = BELOW
        .into_iter()
        .filter_map(bounds)
        .filter(overlaps)
        .map(|[_, y, _, _]| y)
        .fold(height, f32::min);
    [top, bottom]
}

// Anchor to the available span so either edge stays put when the name changes.
fn align(span: f32, size: f32, fraction: f32) -> f32 {
    (span / 2. + (fraction - 0.5) * (span - size - 12.).max(0.)).floor()
}

fn vertical(
    height: f32,
    h: f32,
    fraction: f32,
    top: f32,
    bottom: f32,
    over_aim: bool,
) -> Option<f32> {
    let lo = (top + 6.).ceil();
    let hi = (bottom - h - 6.).floor();
    if hi < lo {
        return None;
    }
    let mut y = (align(height, h, fraction) - h / 2.).round().clamp(lo, hi);
    if over_aim && y < height / 2. + AIM && y + h > height / 2. - AIM {
        let above = (height / 2. - AIM - h).floor();
        let below = (height / 2. + AIM).ceil();
        y = if above >= lo && (fraction <= 0.5 || below > hi) {
            above
        } else if below <= hi {
            below
        } else {
            return None;
        };
    }
    Some(y)
}

fn fit<'a>(draw: &dyn DrawContext, text: &'a str, limit: f32) -> std::borrow::Cow<'a, str> {
    if draw.text_width(text) <= limit {
        return text.into();
    }
    let mut short = String::new();
    let mut remaining = limit - draw.text_width("...");
    for c in text.chars() {
        remaining -= draw.text_width(c.encode_utf8(&mut [0; 4]));
        if remaining < 0. {
            break;
        }
        short.push(c);
    }
    short.push_str("...");
    short.into()
}

/// The first `letters` of a name and what is left of the question marks.
fn spell(name: &str, letters: usize) -> String {
    let left = if letters < name.chars().count() {
        UNKNOWN.len().saturating_sub(letters)
    } else {
        0
    };
    name.chars()
        .take(letters)
        .chain(UNKNOWN.chars().take(left))
        .collect()
}

fn heading(pen: &mut Pen, sheet: &Sheet, at: [f32; 2], outlined: bool) {
    match sheet.bar {
        Some(wide) => pen.censor(at, wide, sheet.age),
        None => pen.write(sheet.name, at, sheet.colour, 1.0, outlined),
    }
}

/// A thin band that dissolves at its ends in four steps.
fn ribbon(pen: &mut Pen, sheet: &Sheet, y: f32) {
    let (w, h) = (sheet.wide + RIBBON_MARGIN, 13.0 + sheet.more);
    let x = (sheet.middle - w / 2.0).round();
    pen.dark([x, y, w, h], 1.);
    for (i, alpha) in [0.45, 0.3, 0.16, 0.06].into_iter().enumerate() {
        pen.dark([x - 1.0 - i as f32, y, 1.0, h], alpha);
        pen.dark([x + w + i as f32, y, 1.0, h], alpha);
    }
    heading(pen, sheet, [sheet.middle, y + 3.0], false);
    if let Some(line) = sheet.line {
        pen.write(line, [sheet.middle, y + 13.0], SECOND, sheet.small, false);
    }
}

/// Outlined words with no background.
fn caption(pen: &mut Pen, sheet: &Sheet, y: f32) {
    heading(pen, sheet, [sheet.middle, y], true);
    if let Some(line) = sheet.line {
        pen.write(line, [sheet.middle, y + 11.0], SECOND, sheet.small, true);
    }
}

fn frame(pen: &mut Pen, sheet: &Sheet, y: f32) {
    let w = sheet.wide + 16.;
    let h = 16. + sheet.more;
    let x = (sheet.middle - w / 2.).round();
    pen.dark([x, y, w, h], 1.);
    for left in [x, x + w - 1.] {
        for edge in [y, y + h - 1.] {
            pen.fill(
                [if left == x { x } else { x + w - 5. }, edge, 5., 1.],
                sheet.colour,
            );
            pen.fill(
                [left, if edge == y { y + 1. } else { y + h - 4. }, 1., 3.],
                sheet.colour,
            );
        }
    }
    heading(pen, sheet, [sheet.middle, y + 4.], false);
    if let Some(line) = sheet.line {
        pen.write(line, [sheet.middle, y + 14.], SECOND, sheet.small, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_text_width_preserves_the_anchor() {
        for width in [320., 432., 800.] {
            for size in [48., 156., 288.] {
                assert_eq!(align(width, size, 0.) - size / 2., 6.);
                assert_eq!(align(width, size, 0.5), width / 2.);
                assert_eq!(align(width, size, 1.) + size / 2., width - 6.);
            }
        }
    }

    #[test]
    fn only_the_center_column_yields_to_the_crosshair() {
        assert_eq!(vertical(240., 24., 0.5, 0., 240., false), Some(108.));
        assert_eq!(vertical(240., 24., 0.5, 0., 240., true), Some(86.));
        assert_eq!(vertical(240., 24., 0.5, 105., 240., true), Some(130.));
    }

    #[test]
    fn side_labels_avoid_effects_and_nearby_hud_widgets_only() {
        let bounds = |id: &str| match id {
            "minecraft:effects" => Some([408., 0., 24., 24.]),
            "weatherfront:exposure" => Some([313., 222., 65., 18.]),
            "voxtrail:voice" => Some([106., 223., 16., 16.]),
            _ => None,
        };
        assert_eq!(free_span(271., 426., 243., bounds), [24., 222.]);
        assert_eq!(free_span(6., 161., 243., bounds), [0., 223.]);
        assert_eq!(free_span(123., 312., 243., bounds), [0., 243.]);
    }

    #[test]
    fn respects_boss_bars_and_hotbar() {
        assert_eq!(vertical(240., 24., 0., 30., 200., true), Some(36.));
        assert_eq!(vertical(240., 24., 1., 30., 200., true), Some(170.));
        assert_eq!(vertical(240., 24., 0., 100., 140., true), None);
    }

    #[test]
    fn reveal_preserves_unicode_characters() {
        assert_eq!(spell("Łąka", 1), "Ł??");
        assert_eq!(spell("Łąka", 2), "Łą?");
        assert_eq!(spell("Łąka", 5), "Łąka");
    }
}
