use crate::{
    client::{icon, name, tr},
    rules::Album,
    waters::{self, BASE, TOTAL},
    wire::*,
    workbench::within,
    workshop::Workshop,
};
use mod_api::*;
pub enum Action {
    Close,
    Submit(Writer),
    Sound(&'static str),
}
const PAGE_SIZE: usize = 12;

/// The window that is open.
pub enum Menu {
    Pages(Pages),
    Bench(Workshop),
}
impl Menu {
    pub fn read(kind: u8, r: &mut Reader) -> Option<Self> {
        Some(if kind == BENCH {
            Self::Bench(Workshop::read(r)?)
        } else {
            Self::Pages(Pages::read(kind, r)?)
        })
    }
    /// Takes the place of an older window of the same kind.
    pub fn follow(&mut self, old: &Self) {
        if let (Self::Bench(new), Self::Bench(old)) = (self, old) {
            new.follow(old)
        }
    }
    pub fn click(&mut self, size: [f32; 2], mouse: [f32; 2]) -> Option<Action> {
        match self {
            Self::Pages(m) => m.click(size, mouse),
            Self::Bench(m) => m.click(size, mouse),
        }
    }
    pub fn scroll(&mut self, by: f32) {
        if let Self::Bench(m) = self {
            m.scroll(by)
        }
    }
    pub fn draw(&mut self, h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: [f32; 2]) {
        match self {
            Self::Pages(m) => {
                m.total = waters::shown(h);
                m.draw(h, d)
            }
            Self::Bench(m) => m.draw(h, d, mouse),
        }
    }
}

/// The album and the board of records.
pub struct Pages {
    kind: u8,
    stage: usize,
    album: Album,
    records: Vec<(String, u16)>,
    page: usize,
    /// How many entries there are to turn through.
    total: usize,
}
fn corner([w, h]: [f32; 2]) -> [f32; 2] {
    [(w * 0.5).floor() - 125., (h * 0.5).floor() - 100.]
}
impl Pages {
    fn read(kind: u8, r: &mut Reader) -> Option<Self> {
        let album = r.album()?;
        let mut m = Self {
            kind,
            stage: album.stage(),
            album,
            records: Vec::new(),
            page: 0,
            total: TOTAL,
        };
        for _ in 0..TOTAL {
            m.records.push((r.text()?, r.u16()?))
        }
        Some(m)
    }
    fn pages(&self) -> usize {
        self.total.div_ceil(PAGE_SIZE)
    }
    fn click(&mut self, size: [f32; 2], mouse: [f32; 2]) -> Option<Action> {
        let [x, y] = corner(size);
        let at = [mouse[0] - x, mouse[1] - y];
        if within([225., 4., 22., 17.], at) {
            return Some(Action::Close);
        }
        if within([5., 4., 215., 17.], at) {
            self.kind = if self.kind == BOARD { BOOK } else { BOARD }
        }
        if within([8., 169., 234., 26.], at) {
            self.page = (self.page + 1) % self.pages()
        }
        None
    }
    fn draw(&self, h: &dyn ClientHost, d: &mut dyn DrawContext) {
        let size = d.size();
        let [x, y] = corner(size);
        d.fill([0., 0., size[0], size[1]], 0x88000000);
        let ink = 0xff363637;
        let board = self.kind == BOARD;
        d.fill([x, y, 250., 200.], 0xff382118);
        d.fill(
            [x + 3., y + 3., 244., 194.],
            if board { 0xff946336 } else { 0xffebcc8d },
        );
        d.fill([x + 4., y + 4., 242., 18.], 0xff5d351e);
        d.text(
            &format!(
                "{}  /  {}",
                name(
                    h,
                    if board {
                        "angler:board"
                    } else {
                        "angler:album"
                    }
                ),
                name(
                    h,
                    if board {
                        "angler:album"
                    } else {
                        "angler:board"
                    }
                )
            ),
            [x + 9., y + 9.],
            0xffffeebb,
            true,
        );
        d.text("X", [x + 233., y + 9.], 0xffffffff, true);
        let total = self.total;
        for i in 0..PAGE_SIZE {
            let k = self.page * PAGE_SIZE + i;
            let left = x + 7. + (i % 2) as f32 * 119.;
            let top = y + 25. + (i / 2) as f32 * 24.;
            if k >= total {
                break;
            }
            let species = waters::species(k);
            let (count, best) = self.album.entries[k];
            let (who, mm) = &self.records[k];
            let known = if board { *mm > 0 } else { count > 0 };
            d.fill(
                [left, top, 116., 22.],
                if board { 0xffdba463 } else { 0xfff8e2ae },
            );
            if known {
                icon(h, d, species.id, [left + 2., top + 3.], 16.);
            } else {
                d.text("?", [left + 7., top + 7.], ink, false)
            }
            let title = if known {
                name(h, species.id)
            } else {
                tr(h, "missing")
            };
            let scale = (92. / d.text_width(&title).max(1.)).min(1.0);
            d.text_scaled(&title, [left + 20., top + 2.], ink, false, scale);
            let details = if !known {
                if k < BASE {
                    tr(h, &format!("spot{k}"))
                } else {
                    h.translate(&format!(
                        "gui.angler.fishing.{}",
                        species.id.split_once(':').unwrap().1
                    ))
                    .unwrap_or_default()
                }
            } else if board {
                format!("{} · {:.1} cm", who, *mm as f32 / 10.)
            } else {
                format!("{count} × · {:.1} cm", best as f32 / 10.)
            };
            let scale = (92. / d.text_width(&details).max(1.)).min(1.);
            d.text_scaled(&details, [left + 20., top + 12.], 0xff754322, false, scale);
        }
        let [a, b, c] = self.album.counts();
        let text = if self.page * PAGE_SIZE >= BASE {
            let found = self.album.entries[BASE..total]
                .iter()
                .filter(|(count, _)| *count > 0)
                .count();
            format!("Angler · {found}/{}", total - BASE)
        } else {
            format!(
                "{} · {a}/15 · {b}/5 · {c}/4",
                tr(h, &format!("stage{}", self.stage))
            )
        };
        d.fill([x + 6., y + 172., 238., 21.], 0xff624228);
        d.text(&text, [x + 10., y + 178.], 0xfffff2cc, false);
        d.text(
            &format!("< {} / {} >", self.page + 1, self.pages()),
            [x + 191., y + 178.],
            0xffffffff,
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn album_and_board_share_the_bonus_page_and_wrap_to_the_first() {
        let mut packet = Writer::new();
        packet.album(&Album::default());
        for i in 0..TOTAL {
            packet.text("Fisher");
            packet.u16(i as u16);
        }
        let mut menu = Pages::read(BOOK, &mut Reader(&packet.0)).unwrap();
        let size = [250., 200.];
        for page in [1, 2] {
            menu.click(size, [100., 180.]);
            assert_eq!(menu.page, page);
        }
        menu.click(size, [80., 12.]);
        assert_eq!(menu.kind, BOARD);
        assert_eq!(menu.records[menu.page * PAGE_SIZE].1 as usize, BASE);
        menu.click(size, [100., 180.]);
        assert_eq!(menu.page, 3);
        // Without Deepwild there are three pages.
        menu.total = waters::LARVA;
        menu.page = 2;
        menu.click(size, [100., 180.]);
        assert_eq!(menu.page, 0);
        packet.0.pop();
        assert!(Pages::read(BOOK, &mut Reader(&packet.0)).is_none());
    }
}
