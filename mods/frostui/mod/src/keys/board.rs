//! The keyboard on the screen: where its keys are and how the page is divided.
use std::sync::LazyLock;

/// The width and height of the keyboard, in widths of a letter key.
pub const SIZE: [f32; 2] = [22.5, 6.25];
pub const ROW: f32 = 18.;
pub const HEAD: f32 = 16.;
const MARGIN: f32 = 6.;
const FOOT: f32 = 30.;

// Keys from left to right as `name:width^height=text`. `_` is a gap. Without a text a key shows
// what the player's own layout writes with it.
const ROWS: [(f32, f32, &str); 17] = [
    (
        0.,
        0.,
        "escape=Esc _ f1=F1 f2=F2 f3=F3 f4=F4 _:.5 f5=F5 f6=F6 f7=F7 f8=F8 _:.5 f9=F9 f10=F10 f11=F11 f12=F12",
    ),
    (
        0.,
        1.25,
        "grave.accent 1 2 3 4 5 6 7 8 9 0 minus equal backspace:2",
    ),
    (
        0.,
        2.25,
        "tab:1.5=Tab q w e r t y u i o p left.bracket right.bracket backslash:1.5",
    ),
    (
        0.,
        3.25,
        "caps.lock:1.75=Caps a s d f g h j k l semicolon apostrophe enter:2.25=Enter",
    ),
    (
        0.,
        4.25,
        "left.shift:2.25=Shift z x c v b n m comma period slash right.shift:2.75=Shift",
    ),
    (
        0.,
        5.25,
        "left.control:1.25=Ctrl left.win:1.25=Win left.alt:1.25=Alt space:6.25= right.alt:1.25=Alt right.win:1.25=Win menu:1.25=Menu right.control:1.25=Ctrl",
    ),
    (15.25, 0., "print.screen=Prt scroll.lock=Scr pause=Pau"),
    (15.25, 1.25, "insert=Ins home=Hom page.up=PgU"),
    (15.25, 2.25, "delete=Del end=End page.down=PgD"),
    (16.25, 4.25, "up"),
    (15.25, 5.25, "left down right"),
    (
        18.5,
        0.,
        "mouse.left:.8 mouse.middle:.8 mouse.right:.8 mouse.4:.8=4 mouse.5:.8=5",
    ),
    (
        18.5,
        1.25,
        "num.lock=Num keypad.divide=/ keypad.multiply=* keypad.subtract=-",
    ),
    (
        18.5,
        2.25,
        "keypad.7=7 keypad.8=8 keypad.9=9 keypad.add^2=+",
    ),
    (18.5, 3.25, "keypad.4=4 keypad.5=5 keypad.6=6"),
    (
        18.5,
        4.25,
        "keypad.1=1 keypad.2=2 keypad.3=3 keypad.enter^2=",
    ),
    (18.5, 5.25, "keypad.0:2=0 keypad.period=."),
];

pub struct Cap {
    pub key: String,
    at: [f32; 4],
    pub text: Option<&'static str>,
}
pub static CAPS: LazyLock<Vec<Cap>> = LazyLock::new(|| {
    let mut caps = vec![];
    for (mut x, y, keys) in ROWS {
        for word in keys.split(' ') {
            let (word, text) = match word.split_once('=') {
                Some((word, text)) => (word, Some(text)),
                None => (word, None),
            };
            let (word, h) = word.split_once('^').unwrap_or((word, "1"));
            let (name, w) = word.split_once(':').unwrap_or((word, "1"));
            let [w, h] = [w, h].map(|v| v.parse().unwrap());
            if name != "_" {
                let device = if name.starts_with("mouse.") {
                    "key"
                } else {
                    "key.keyboard"
                };
                caps.push(Cap {
                    key: format!("{device}.{name}"),
                    at: [x, y, w, h],
                    text,
                });
            }
            x += w;
        }
    }
    caps
});

