//! Pixel-aligned rescue symbols and progress bars in GUI coordinates.
use mod_api::{DrawContext, Text};

const HEART: [&[u8]; 9] = [
    b".###.###.",
    b"#+++#+++#",
    b"#+w+++++#",
    b"#++++++-#",
    b"#+++++--#",
    b".#+++--#.",
    b"..#+--#..",
    b"...#-#...",
    b"....#....",
];
const AID: [&[u8]; 9] = [
    b"..#####..",
    b"..#+++#..",
    b"###+++###",
    b"#+++w+++#",
    b"#+-www+-#",
    b"#+++w++-#",
    b"###++-###",
    b"..#---#..",
    b"..#####..",
];
const ARROW: [&[u8]; 9] = [
    b".##....", b".#+#...", b".#++#..", b"##+++#.", b"#+++++#", b"##++-#.", b".#+-#..", b".#-#...",
    b".##....",
];
const INK: u32 = 0xff100d12;
const WHITE: u32 = 0xffffffff;

fn half(rgb: u32) -> u32 {
    (rgb & 0x00fefefe) >> 1
}

pub fn symbol(
    d: &mut dyn DrawContext,
    [x, y]: [f32; 2],
    rgb: u32,
    helping: bool,
    flash: bool,
    edge: i32,
) {
    let sprite = |d: &mut dyn DrawContext, rows: [&[u8]; 9], left: f32, mirror: bool| {
        for (i, row) in rows.iter().enumerate() {
            let mut j = 0;
            while j < row.len() {
                let start = j;
                j += 1;
                while j < row.len() && row[j] == row[start] {
                    j += 1;
                }
                let color = match row[start] {
                    b'#' => INK,
                    b'w' => WHITE,
                    b'-' => half(rgb),
                    b'+' if flash => half(rgb) + half(WHITE),
                    b'+' => rgb,
                    _ => continue,
                };
                let offset = if mirror { row.len() - j } else { start };
                d.fill(
                    [
                        left + offset as f32,
                        y - 4. + i as f32,
                        (j - start) as f32,
                        1.,
                    ],
                    0xff000000 | color,
                );
            }
        }
    };
    sprite(d, if helping { AID } else { HEART }, x - 4., false);
    if edge != 0 {
        sprite(d, ARROW, x + if edge < 0 { -12. } else { 6. }, edge < 0);
    }
}

pub fn flash(pulse: bool, ticks: u32, remaining: u32) -> bool {
    pulse && ticks % if remaining <= 25 { 10 } else { 20 } < 4
}

pub fn shortcut(key: String, modifiers: u32) -> Text {
    let mut button = Text::literal("");
    for (bit, label) in [(2, "Ctrl + "), (4, "Alt + "), (1, "Shift + ")] {
        if modifiers & bit != 0 {
            button = button.append(Text::literal(label));
        }
    }
    button.append(match key.strip_prefix("key.keyboard.") {
        Some(short) if short.len() == 1 => Text::literal(short.to_uppercase()),
        _ => Text::translate(key, vec![]),
    })
}

/// A backing sized to the translated text, including a rebound mouse or keyboard chord.
pub fn caption(draw: &mut dyn DrawContext, text: &str, y: f32, icon: Option<(u32, bool, bool)>) {
    let width = draw.size()[0];
    let padding = if icon.is_some() { 13. } else { 0. };
    let measured = draw.text_width(text).max(1.);
    let scale = ((width - 16. - padding) / measured).clamp(0., 1.);
    let length = (measured * scale).ceil() + padding;
    let x = ((width - length) / 2.).floor();
    draw.fill([x - 4., y - 3., length + 8., 14.], 0x99000000);
    if let Some((rgb, helping, pulse)) = icon {
        symbol(draw, [x + 4., y + 4.], rgb, helping, pulse, 0);
    }
    draw.text_scaled(
        text,
        [x + padding, y],
        if icon.is_some() { WHITE } else { 0xffe0e0e0 },
        true,
        scale,
    );
}

/// Five pixels including the outline, with the bright rim on top of the fill
/// and on the bottom of the empty track.
pub fn bar(draw: &mut dyn DrawContext, y: f32, width: f32, fraction: f32, rgb: u32) {
    let screen = draw.size()[0];
    let w = width.min(screen - 16.).floor();
    let x = ((screen - w) / 2.).floor();
    let fill = ((w - 2.) * fraction.clamp(0., 1.)).round();
    draw.fill([x, y, w, 5.], INK);
    for (i, (track, tint)) in [
        (0x241e26, half(rgb) + half(WHITE)),
        (0x484248, rgb),
        (0x726b6c, half(rgb)),
    ]
    .into_iter()
    .enumerate()
    {
        let row = y + 1. + i as f32;
        draw.fill([x + 1., row, w - 2., 1.], 0xff000000 | track);
        if fill > 0. {
            draw.fill([x + 1., row, fill, 1.], 0xff000000 | tint);
        }
    }
    for i in (9..(w - 2.) as i32).step_by(9) {
        draw.fill([x + i as f32, y + 1., 1., 3.], 0x52000000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Capture {
        width: f32,
        rects: Vec<([f32; 4], u32)>,
    }
    impl DrawContext for Capture {
        fn size(&self) -> [f32; 2] {
            [self.width, 180.]
        }
        fn fill(&mut self, r: [f32; 4], color: u32) {
            assert!(r[0] >= 0. && r[0] + r[2] <= self.width);
            assert!(r.into_iter().all(|n| n.fract() == 0.));
            self.rects.push((r, color));
        }
        fn text_width(&self, text: &str) -> f32 {
            6. * text.len() as f32
        }
        fn text_scaled(&mut self, text: &str, at: [f32; 2], _: u32, shadow: bool, scale: f32) {
            assert!(shadow && scale > 0. && scale <= 1.);
            assert!(at[0] > 0. && at[0] + self.text_width(text) * scale < self.width);
        }
    }
    #[test]
    fn symbols_and_captions_fit_even_with_long_bindings_and_identical_colors() {
        for width in [180., 321., 640.] {
            let mut d = Capture {
                width,
                rects: vec![],
            };
            let text = "Przytrzymaj Ctrl + Alt + Prawy przycisk myszy, żeby się poddać";
            caption(&mut d, text, 30., Some((0xff0000, false, false)));
            let heart = std::mem::take(&mut d.rects);
            caption(&mut d, text, 30., Some((0xff0000, true, false)));
            assert_ne!(d.rects, heart);
            for progress in [0., 0.45, 1., 2.] {
                bar(&mut d, 50., 182., progress, 0xff0000);
            }
        }
    }
    #[test]
    fn rebound_chords_keep_their_modifiers() {
        assert_eq!(
            shortcut("key.keyboard.k".into(), 3),
            Text::literal("")
                .append(Text::literal("Ctrl + "))
                .append(Text::literal("Shift + "))
                .append(Text::literal("K"))
        );
    }
}
