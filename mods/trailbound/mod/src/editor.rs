//! One drawing surface and a vanilla Done button. The held chalk is selected first.
use crate::{
    MOD_ID,
    chalk::{self, COLORS, INKS, Page},
    lock,
};
use mod_api::*;
use std::sync::Mutex;

type Rect = [f32; 4];
type Point = [f32; 2];

pub fn settings() -> [SettingSpec; 6] {
    let label = |key| format!("setting.trailbound.{key}");
    [
        SettingSpec::choice(
            "brush",
            label("brush"),
            ["thin", "medium", "thick"].map(label),
            0,
        ),
        SettingSpec::choice(
            "size",
            label("size"),
            ["small", "normal", "large"].map(label),
            1,
        ),
        SettingSpec::range(
            "opacity",
            label("opacity"),
            50.,
            100.,
            5.,
            chalk::DEFAULT_OPACITY,
        ),
        SettingSpec::choice(
            "stroke",
            label("stroke"),
            ["soft", "smooth", "grain"].map(label),
            0,
        ),
        SettingSpec::toggle("grid", label("grid"), false),
        SettingSpec::toggle("hints", label("hints"), true),
    ]
}

#[derive(Clone, Copy)]
struct Options {
    width: i32,
    size: u32,
    grid: bool,
    hints: bool,
}
impl Options {
    fn read(h: &dyn ClientHost) -> Self {
        Self {
            width: 1 + h.setting_choice("brush").unwrap_or(0).min(2) as i32,
            size: h.setting_choice("size").unwrap_or(1).min(2),
            grid: h.setting_bool("grid").unwrap_or(false),
            hints: h.setting_bool("hints").unwrap_or(true),
        }
    }
}

fn inside([x, y, w, h]: Rect, [u, v]: Point) -> bool {
    u >= x && v >= y && u < x + w && v < y + h
}

#[derive(Default)]
struct Layout {
    pad: Rect,
    done: Rect,
    header: Rect,
    unit: f32,
}
impl Layout {
    fn new([sw, sh]: Point, (w, h): (usize, usize), options: Options) -> Self {
        let (w, h) = (w as f32, h as f32);
        let gap = if options.hints { 36. } else { 18. };
        let available = (sh - gap - 64.) / h;
        let max_unit = available.min((sw - 24.) / w).floor().max(1.);
        let unit = (max_unit.min(9.) - (2 - options.size) as f32).clamp(1., 9.);
        let center = |width: f32| ((sw - width) / 2.).floor();
        let top = ((sh - (h * unit + gap + 20.) + 32.) / 2.).floor();
        Self {
            pad: [center(w * unit), top, w * unit, h * unit],
            done: [center(200.), top + h * unit + gap, 200., 20.],
            header: [0.; 4],
            unit,
        }
    }
    fn chalk_slot(&self, index: usize, count: usize) -> Rect {
        let [x, y, w, _] = self.pad;
        let left = x + (w - count as f32 * 24.) / 2.;
        [left + 24. * index as f32 + 1., y - 34., 22., 22.]
    }
}

struct Stroke {
    last: Option<[i32; 2]>,
    color: u8,
}

struct Board {
    page: Page,
    ink: u8,
    inks: Vec<u8>,
    choosing: bool,
    options: Options,
    layout: Layout,
    history: Vec<Vec<u8>>,
    redo: Vec<Vec<u8>>,
    stroke: Option<Stroke>,
    finished: bool,
}

