//! The key bindings page as a whole keyboard. The game still owns the page it is drawn over, saves
//! the keys and shows its own list one click away. In a world the same keyboard opens with a key.
mod binds;
mod board;
mod paint;
use binds::{Book, FILTERS, Filter, Fix, NONE, Step};
use board::{CAPS, HEAD, Places, ROW, inside};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const ID: &str = "frostui";
const BUTTON: &str = "keys";
const PAGE: &str = "key_binds";
/// The keys of Frost UI itself, in the order the game lists them.
const OWN: [(&str, &str, KeyConflictContext, &str, &str); 3] = [
    (
        "keys",
        "key.keyboard.f7",
        KeyConflictContext::InGame,
        "Otwórz klawiaturę",
        "Open the keyboard",
    ),
    (
        "original",
        "key.keyboard.f8",
        KeyConflictContext::Gui,
        "Przełącz oryginalny ekran",
        "Switch to the original screen",
    ),
    (
        "reload",
        "key.keyboard.f9",
        KeyConflictContext::Gui,
        "Wczytaj układ menu ponownie",
        "Load the menu layout again",
    ),
];
const TEXTS: [(&str, &str, &str); 18] = [
    ("all", "Wszystkie", "All"),
    ("clashes", "Kolizje", "Conflicts"),
    ("changed", "Zmienione", "Changed"),
    ("unbound", "Bez klawisza", "Unbound"),
    ("search", "Szukaj...", "Search..."),
    ("list", "Lista", "List"),
    ("board", "Klawiatura", "Keyboard"),
    ("undo", "Cofnij", "Undo"),
    ("reset", "Domyślne", "Defaults"),
    ("swap", "Zamień", "Swap"),
    ("free", "Odepnij", "Unbind it"),
    (
        "wait",
        "%s: naciśnij klawisz. Esc odpina, klik obok anuluje.",
        "%s: press a key. Esc unbinds, a click elsewhere cancels.",
    ),
    (
        "pick",
        "%s: wybierz akcję z listy.",
        "%s: pick an action from the list.",
    ),
    ("also", "%s to także: %s", "%s is also: %s"),
    ("empty", "Nic tu nie ma", "Nothing here"),
    ("unused", "Wolny", "Free"),
    ("add", "Dodaj akcję", "Add an action"),
    ("default", "Przywróć: %s", "Reset to %s"),
];
/// The texts above in the player's language.
struct Words(HashMap<&'static str, String>);
impl Words {
    fn read(host: &dyn ClientHost) -> Self {
        let read = |(key, _, en): (&'static str, _, &str)| {
            (key, host.translate(&key_of(key)).unwrap_or(en.into()))
        };
        let mut words: HashMap<_, _> = TEXTS.into_iter().map(read).collect();
        let done = host.translate("gui.done").unwrap_or("Done".into());
        words.insert("done", done);
        Self(words)
    }
    fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", |w| w)
    }
    fn with(&self, key: &str, values: &[&str]) -> String {
        let mut text = self.get(key).to_owned();
        for value in values {
            text = text.replacen("%s", value, 1)
        }
        text
    }
}
fn key_of(text: &str) -> String {
    format!("frostui.keys.{text}")
}
fn label_of(own: &str) -> String {
    format!("key.frostui.{own}")
}

pub fn register(registrar: &mut dyn Registrar) {
    for (id, key, context, _, _) in OWN {
        let own = KeyRegistration::new(id, key).label(&label_of(id));
        registrar.register_key_mapping(own.context(context))
    }
}
pub fn texts(polish: bool) -> impl Iterator<Item = (String, String)> {
    let own = OWN.map(|(id, _, _, pl, en)| (label_of(id), pl, en));
    TEXTS
        .map(|(key, pl, en)| (key_of(key), pl, en))
        .into_iter()
        .chain(own)
        .map(move |(key, pl, en)| (key, if polish { pl } else { en }.to_owned()))
}
/// Whether a key pressed over a screen is the one for `own`.
pub fn is(host: &dyn ClientHost, own: &str, event: &ScreenKeyPressedPreEvent<'_>) -> bool {
    host.key_mapping_matches(ID, own, event.key, event.modifiers)
}