/// A rectangle per part of the page, in GUI pixels.
pub struct Places {
    pub unit: f32,
    from: [f32; 2],
    pub search: [f32; 4],
    /// The head of the page, without the search.
    pub tabs: [f32; 4],
    pub list: [f32; 4],
    pub columns: usize,
    pub undo: [f32; 4],
    pub reset: [f32; 4],
    /// Inside the button that the game's own page has there, which takes the click.
    pub done: [f32; 4],
    pub stock: [f32; 4],
}
impl Places {
    pub fn new([w, h]: [f32; 2]) -> Self {
        let top = 27.;
        // Three rows of the list stay in sight below the keyboard.
        let tall = h - top - FOOT - 3. * ROW - 6.;
        let unit = ((w - 2. * MARGIN) / SIZE[0])
            .min(tall / SIZE[1])
            .floor()
            .clamp(10., 32.);
        let middle = (w * 0.5).floor();
        let board = (unit * SIZE[0]).round();
        let wide = (w - 2. * MARGIN).min(board.max(660.));
        let left = ((w - wide) * 0.5).round();
        let y = top + (unit * SIZE[1]).round() + 3.;
        let foot = h - 26.;
        let search = (wide * 0.3).clamp(80., 130.).round();
        Self {
            unit,
            from: [((w - board) * 0.5).round(), top],
            search: [left + wide - search, 5., search, 18.],
            tabs: [left, 5., wide - search - 6., 18.],
            list: [left, y, wide, (h - FOOT - y).max(ROW)],
            columns: ((wide / 200.) as usize).clamp(1, 3),
            undo: [middle - 156., foot, 56., 18.],
            reset: [middle - 98., foot, 98., 18.],
            done: [middle + 4., foot, 94., 18.],
            stock: [middle + 100., foot, 56., 18.],
        }
    }
    pub fn cap(&self, cap: &Cap) -> [f32; 4] {
        let [x, y, w, h] = cap.at;
        let [a, b, c, d] = [x, y, x + w, y + h].map(|v| (v * self.unit).round());
        [self.from[0] + a, self.from[1] + b, c - a - 1., d - b - 1.]
    }
    /// A key and the gap next to it, so that none of the clicks between two keys get lost.
    pub fn hit(&self, at: [f32; 2]) -> Option<usize> {
        CAPS.iter().position(|cap| {
            let [x, y, w, h] = self.cap(cap);
            inside([x, y, w + 1., h + 1.], at)
        })
    }
}
pub fn inside([x, y, w, h]: [f32; 4], at: [f32; 2]) -> bool {
    x <= at[0] && at[0] < x + w && y <= at[1] && at[1] < y + h
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_key_is_on_the_board_once_and_none_overlap() {
        let names: HashSet<_> = CAPS.iter().map(|c| &*c.key).collect();
        assert_eq!(names.len(), CAPS.len());
        assert_eq!(CAPS.len(), 109);
        for key in ["key.keyboard.w", "key.keyboard.keypad.enter", "key.mouse.5"] {
            assert!(names.contains(key));
        }
        // 320 by 240 is the smallest window the game draws for.
        for size in [
            [320., 240.],
            [427., 240.],
            [480., 270.],
            [960., 540.],
            [1280., 400.],
        ] {
            let places = Places::new(size);
            let rects: Vec<_> = CAPS.iter().map(|c| places.cap(c)).collect();
            for (i, a) in rects.iter().enumerate() {
                assert!(a[0] >= 0. && a[0] + a[2] <= size[0] && a[2] >= 7. && a[3] >= 8.);
                assert!(a[1] + a[3] < places.list[1]);
                for b in &rects[..i] {
                    let apart = a[0] + a[2] <= b[0]
                        || b[0] + b[2] <= a[0]
                        || a[1] + a[3] <= b[1]
                        || b[1] + b[3] <= a[1];
                    assert!(apart, "{a:?} {b:?}");
                }
                assert_eq!(places.hit([a[0] + 1., a[1] + 1.]), Some(i));
            }
            let [_, y, _, h] = places.list;
            assert!(h >= 3. * ROW && y + h <= places.done[1], "{size:?}");
        }
    }

    #[test]
    fn done_lies_on_the_games_own_button() {
        for w in [320., 427., 481., 960.] {
            let [x, y, width, h] = Places::new([w, 270.]).done;
            // Its footer: 150 by 20, right of the middle and 27 above the bottom.
            let own = [w * 0.5 + 4., 270. - 27., 150., 20.];
            assert!(x + 0.5 >= own[0] && x + width <= own[0] + own[2]);
            assert!(y >= own[1] && y + h <= own[1] + own[3]);
        }
    }
}
