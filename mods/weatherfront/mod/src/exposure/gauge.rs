use super::body::Body;
use mod_api::{ClientHost, DrawContext};
use std::sync::LazyLock;
use std::time::Instant;

const EDGE: u32 = 0xff10131c;
const RED: u32 = 0xffe04b3f;
const CREAM: u32 = 0xfff4efe2;
const HOT: [u32; 2] = [0xffd2452c, 0xffff7f50];

fn icon(b: Body) -> &'static str {
    if b.heat > 0. {
        "weatherfront:exposure/sun"
    } else if b.warming {
        "weatherfront:exposure/flame"
    } else {
        "weatherfront:exposure/snowflake"
    }
}

fn sprite(
    draw: &mut dyn DrawContext,
    name: &str,
    [w, h]: [f32; 2],
    x: f32,
    y: f32,
    tint: Option<u32>,
) {
    draw.sprite(name, [0., 0., w, h], [x, y, w, h], tint);
}

fn drops(draw: &mut dyn DrawContext, places: [[f32; 2]; 3], b: Body, time: f32) {
    for (i, [x, y]) in places.into_iter().take(b.drops()).enumerate() {
        let slide = if (time * 0.8 + i as f32 * 0.37).fract() > 0.72 {
            1.
        } else {
            0.
        };
        sprite(
            draw,
            "weatherfront:exposure/drop",
            [5., 8.],
            x,
            y + slide,
            None,
        );
    }
}

fn arrows(draw: &mut dyn DrawContext, x: f32, y: f32, rising: bool, vertical: bool, time: f32) {
    let name = match (vertical, rising) {
        (true, true) => "weatherfront:exposure/up",
        (true, false) => "weatherfront:exposure/down",
        (false, true) => "weatherfront:exposure/right",
        (false, false) => "weatherfront:exposure/left",
    };
    let phase = (time * 4.) as u32 % 3;
    for i in 0..2 {
        let bright = phase == 2 || phase == if rising != vertical { i } else { 1 - i };
        let tint = if bright { CREAM } else { 0x73f4efe2 };
        if vertical {
            let y = y + i as f32 * 5.;
            for (dx, dy) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                sprite(draw, name, [5., 3.], x + dx, y + dy, Some(EDGE));
            }
            sprite(draw, name, [5., 3.], x, y, Some(tint));
        } else {
            sprite(draw, name, [3., 5.], x + i as f32 * 4., y, Some(tint));
        }
    }
}

fn bar(draw: &mut dyn DrawContext, b: Body, x: f32, y: f32, time: f32) {
    let critical = b.critical();
    let dark = 0xb810131c;
    let edge = if !critical {
        dark
    } else if time % 0.8 < 0.4 {
        0xfffff3ea
    } else {
        RED
    };
    draw.fill([x + 1., y, 60., 1.], edge);
    draw.fill([x, y + 1., 62., 15.], dark);
    draw.fill([x + 1., y + 16., 60., 1.], edge);
    if critical {
        for dx in [0., 61.] {
            draw.fill([x + dx, y + 1., 1., 15.], edge);
        }
    }
    sprite(draw, icon(b), [11., 11.], x + 3., y + 3., None);
    drops(
        draw,
        [[x + 12., y + 8.], [x + 12., y], [x, y + 8.]],
        b,
        time,
    );

    let (left, top) = (x + 20., y + 6.);
    let full = (38. * b.warmth).round();
    let (color, light) = if critical && !b.overheated() {
        (RED, 0xffff8a78)
    } else {
        (0xfff2a541, 0xffffc36b)
    };
    draw.fill([left - 1., top - 1., 40., 7.], 0xcc06080e);
    if full > 0. {
        draw.fill([left, top, full, 5.], color);
        draw.fill([left, top, full, 1.], light);
    }
    // The heat covers the warmth from the same side.
    let hot = (38. * b.heat).ceil();
    if hot > 0. {
        draw.fill([left, top, hot, 5.], HOT[0]);
        draw.fill([left, top, hot, 1.], HOT[1]);
    }
    for dx in [10., 19.] {
        draw.fill([left + dx, top + 3., 1., 2.], 0xbf06080e);
    }
    if b.changing() {
        let end = if hot > 0. { hot } else { full };
        let at = left + (end + 1.).min(30.);
        if at < left + full {
            draw.fill([at - 1., top, 9., 5.], 0x8c06080e);
        }
        arrows(draw, at, top, b.warming, false, time);
    }
}

