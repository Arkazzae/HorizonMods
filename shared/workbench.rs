//! The window that every workbench and kitchen here shares: tabs, a well of recipes, the place
//! where something comes together, a button and the bag. It is drawn from the game's own parts,
//! so a texture pack changes it along with the other windows.
// No mod uses every part.
#![allow(dead_code)]
use mod_api::*;

pub type Rect = [f32; 4];
type Point = [f32; 2];

/// The tabs hang off the left edge of the panel, as on the recipe book.
pub const EDGE: f32 = 31.;
pub const WIDTH: f32 = 176.;
/// How tall a window with a well of recipes is.
pub const HEIGHT: f32 = 228.;
pub const CELL: f32 = 18.;

pub const INK: u32 = 0xff404040;
const SLOT: u32 = 0xff8b8b8b;
const SHADE: u32 = 0xff373737;
/// What is out of reach fades into its slot.
const FADED: u32 = 0x73ffffff;

pub fn within([x, y, w, h]: Rect, at: Point) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

/// A place in a grid of slots.
pub fn cell(from: Point, columns: usize, i: usize) -> Rect {
    let [x, y] = [i % columns, i / columns].map(|n| n as f32 * CELL);
    [from[0] + x, from[1] + y, CELL, CELL]
}

fn tab(i: usize) -> Rect {
    [0., 4. + i as f32 * 27., 35., 27.]
}

/// The tab under the mouse. The panel covers the end of each one.
pub fn tab_at(count: usize, at: Point) -> Option<usize> {
    (0..count).find(|&i| within(tab(i), at) && at[0] < EDGE)
}

/// A slot of the bag at the bottom of a window. The first nine are the hotbar.
pub fn bag_slot(left: f32, height: f32, i: usize) -> Rect {
    let row = if i < 9 { 3 } else { i / 9 - 1 };
    let gap = if i < 9 { 4. } else { 0. };
    let [x, y, w, h] = cell([left + 7., height - 83.], 9, row * 9 + i % 9);
    [x, y + gap, w, h]
}

/// What can be made, nine to a row and three rows at a time.
pub struct Well {
    left: f32,
    count: usize,
    row: usize,
}

impl Well {
    const TOP: f32 = 17.;

    pub fn new(left: f32, count: usize, row: usize) -> Self {
        let last = count.div_ceil(9).saturating_sub(3);
        Self {
            left,
            count,
            row: row.min(last),
        }
    }
    fn last(&self) -> usize {
        self.count.div_ceil(9).saturating_sub(3)
    }
    /// The first row in view after so many steps down.
    pub fn turned(&self, steps: i32) -> usize {
        self.row.saturating_add_signed(steps as isize).min(self.last())
    }
    /// The first row that a press on the bar asks for.
    pub fn pulled(&self, at: Point) -> Option<usize> {
        let bar = [self.left + 155., Self::TOP, 14., 56.];
        let way = ((at[1] - Self::TOP - 8.) / 40.).clamp(0., 1.);
        within(bar, at).then(|| (way * self.last() as f32).round() as usize)
    }
    fn place(&self, i: usize) -> Option<Rect> {
        let i = i.checked_sub(self.row * 9).filter(|&i| i < 27)?;
        let [x, y] = [i % 9, i / 9].map(|n| n as f32);
        Some([
            self.left + 8. + x * 16.,
            Self::TOP + 1. + y * CELL,
            16.,
            CELL,
        ])
    }
    /// The entry under the mouse.
    pub fn find(&self, at: Point) -> Option<usize> {
        (0..self.count).find(|&i| self.place(i).is_some_and(|rect| within(rect, at)))
    }
}

/// An ingredient on the grid.
#[derive(Default)]
pub struct Need {
    pub stack: Option<ItemStack>,
    pub missing: bool,
    /// A small picture in the corner.
    pub sign: Option<&'static str>,
}

pub fn grid(left: f32, i: usize) -> Rect {
    cell([left + 7., 77.], 3, i)
}
pub fn output(left: f32) -> Rect {
    [left + 99., 78., 26., 26.]
}
pub fn button(left: f32) -> Rect {
    [left + 66., 111., 103., 20.]
}

/// The layout of a window with a menu. The game draws the things in the bag.
pub fn screen(left: f32, height: f32) -> Screen {
    let [x, y, ..] = bag_slot(left, height, 9);
    Screen {
        width: left + WIDTH,
        height,
        // A menu needs one slot of its own. This one stays out of sight.
        slots: vec![Some([-10_000.; 2])],
        inventory_x: x + 1.,
        inventory_y: y + 1.,
        own_labels: true,
        own_background: true,
        ..Screen::default()
    }
}

/// A window while it is drawn. Everything counts from its top left corner.
pub struct Sheet<'a> {
    draw: &'a mut dyn DrawContext,
    origin: Point,
    mouse: Point,
}