/// A line of the list. Its place is counted from the top of the list.
struct Item {
    rect: [f32; 4],
    kind: Kind,
}
#[derive(Clone, PartialEq, Debug)]
enum Kind {
    Head(String),
    Row(usize),
    /// Puts one more action on the picked key.
    Add,
}
/// What the pointer can be over.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot {
    Cap(usize),
    Tab(Filter),
    Search,
    Row(usize),
    Reset(usize),
    Add,
    Bar,
    Fix,
    Undo,
    Defaults,
    Done,
    Stock,
}
/// The last change put two actions on one key.
struct Note {
    text: String,
    fix: Option<(Fix, Step)>,
}
enum Todo {
    Change(Step),
    /// Joins the change before it, so that one Undo takes back both.
    Settle(Step),
    Undo,
    Close,
}
/// Read from the game while the page is open.
struct Open {
    book: Book,
    names: HashMap<String, String>,
    words: Words,
    read: Instant,
    places: Places,
    tabs: [[f32; 4]; 4],
    size: [f32; 2],
    mouse: [f32; 2],
    filter: Filter,
    query: String,
    typing: bool,
    /// The key whose actions are listed.
    key: Option<String>,
    /// The next action picked from the list goes on that key.
    adding: bool,
    /// The action that waits for a key, by owner and id.
    wait: Option<(String, String)>,
    /// Shift, Control or Alt alone, until it is let go or another key joins it.
    held: Option<String>,
    note: Option<Note>,
    items: Vec<Item>,
    tall: f32,
    scroll: f32,
    dragged: bool,
    undo: Vec<Step>,
}
struct State {
    /// The player chose the game's own list. It holds until they choose again.
    stock: bool,
    open: Option<Open>,
    todo: Vec<Todo>,
}
static STATE: Mutex<State> = Mutex::new(State {
    stock: false,
    open: None,
    todo: vec![],
});
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The game's page, or Frost UI's own screen in a world.
fn page(host: &dyn ClientHost, screen: &str) -> bool {
    match screen {
        "options" => host.options_page().as_deref() == Some(PAGE),
        "mod" => host.mod_screen() == Some(ID),
        _ => false,
    }
}
impl State {
    fn shown(&mut self, host: &dyn ClientHost, screen: &ScreenView<'_>) -> Option<&mut Open> {
        if !page(host, screen.id) || self.stock && screen.id != "mod" {
            return None;
        }
        self.open.as_mut()
    }
}

fn read_keys(host: &dyn ClientHost) -> (Book, HashMap<String, String>) {
    let all = host.all_keybinds();
    let named = all.iter().flat_map(|b| [&b.key, &b.default_key]);
    let mut names = HashMap::new();
    for key in named.chain(CAPS.iter().map(|c| &c.key)) {
        if !names.contains_key(key) {
            names.insert(key.clone(), name(host, key));
        }
    }
    let categories = [
        "movement",
        "gameplay",
        "inventory",
        "multiplayer",
        "misc",
        "creative",
        "spectator",
    ]
    .map(|c| {
        let key = format!("key.category.minecraft.{c}");
        host.translate(&key).unwrap_or(key)
    });
    let book = Book::new(all, &categories, |key| {
        names.get(key).cloned().unwrap_or_default()
    });
    (book, names)
}
fn name(host: &dyn ClientHost, key: &str) -> String {
    let drawn = host.key_input_glyph(key).filter(|_| key != NONE);
    drawn
        .map(|g| g.label().to_owned())
        .filter(|label| !label.is_empty())
        .or_else(|| host.translate(key))
        .unwrap_or_else(|| key.to_owned())
}

