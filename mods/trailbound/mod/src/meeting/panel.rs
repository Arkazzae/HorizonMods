//! Private visitor list. The server chooses whose list to edit from the connection.
use super::{Action, GUESTS, REQUESTS, TTL, decide};
use crate::{Deed, MOD_ID, lock, queue};
use mod_api::*;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Copy, PayloadCodec)]
struct Id(i64, i64);
impl Id {
    fn new(id: u128) -> Self {
        Self((id >> 64) as i64, id as i64)
    }
    fn uuid(self) -> u128 {
        ((self.0 as u128) << 64) | self.1 as u64 as u128
    }
}
#[derive(PayloadCodec)]
struct Row {
    player: Id,
    name: String,
    seconds: Option<u8>,
}
#[derive(PayloadCodec)]
struct List {
    open: bool,
    rows: Vec<Row>,
}
#[derive(Clone, Copy, PayloadCodec)]
pub struct Decision {
    action: Action,
    player: Id,
}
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
            list.open |= inbox.as_ref().is_some_and(|old| old.open);
            *inbox = Some(list);
            Ok(())
        },
    ));
    let _ = UP.set(view.play_to_server_typed::<Decision>(
        PayloadId("trailbound:visit_decision".into()),
        |decision, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            queue(player.uuid(), Deed::Visit(decision));
            Ok(())
        },
    ));
}

pub fn apply(h: &mut dyn ServerHost, p: PlayerRef, decision: Decision) {
    decide(h, p, decision.action, decision.player.uuid());
}

pub fn send(h: &mut dyn ServerHost, p: PlayerRef, open: bool) {
    let Some(down) = DOWN.get() else { return };
    let Ok(guests) = GUESTS.get_existing(h, Holder::Player(p.uuid())) else {
        return;
    };
    let requests: Vec<_> = lock(&REQUESTS)
        .iter()
        .filter(|q| q.to == p.uuid())
        .filter_map(|q| Some((q.from, TTL.checked_sub(q.created.elapsed())?)))
        .collect();
    let mut rows: Vec<_> = requests
        .into_iter()
        .filter_map(|(id, remaining)| {
            Some(Row {
                player: Id::new(id),
                name: h.player(id)?.name(h)?,
                seconds: Some(remaining.as_secs_f32().ceil() as u8),
            })
        })
        .collect();
    let mut guests = guests.unwrap_or_default();
    guests.sort_by(|a, b| a.1.cmp(&b.1));
    rows.extend(guests.into_iter().map(|(id, name)| Row {
        player: Id::new(id),
        name,
        seconds: None,
    }));
    let _ = down.send(h, p, &List { open, rows });
}

