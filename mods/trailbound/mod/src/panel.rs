//! Shared crystal screen. Each edit is checked against the server-side held item.
pub mod rename;
mod signs;
use crate::{Deed, MOD_ID, crystal, lock, ours, queue};
use crate::{
    crystal::{Book, SignChange, Waypoint},
    meeting::{self, Action, decide},
};
use mod_api::*;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, PayloadCodec)]
pub struct Id(i64, i64);
impl Id {
    fn new(id: u128) -> Self {
        Self((id >> 64) as i64, id as i64)
    }
    fn uuid(self) -> u128 {
        ((self.0 as u128) << 64) | self.1 as u64 as u128
    }
}
#[derive(PayloadCodec)]
pub struct Row {
    player: Id,
    name: String,
    seconds: Option<u8>,
}
impl Row {
    pub fn new(id: u128, name: String, seconds: Option<u8>) -> Self {
        Self {
            player: Id::new(id),
            name,
            seconds,
        }
    }
}
#[derive(PayloadCodec)]
struct List {
    book: Option<Book>,
    open: Option<u8>,
    rows: Vec<Row>,
}
#[derive(PayloadCodec)]
struct Targets {
    slot: u8,
    selected: Option<Id>,
    rows: Vec<Row>,
}
impl Targets {
    // Look up the UUID again in the freshly authorized list. Its order may
    // have changed while the visitor had the screen open.
    fn choice(&self, id: Id) -> Option<&Row> {
        self.rows.iter().find(|row| row.player == id)
    }
}
#[derive(Clone, PayloadCodec)]
pub enum Decision {
    Sign {
        slot: u8,
        sign: Waypoint,
        change: SignChange,
    },
    Visit {
        action: Action,
        player: Id,
    },
    Targets {
        slot: u8,
        pick: Option<Id>,
    },
}
static TARGETS: OnceLock<ToClient<Targets>> = OnceLock::new();
static DOWN: OnceLock<ToClient<List>> = OnceLock::new();
static UP: OnceLock<ToServer<Decision>> = OnceLock::new();
static INBOX: Mutex<Option<List>> = Mutex::new(None);
static PANEL: Mutex<Option<Panel>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let _ = DOWN.set(view.play_to_client_typed::<List>(
        PayloadId("trailbound:visitors".into()),
        |mut list, _| {
            let mut inbox = lock(&INBOX);
            if let Some(prev) = inbox.as_ref()
                && list.open.is_none()
            {
                if prev.book.is_some() != list.book.is_some() {
                    return Ok(());
                }
                list.open = prev.open;
            }
            *inbox = Some(list);
            Ok(())
        },
    ));
    let _ = TARGETS.set(view.play_to_client_typed::<Targets>(
        PayloadId("trailbound:destinations".into()),
        |targets, _| {
            if let Some(panel) = lock(&PANEL).as_mut()
                && panel.book.is_none()
                && panel.slot == targets.slot
            {
                panel.targets = Some(targets);
                if panel.tab == Tab::Destinations {
                    panel.buttons.clear();
                }
            }
            Ok(())
        },
    ));
    let _ = UP.set(view.play_to_server_typed::<Decision>(
        PayloadId("trailbound:visit_decision".into()),
        |decision, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            queue(player.uuid(), Deed::CrystalChoice(decision));
            Ok(())
        },
    ));
}

pub fn apply(h: &mut dyn ServerHost, p: PlayerRef, decision: Decision) {
    match decision {
        Decision::Sign { slot, sign, change } => change_sign(h, p, slot, sign, change),
        Decision::Visit { action, player } => decide(h, p, action, player.uuid()),
        Decision::Targets { slot, pick } => destinations(h, p, slot, pick),
    }
}

// Read the authoritative hand and permissions again on every selection.
// A destination changes only this stack. Payment and travel still require use.
const OFFHAND: u8 = 40;
fn held(h: &dyn Host, p: PlayerRef, slot: u8, item: &str) -> Option<(Hand, ItemStack)> {
    let hand = match slot {
        OFFHAND => Hand::Off,
        0..=8 if p.selected_slot(h)? == usize::from(slot) => Hand::Main,
        _ => return None,
    };
    let stack = LivingRef::new(p.entity()).hand_item(h, hand)?;
    (ours(h, &stack)? == item).then_some((hand, stack))
}