impl Open {
    fn new(host: &dyn ClientHost, size: [f32; 2]) -> Self {
        let (book, names) = read_keys(host);
        let mut open = Self {
            book,
            names,
            words: Words::read(host),
            read: Instant::now(),
            places: Places::new(size),
            tabs: [[0.; 4]; 4],
            size,
            mouse: [-1.; 2],
            filter: Filter::All,
            query: String::new(),
            typing: false,
            key: None,
            adding: false,
            wait: None,
            held: None,
            note: None,
            items: vec![],
            tall: 0.,
            scroll: 0.,
            dragged: false,
            undo: vec![],
        };
        open.arrange();
        open
    }
    fn refresh(&mut self, host: &dyn ClientHost) {
        (self.book, self.names) = read_keys(host);
        self.read = Instant::now();
        if let Some((owner, id)) = &self.wait
            && self.book.find(owner, id).is_none()
        {
            self.wait = None
        }
        self.arrange()
    }
    fn resize(&mut self, size: [f32; 2]) {
        self.size = size;
        self.places = Places::new(size);
        self.arrange()
    }
    fn name<'a>(&'a self, key: &'a str) -> &'a str {
        self.names.get(key).map_or(key, |n| n)
    }
    /// A key with everything that is held with it.
    fn chord(&self, key: &str, modifiers: u32, debug: bool) -> String {
        let mut text = String::new();
        if debug && let Some(i) = self.book.find("", "key.debug.modifier") {
            text = format!("{} + ", self.name(&self.book.binds[i].raw.key))
        }
        for (bit, name, _) in binds::MODIFIERS {
            if modifiers & bit != 0 {
                text += name;
                text += " + "
            }
        }
        text + self.name(key)
    }
    fn waiting(&self) -> Option<usize> {
        let (owner, id) = self.wait.as_ref()?;
        self.book.find(owner, id)
    }