impl<'a> Sheet<'a> {
    pub fn new(draw: &'a mut dyn DrawContext, origin: Point, cursor: Point) -> Self {
        let mouse = [cursor[0] - origin[0], cursor[1] - origin[1]];
        Self {
            draw,
            origin,
            mouse,
        }
    }
    fn on(&self, [x, y, w, h]: Rect) -> Rect {
        [self.origin[0] + x, self.origin[1] + y, w, h]
    }
    pub fn hovers(&self, rect: Rect) -> bool {
        within(rect, self.mouse)
    }
    pub fn hovered_tab(&self, count: usize) -> Option<usize> {
        tab_at(count, self.mouse)
    }
    pub fn fill(&mut self, rect: Rect, colour: u32) {
        let rect = self.on(rect);
        self.draw.fill(rect, colour);
    }
    fn fills(&mut self, [x, y]: Point, parts: &[(Rect, u32)]) {
        for &([u, v, w, h], colour) in parts {
            self.fill([x + u, y + v, w, h], colour);
        }
    }
    pub fn sprite(&mut self, name: &str, rect: Rect) {
        let on = self.on(rect);
        self.draw
            .sprite(name, [0., 0., rect[2], rect[3]], on, None);
    }
    /// The lowest rows of a picture, for the flame of a furnace.
    pub fn rising(&mut self, name: &str, [x, y, w, h]: Rect, rows: f32) {
        let on = self.on([x, y + h - rows, w, rows]);
        self.draw.sprite(name, [0., h - rows, w, rows], on, None);
    }
    /// How wide a text is when it isn't squeezed.
    pub fn wide(&self, text: &str) -> f32 {
        self.draw.text_width(text)
    }
    /// A line of text, smaller if it is longer than its place.
    pub fn text(&mut self, text: &str, [x, y]: Point, width: f32, colour: u32) {
        let scale = (width / self.draw.text_width(text).max(1.)).min(1.);
        let at = [
            self.origin[0] + x,
            self.origin[1] + y + (4. * (1. - scale)).round(),
        ];
        self.draw.text_scaled(text, at, colour, false, scale);
    }
    /// The same, around the middle of its place.
    pub fn centred(&mut self, text: &str, [x, y]: Point, width: f32, colour: u32) {
        let wide = self.draw.text_width(text).min(width);
        self.text(text, [(x - wide / 2.).round(), y], width, colour);
    }
    /// The game's own container panel at any size.
    pub fn panel(&mut self, [x, y, w, h]: Rect) {
        const BLACK: u32 = 0xff000000;
        const LIGHT: u32 = 0xffffffff;
        const DARK: u32 = 0xff555555;
        const FACE: u32 = 0xffc6c6c6;
        self.fills(
            [x, y],
            &[
                ([2., 0., w - 4., h], BLACK),
                ([1., 1., w - 2., h - 2.], BLACK),
                ([0., 2., w, h - 4.], BLACK),
                ([2., 1., w - 5., h - 3.], LIGHT),
                ([1., 2., w - 3., h - 5.], LIGHT),
                ([3., 3., w - 4., h - 5.], DARK),
                ([3., 3., w - 5., h - 4.], DARK),
                ([3., 3., w - 6., h - 6.], FACE),
                ([w - 3., 2., 1., 1.], FACE),
                ([2., h - 3., 1., 1.], FACE),
            ],
        );
    }
    /// A slot of any size.
    pub fn hollow(&mut self, [x, y, w, h]: Rect) {
        self.fills(
            [x, y],
            &[
                ([0., 0., w, h], 0xffffffff),
                ([0., 0., w - 1., h - 1.], SHADE),
                ([1., 1., w - 2., h - 2.], SLOT),
                ([0., h - 1., 1., 1.], SLOT),
                ([w - 1., 0., 1., 1.], SLOT),
            ],
        );
    }
    pub fn slot(&mut self, rect: Rect) {
        self.sprite("container/slot", rect);
    }
    /// Lights a slot up under the mouse.
    pub fn shine(&mut self, [x, y, w, h]: Rect) {
        if self.hovers([x, y, w, h]) {
            self.fill([x + 1., y + 1., w - 2., h - 2.], 0x80ffffff);
        }
    }
    pub fn missing(&mut self, [x, y, w, h]: Rect) {
        self.fill([x + 1., y + 1., w - 2., h - 2.], 0x60e04030);
    }
    /// A stack in the middle of a place. It counts from two on.
    pub fn item(&mut self, stack: &ItemStack, rect: Rect, count: u32, bright: bool) {
        let [x, y, w, h] = self.on(rect);
        let at = [x + (w - 16.) / 2., y + (h - 16.) / 2.];
        let count = if count > 1 {
            count.to_string()
        } else {
            String::new()
        };
        let tint = if bright { u32::MAX } else { FADED };
        self.draw
            .gui_draw_item_tinted(stack, at, Some(&count), tint);
    }
    pub fn arrow(&mut self, [x, y]: Point) {
        self.fill([x, y + 6., 14., 3.], SLOT);
        for i in 0..8 {
            let i = i as f32;
            self.fill([x + 14. + i, y + i, 1., 15. - 2. * i], SLOT);
        }
    }
    pub fn button(&mut self, rect: Rect, label: &Text, active: bool) {
        let hovered = active && self.hovers(rect);
        let rect = self.on(rect);
        let _ = self.draw.widget_button(rect, label, active, hovered);
    }
    /// The panel with its tabs. The open one joins the panel.
    pub fn tabs(&mut self, icons: &[Option<ItemStack>], open: usize, height: f32) {
        for i in (0..icons.len()).filter(|&i| i != open) {
            self.sprite("recipe_book/tab", tab(i));
        }
        self.panel([EDGE, 0., WIDTH, height]);
        self.sprite("recipe_book/tab_selected", tab(open));
        for (i, icon) in icons.iter().enumerate() {
            if let Some(icon) = icon {
                self.item(icon, tab(i), 1, true);
            }
        }
    }
    pub fn well(&mut self, well: &Well) {
        let [x, y] = [well.left + 7., Well::TOP];
        self.fills(
            [x, y],
            &[
                ([0., 0., 146., 56.], 0xff6b614c),
                ([0., 0., 145., 55.], SHADE),
                ([1., 1., 144., 54.], 0xff51493a),
            ],
        );
        self.hollow([x + 148., y, 14., 56.]);
        let (name, way) = match well.last() {
            0 => ("container/stonecutter/scroller_disabled", 0.),
            last => (
                "container/stonecutter/scroller",
                (39. * well.row as f32 / last as f32).round(),
            ),
        };
        self.sprite(name, [x + 149., y + 1. + way, 12., 15.]);
    }
    /// One entry of the well. Returns its place if it is in view.
    pub fn entry(
        &mut self,
        well: &Well,
        i: usize,
        stack: &ItemStack,
        picked: bool,
        ready: bool,
    ) -> Option<Rect> {
        let rect = well.place(i)?;
        let name = if picked {
            "container/stonecutter/recipe_selected"
        } else if self.hovers(rect) {
            "container/stonecutter/recipe_highlighted"
        } else {
            "container/stonecutter/recipe"
        };
        self.sprite(name, rect);
        self.item(stack, rect, 1, ready || picked);
        Some(rect)
    }
    /// The place for what comes out.
    pub fn result(&mut self, rect: Rect, stack: Option<&ItemStack>, count: u32, ready: bool) {
        self.hollow(rect);
        if let Some(stack) = stack {
            self.item(stack, rect, count, ready);
        }
        self.shine(rect);
    }
    pub fn need(&mut self, rect: Rect, need: &Need) {
        self.slot(rect);
        if need.missing {
            self.missing(rect);
        }
        if let Some(stack) = &need.stack {
            self.item(stack, rect, 1, true);
            self.shine(rect);
        }
        if let Some(sign) = need.sign {
            self.sprite(sign, [rect[0] + 10., rect[1] + 10., 7., 7.]);
        }
    }
    /// The slots of the bag and the line above them.
    pub fn bag(&mut self, host: &dyn ClientHost, left: f32, height: f32) {
        let title = host.translate("container.inventory").unwrap_or_default();
        self.text(&title, [left + 8., height - 94.], 160., INK);
        for i in 0..36 {
            self.slot(bag_slot(left, height, i));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(a: Rect, b: Rect) -> bool {
        (0..2).any(|k| a[k] + a[k + 2] <= b[k] || b[k] + b[k + 2] <= a[k])
    }

    #[test]
    fn controls_stay_on_the_panel_and_apart() {
        for left in [0., EDGE] {
            let well = Well::new(left, 27, 0);
            let mut rects = vec![output(left), button(left)];
            rects.extend((0..27).filter_map(|i| well.place(i)));
            rects.extend((0..9).map(|i| grid(left, i)));
            rects.extend((0..36).map(|i| bag_slot(left, HEIGHT, i)));
            for (i, &a) in rects.iter().enumerate() {
                assert!(a[0] >= left + 7. && a[0] + a[2] <= left + WIDTH - 7.);
                assert!(a[1] + a[3] <= HEIGHT - 7.);
                assert!(rects[..i].iter().all(|&b| apart(a, b)));
            }
        }
    }

    #[test]
    fn every_entry_of_a_long_list_comes_into_view() {
        let long = Well::new(0., 40, 9);
        assert_eq!((long.row, long.turned(1), long.turned(-9)), (2, 2, 0));
        assert_eq!(long.find([10., 20.]), Some(18));
        assert_eq!(long.find([10. + 16. * 3., 20. + 36.]), Some(39));
        assert_eq!(long.find([10. + 16. * 4., 20. + 36.]), None);
        assert_eq!(long.pulled([160., 18.]), Some(0));
        assert_eq!(long.pulled([160., 72.]), Some(2));
        assert_eq!(Well::new(0., 27, 5).row, 0);
    }

    #[test]
    fn a_tab_ends_where_the_panel_begins() {
        assert_eq!(tab_at(3, [5., 32.]), Some(1));
        assert_eq!(tab_at(3, [33., 32.]), None);
        assert_eq!(tab_at(1, [5., 32.]), None);
    }
}