fn destinations(h: &mut dyn ServerHost, p: PlayerRef, slot: u8, pick: Option<Id>) {
    let Some(down) = TARGETS.get() else { return };
    let mut list = Targets {
        slot,
        selected: None,
        rows: vec![],
    };
    if let Some((hand, mut stack)) = held(h, p, slot, meeting::ITEM) {
        list.selected = crystal::custom(&stack).and_then(meeting::read).map(Id::new);
        let players = p
            .entity()
            .level(h)
            .and_then(|l| l.online_players(h))
            .unwrap_or_default();
        for other in players {
            let id = other.uuid();
            if id != p.uuid()
                && meeting::partner(h, p, id).is_ok()
                && let Some(name) = other.name(h)
            {
                list.rows.push(Row {
                    player: Id::new(id),
                    name,
                    seconds: None,
                });
            }
        }
        list.rows.sort_by(|a, b| a.name.cmp(&b.name));
        if let Some(id) = pick
            && let Some(target) = list.choice(id)
            && meeting::write_target(h, &mut stack, id.uuid(), &target.name).is_ok()
            && LivingRef::new(p.entity()).set_hand_item(h, hand, Some(stack)) == Ok(true)
        {
            crystal::cancel(h, p.uuid());
            list.selected = Some(id);
        }
    }
    let _ = down.send(h, p, &list);
}

fn slot(h: &dyn Host, p: PlayerRef, hand: Hand) -> Option<u8> {
    if hand == Hand::Off {
        Some(OFFHAND)
    } else {
        p.selected_slot(h)?.try_into().ok()
    }
}
pub fn send(h: &mut dyn ServerHost, p: PlayerRef, opening: Option<Hand>) {
    if let Some(down) = DOWN.get()
        && let Some(rows) = meeting::visitors(h, p)
    {
        let open = opening.and_then(|hand| slot(h, p, hand));
        let _ = down.send(
            h,
            p,
            &List {
                open,
                rows,
                book: None,
            },
        );
    }
}
pub fn show_book(h: &mut dyn ServerHost, p: PlayerRef, hand: Hand, book: Book) {
    if let Some(slot) = slot(h, p, hand) {
        send_book(h, p, Some(slot), book)
    }
}
fn send_book(h: &mut dyn ServerHost, p: PlayerRef, open: Option<u8>, book: Book) {
    if let Some(down) = DOWN.get() {
        let _ = down.send(
            h,
            p,
            &List {
                open,
                rows: vec![],
                book: Some(book),
            },
        );
    }
}
fn change_sign(h: &mut dyn ServerHost, p: PlayerRef, slot: u8, sign: Waypoint, change: SignChange) {
    let Some((hand, mut stack)) = held(h, p, slot, crystal::CRYSTAL) else {
        return;
    };
    let mut book = Book::read(h, &stack);
    if book.change(&sign, change) {
        if book.write(h, &mut stack).is_none()
            || LivingRef::new(p.entity()).set_hand_item(h, hand, Some(stack)) != Ok(true)
        {
            crate::say(h, p, "unavailable", vec![]);
            return;
        }
        crystal::cancel(h, p.uuid());
    }
    send_book(h, p, None, book);
}