impl Board {
    fn new(page: Page, options: Options) -> Self {
        Self {
            ink: page.ink,
            inks: vec![page.ink],
            choosing: false,
            page,
            options,
            layout: Layout::default(),
            history: vec![],
            redo: vec![],
            stroke: None,
            finished: false,
        }
    }
    fn remember(&mut self) {
        if self.history.len() == 48 {
            self.history.remove(0);
        }
        self.history.push(self.page.pixels.clone());
        self.redo.clear();
    }
    fn key(&mut self, key: &str, modifiers: u32) -> bool {
        let command = modifiers & (2 | 8) != 0;
        match key {
            "key.keyboard.escape" if self.choosing => self.choosing = false,
            "key.keyboard.z" | "key.keyboard.y" if command => {
                self.stroke = None;
                let (from, to) = if key == "key.keyboard.y" || modifiers & 1 != 0 {
                    (&mut self.redo, &mut self.history)
                } else {
                    (&mut self.history, &mut self.redo)
                };
                if let Some(pixels) = from.pop() {
                    to.push(std::mem::replace(&mut self.page.pixels, pixels))
                }
            }
            "key.keyboard.delete" | "key.keyboard.backspace" => {
                self.stroke = None;
                if self.page.pixels.iter().any(|&v| v != 0) {
                    self.remember();
                    self.page.pixels.fill(0);
                }
            }
            "key.keyboard.enter" | "key.keyboard.keypad.enter" => self.finished = true,
            _ => return false,
        }
        true
    }
    fn pixel(&self, mouse: Point) -> Option<[i32; 2]> {
        inside(self.layout.pad, mouse).then(|| {
            std::array::from_fn(|i| ((mouse[i] - self.layout.pad[i]) / self.layout.unit) as i32)
        })
    }
    // Both the hover outline and the brush clip to the exact same cells.
    fn brush(&self, [x, y]: [i32; 2]) -> [usize; 4] {
        let (w, h) = self.page.size();
        let width = self.options.width;
        let left = x - width / 2;
        let top = y - width / 2;
        [
            left.max(0) as usize,
            top.max(0) as usize,
            (left + width).min(w as i32) as usize,
            (top + width).min(h as i32) as usize,
        ]
    }
    fn stroke_to(&mut self, mouse: Point) {
        let cell = self.pixel(mouse);
        let Some(stroke) = self.stroke.as_mut() else {
            return;
        };
        let last = std::mem::replace(&mut stroke.last, cell);
        let Some(to) = cell else { return };
        let color = stroke.color;
        let [x, y] = last.unwrap_or(to);
        let dx = to[0] - x;
        let dy = to[1] - y;
        let steps = dx.abs().max(dy.abs()).max(1);
        let (w, _) = self.page.size();
        for t in 0..=steps {
            // Round absolute coordinates so a reverse drag erases the same cells at half steps.
            let at = |a, b| (a * (steps - t) + b * t + steps / 2) / steps;
            let [left, top, right, bottom] = self.brush([at(x, to[0]), at(y, to[1])]);
            for v in top..bottom {
                self.page.pixels[w * v + left..w * v + right].fill(color);
            }
        }
    }
    fn press(&mut self, mouse: Point, button: i32) {
        if self.choosing {
            self.choosing = false;
            if button == 0
                && let Some(i) = (0..self.inks.len())
                    .find(|&i| inside(self.layout.chalk_slot(i, self.inks.len()), mouse))
            {
                self.ink = self.inks[i];
                return;
            }
        } else if button == 0 && self.inks.len() > 1 && inside(self.layout.header, mouse) {
            self.choosing = true;
            return;
        }
        if button == 0 && inside(self.layout.done, mouse) {
            self.finished = true;
        } else if (0..=1).contains(&button) && inside(self.layout.pad, mouse) {
            self.remember();
            self.stroke = Some(Stroke {
                last: None,
                color: if button == 1 { 0 } else { self.ink },
            });
            self.stroke_to(mouse);
        }
    }
}