type Point = [f32; 2];
type Rect = [f32; 4];
#[derive(Clone, Copy)]
enum Click {
    Close,
    Prev,
    Next,
    Decide(Decision),
}
struct Panel {
    rows: Vec<Row>,
    received: Instant,
    page: usize,
    pages: usize,
    buttons: Vec<(Rect, Click)>,
    pending: Option<Click>,
}
impl Panel {
    fn click(&mut self, click: Click) {
        match click {
            Click::Prev => self.page = self.page.saturating_sub(1),
            Click::Next => self.page = (self.page + 1).min(self.pages - 1),
            _ => self.pending = Some(click),
        }
        self.buttons.clear();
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
        if !open && list.open && h.current_screen().is_none() && h.mod_screen_open(MOD_ID) {
            *lock(&PANEL) = Some(Panel {
                rows: list.rows,
                received: Instant::now(),
                page: 0,
                pages: 1,
                buttons: Vec::new(),
                pending: None,
            });
        } else if let Some(panel) = lock(&PANEL).as_mut() {
            panel.rows = list.rows;
            panel.received = Instant::now();
            panel.buttons.clear();
        }
    }
    let click = lock(&PANEL).as_mut().and_then(|p| p.pending.take());
    match click {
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
pub fn press(mouse: Point, button: i32) -> bool {
    let mut state = lock(&PANEL);
    let Some(panel) = state.as_mut() else {
        return false;
    };
    if button == 0
        && let Some(&(_, click)) = panel.buttons.iter().find(|(r, _)| inside(*r, mouse))
    {
        panel.click(click);
    }
    true
}
pub fn key(key: &str) -> bool {
    let mut state = lock(&PANEL);
    let Some(panel) = state.as_mut() else {
        return false;
    };
    panel.click(match key {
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
    if amount != 0. {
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
struct Layout {
    x: f32,
    y: f32,
    height: f32,
    count: usize,
    pages: usize,
}
impl Layout {
    fn new([sw, sh]: Point, len: usize) -> Self {
        let capacity = ((sh - 88.) / ROW).floor().clamp(1., 5.) as usize;
        let count = len.max(2).min(capacity);
        let height = 72. + count as f32 * ROW;
        Self {
            x: ((sw - WIDTH) / 2.).floor(),
            y: ((sh - height) / 2.).floor(),
            height,
            count,
            pages: len.div_ceil(count).max(1),
        }
    }
}

fn frame(d: &mut dyn DrawContext, [x, y, w, h]: Rect) {
    d.fill([x + 2., y, w - 4., h], 0xff101010);
    d.fill([x, y + 2., w, h - 4.], 0xff101010);
    d.fill([x + 1., y + 2., w - 2., h - 4.], 0xff555555);
    d.fill([x + 2., y + 1., w - 4., h - 2.], 0xff555555);
    d.fill([x + 1., y + 2., w - 5., h - 5.], 0xffffffff);
    d.fill([x + 2., y + 1., w - 5., h - 5.], 0xffffffff);
    d.fill([x + 3., y + 3., w - 6., h - 6.], 0xffc6c6c6);
}

fn label(h: &dyn ClientHost, key: &str) -> String {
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

pub fn draw(h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: Point) -> bool {
    let mut state = lock(&PANEL);
    let Some(p) = state.as_mut() else {
        return false;
    };
    let elapsed = p.received.elapsed().as_secs();
    p.rows
        .retain(|row| row.seconds.is_none_or(|s| u64::from(s) > elapsed));
    let [sw, sh] = d.size();
    let Layout {
        x,
        y,
        height,
        count,
        pages,
    } = Layout::new([sw, sh], p.rows.len());
    p.pages = pages;
    p.page = p.page.min(pages - 1);
    let bottom = y + height;
    d.blur_behind();
    d.fill([0., 0., sw, sh], 0x8308060b);
    frame(d, [x, y, WIDTH, height]);
    if let Ok(id) = Identifier::parse("trailbound:meeting_crystal")
        && let Some(key) = h.item_key(&id)
    {
        d.item(key, [x + 9., y + 8.], 20.);
    }
    d.text(&label(h, "visits"), [x + 35., y + 8.], 0xff303030, false);
    d.text(
        &label(h, "visits_hint"),
        [x + 35., y + 19.],
        0xff545454,
        false,
    );
    let top = y + 34.;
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
    if p.rows.is_empty() {
        let center = top + ROW * count as f32 / 2.;
        centered(d, &label(h, "visits_empty"), mid, center - 10., 0xffeeeeee);
        centered(d, &label(h, "visits_wait"), mid, center + 3., 0xffaaaaaa);
    }
    p.buttons.clear();
    let mut button = |d: &mut dyn DrawContext, r: Rect, text: Text, click: Click, enabled: bool| {
        let hover = enabled && inside(r, mouse);
        if hover {
            d.request_cursor(CursorShape::PointingHand);
        }
        let _ = d.widget_button(r, &text, enabled, hover);
        if enabled {
            p.buttons.push((r, click));
        }
    };
    for (n, row) in p.rows.iter().skip(p.page * count).take(count).enumerate() {
        let ry = top + ROW * n as f32;
        let player = row.player;
        d.fill(
            [x + 8., ry, WIDTH - 16., ROW - 1.],
            if row.seconds.is_some() {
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
        let mut name = row.name.clone();
        if d.text_width(&name) > 102. {
            while !name.is_empty() && d.text_width(&name) + d.text_width("…") > 102. {
                name.pop();
            }
            name.push('…');
        }
        d.text(&name, [x + 38., ry + 6.], 0xffffffff, true);
        let decide = |action| Click::Decide(Decision { player, action });
        let text = |key| Text::translate(format!("gui.trailbound.{key}"), vec![]);
        if let Some(sec) = row.seconds {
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
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decisions_use_the_full_player_id_even_when_rows_move() {
        for uuid in [0, u128::MAX, 1 << 127, 1 << 63, 1 << 64, 42] {
            let click = Decision {
                action: Action::Revoke,
                player: Id::new(uuid),
            };
            assert_eq!(click.player.uuid(), uuid);
        }
    }

    #[test]
    fn pages_fit_small_screens_and_leave_room_for_the_footer() {
        for size in [[320., 180.], [320., 240.], [480., 270.], [960., 540.]] {
            for len in 0..=128 {
                let layout = Layout::new(size, len);
                assert!(layout.x >= 0. && layout.x + WIDTH <= size[0]);
                assert!(layout.y >= 0. && layout.y + layout.height <= size[1]);
                assert!(34. + ROW * (layout.count as f32) < layout.height - 28.);
                assert!(layout.count * layout.pages >= len);
                assert!((layout.pages - 1) * layout.count < len.max(1));
            }
        }
    }
}