    /// Lays the list out again after anything in it has changed.
    fn arrange(&mut self) {
        let [_, _, width, height] = self.places.list;
        let columns = self.places.columns;
        let listed = match &self.key {
            Some(key) if !self.adding => self.book.on(key).collect(),
            _ => self.book.list(self.filter, &self.query),
        };
        let wide = ((width - 8. + 4.) / columns as f32).floor();
        let mut items = vec![];
        let (mut y, mut column, mut section) = (0., 0, None);
        for i in listed {
            let own = self.book.binds[i].section;
            // The few actions of one key need no heads above them.
            let alone = self.key.is_some() && !self.adding;
            if !alone && section != Some(own) {
                if column > 0 {
                    y += ROW;
                    column = 0
                }
                section = Some(own);
                items.push(Item {
                    rect: [0., y, width - 8., HEAD],
                    kind: Kind::Head(self.book.sections[own].clone()),
                });
                y += HEAD
            }
            items.push(Item {
                rect: [column as f32 * wide, y, wide - 4., ROW],
                kind: Kind::Row(i),
            });
            column += 1;
            if column == columns {
                column = 0;
                y += ROW
            }
        }
        if column > 0 {
            y += ROW
        }
        if self.key.is_some() && !self.adding {
            items.push(Item {
                rect: [0., y + 2., 110., ROW],
                kind: Kind::Add,
            });
            y += ROW + 2.
        }
        self.items = items;
        self.tall = y;
        self.scroll = self.scroll.clamp(0., (y - height).max(0.));
    }
    fn place(&self, item: &Item) -> [f32; 4] {
        let [left, top, _, _] = self.places.list;
        let [x, y, w, h] = item.rect;
        [left + x, top + y - self.scroll.round(), w, h]
    }
    fn bar(&self) -> Option<[f32; 4]> {
        let [x, y, w, h] = self.places.list;
        (self.tall > h).then_some([x + w - 6., y, 6., h])
    }
    fn tab_text(&self, i: usize) -> String {
        let word = self.words.get(["all", "clashes", "changed", "unbound"][i]);
        match FILTERS[i] {
            Filter::All => word.to_owned(),
            filter => format!("{word} {}", self.book.count(filter)),
        }
    }
    /// Gives every tab the room its text needs.
    fn measure(&mut self, draw: &dyn DrawContext) {
        let [mut x, y, w, h] = self.places.tabs;
        let wide = [0, 1, 2, 3].map(|i| draw.text_width(&self.tab_text(i)));
        let spare = ((w - wide.iter().sum::<f32>()) / 4. - 2.).clamp(-12., 18.);
        self.tabs = wide.map(|wide| {
            let tab = [x, y, (wide + spare).floor(), h];
            x += tab[2] + 2.;
            tab
        })
    }
    /// The button at the end of the message about two actions on one key.
    fn fix(&self) -> [f32; 4] {
        let [x, y, w, h] = self.places.tabs;
        let end = x + w + 6. + self.places.search[2];
        [end - 70., y, 70., h]
    }
    fn message(&self) -> bool {
        self.wait.is_some() || self.adding || self.note.is_some()
    }
    /// The reset button of a changed row.
    fn reset([x, y, w, _]: [f32; 4]) -> [f32; 4] {
        [x + w - 16., y + 1., 16., 16.]
    }
    fn spot(&self, at: [f32; 2]) -> Option<Spot> {
        let p = &self.places;
        if let Some(i) = p.hit(at) {
            return Some(Spot::Cap(i));
        }
        for (rect, spot) in [
            (p.undo, Spot::Undo),
            (p.reset, Spot::Defaults),
            (p.done, Spot::Done),
            (p.stock, Spot::Stock),
        ] {
            if inside(rect, at) {
                return Some(spot);
            }
        }
        if self.note.as_ref().is_some_and(|n| n.fix.is_some()) && inside(self.fix(), at) {
            return Some(Spot::Fix);
        }
        // A list of actions for a picked key can be searched as well.
        if self.wait.is_none() && self.note.is_none() && inside(p.search, at) {
            return Some(Spot::Search);
        }
        if !self.message()
            && let Some(i) = (0..FILTERS.len()).find(|&i| inside(self.tabs[i], at))
        {
            return Some(Spot::Tab(FILTERS[i]));
        }
        if self.bar().is_some_and(|bar| inside(bar, at)) {
            return Some(Spot::Bar);
        }
        if !inside(p.list, at) {
            return None;
        }
        let item = self.items.iter().find(|i| inside(self.place(i), at))?;
        match item.kind {
            Kind::Head(_) => None,
            Kind::Add => Some(Spot::Add),
            Kind::Row(i)
                if self.book.binds[i].changed()
                    && !self.adding
                    && inside(Self::reset(self.place(item)), at) =>
            {
                Some(Spot::Reset(i))
            }
            Kind::Row(i) => Some(Spot::Row(i)),
        }
    }