type Point = [f32; 2];
type Rect = [f32; 4];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Visitors,
    Destinations,
}
#[derive(Clone)]
enum Click {
    Rename(usize),
    Icon(usize),
    Confirm(Option<usize>),
    Tab(Tab),
    Close,
    Prev,
    Next,
    Decide(Decision),
}
struct Panel {
    rename: Option<rename::Rename>,
    book: Option<Book>,
    confirm: Option<usize>,
    slot: u8,
    tab: Tab,
    targets: Option<Targets>,
    last_check: Option<Instant>,
    rows: Vec<Row>,
    received: Instant,
    page: usize,
    pages: usize,
    buttons: Vec<(Rect, Click)>,
    pending: Option<Click>,
}
impl Panel {
    fn new(slot: u8, rows: Vec<Row>, book: Option<Book>) -> Self {
        Self {
            slot,
            book,
            confirm: None,
            rename: None,
            tab: Tab::Visitors,
            targets: None,
            last_check: None,
            rows,
            received: Instant::now(),
            page: 0,
            pages: 1,
            buttons: Vec::new(),
            pending: None,
        }
    }
    fn click(&mut self, click: Click) {
        self.confirm = None;
        match click {
            Click::Confirm(index) => self.confirm = index,
            Click::Tab(tab) => {
                self.tab = tab;
                self.page = 0;
                self.last_check = None;
            }
            Click::Prev => self.page = self.page.saturating_sub(1),
            Click::Next => self.page = (self.page + 1).min(self.pages - 1),
            _ => self.pending = Some(click),
        }
        self.buttons.clear();
    }
    fn next_action(&mut self) -> Option<Click> {
        if let Some(click) = self.pending.take() {
            return Some(click);
        }
        if self.tab == Tab::Destinations
            && self
                .last_check
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(2))
        {
            self.last_check = Some(Instant::now());
            return Some(Click::Decide(Decision::Targets {
                slot: self.slot,
                pick: None,
            }));
        }
        None
    }
}

pub fn closed() {
    lock(&PANEL).take();
    lock(&INBOX).take();
}
pub fn tick(h: &mut dyn ClientHost) {
    let update = lock(&INBOX).take();
    if let Some(list) = update {
        let open = lock(&PANEL).is_some();
        if !open
            && let Some(slot) = list.open
            && h.current_screen().is_none()
            && h.mod_screen_open(MOD_ID)
        {
            *lock(&PANEL) = Some(Panel::new(slot, list.rows, list.book));
        } else if let Some(panel) = lock(&PANEL).as_mut()
            && panel.book.is_some() == list.book.is_some()
        {
            panel.book = list.book;
            panel.confirm = None;
            panel.rows = list.rows;
            panel.received = Instant::now();
            panel.buttons.clear();
        }
    }
    let click = lock(&PANEL).as_mut().and_then(Panel::next_action);
    match click {
        Some(Click::Rename(index) | Click::Icon(index)) => {
            if let Some(panel) = lock(&PANEL).as_mut() {
                panel.begin_rename(h, index);
            }
        }
        Some(Click::Close) => h.mod_screen_close(MOD_ID),
        Some(Click::Decide(choice)) => {
            if let Some(up) = UP.get() {
                let _ = up.send(h, &choice);
            }
        }
        _ => {}
    }
}

fn inside([x, y, w, h]: Rect, [u, v]: Point) -> bool {
    x <= u && u < x + w && y <= v && v < y + h
}
pub fn press(h: &dyn ClientHost, mouse: Point, button: i32, modifiers: u32) -> bool {
    let mut state = lock(&PANEL);
    let Some(panel) = state.as_mut() else {
        return false;
    };
    if panel.input(h, |w| w.mouse_pressed(h, mouse, button, modifiers)) {
        return true;
    }
    if button == 0
        && let Some((_, click)) = panel.buttons.iter().find(|(r, _)| inside(*r, mouse))
    {
        panel.click(click.clone());
    }
    true
}
pub fn key(h: &dyn ClientHost, key: &str, modifiers: u32) -> bool {
    let mut state = lock(&PANEL);
    let Some(panel) = state.as_mut() else {
        return false;
    };
    if panel.rename.is_some() {
        if key == "key.keyboard.escape" {
            panel.rename = None;
        } else {
            panel.input(h, |w| w.key_pressed(h, key, modifiers));
        }
        return true;
    }
    panel.click(match key {
        "key.keyboard.escape" if panel.confirm.is_some() => Click::Confirm(None),
        "key.keyboard.tab" if panel.book.is_none() => Click::Tab(if panel.tab == Tab::Visitors {
            Tab::Destinations
        } else {
            Tab::Visitors
        }),
        "key.keyboard.left" | "key.keyboard.page.up" => Click::Prev,
        "key.keyboard.right" | "key.keyboard.page.down" => Click::Next,
        "key.keyboard.enter" | "key.keyboard.keypad.enter" => Click::Close,
        _ => return false,
    });
    true
}
pub fn scroll(amount: f64) -> bool {
    let mut state = lock(&PANEL);
    let Some(panel) = state.as_mut() else {
        return false;
    };
    if panel.rename.is_none() && amount != 0. {
        panel.click(if amount > 0. {
            Click::Prev
        } else {
            Click::Next
        });
    }
    true
}

