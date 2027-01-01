//! The window that chooses what a signpost shows.
use crate::{Deed, MOD_ID, Pos, boards::PICTURES, lock, queue};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

type Rect = [f32; 4];
type Point = [f32; 2];

#[derive(Clone, PayloadCodec)]
struct Offer {
    x: i32,
    y: i32,
    z: i32,
    shown: u8,
    drawn: bool,
}
#[derive(PayloadCodec)]
struct Choice {
    x: i32,
    y: i32,
    z: i32,
    picture: u8,
}
struct Picker {
    offer: Offer,
    // Where the last frame drew the window.
    layout: Layout,
    chosen: Option<u8>,
}
static DOWN: OnceLock<ToClient<Offer>> = OnceLock::new();
static UP: OnceLock<ToServer<Choice>> = OnceLock::new();
static INBOX: Mutex<Option<Offer>> = Mutex::new(None);
static PICKER: Mutex<Option<Picker>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let _ = DOWN.set(view.play_to_client_typed::<Offer>(
        PayloadId("trailbound:pictures".into()),
        |offer, _| {
            *lock(&INBOX) = Some(offer);
            Ok(())
        },
    ));
    let _ = UP.set(view.play_to_server_typed::<Choice>(
        PayloadId("trailbound:picture".into()),
        |choice, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let Choice { x, y, z, picture } = choice;
            queue(player.uuid(), Deed::Picture([x, y, z], picture));
            Ok(())
        },
    ));
}

pub fn offer(h: &mut dyn ServerHost, p: PlayerRef, [x, y, z]: Pos, shown: u8, drawn: bool) {
    if let Some(down) = DOWN.get() {
        let offer = Offer {
            x,
            y,
            z,
            shown,
            drawn,
        };
        let _ = down.send(h, p, &offer);
    }
}

pub fn closed() {
    lock(&INBOX).take();
    lock(&PICKER).take();
}

pub fn tick(h: &mut dyn ClientHost) {
    let inbox = lock(&INBOX).take();
    if let Some(offer) = inbox
        && h.current_screen().is_none()
        && h.mod_screen_open(MOD_ID)
    {
        *lock(&PICKER) = Some(Picker {
            offer,
            layout: Layout::default(),
            chosen: None,
        });
    }
    let done = lock(&PICKER).take_if(|picker| picker.chosen.is_some());
    if let Some(Picker {
        offer: Offer { x, y, z, .. },
        chosen: Some(picture),
        ..
    }) = done
    {
        if let Some(up) = UP.get() {
            let _ = up.send(h, &Choice { x, y, z, picture });
        }
        h.mod_screen_close(MOD_ID);
    }
}

pub fn press(mouse: Point, button: i32) -> bool {
    let mut state = lock(&PICKER);
    let Some(picker) = state.as_mut() else {
        return false;
    };
    if button == 0 {
        picker.chosen = picker.layout.under(mouse);
    }
    true
}

const COLUMNS: usize = 4;
// The face of the board is 16 by 10 texels, drawn three times as large.
const TILE: Point = [48., 30.];
const STEP: Point = [56., 38.];
const WIDTH: f32 = STEP[0] * COLUMNS as f32 + 12.;
const HEADER: f32 = 34.;
const HEIGHT: f32 = HEADER + STEP[1] * PICTURES.len().div_ceil(COLUMNS) as f32 + 24.;
const FACE: [Point; 4] = [[0., 0.125], [0., 0.75], [1., 0.75], [1., 0.125]];

#[derive(Clone, Copy, Default)]
struct Layout {
    x: f32,
    y: f32,
}
impl Layout {
    fn new([w, h]: Point) -> Self {
        Self {
            x: ((w - WIDTH) / 2.).floor(),
            y: ((h - HEIGHT) / 2.).floor(),
        }
    }
    fn tile(&self, index: usize) -> Rect {
        let (column, row) = (index % COLUMNS, index / COLUMNS);
        [
            self.x + 10. + STEP[0] * column as f32,
            self.y + HEADER + STEP[1] * row as f32,
            TILE[0],
            TILE[1],
        ]
    }
    fn under(&self, [u, v]: Point) -> Option<u8> {
        (0..PICTURES.len())
            .find(|&index| {
                let [x, y, w, h] = self.tile(index);
                x <= u && u < x + w && y <= v && v < y + h
            })
            .map(|index| index as u8)
    }
}

pub fn draw(h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: Point) -> bool {
    let mut state = lock(&PICKER);
    let Some(Picker { offer, layout, .. }) = state.as_mut() else {
        return false;
    };
    let size = d.size();
    *layout = Layout::new(size);
    let Layout { x, y } = *layout;
    d.blur_behind();
    d.fill([0., 0., size[0], size[1]], 0x8308060b);
    crate::panel::frame(d, [x, y, WIDTH, HEIGHT]);
    let label = |key: &str| crate::panel::label(h, key);
    d.text(
        &label("picture_title"),
        [x + 10., y + 8.],
        0xff303030,
        false,
    );
    let hint = if offer.drawn {
        "picture_drawn"
    } else {
        "picture_hint"
    };
    let hint = crate::panel::fit(d, &label(hint), WIDTH - 20.);
    d.text(&hint, [x + 10., y + 19.], 0xff545454, false);
    let over = layout.under(mouse);
    for (index, picture) in PICTURES.iter().enumerate() {
        let [left, top, w, h] = layout.tile(index);
        let shown = !offer.drawn && usize::from(offer.shown) == index;
        let edge = if over == Some(index as u8) {
            0xffffffff
        } else if shown {
            0xff75d8bb
        } else {
            0xff373737
        };
        d.fill([left - 2., top - 2., w + 4., h + 4.], edge);
        let corners = [
            [left, top],
            [left, top + h],
            [left + w, top + h],
            [left + w, top],
        ];
        d.sprite_quad(
            &format!("trailbound:block/trail_sign_{picture}"),
            corners,
            FACE,
            None,
        );
    }
    let named = over.unwrap_or(offer.shown).min(PICTURES.len() as u8 - 1);
    if over.is_some() {
        d.request_cursor(CursorShape::PointingHand);
    }
    if over.is_some() || !offer.drawn {
        let name = label(&format!("picture.{}", PICTURES[usize::from(named)]));
        let middle = x + (WIDTH - d.text_width(&name)) / 2.;
        d.text(&name, [middle.floor(), y + HEIGHT - 17.], 0xff303030, false);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_has_its_own_place_on_the_smallest_screen() {
        for size in [[320., 180.], [320., 240.], [480., 270.], [960., 540.]] {
            let layout = Layout::new(size);
            assert!(layout.x >= 0. && layout.y >= 0.);
            for index in 0..PICTURES.len() {
                let [x, y, w, h] = layout.tile(index);
                assert!(x + w < layout.x + WIDTH && y + h < layout.y + HEIGHT - 17.);
                assert_eq!(layout.under([x, y]), Some(index as u8));
                assert_eq!(layout.under([x + w - 1., y + h - 1.]), Some(index as u8));
                assert_eq!(layout.under([x + w + 2., y]), None);
            }
        }
    }
}