    fn look(&mut self, key: Option<String>) {
        self.adding = key
            .as_ref()
            .is_some_and(|k| self.book.on(k).next().is_none());
        self.key = key;
        self.query.clear();
        self.filter = Filter::All;
        self.typing = false;
        self.scroll = 0.;
        self.arrange()
    }
    fn show(&mut self, filter: Filter) {
        self.key = None;
        self.adding = false;
        self.filter = filter;
        self.scroll = 0.;
        self.arrange()
    }
    /// The next or the previous tab.
    fn turn(&mut self, forward: bool) {
        if self.message() {
            return;
        }
        let now = FILTERS.iter().position(|f| *f == self.filter).unwrap_or(0);
        let step = if forward { 1 } else { FILTERS.len() - 1 };
        self.show(FILTERS[(now + step) % FILTERS.len()])
    }
    fn pick(&mut self, i: usize) {
        let raw = &self.book.binds[i].raw;
        self.wait = Some((raw.owner.clone(), raw.id.clone()));
        self.held = None;
        self.typing = false
    }
    /// Gives the waiting action its key.
    fn give(&mut self, key: &str, modifiers: u32) -> Option<Todo> {
        let i = self.waiting()?;
        self.wait = None;
        self.held = None;
        if self.key.is_some() && key != NONE {
            self.key = Some(key.to_owned())
        }
        let step = self.book.bind(i, key, modifiers);
        (!step.is_empty()).then_some(Todo::Change(step))
    }
    /// A left click. `None` leaves it to the game's own page.
    fn click(&mut self, modifiers: u32) -> Option<Clicked> {
        let spot = self.spot(self.mouse);
        if spot == Some(Spot::Done) {
            return None;
        }
        if let (true, Some(Spot::Cap(i))) = (self.wait.is_some(), spot) {
            return Some(Clicked::from(self.give(&CAPS[i].key, modifiers)));
        }
        self.wait = None;
        self.held = None;
        self.typing = spot == Some(Spot::Search);
        let note = self.note.take();
        let todo = match spot {
            None => return Some(Clicked::Nothing),
            Some(Spot::Bar) => {
                self.dragged = true;
                self.slide();
                return Some(Clicked::Nothing);
            }
            Some(Spot::Search) => {
                if !self.adding {
                    self.key = None;
                    self.arrange()
                }
                None
            }
            Some(Spot::Cap(i)) => {
                let key = &CAPS[i].key;
                self.look((self.key.as_ref() != Some(key)).then(|| key.clone()));
                None
            }
            Some(Spot::Tab(filter)) => {
                self.show(filter);
                None
            }
            Some(Spot::Row(i)) => match self.key.clone().filter(|_| self.adding) {
                Some(key) => {
                    self.query.clear();
                    self.adding = false;
                    self.scroll = 0.;
                    self.arrange();
                    let step = self.book.bind(i, &key, modifiers);
                    (!step.is_empty()).then_some(Todo::Change(step))
                }
                None => {
                    self.pick(i);
                    None
                }
            },
            Some(Spot::Add) => {
                self.adding = true;
                self.scroll = 0.;
                self.arrange();
                None
            }
            Some(Spot::Reset(i)) => Some(Todo::Change(self.book.reset([i].into_iter()))),
            Some(Spot::Defaults) => {
                let step = self.book.reset(0..self.book.binds.len());
                if step.is_empty() {
                    return Some(Clicked::Nothing);
                }
                Some(Todo::Change(step))
            }
            Some(Spot::Undo) if self.undo.is_empty() => return Some(Clicked::Nothing),
            Some(Spot::Undo) => Some(Todo::Undo),
            Some(Spot::Fix) => note.and_then(|n| n.fix).map(|(_, step)| Todo::Settle(step)),
            Some(Spot::Stock) => return Some(Clicked::Stock),
            Some(Spot::Done) => None,
        };
        Some(Clicked::from(todo))
    }
    /// The scroll bar follows the pointer.
    fn slide(&mut self) {
        let [_, y, _, h] = self.places.list;
        let most = (self.tall - h).max(0.);
        let grip = self.grip();
        self.scroll = ((self.mouse[1] - y - grip * 0.5) / (h - grip).max(1.) * most).clamp(0., most)
    }
    fn grip(&self) -> f32 {
        let h = self.places.list[3];
        (h * h / self.tall.max(h)).clamp(12., h).round()
    }
    fn wheel(&mut self, lines: f32) {
        let most = (self.tall - self.places.list[3]).max(0.);
        self.scroll = (self.scroll - lines * ROW).clamp(0., most)
    }
    /// One step back: out of a choice, a search, a key. False when there is nothing to leave.
    fn leave(&mut self) -> bool {
        if self.wait.take().is_some() || self.note.take().is_some() {
            self.held = None;
            return true;
        }
        if self.typing || !self.query.is_empty() || self.key.is_some() {
            self.look(None);
            return true;
        }
        false
    }
}
enum Clicked {
    Nothing,
    Took,
    Stock,
    Do(Todo),
}
impl From<Option<Todo>> for Clicked {
    fn from(todo: Option<Todo>) -> Self {
        todo.map_or(Self::Took, Self::Do)
    }
}
/// Shift, Control and Alt, whichever side they are on.
fn modifier(key: &str) -> u32 {
    let side = key
        .strip_prefix("key.keyboard.left.")
        .or_else(|| key.strip_prefix("key.keyboard.right."));
    binds::MODIFIERS
        .iter()
        .find(|m| side == Some(m.2))
        .map_or(0, |m| m.0)
}

