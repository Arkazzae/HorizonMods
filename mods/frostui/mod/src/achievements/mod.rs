//! The achievements screen: every mod's branch on one spruce. The game still owns the screen it
//! is drawn over, keeps the progress and shows its own tabs one click away.
mod paint;
mod tree;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tree::{File, ROOT, Tree};

const SCREEN: &str = "advancements";
const BUTTON: &str = "achievements";
const LINE: f32 = 40.;

const TEXTS: [(&str, &str, &str); 6] = [
    ("unknown", "Jeszcze nieodkryte", "Not discovered yet"),
    ("first", "Najpierw: %s", "First: %s"),
    (
        "secret",
        "Tajne. Dowiesz się, kiedy to zrobisz.",
        "A secret. You will know it when you do it.",
    ),
    ("shared", "Wspólne z %s", "Shared with %s"),
    ("earned", "Zdobyte %s", "Earned %s"),
    (
        "months",
        "sty lut mar kwi maj cze lip sie wrz paź lis gru",
        "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec",
    ),
];
/// The texts above in the player's language, after the game's own name for the screen.
struct Words([String; 7]);
impl Words {
    fn read(host: &dyn ClientHost) -> Self {
        let mut words = [const { String::new() }; 7];
        words[0] = host.translate("gui.advancements").unwrap_or_default();
        for (word, (key, _, en)) in words[1..].iter_mut().zip(TEXTS) {
            *word = host.translate(&key_of(key)).unwrap_or_else(|| en.into())
        }
        Self(words)
    }
}
fn key_of(text: &str) -> String {
    format!("frostui.achievements.{text}")
}
pub fn setup(host: &dyn ClientHost) {
    for (locale, polish) in [("pl_pl", true), ("en_us", false)] {
        let texts = TEXTS.map(|(key, pl, en)| (key_of(key), if polish { pl } else { en }.into()));
        host.set_translations(locale, &texts);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Node(usize),
    Button,
}
/// Read from the game while the screen is open.
struct Open {
    files: Vec<File>,
    tree: Tree,
    leaves: Vec<paint::Leaf>,
    words: Words,
    read: Instant,
    drawn: Instant,
    size: [f32; 2],
    /// The height the view looks at now, and the one it is on the way to.
    y: f32,
    want: f32,
    mouse: [f32; 2],
    focus: Option<Focus>,
    dragged: bool,
}
struct State {
    /// The player chose the game's own tabs. It holds until they choose again.
    stock: bool,
    open: Option<Open>,
}
static STATE: Mutex<State> = Mutex::new(State {
    stock: false,
    open: None,
});
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

impl State {
    /// The tree of the open screen, if there is one to show.
    fn read(&mut self, host: &dyn ClientHost, size: [f32; 2]) -> Option<&mut Open> {
        let open = self.open.get_or_insert_with(|| Open::new(host, size));
        if open.size != size || open.read.elapsed() > Duration::from_millis(500) {
            open.refresh(host, size)
        }
        self.open.as_mut().filter(|o| !o.tree.branches.is_empty())
    }
    /// The same, for the input while the tree is what the player sees.
    fn shown(&mut self, screen: &ScreenView<'_>) -> Option<&mut Open> {
        if screen.id != SCREEN || self.stock {
            return None;
        }
        self.open.as_mut().filter(|o| !o.tree.branches.is_empty())
    }
}
impl Open {
    fn new(host: &dyn ClientHost, size: [f32; 2]) -> Self {
        let files = tree::files(host);
        let tree = Tree::read(host, &files, size[0]);
        // It opens on the ground, with the first branches in sight.
        let y = -size[1] * 0.8;
        Self {
            files,
            leaves: paint::leaves(&tree),
            tree,
            words: Words::read(host),
            read: Instant::now(),
            drawn: Instant::now(),
            size,
            y,
            want: y,
            mouse: [-1.; 2],
            focus: None,
            dragged: false,
        }
    }
    fn refresh(&mut self, host: &dyn ClientHost, size: [f32; 2]) {
        let tree = Tree::read(host, &self.files, size[0]);
        if tree.nodes.len() != self.tree.nodes.len() {
            self.focus = None
        }
        self.leaves = paint::leaves(&tree);
        self.tree = tree;
        self.size = size;
        self.read = Instant::now();
    }
    /// The lowest and the highest position of the view.
    fn range(&self) -> [f32; 2] {
        let top = self.tree.top - 96. - paint::BAR;
        [top, (self.tree.bottom + 56. - self.size[1]).max(top)]
    }
    fn button(&self) -> [f32; 4] {
        paint::button(self.size[0])
    }
    fn under(&self) -> Option<Focus> {
        if self.dragged {
            return None;
        }
        if inside(self.button(), self.mouse) {
            return Some(Focus::Button);
        }
        let [x, y] = self.mouse;
        let at = [x - (self.size[0] * 0.5).round(), y + self.y];
        self.tree
            .nodes
            .iter()
            .position(|n| (n.at[0] - at[0]).abs() <= 13. && (n.at[1] - at[1]).abs() <= 13.)
            .filter(|_| y >= paint::BAR)
            .map(Focus::Node)
    }
    fn step(&mut self, way: [f32; 2]) {
        let middle = self.y + self.size[1] * 0.5;
        let next = match self.focus {
            Some(Focus::Node(i)) => self.tree.next(i, way),
            _ => (0..self.tree.nodes.len()).min_by(|&a, &b| {
                let far = |i: usize| {
                    let [x, y] = self.tree.nodes[i].at;
                    x.hypot(y - middle)
                };
                far(a).total_cmp(&far(b))
            }),
        };
        if let Some(i) = next {
            self.focus = Some(Focus::Node(i));
            self.want = self.tree.nodes[i].at[1] - self.size[1] * 0.5;
        }
    }
}
fn inside([x, y, w, h]: [f32; 4], at: [f32; 2]) -> bool {
    x <= at[0] && at[0] < x + w && y <= at[1] && at[1] < y + h
}
fn stock(state: &mut State, host: &dyn ClientHost, stock: bool) {
    state.stock = stock;
    crate::media::sound(host, false);
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPreEvent<'_>) -> Flow {
    let mut state = state();
    if event.screen.id != SCREEN || state.stock {
        return Flow::Continue;
    }
    let Some(open) = state.read(host, event.draw.size()) else {
        return Flow::Continue;
    };
    let now = Instant::now();
    let passed = now.duration_since(open.drawn).as_secs_f32().min(0.1);
    open.drawn = now;
    let [low, high] = open.range();
    open.want = open.want.clamp(low, high);
    open.y += (open.want - open.y) * (1. - (-18. * passed).exp());
    if (open.want - open.y).abs() < 0.3 {
        open.y = open.want
    }
    if open.mouse != event.screen.mouse {
        open.mouse = event.screen.mouse;
        open.focus = None;
    }
    let picked = open.focus.or_else(|| open.under());
    // Whole pixels of the window keep the textures sharp while they move.
    let pixel = host.gui_scale().unwrap_or(1).max(1) as f32;
    let y = (open.y * pixel).round() / pixel;
    paint::screen(event.draw, open, y, picked);
    Flow::Cancel
}

pub fn press(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32) -> Flow {
    let mut state = state();
    let Some(open) = state.shown(screen) else {
        return Flow::Continue;
    };
    if button == 0 {
        if inside(open.button(), screen.mouse) {
            stock(&mut state, host, true)
        } else {
            open.dragged = true
        }
    }
    Flow::Cancel
}
pub fn release(screen: &ScreenView<'_>) -> Flow {
    // Only a release whose press was cancelled as well.
    if state()
        .shown(screen)
        .is_some_and(|open| std::mem::take(&mut open.dragged))
    {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
pub fn drag(screen: &ScreenView<'_>, by: [f32; 2]) -> Flow {
    let mut state = state();
    let Some(open) = state.shown(screen) else {
        return Flow::Continue;
    };
    if open.dragged {
        let [low, high] = open.range();
        open.want = (open.want - by[1]).clamp(low, high);
        open.y = open.want;
    }
    Flow::Cancel
}
pub fn scroll(screen: &ScreenView<'_>, lines: f64) -> Flow {
    let mut state = state();
    let Some(open) = state.shown(screen) else {
        return Flow::Continue;
    };
    open.want -= lines as f32 * LINE;
    Flow::Cancel
}

pub fn key(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> Flow {
    let mut state = state();
    if event.screen.id != SCREEN {
        return Flow::Continue;
    }
    // The same key brings back the game's title and pause screens.
    if event.key == "key.keyboard.f8" {
        if !event.repeat {
            let now = !state.stock;
            stock(&mut state, host, now)
        }
        return Flow::Cancel;
    }
    let Some(open) = state.shown(event.screen) else {
        return Flow::Continue;
    };
    let [low, high] = open.range();
    open.want = match event.key {
        "key.keyboard.page.up" => open.want - open.size[1] * 0.8,
        "key.keyboard.page.down" => open.want + open.size[1] * 0.8,
        "key.keyboard.home" => low,
        "key.keyboard.end" => high,
        _ => return Flow::Continue,
    };
    Flow::Cancel
}
pub fn action(host: &dyn ClientHost, screen: &ScreenView<'_>, input: ScreenAction) -> Flow {
    let mut state = state();
    let Some(open) = state.shown(screen) else {
        return Flow::Continue;
    };
    match input {
        ScreenAction::Navigate(ScreenDirection::Up) => open.step([0., -1.]),
        ScreenAction::Navigate(ScreenDirection::Down) => open.step([0., 1.]),
        ScreenAction::Navigate(ScreenDirection::Left) => open.step([-1., 0.]),
        ScreenAction::Navigate(ScreenDirection::Right) => open.step([1., 0.]),
        ScreenAction::FocusNext { .. } => {
            open.focus = Some(match open.focus {
                Some(Focus::Button) => Focus::Node(ROOT),
                _ => Focus::Button,
            })
        }
        ScreenAction::Activate if open.focus.or_else(|| open.under()) == Some(Focus::Button) => {
            stock(&mut state, host, true)
        }
        ScreenAction::Scroll { y, .. } => open.want -= y * LINE,
        ScreenAction::Page { forward } => {
            open.want += open.size[1] * if forward { 0.8 } else { -0.8 }
        }
        ScreenAction::Back => return Flow::Continue,
        _ => {}
    }
    Flow::Cancel
}

/// The way back from the game's own tabs, in the place of the button that led to them.
pub fn widgets(host: &dyn ClientHost, event: &mut ScreenWidgetsEvent<'_>) {
    let mut state = state();
    let [_, _, w, h] = event.screen.rect;
    if event.screen.id == SCREEN && state.stock && state.read(host, [w, h]).is_some() {
        event.widgets.push(ScreenWidget::button(
            BUTTON,
            Text::literal("HorizonMods"),
            paint::button(w),
        ));
    }
}
pub fn click(host: &dyn ClientHost, event: &ScreenWidgetClickEvent<'_>) -> Option<bool> {
    (event.id == BUTTON).then(|| {
        stock(&mut state(), host, false);
        true
    })
}
pub fn closing(screen: &str) {
    if screen == SCREEN {
        state().open = None
    }
}