fn thermometer(draw: &mut dyn DrawContext, b: Body, x: f32, y: f32, time: f32) {
    let critical = b.critical();
    let outline = if critical && time % 0.8 < 0.4 {
        0xffff6a58
    } else {
        EDGE
    };
    let (empty, full) = if critical {
        (
            "weatherfront:exposure/thermometer_empty_bad",
            "weatherfront:exposure/thermometer_full_bad",
        )
    } else {
        (
            "weatherfront:exposure/thermometer_empty",
            "weatherfront:exposure/thermometer_full",
        )
    };
    sprite(
        draw,
        "weatherfront:exposure/thermometer_outline",
        [11., 23.],
        x,
        y,
        Some(outline),
    );
    sprite(draw, empty, [11., 23.], x, y, None);
    // The bulb begins at row 14. Only the twelve rows of the stem change.
    let from = 14. - (12. * b.warmth).round();
    draw.sprite(
        full,
        [0., from, 11., 23. - from],
        [x, y + from, 11., 23. - from],
        None,
    );
    if b.heat > 0. {
        // Red climbs from the bulb through the full stem.
        let from = (23. - (22. * b.heat).ceil()).max(1.);
        draw.sprite(
            "weatherfront:exposure/thermometer_full_bad",
            [0., from, 11., 23. - from],
            [x, y + from, 11., 23. - from],
            None,
        );
    }
    drops(
        draw,
        [[x + 9., y + 12.], [x + 13., y + 5.], [x + 9., y + 1.]],
        b,
        time,
    );
    if b.changing() {
        let dx = if b.wetness > 0. { 21. } else { 14. };
        arrows(draw, x + dx, y + 7., b.warming, true, time);
    }
}

pub fn draw(b: Body, host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    if host.local_player().and_then(|p| p.is_spectator(host)) != Some(false) {
        return;
    }
    let style = host.setting_choice("gauge").unwrap_or(0);
    let (width, height) = match style {
        1 => (28., 23.),
        2 => (65., 18.),
        _ => (62., 17.),
    };
    let [w, h] = draw.size().map(f32::floor);
    let hotbar = (w / 2.).floor() + 91.;
    let right = host
        .hud_layer_bounds("minecraft:hotbar")
        .map_or(hotbar, |[x, _, size, _]| (x + size).ceil().max(hotbar));
    let (x, y) = if right + 6. + width <= w {
        (right + 6., h - height - 2.)
    } else {
        (w - width - 2., h - height - 48.)
    };
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    let time = (START.elapsed().as_secs_f64() % 3600.) as f32;
    match style {
        1 => thermometer(draw, b, x, y, time),
        2 => bars(draw, b, x, y),
        _ => bar(draw, b, x, y, time),
    }
}

fn bars(draw: &mut dyn DrawContext, b: Body, x: f32, y: f32) {
    draw.fill([x, y, 65., 18.], 0xc410141d);
    draw.sprite(icon(b), [0., 0., 11., 11.], [x + 3., y + 3., 11., 11.], None);
    let color = if b.critical() && !b.overheated() {
        0xffff6558
    } else if b.warmth < 0.5 {
        0xff94d8ff
    } else {
        0xffffb54c
    };
    for (dy, amount, tint) in [(4., b.warmth, color), (11., b.wetness, 0xff69bfff)] {
        draw.fill([x + 18., y + dy, 43., 4.], 0xff353d4c);
        if amount > 0. {
            draw.fill([x + 18., y + dy, (43. * amount).round().max(1.), 4.], tint);
        }
    }
    if b.heat > 0. {
        draw.fill([x + 18., y + 4., (43. * b.heat).ceil(), 4.], HOT[0]);
    }
    for i in 0..b.drops() {
        draw.sprite(
            "weatherfront:exposure/drop",
            [0., 0., 5., 8.],
            [x + 11. - 5. * i as f32, y + 9., 5., 8.],
            None,
        );
    }
}