const WIDTH: f32 = 268.;
const ROW: f32 = 32.;
const TOP: f32 = 58.;
struct Layout {
    x: f32,
    y: f32,
    height: f32,
    count: usize,
    pages: usize,
}
impl Layout {
    fn new([sw, sh]: Point, len: usize, header: f32) -> Self {
        let capacity = ((sh - header - 54.) / ROW).floor().clamp(1., 5.) as usize;
        let count = len.max(2).min(capacity);
        let height = header + 38. + count as f32 * ROW;
        Self {
            x: ((sw - WIDTH) / 2.).floor(),
            y: ((sh - height) / 2.).floor(),
            height,
            count,
            pages: len.div_ceil(count).max(1),
        }
    }
}

pub fn frame(d: &mut dyn DrawContext, [x, y, w, h]: Rect) {
    d.fill([x + 2., y, w - 4., h], 0xff101010);
    d.fill([x, y + 2., w, h - 4.], 0xff101010);
    d.fill([x + 1., y + 2., w - 2., h - 4.], 0xff555555);
    d.fill([x + 2., y + 1., w - 4., h - 2.], 0xff555555);
    d.fill([x + 1., y + 2., w - 5., h - 5.], 0xffffffff);
    d.fill([x + 2., y + 1., w - 5., h - 5.], 0xffffffff);
    d.fill([x + 3., y + 3., w - 6., h - 6.], 0xffc6c6c6);
}

pub fn label(h: &dyn ClientHost, key: &str) -> String {
    h.translate(&format!("gui.trailbound.{key}"))
        .unwrap_or_else(|| key.to_string())
}
fn centered(d: &mut dyn DrawContext, text: &str, x: f32, y: f32, color: u32) {
    d.text(
        text,
        [(x - d.text_width(text) / 2.).floor(), y],
        color,
        true,
    );
}

pub fn fit(d: &dyn DrawContext, text: &str, width: f32) -> String {
    let mut name = text.to_owned();
    if d.text_width(&name) > width {
        while !name.is_empty() && d.text_width(&name) + d.text_width("…") > width {
            name.pop();
        }
        name.push('…');
    }
    name
}