static PENDING: Mutex<Option<Page>> = Mutex::new(None);
static BOARD: Mutex<Option<Board>> = Mutex::new(None);
pub fn open(p: Page) {
    *lock(&PENDING) = Some(p)
}
pub fn closed() {
    lock(&BOARD).take();
    lock(&PENDING).take();
}
pub fn tick(h: &mut dyn ClientHost) {
    let pending = lock(&PENDING).take();
    if let Some(p) = pending
        && h.mod_screen() != Some(MOD_ID)
        && h.mod_screen_open(MOD_ID)
    {
        crate::stroke::prepare_editor(h);
        let mut board = Board::new(p, Options::read(h));
        if let Some(player) = h.local_player() {
            board.inks = chalk::carried_inks(h, player, board.ink);
        }
        *lock(&BOARD) = Some(board);
    }
    let finished = {
        let mut board = lock(&BOARD);
        if !board.as_ref().is_some_and(|b| b.finished) {
            return;
        }
        board.take()
    };
    if let Some(board) = finished {
        chalk::send(h, &board.page);
        h.mod_screen_close(MOD_ID);
    }
}
pub fn key(key: &str, modifiers: u32) -> bool {
    lock(&BOARD).as_mut().is_some_and(|b| b.key(key, modifiers))
}
pub fn press(mouse: Point, button: i32) {
    if let Some(b) = lock(&BOARD).as_mut() {
        b.press(mouse, button)
    }
}
pub fn drag(mouse: Point) {
    if let Some(b) = lock(&BOARD).as_mut() {
        b.stroke_to(mouse)
    }
}
pub fn release(mouse: Point) {
    if let Some(b) = lock(&BOARD).as_mut() {
        b.stroke_to(mouse);
        b.stroke = None
    }
}

fn outline(d: &mut dyn DrawContext, [x, y, w, h]: Rect, color: u32) {
    for r in [
        [x, y, w, 1.],
        [x, y + h - 1., w, 1.],
        [x, y, 1., h],
        [x + w - 1., y, 1., h],
    ] {
        d.fill(r, color);
    }
}

fn surface(d: &mut dyn DrawContext, [x, y, w, h]: Rect, kind: u8) {
    let (light, dark, texture, uv) = if kind >= 3 {
        (
            0xffbb8754,
            0xff4a2d1b,
            crate::stroke::WOOD,
            crate::stroke::board_uv(kind),
        )
    } else {
        (
            0xff929291,
            0xff353537,
            "minecraft:block/stone",
            [[0., 0.], [0., 1.], [1., 1.], [1., 0.]],
        )
    };
    d.fill([x - 4., y - 4., w + 8., h + 8.], 0xff151311);
    d.fill([x - 3., y - 3., w + 6., h + 6.], dark);
    d.fill([x - 3., y - 3., w + 6., 2.], light);
    d.fill([x - 3., y - 2., 2., h + 3.], light);
    let corners = [[x, y], [x, y + h], [x + w, y + h], [x + w, y]];
    if !d.sprite_quad(texture, corners, uv, None) {
        d.fill(
            [x, y, w, h],
            if kind >= 3 { 0xff815333 } else { 0xff68686a },
        );
    }
}

fn chalk_icon(host: &dyn ClientHost, d: &mut dyn DrawContext, ink: u8, pos: Point) {
    let name = INKS[ink as usize - 1];
    if let Ok(id) = Identifier::parse(&format!("trailbound:{name}"))
        && let Some(item) = host.item_key(&id)
    {
        d.item(item, pos, 16.);
    }
}

// Replace the heading with the player's chalk for the duration of a pick.
// No extra row or smaller drawing area, even at the largest GUI scale.
fn header(host: &dyn ClientHost, d: &mut dyn DrawContext, b: &mut Board, mouse: Point) {
    if b.choosing {
        for (i, &ink) in b.inks.iter().enumerate() {
            let slot = b.layout.chalk_slot(i, b.inks.len());
            let [x, y, w, h] = slot;
            let hover = inside(slot, mouse);
            if hover {
                d.request_cursor(CursorShape::PointingHand);
            }
            d.fill(slot, if hover { 0xdd606060 } else { 0xc0181818 });
            outline(
                d,
                slot,
                if ink == b.ink || hover {
                    0xffffffff
                } else {
                    0xff858585
                },
            );
            chalk_icon(host, d, ink, [x + 3., y + 2.]);
            d.fill([x + 2., y + h - 4., w - 4., 2.], COLORS[ink as usize]);
        }
        return;
    }
    let name = INKS[b.ink as usize - 1];
    let title = host
        .translate(&format!("item.trailbound.{name}"))
        .unwrap_or_default();
    let multiple = b.inks.len() > 1;
    let width = d.text_width(&title) + if multiple { 42. } else { 28. };
    let x = ((d.size()[0] - width) / 2.).floor();
    let y = b.layout.pad[1] - 34.;
    b.layout.header = [x, y, width, 22.];
    let hover = multiple && inside(b.layout.header, mouse);
    if multiple {
        if hover {
            d.request_cursor(CursorShape::PointingHand);
        }
        d.fill(b.layout.header, if hover { 0xbb515151 } else { 0x80000000 });
        if hover {
            outline(d, b.layout.header, 0xffffffff);
        }
        for i in 0..3 {
            let i = i as f32;
            d.fill(
                [x + width - 12. + i, y + 10. + i, 5. - i * 2., 1.],
                0xffffffff,
            );
        }
    }
    chalk_icon(host, d, b.ink, [x + 4., y + 3.]);
    d.text(&title, [x + 24., y + 7.], 0xffffffff, true);
}