/// Input hooks only read the game. Everything they asked for happens here.
pub fn frame(host: &mut dyn ClientHost) {
    if host.consume_click(ID, "keys") {
        host.mod_screen_open(ID);
    }
    let todo = std::mem::take(&mut state().todo);
    for todo in todo {
        let mut settle = false;
        let mut undone = false;
        let step = match todo {
            Todo::Close => {
                host.mod_screen_close(ID);
                continue;
            }
            Todo::Change(step) => step,
            Todo::Settle(step) => {
                settle = true;
                step
            }
            Todo::Undo => {
                undone = true;
                let last = state().open.as_mut().and_then(|o| o.undo.pop());
                binds::back(&last.unwrap_or_default())
            }
        };
        // The game may call other hooks while it saves the keys.
        let done: Step = step
            .into_iter()
            .filter(|e| host.set_keybind(&e.owner, &e.id, &e.to.0, e.to.1))
            .collect();
        let mut state = state();
        let Some(open) = state.open.as_mut().filter(|_| !done.is_empty()) else {
            continue;
        };
        open.refresh(host);
        open.note = None;
        if undone {
            continue;
        }
        if let [edit] = &done[..]
            && !settle
            && let Some((fix, more)) = open.book.fix(edit)
        {
            let others: Vec<_> = more
                .iter()
                .filter_map(|e| open.book.find(&e.owner, &e.id))
                .map(|i| &*open.book.binds[i].raw.label)
                .collect();
            let key = open.chord(&edit.to.0, edit.to.1, false);
            open.note = Some(Note {
                text: open.words.with("also", &[&key, &others.join(", ")]),
                fix: Some((fix, more)),
            })
        }
        match open.undo.last_mut().filter(|_| settle) {
            Some(last) => last.extend(done),
            None => open.undo.push(done),
        }
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPreEvent<'_>) -> Flow {
    if !page(host, event.screen.id) {
        return Flow::Continue;
    }
    let mut state = state();
    if state.stock && event.screen.id != "mod" {
        return Flow::Continue;
    }
    let size = event.draw.size();
    let open = state.open.get_or_insert_with(|| Open::new(host, size));
    if open.size != size {
        open.resize(size)
    }
    // Keys can change elsewhere, for example with the settings of a mod.
    if open.read.elapsed() > Duration::from_millis(1000) {
        open.refresh(host)
    }
    open.mouse = event.screen.mouse;
    open.measure(event.draw);
    event.draw.blur_behind();
    let world = host.local_player().is_some();
    event
        .draw
        .draw_menu_background([0., 0., size[0], size[1]], world);
    let pixel = host.gui_scale().unwrap_or(1).max(1) as f32;
    paint::page(event.draw, open, pixel, host.millis());
    Flow::Cancel
}

pub fn press(host: &dyn ClientHost, event: &ScreenMouseButtonPressedPreEvent<'_>) -> Option<Flow> {
    let mut state = state();
    let own = event.screen.id == "mod";
    let open = state.shown(host, event.screen)?;
    open.mouse = event.screen.mouse;
    if event.button != 0 {
        // Every other button of the mouse is a key like any other.
        let key = match event.button {
            1 => "key.mouse.right".to_owned(),
            2 => "key.mouse.middle".to_owned(),
            n => format!("key.mouse.{}", n + 1),
        };
        let clicked = Clicked::from(open.give(&key, event.modifiers));
        finish(host, state, clicked, false);
        return Some(Flow::Cancel);
    }
    tap(host, state, own, event.modifiers)
}
/// A left click where the pointer is.
fn tap(
    host: &dyn ClientHost,
    mut state: MutexGuard<'_, State>,
    own: bool,
    modifiers: u32,
) -> Option<Flow> {
    match state.open.as_mut()?.click(modifiers) {
        Some(clicked) => finish(host, state, clicked, true),
        None if own => {
            state.todo.push(Todo::Close);
            drop(state);
            crate::media::sound(host, false)
        }
        // The game's own button is below this one, closes the page and plays its sound.
        None => return Some(Flow::Continue),
    }
    Some(Flow::Cancel)
}
fn finish(host: &dyn ClientHost, mut state: MutexGuard<'_, State>, clicked: Clicked, loud: bool) {
    let mut sound = loud;
    match clicked {
        Clicked::Nothing => sound = false,
        Clicked::Took => {}
        Clicked::Stock => {
            // Only the game's page has a list of its own.
            if host.options_page().is_some() {
                state.stock = true
            } else {
                state.todo.push(Todo::Close)
            }
        }
        Clicked::Do(todo) => {
            state.todo.push(todo);
            sound = true
        }
    }
    drop(state);
    if sound {
        crate::media::sound(host, false)
    }
}
pub fn release(host: &dyn ClientHost, screen: &ScreenView<'_>) -> Option<Flow> {
    let mut state = state();
    let open = state.shown(host, screen)?;
    open.dragged = false;
    Some(Flow::Continue)
}
pub fn drag(host: &dyn ClientHost, screen: &ScreenView<'_>) -> Option<Flow> {
    let mut state = state();
    let open = state.shown(host, screen)?;
    open.mouse = screen.mouse;
    if open.dragged {
        open.slide()
    }
    Some(Flow::Cancel)
}
pub fn scroll(host: &dyn ClientHost, screen: &ScreenView<'_>, lines: f64) -> Option<Flow> {
    let mut state = state();
    state.shown(host, screen)?.wheel(lines as f32);
    Some(Flow::Cancel)
}

pub fn key(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> Option<Flow> {
    let mut state = state();
    let own = event.screen.id == "mod";
    let open = state.shown(host, event.screen)?;
    let (key, modifiers) = (event.key, event.modifiers);
    if let Some(i) = open.waiting() {
        if event.repeat {
            return Some(Flow::Cancel);
        }
        // A mod's action may want Shift, Control or Alt together with another key.
        if modifier(key) != 0 && !open.book.binds[i].raw.owner.is_empty() {
            open.held = Some(key.to_owned());
            return Some(Flow::Cancel);
        }
        let key = if key == "key.keyboard.escape" {
            NONE
        } else {
            key
        };
        let clicked = Clicked::from(open.give(key, modifiers));
        finish(host, state, clicked, false);
        return Some(Flow::Cancel);
    }
    open.held = None;
    if modifier(key) != 0 {
        // Ctrl+Z must not lead to the actions of Ctrl on its way.
        if !open.typing && !event.repeat {
            open.held = Some(key.to_owned())
        }
        return Some(Flow::Cancel);
    }
    let command = modifiers & 2 != 0;
    match key {
        "key.keyboard.escape" => {
            return Some(if open.leave() {
                Flow::Cancel
            } else {
                Flow::Continue
            });
        }
        "key.keyboard.z" if command => {
            if !open.undo.is_empty() {
                finish(host, state, Clicked::Do(Todo::Undo), true)
            }
        }
        "key.keyboard.f" if command => {
            if !open.adding {
                open.look(None)
            }
            open.note = None;
            open.typing = true
        }
        "key.keyboard.backspace" if open.typing => {
            if command {
                open.query.clear()
            } else {
                open.query.pop();
            }
            open.scroll = 0.;
            open.arrange()
        }
        "key.keyboard.enter" | "key.keyboard.keypad.enter" if open.typing => open.typing = false,
        // The game moves between the buttons with these.
        "key.keyboard.tab"
        | "key.keyboard.enter"
        | "key.keyboard.keypad.enter"
        | "key.keyboard.up"
        | "key.keyboard.down"
        | "key.keyboard.left"
        | "key.keyboard.right" => return Some(Flow::Continue),
        "key.keyboard.space" if !open.typing => return Some(Flow::Continue),
        _ if open.typing || event.repeat => {}
        _ if own
            && host
                .mod_key(ID, "keys")
                .is_some_and(|(k, m)| k == key && m.bits == modifiers) =>
        {
            state.todo.push(Todo::Close)
        }
        _ if !own && is(host, "original", event) => finish(host, state, Clicked::Stock, true),
        // Any other key shows what it does.
        _ if CAPS.iter().any(|c| c.key == key) => {
            open.note = None;
            open.look(Some(key.to_owned()))
        }
        _ => {}
    }
    Some(Flow::Cancel)
}
pub fn lifted(host: &dyn ClientHost, event: &ScreenKeyReleasedPreEvent<'_>) -> Flow {
    let mut state = state();
    let Some(open) = state.shown(host, event.screen) else {
        return Flow::Continue;
    };
    if open.held.as_deref() != Some(event.key) {
        return Flow::Continue;
    }
    if open.wait.is_some() {
        let others = event.modifiers & !modifier(event.key);
        let clicked = Clicked::from(open.give(event.key, others));
        finish(host, state, clicked, false)
    } else {
        open.held = None;
        open.note = None;
        open.look(Some(event.key.to_owned()))
    }
    Flow::Continue
}
pub fn typed(host: &dyn ClientHost, event: &ScreenCharTypedPreEvent<'_>) -> Flow {
    let mut state = state();
    let Some(open) = state.shown(host, event.screen) else {
        return Flow::Continue;
    };
    if open.typing && event.modifiers & 2 == 0 && open.query.chars().count() < 40 {
        open.query.push(event.c);
        open.scroll = 0.;
        open.arrange()
    }
    // The game's own search box must not hear it as well.
    Flow::Cancel
}
pub fn action(
    host: &dyn ClientHost,
    screen: &ScreenView<'_>,
    input: &ScreenActionInput,
) -> Option<Flow> {
    let mut state = state();
    let open = state.shown(host, screen)?;
    Some(match input.action {
        ScreenAction::Back if open.leave() => Flow::Cancel,
        ScreenAction::Scroll { y, .. } => {
            open.wheel(y);
            Flow::Cancel
        }
        ScreenAction::Page { forward } => {
            open.turn(forward);
            Flow::Cancel
        }
        // The game would click what lies below on its own page, and no mouse hook would hear it.
        ScreenAction::Activate => {
            open.mouse = match input.focused {
                Some([x, y, w, h]) => [x + w * 0.5, y + h * 0.5],
                None => screen.mouse,
            };
            return tap(host, state, screen.id == "mod", 0);
        }
        _ => Flow::Continue,
    })
}

/// The way back from the game's own list. No key does this: the list may be waiting for one.
pub fn widgets(host: &dyn ClientHost, event: &mut ScreenWidgetsEvent<'_>) {
    if event.screen.id == "options" && state().stock && page(host, event.screen.id) {
        // Next to the game's search box. The row of buttons below has no room in a small window.
        let [_, _, w, _] = event.screen.rect;
        let x = w * 0.5 + 104.;
        let rect = [x, 15., (w - x - 4.).min(70.), 20.];
        let text = host
            .translate(&key_of("board"))
            .unwrap_or("Keyboard".into());
        event
            .widgets
            .push(ScreenWidget::button(BUTTON, Text::literal(text), rect));
    }
}
pub fn click(host: &dyn ClientHost, event: &ScreenWidgetClickEvent<'_>) -> Option<bool> {
    (event.id == BUTTON).then(|| {
        state().stock = false;
        crate::media::sound(host, false);
        true
    })
}
pub fn closing(screen: &str) {
    if matches!(screen, "options" | "mod") {
        state().open = None
    }
}