pub fn draw(h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: Point) -> bool {
    let mut state = lock(&PANEL);
    let Some(p) = state.as_mut() else {
        return false;
    };
    if let Some(form) = &mut p.rename {
        form.draw(h, d, mouse);
        return true;
    }
    let elapsed = p.received.elapsed().as_secs();
    p.rows
        .retain(|row| row.seconds.is_none_or(|s| u64::from(s) > elapsed));
    let destinations = p.tab == Tab::Destinations;
    let (rows, selected) = if destinations {
        p.targets.as_ref().map_or((&[][..], None), |list| {
            (list.rows.as_slice(), list.selected)
        })
    } else {
        (p.rows.as_slice(), None)
    };
    let (len, header, icon, title, hint) = if let Some(book) = &p.book {
        (
            book.signs.len(),
            34.,
            "trailbound:return_crystal",
            "return_title",
            "return_hint",
        )
    } else {
        (
            rows.len(),
            TOP,
            "trailbound:meeting_crystal",
            "visits",
            if destinations {
                "targets_hint"
            } else {
                "visits_hint"
            },
        )
    };
    let [sw, sh] = d.size();
    let Layout {
        x,
        y,
        height,
        count,
        pages,
    } = Layout::new([sw, sh], len, header);
    p.pages = pages;
    p.page = p.page.min(pages - 1);
    let bottom = y + height;
    d.blur_behind();
    d.fill([0., 0., sw, sh], 0x8308060b);
    frame(d, [x, y, WIDTH, height]);
    if let Ok(id) = Identifier::parse(icon)
        && let Some(key) = h.item_key(&id)
    {
        d.item(key, [x + 9., y + 8.], 20.);
    }
    d.text(&label(h, title), [x + 35., y + 8.], 0xff303030, false);
    d.text(&label(h, hint), [x + 35., y + 19.], 0xff545454, false);
    let top = y + header;
    let mid = x + WIDTH / 2.;
    d.fill(
        [x + 7., top - 1., WIDTH - 14., ROW * count as f32 + 2.],
        0xffffffff,
    );
    d.fill(
        [x + 7., top - 1., WIDTH - 15., ROW * count as f32 + 1.],
        0xff373737,
    );
    d.fill([x + 8., top, WIDTH - 16., ROW * count as f32], 0xff252425);
    if len == 0 {
        let center = top + ROW * count as f32 / 2.;
        let (title, hint) = if p.book.is_some() {
            ("return_empty", "return_save")
        } else if destinations {
            ("targets_empty", "targets_wait")
        } else {
            ("visits_empty", "visits_wait")
        };
        if destinations && p.targets.is_none() {
            centered(d, "…", mid, center - 4., 0xffeeeeee);
        } else {
            centered(d, &label(h, title), mid, center - 10., 0xffeeeeee);
            centered(d, &label(h, hint), mid, center + 3., 0xffaaaaaa);
        }
    }
    p.buttons.clear();
    let mut button = |d: &mut dyn DrawContext, r: Rect, text: Text, click: Click, enabled: bool| {
        let hover = enabled && inside(r, mouse);
        if hover {
            d.request_cursor(CursorShape::PointingHand);
        }
        if matches!(click, Click::Icon(_)) {
            if hover {
                d.fill(r, 0x40ffffff);
            }
        } else {
            let _ = d.widget_button(r, &text, enabled, hover);
        }
        if enabled {
            p.buttons.push((r, click));
        }
    };
    let mut tooltip = None;
    if let Some(book) = &p.book {
        tooltip = signs::Signs {
            book,
            slot: p.slot,
            confirm: p.confirm,
            page: p.page,
            mouse,
        }
        .draw(h, d, [x, top], count, &mut button);
    } else {
        let text = |key| Text::translate(format!("gui.trailbound.{key}"), vec![]);
        for (left, tab, key) in [
            (x + 8., Tab::Visitors, "visits_tab"),
            (mid + 1., Tab::Destinations, "targets_tab"),
        ] {
            let r = [left, y + 33., 125., 20.];
            if tab == p.tab {
                d.fill(r, 0xff29272c);
                d.fill([left + 1., y + 34., 123., 18.], 0xff50495c);
                d.fill([left + 1., y + 50., 123., 2.], 0xffc7a2ef);
                centered(d, &label(h, key), left + 62.5, y + 38., 0xffffffff);
            } else {
                button(d, r, text(key), Click::Tab(tab), true);
            }
        }
        for (n, row) in rows.iter().skip(p.page * count).take(count).enumerate() {
            let ry = top + ROW * n as f32;
            let player = row.player;
            let active = Some(player) == selected;
            d.fill(
                [x + 8., ry, WIDTH - 16., ROW - 1.],
                if row.seconds.is_some() || active {
                    0xff40384a
                } else {
                    0xff373737
                },
            );
            let _ = d.gui_paint(&[GuiDraw::PlayerFace {
                uuid: player.uuid(),
                x: (x + 15.) as i32,
                y: (ry + 8.) as i32,
                size: 16,
                hat: true,
                flip: false,
                color: 0xffffffff,
            }]);
            let name = fit(d, &row.name, 102.);
            d.text(&name, [x + 38., ry + 6.], 0xffffffff, true);
            let decide = |action| Click::Decide(Decision::Visit { player, action });
            if destinations {
                let (status, color, key) = if active {
                    ("target_current", 0xffd5b5ff, "target_selected")
                } else {
                    ("target_available", 0xff91df88, "target_select")
                };
                d.text(&label(h, status), [x + 38., ry + 18.], color, true);
                button(
                    d,
                    [x + 168., ry + 6., 86., 20.],
                    text(key),
                    Click::Decide(Decision::Targets {
                        slot: p.slot,
                        pick: Some(player),
                    }),
                    !active,
                );
            } else if let Some(sec) = row.seconds {
                let time = format!(
                    "{} · {} s",
                    label(h, "visit_request"),
                    u64::from(sec) - elapsed
                );
                d.text(&time, [x + 38., ry + 18.], 0xffffd66b, true);
                button(
                    d,
                    [x + 144., ry + 6., 55., 20.],
                    text("visit_accept"),
                    decide(Action::Accept),
                    true,
                );
                button(
                    d,
                    [x + 201., ry + 6., 53., 20.],
                    text("visit_deny"),
                    decide(Action::Deny),
                    true,
                );
            } else {
                d.text(
                    &label(h, "visit_allowed"),
                    [x + 38., ry + 18.],
                    0xff91df88,
                    true,
                );
                button(
                    d,
                    [x + 168., ry + 6., 86., 20.],
                    text("visit_revoke"),
                    decide(Action::Revoke),
                    true,
                );
            }
        }
    }
    let by = bottom - 28.;
    if pages > 1 {
        button(
            d,
            [x + 8., by, 20., 20.],
            Text::literal("<"),
            Click::Prev,
            p.page > 0,
        );
        button(
            d,
            [x + 90., by, 20., 20.],
            Text::literal(">"),
            Click::Next,
            p.page + 1 < pages,
        );
        let number = format!("{} / {}", p.page + 1, pages);
        d.text(
            &number,
            [x + 59. - (d.text_width(&number) / 2.).ceil(), by + 6.],
            0xff303030,
            false,
        );
    }
    let left = if pages > 1 { x + 118. } else { x + 8. };
    button(
        d,
        [left, by, x + WIDTH - 8. - left, 20.],
        Text::translate("gui.trailbound.done", vec![]),
        Click::Close,
        true,
    );
    if let Some(lines) = tooltip {
        let _ = d.gui_tooltip(&lines, mouse);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decisions_use_the_full_player_id_even_when_rows_move() {
        for uuid in [0, u128::MAX, 1 << 127, 1 << 63, 1 << 64, 42] {
            assert_eq!(Id::new(uuid).uuid(), uuid);
        }
    }

    #[test]
    fn destinations_refresh_only_when_visible_and_never_auto_select() {
        let mut panel = Panel::new(OFFHAND, vec![], None);
        assert!(panel.next_action().is_none());
        panel.page = 3;
        panel.click(Click::Tab(Tab::Destinations));
        assert_eq!(panel.page, 0);
        assert!(matches!(
            panel.next_action(),
            Some(Click::Decide(Decision::Targets {
                slot: OFFHAND,
                pick: None
            }))
        ));
        assert!(panel.next_action().is_none());
        panel.click(Click::Tab(Tab::Visitors));
        assert!(panel.next_action().is_none());
    }

    #[test]
    fn removed_players_cannot_be_chosen_by_a_stale_row() {
        let id = Id::new(u128::MAX);
        let mut list = Targets {
            slot: 1,
            selected: Some(id),
            rows: vec![
                Row {
                    player: id,
                    name: "Reader".into(),
                    seconds: None,
                },
                Row {
                    player: Id::new(4),
                    name: "Writer".into(),
                    seconds: None,
                },
            ],
        };
        assert_eq!(list.choice(id).unwrap().name, "Reader");
        list.rows.remove(0);
        assert!(list.choice(id).is_none());
        assert_eq!(list.choice(Id::new(4)).unwrap().name, "Writer");
    }

    #[test]
    fn pages_fit_small_screens_and_leave_room_for_the_footer() {
        for size in [[320., 180.], [320., 240.], [480., 270.], [960., 540.]] {
            for len in 0..=128 {
                for header in [34., TOP] {
                    let layout = Layout::new(size, len, header);
                    assert!(layout.x >= 0. && layout.x + WIDTH <= size[0]);
                    assert!(layout.y >= 0. && layout.y + layout.height <= size[1]);
                    assert!(header + ROW * (layout.count as f32) < layout.height - 28.);
                    assert!(layout.count * layout.pages >= len);
                    assert!((layout.pages - 1) * layout.count < len.max(1));
                }
            }
        }
    }
}