pub fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext, mouse: Point) {
    let Some(mut b) = lock(&BOARD).take() else {
        return;
    };
    let [sw, sh] = d.size();
    let (w, h) = b.page.size();
    b.layout = Layout::new([sw, sh], (w, h), b.options);
    let [x, y, pw, ph] = b.layout.pad;
    let unit = b.layout.unit;
    d.blur_behind();
    d.fill([0., 0., sw, sh], 0x8308060b);
    header(host, d, &mut b, mouse);
    surface(d, b.layout.pad, b.page.kind);
    let alpha = chalk::opacity(host);
    b.page
        .runs(crate::stroke::Style::read(host), |u, v, n, c, src| {
            crate::stroke::preview(
                d,
                src,
                [
                    x + u as f32 * unit,
                    y + v as f32 * unit,
                    n as f32 * unit,
                    unit,
                ],
                chalk::pigment(c, alpha, 15),
            )
        });
    if b.options.grid && unit >= 2. {
        for u in 1..w {
            d.fill([x + u as f32 * unit, y, 1., ph], 0x37000000);
        }
        for v in 1..h {
            d.fill([x, y + v as f32 * unit, pw, 1.], 0x37000000);
        }
    }
    if let Some(cell) = b.pixel(mouse) {
        d.request_cursor(CursorShape::Crosshair);
        let [u, v, r, t] = b.brush(cell);
        let rect = [
            x + u as f32 * unit,
            y + v as f32 * unit,
            (r - u) as f32 * unit,
            (t - v) as f32 * unit,
        ];
        outline(
            d,
            rect,
            if b.stroke.as_ref().is_some_and(|s| s.color == 0) {
                0xff151515
            } else {
                COLORS[b.ink as usize]
            },
        );
    }
    if b.options.hints
        && let Some(hint) = host.translate("gui.trailbound.hint")
    {
        d.text(
            &hint,
            [((sw - d.text_width(&hint)) / 2.).floor(), y + ph + 14.],
            0xffdddddd,
            true,
        );
    }
    let hover = inside(b.layout.done, mouse);
    if hover {
        d.request_cursor(CursorShape::PointingHand);
    }
    let _ = d.widget_button(
        b.layout.done,
        &Text::translate("gui.trailbound.done", vec![]),
        true,
        hover,
    );
    *lock(&BOARD) = Some(b);
}

#[cfg(test)]
mod tests {
    use super::*;
    const OPTIONS: Options = Options {
        width: 1,
        size: 1,
        grid: false,
        hints: true,
    };

    #[test]
    fn retracing_a_diagonal_erases_the_whole_stroke() {
        for end in [[14., 7.], [7., 14.], [0., 4.], [13., 7.]] {
            let mut board = Board::new(Page::blank(3, 2), OPTIONS);
            board.layout.pad = [0., 0., 48., 30.];
            board.layout.unit = 1.;
            board.press([6., 3.], 0);
            board.stroke_to(end);
            assert!(board.page.pixels.contains(&2));
            board.press(end, 1);
            board.stroke_to([6., 3.]);
            assert!(board.page.pixels.iter().all(|&pixel| pixel == 0));
        }
    }

    #[test]
    fn continuous_draw_erase_and_undo() {
        let mut b = Board::new(Page::blank(3, 2), OPTIONS);
        b.layout.pad = [0., 0., 48., 30.];
        b.layout.unit = 1.;
        b.press([0., 0.], 0);
        b.stroke_to([47., 0.]);
        assert!(b.page.pixels[..48].iter().all(|v| *v == 2));
        b.key("key.keyboard.z", 2);
        assert!(b.page.pixels.iter().all(|v| *v == 0));
        b.key("key.keyboard.z", 9);
        assert!(b.page.pixels[..48].iter().all(|v| *v == 2));
        b.press([0., 0.], 1);
        b.stroke_to([47., 0.]);
        assert!(b.page.pixels.iter().all(|v| *v == 0));
    }
    #[test]
    fn choose_carried_chalk_without_recoloring_the_page_or_changing_the_opening_hand() {
        let mut b = Board::new(Page::blank(3, 2), OPTIONS);
        b.layout = Layout::new([480., 270.], b.page.size(), OPTIONS);
        b.layout.header = [190., 29., 100., 22.];
        b.press([220., 36.], 0);
        assert!(!b.choosing);
        b.inks = vec![2, 4, 6];
        let [x, y, _, _] = b.layout.pad;
        b.press([x, y], 0);
        b.stroke = None;
        b.press([220., 36.], 0);
        assert!(b.choosing);
        let [sx, sy, _, _] = b.layout.chalk_slot(1, 3);
        b.press([sx + 10., sy + 10.], 0);
        assert!(!b.choosing);
        b.press([x + b.layout.unit, y], 0);
        assert_eq!(&b.page.pixels[..2], &[2, 4]);
        assert_eq!(b.page.ink, 2);
        b.key("key.keyboard.z", 2);
        assert_eq!(&b.page.pixels[..2], &[2, 0]);
    }
    #[test]
    fn clipped_brush_does_not_wrap_or_bridge_off_surface_drags() {
        let mut b = Board::new(
            Page::blank(1, 4),
            Options {
                width: 3,
                ..OPTIONS
            },
        );
        b.layout.pad = [0., 0., 32., 32.];
        b.layout.unit = 1.;
        b.press([0., 0.], 0);
        b.stroke_to([-1., 8.]);
        b.stroke_to([31., 31.]);
        assert_eq!(b.page.pixels.iter().filter(|v| **v == 4).count(), 8);
        b.key("key.keyboard.backspace", 0);
        assert!(b.page.pixels.iter().all(|v| *v == 0));
        b.key("key.keyboard.z", 8);
        assert_eq!(b.page.pixels[0], 4);
    }
    #[test]
    fn controls_fit_every_surface_and_scale() {
        for screen in [[320., 240.], [458., 258.], [534., 300.], [1280., 720.]] {
            for kind in 0..=chalk::POST_LEFT {
                for hints in [true, false] {
                    let mut previous = 0.;
                    for size in 0..3 {
                        let options = Options {
                            size,
                            hints,
                            ..OPTIONS
                        };
                        let mut b = Board::new(Page::blank(kind, 3), options);
                        b.layout = Layout::new(screen, b.page.size(), options);
                        let [x, y, w, h] = b.layout.pad;
                        let [u, v, a, c] = b.layout.done;
                        assert!(x >= 4. && x + w + 4. <= screen[0] && y >= 34.);
                        for i in 0..6 {
                            let [a, b, c, d] = b.layout.chalk_slot(i, 6);
                            assert!(a >= 0. && a + c <= screen[0] && b >= 0. && b + d < y - 4.);
                        }
                        assert!(
                            u >= 0. && u + a <= screen[0] && v + c <= screen[1] && v >= y + h + 18.
                        );
                        assert!(w >= previous);
                        previous = w;
                        b.press([u + 1., v + 1.], 0);
                        assert!(b.finished);
                    }
                }
            }
        }
    }
}
