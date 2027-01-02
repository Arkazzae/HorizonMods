//! Draw on the clicked support, without placing a block in the adjacent cell.
//! Coordinates, dimension and revision belong to the server's edit session.
use crate::achievements::earn;
use crate::stroke::Style;
use crate::{Deed, MOD_ID, Pos, distance, editor, lock, ours, queue, say, sound, symbols::MASKS};
use mod_api::*;
use std::collections::{HashMap, HashSet};
use std::sync::{
    LazyLock, Mutex, OnceLock,
    atomic::{AtomicI32, Ordering},
};

pub const COLORS: [u32; 7] = [
    0, 0xfff1e9d8, 0xffde6855, 0xfff0c25e, 0xff91b765, 0xff719fca, 0xff8ce5d2,
];
const GLOW: u8 = 6;
// The colors of ordinary chalk, inks 1 to 5. The item model shows the one a stick is set to.
const PLAIN: [&str; 5] = ["white", "red", "yellow", "green", "blue"];
const LOOK: &str = "minecraft:custom_model_data";
/// Ordinary chalk takes every color but glow, which has a stick of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stick {
    Plain,
    Glow,
}
impl Stick {
    const ALL: [Self; 2] = [Self::Plain, Self::Glow];
    const fn id(self) -> &'static str {
        match self {
            Self::Plain => "chalk",
            Self::Glow => "glow_chalk",
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|stick| stick.id() == id)
    }
    pub const fn of(ink: u8) -> Self {
        if ink == GLOW { Self::Glow } else { Self::Plain }
    }
}
pub const DEFAULT_OPACITY: f64 = 85.;
pub fn opacity(h: &dyn ClientHost) -> u8 {
    (h.setting_f64("opacity").unwrap_or(DEFAULT_OPACITY) * 255. / 100.).round() as u8
}

// The pipeline uses unlit ARGB. Shade ordinary pigments and the sign backing
// with local light, leaving glow ink legible even underground.
fn shade(argb: u32, light: u8) -> u32 {
    let [a, r, g, b] = argb.to_be_bytes();
    // Leave a faint trace in darkness and reach the original color at light 15.
    let scale = 30 + 15 * u16::from(light);
    let channel = |v: u8| ((u16::from(v) * scale + 127) / 255) as u8;
    u32::from_be_bytes([a, channel(r), channel(g), channel(b)])
}
pub fn pigment(ink: u8, alpha: u8, light: u8) -> u32 {
    let color = (COLORS[ink as usize] & 0x00ff_ffff) | (u32::from(alpha) << 24);
    if ink == GLOW {
        color
    } else {
        shade(color, light)
    }
}

fn stick(h: &dyn Host, stack: &ItemStack) -> Option<Stick> {
    Stick::from_id(&ours(h, stack)?)
}
/// What a stick of chalk draws with. A new one is white.
fn ink(h: &dyn Host, stack: &ItemStack) -> Option<u8> {
    let set = || {
        let Tag::Compound(look) = stack.components()?.as_nbt().get(&LOOK.into())? else {
            return None;
        };
        let Tag::List(names) = look.get(&"strings".into())? else {
            return None;
        };
        let Tag::String(name) = names.first()? else {
            return None;
        };
        let name = name.to_string_lossy();
        PLAIN.iter().position(|v| *v == name)
    };
    Some(match stick(h, stack)? {
        Stick::Glow => GLOW,
        Stick::Plain => set().unwrap_or(0) as u8 + 1,
    })
}
/// Sets an ordinary stick to this color.
fn dip(stack: &mut ItemStack, ink: u8) -> Option<()> {
    let name = Tag::String((*PLAIN.get(ink as usize - 1)?).into());
    let look = Compound::from([("strings".into(), Tag::List(vec![name]))]);
    stack
        .apply_components(&Compound::from([(LOOK.into(), Tag::Compound(look))]))
        .ok()
}
/// A stick of this color, as the drawing window shows it.
pub fn colored(h: &dyn Host, ink: u8) -> Option<ItemStack> {
    let id = Identifier::parse(&format!("{MOD_ID}:{}", Stick::of(ink).id())).ok()?;
    let mut stack = ItemStack::of(h.item_key(&id)?);
    let _ = dip(&mut stack, ink);
    Some(stack)
}

// Every color of the chalk at hand, always in the same order. Include the hotbar, main
// inventory and off hand, but never infer ownership from existing pixels or the contents of a bag.
pub fn carried_inks(h: &dyn Host, p: PlayerRef, held: u8) -> Vec<u8> {
    let offhand = LivingRef::new(p.entity()).hand_item(h, Hand::Off);
    let mut sticks = vec![Stick::of(held)];
    let all = p.inventory(h).into_iter().flatten().chain(offhand);
    sticks.extend(all.filter_map(|stack| stick(h, &stack)));
    inks(&sticks)
}
fn inks(sticks: &[Stick]) -> Vec<u8> {
    (1..=GLOW)
        .filter(|ink| sticks.contains(&Stick::of(*ink)))
        .collect()
}

const NORMALS: [Pos; 6] = [
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [-1, 0, 0],
    [0, 0, -1],
    [1, 0, 0],
];
const FACES: [BlockFace; 6] = [
    BlockFace::Up,
    BlockFace::Down,
    BlockFace::South,
    BlockFace::West,
    BlockFace::North,
    BlockFace::East,
];
const LIMIT: usize = 64;
pub const FREE: u8 = 8;
// The boards of signposts that point right and left. Full faces are 0 to 2, wall arrows 4 and 5.
pub const POST: u8 = 3;
pub const POST_LEFT: u8 = 6;

#[derive(Clone, Debug, PartialEq, Eq, PayloadCodec)]
pub struct Page {
    pub serial: i32,
    pub kind: u8,
    pub ink: u8,
    pub preset: u8,
    pub turn: u8,
    pub pixels: Vec<u8>,
}
impl Page {
    pub fn size(&self) -> (usize, usize) {
        match self.kind {
            POST | POST_LEFT => (48, 30),
            4 | 5 => (36, 30),
            _ => (32, 32),
        }
    }
    pub fn blank(kind: u8, ink: u8) -> Self {
        let mut p = Self {
            serial: 0,
            kind,
            ink,
            preset: FREE,
            turn: 0,
            pixels: vec![],
        };
        let (w, h) = p.size();
        p.pixels.resize(w * h, 0);
        p
    }
    pub fn valid(&self) -> bool {
        let (w, h) = self.size();
        self.kind <= POST_LEFT
            && (1..=6).contains(&self.ink)
            && self.turn < 4
            && self.preset <= FREE
            && self.pixels.len() == w * h
            && self.pixels.iter().all(|v| *v <= 6)
    }
    pub fn stamp(&mut self, symbol: u8, turn: u8) {
        self.turn = turn % 4;
        self.preset = symbol;
        self.pixels.fill(0);
        let (w, h) = self.size();
        for (y, row) in MASKS[symbol as usize].iter().enumerate() {
            for x in 0..16 {
                if row & (1 << x) == 0 {
                    continue;
                }
                let (mut u, mut v) = (x, y);
                for _ in 0..self.turn {
                    (u, v) = (15 - v, u)
                }
                for i in 0..2 {
                    for j in 0..2 {
                        let xx = w / 2 + u * 2 + i - 16;
                        let yy = h / 2 + v * 2 + j;
                        if (16..h + 16).contains(&yy) {
                            self.pixels[xx + w * (yy - 16)] = self.ink
                        }
                    }
                }
            }
        }
    }
    // Horizontal drawings are stored north-up in the world. Rotate the square
    // canvas into the player's view for editing and back again on save.
    fn rotate_pixels(&mut self, turns: u8) {
        if turns.is_multiple_of(4) {
            return;
        }
        let (w, h) = self.size();
        debug_assert_eq!(w, h);
        let source = self.pixels.clone();
        for (i, c) in source.into_iter().enumerate() {
            let (mut u, mut v) = (i % w, i / w);
            for _ in 0..turns % 4 {
                (u, v) = (w - 1 - v, u);
            }
            self.pixels[u + w * v] = c;
        }
        self.turn = (self.turn + turns) % 4;
    }
    fn cycle(&mut self, ink: u8) {
        self.ink = ink;
        let symbol = if self.preset == FREE {
            0
        } else {
            (self.preset + 1) % FREE
        };
        // The arrow comes first and agrees with the side that a signpost points to.
        let back = symbol == 0 && self.kind == POST_LEFT;
        self.stamp(symbol, if back { 2 } else { 0 });
    }
    pub fn runs(&self, style: Style, mut visit: impl FnMut(usize, usize, usize, u8, [usize; 4])) {
        let (w, h) = self.size();
        // Adjacent pigments share an edge. Only bare substrate wears through.
        let edges = |x: usize, y: usize| {
            if style != Style::Soft {
                return 0;
            }
            let i = y * w + x;
            let p = &self.pixels;
            u8::from(x == 0 || p[i - 1] == 0)
                | u8::from(x + 1 == w || p[i + 1] == 0) << 1
                | u8::from(y == 0 || p[i - w] == 0) << 2
                | u8::from(y + 1 == h || p[i + w] == 0) << 3
        };
        for (y, row) in self.pixels.chunks_exact(w).enumerate() {
            let mut x = 0;
            while x < w {
                let start = x;
                let c = row[x];
                x += 1;
                if c == 0 {
                    continue;
                }
                let mask = edges(start, y);
                while x < w && row[x] == c && edges(x, y) == mask {
                    x += 1
                }
                visit(
                    start,
                    y,
                    x - start,
                    c,
                    style.source(start, y, x - start, mask),
                );
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Surface {
    pos: Pos,
    face: u8,
    kind: u8,
    block: String,
}
impl Surface {
    fn holder(&self) -> Holder {
        Holder::Chunk([self.pos[0] >> 4, self.pos[2] >> 4])
    }
    fn center(&self) -> [f64; 3] {
        self.pos.map(|v| v as f64 + 0.5)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Mark {
    site: Surface,
    page: Page,
}

fn encode(marks: &Vec<Mark>) -> Result<Compound, AttachmentError> {
    let mut bytes = Vec::new();
    for m in marks {
        for n in m.site.pos {
            bytes.extend(n.to_le_bytes())
        }
        let p = &m.page;
        let id = m.site.block.as_bytes();
        let len = u8::try_from(id.len()).map_err(|_| AttachmentError::Encode)?;
        bytes.extend([m.site.face, p.kind, p.ink, p.preset, p.turn, len]);
        bytes.extend(id);
        for pair in p.pixels.as_chunks::<2>().0 {
            bytes.push(pair[0] | pair[1] << 4)
        }
    }
    Ok(Compound::from([("v1".into(), Tag::ByteArray(bytes))]))
}
fn decode(mut bytes: &[u8]) -> Option<Vec<Mark>> {
    let mut all = Vec::new();
    while !bytes.is_empty() {
        if all.len() >= LIMIT {
            return None;
        }
        let mut pos = [0; 3];
        for n in &mut pos {
            *n = i32::from_le_bytes(bytes.split_off(..4)?.try_into().ok()?)
        }
        let [face, kind, ink, preset, turn, len]: [u8; 6] =
            bytes.split_off(..6)?.try_into().ok()?;
        if face > 5 || kind > POST_LEFT {
            return None;
        }
        let block = std::str::from_utf8(bytes.split_off(..len as usize)?)
            .ok()?
            .to_string();
        let mut page = Page::blank(kind, ink);
        page.turn = turn;
        page.preset = preset;
        let raw = bytes.split_off(..page.pixels.len() / 2)?;
        for (pair, b) in page.pixels.as_chunks_mut::<2>().0.iter_mut().zip(raw) {
            pair.copy_from_slice(&[b & 15, b >> 4])
        }
        if !page.valid() {
            return None;
        }
        all.push(Mark {
            site: Surface {
                pos,
                face,
                kind,
                block,
            },
            page,
        });
    }
    Some(all)
}
static MARKS: AttachmentType<Vec<Mark>> = AttachmentType {
    namespace: MOD_ID,
    name: "chalk",
    copy_on_death: false,
    sync: true,
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode,
        decode: |data| match data.get(&"v1".into()) {
            Some(Tag::ByteArray(bytes)) => decode(bytes).ok_or(AttachmentError::Decode),
            _ => Err(AttachmentError::Decode),
        },
    }),
};
/// Who drew each mark first: the block, the face and the player.
static AUTHORS: AttachmentType<Vec<(Pos, u8, u128)>> = AttachmentType {
    namespace: MOD_ID,
    name: "chalk_authors",
    copy_on_death: false,
    sync: false,
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |all| {
            let mut bytes = Vec::new();
            for (pos, face, who) in all {
                bytes.extend(pos.iter().flat_map(|n| n.to_le_bytes()));
                bytes.push(*face);
                bytes.extend(who.to_le_bytes());
            }
            Ok(Compound::from([("v1".into(), Tag::ByteArray(bytes))]))
        },
        decode: |data| {
            let Some(Tag::ByteArray(bytes)) = data.get(&"v1".into()) else {
                return Err(AttachmentError::Decode);
            };
            let n = |b: &[u8; 29], i: usize| i32::from_le_bytes(b[i..i + 4].try_into().unwrap());
            let (all, rest) = bytes.as_chunks::<29>();
            if !rest.is_empty() {
                return Err(AttachmentError::Decode);
            }
            Ok(all
                .iter()
                .map(|b| {
                    let who = u128::from_le_bytes(b[13..].try_into().unwrap());
                    ([n(b, 0), n(b, 4), n(b, 8)], b[12], who)
                })
                .collect())
        },
    }),
};
/// Remembers who began a drawing. Marks that are gone lose their entry.
fn drawn(h: &mut dyn ServerHost, p: PlayerRef, site: &Surface, old: Option<&Page>, page: &Page) {
    earn(h, p, "trailbound:chalk");
    let holder = site.holder();
    let Ok(authors) = AUTHORS.get_existing(h, holder) else {
        return;
    };
    let mut authors = authors.unwrap_or_default();
    if let Some(old) = old {
        let begun = |a: &(Pos, u8, u128)| (a.0, a.1) == (site.pos, site.face) && a.2 != p.uuid();
        if adds_to(old, page) && authors.iter().any(begun) {
            earn(h, p, "trailbound:together");
        }
        return;
    }
    let Ok(Some(marks)) = MARKS.get_existing(h, holder) else {
        return;
    };
    authors.retain(|&(pos, face, _)| {
        (pos, face) != (site.pos, site.face)
            && marks
                .iter()
                .any(|m| (m.site.pos, m.site.face) == (pos, face))
    });
    authors.push((site.pos, site.face, p.uuid()));
    let _ = AUTHORS.set(h, holder, authors);
}
/// New strokes next to something that stays.
fn adds_to(old: &Page, new: &Page) -> bool {
    let mut pairs = old.pixels.iter().zip(&new.pixels);
    pairs.clone().any(|(a, b)| a == b && *a > 0) && pairs.any(|(a, b)| a != b && *b > 0)
}
fn surface_turn(kind: u8, yaw: f32) -> u8 {
    let quarter = ((yaw / 90.).round() as i32).rem_euclid(4) as u8;
    match kind {
        1 => (2 + quarter) % 4,
        2 => (6 - quarter) % 4,
        _ => 0,
    }
}
struct Session {
    ink: u8,
    surface_turn: u8,
    level: LevelRef,
    hand: Hand,
    site: Surface,
    old: Option<Page>,
    serial: i32,
}
static SESSIONS: LazyLock<Mutex<HashMap<u128, Session>>> = LazyLock::new(Default::default);
static SERIAL: AtomicI32 = AtomicI32::new(1);
static DOWN: OnceLock<ToClient<Page>> = OnceLock::new();
static UP: OnceLock<ToServer<Page>> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    for stick in Stick::ALL {
        let key = r.item_key(&format!("{MOD_ID}:{}", stick.id()));
        r.item_part(key, Chalk)
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let _ = DOWN.set(view.play_to_client_typed::<Page>(
        PayloadId("trailbound:edit".into()),
        |p, _| {
            if p.valid() {
                editor::open(p)
            }
            Ok(())
        },
    ));
    let _ = UP.set(view.play_to_server_typed::<Page>(
        PayloadId("trailbound:save".into()),
        |p, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            if p.valid() {
                queue(player.uuid(), Deed::Save(p))
            }
            Ok(())
        },
    ));
}
pub fn send(h: &mut dyn ClientHost, p: &Page) {
    if let Some(up) = UP.get() {
        let _ = up.send(h, p);
    }
}
struct Chalk;
#[mod_api::horizon_part]
impl ItemPart for Chalk {
    fn use_on(&self, host: HostSide, e: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(_) = host {
            queue(e.player, Deed::Mark(e.hand, e.pos, e.face))
        }
        Some(InteractionResult::Success)
    }
}
fn target(
    h: &dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    hand: Hand,
    pos: Pos,
    normal: Pos,
) -> Option<(Surface, u8)> {
    let stack = LivingRef::new(p.entity()).hand_item(h, hand)?;
    let ink = ink(h, &stack)?;
    let center = pos.map(|x| x as f64 + 0.5);
    if distance(p.entity().eye_position(h)?, center) > 6.0
        || !p.may_build(h)?
        || !p.may_interact(h, pos)?
    {
        return None;
    }
    let block = l.block(h, pos)?.id(h).to_string();
    let mut face = NORMALS.iter().position(|n| *n == normal)?;
    let kind = if crate::crystal::sign(&block) {
        let facing = l.block_property(h, pos, "facing")?;
        face = 2 + ["south", "west", "north", "east"]
            .iter()
            .position(|v| *v == facing)?;
        if block.ends_with("_left") {
            5
        } else if block.ends_with("mine_sign") {
            4
        } else if l.block_property(h, pos, "points")? == "left" {
            POST_LEFT
        } else {
            POST
        }
    } else {
        if l.block_face_sturdy(h, pos, FACES[face], SupportType::Full) != Some(true) {
            return None;
        }
        match face {
            0 => 1,
            1 => 2,
            _ => 0,
        }
    };
    Some((
        Surface {
            pos,
            face: face as u8,
            kind,
            block,
        },
        ink,
    ))
}
fn existing(h: &mut dyn ServerHost, s: &Surface) -> Option<Page> {
    MARKS
        .get_existing(h, s.holder())
        .ok()??
        .into_iter()
        .find(|m| m.site == *s)
        .map(|m| m.page)
}
/// Whether a hand drawing covers what the sign at `pos` shows.
pub fn drawn_on(h: &mut dyn ServerHost, pos: Pos) -> bool {
    let holder = Holder::Chunk([pos[0] >> 4, pos[2] >> 4]);
    matches!(MARKS.get_existing(h, holder), Ok(Some(marks)) if marks.iter().any(|m| m.site.pos == pos))
}
/// Takes every drawing off the block at `pos`. False when it had none.
pub fn wipe(h: &mut dyn ServerHost, pos: Pos) -> bool {
    let holder = Holder::Chunk([pos[0] >> 4, pos[2] >> 4]);
    let Ok(Some(mut marks)) = MARKS.get_existing(h, holder) else {
        return false;
    };
    let before = marks.len();
    marks.retain(|m| m.site.pos != pos);
    marks.len() != before && store(h, holder, marks)
}
/// Moves a drawing along when its signpost turns to the other side.
pub fn turn(h: &mut dyn ServerHost, pos: Pos, left: bool) {
    let holder = Holder::Chunk([pos[0] >> 4, pos[2] >> 4]);
    let Ok(Some(mut marks)) = MARKS.get_existing(h, holder) else {
        return;
    };
    let kind = if left { POST_LEFT } else { POST };
    let mut moved = false;
    for m in marks.iter_mut().filter(|m| m.site.pos == pos) {
        moved |= m.site.kind != kind;
        (m.site.kind, m.page.kind) = (kind, kind);
    }
    if moved {
        store(h, holder, marks);
    }
}
fn store(h: &mut dyn ServerHost, holder: Holder, marks: Vec<Mark>) -> bool {
    if marks.is_empty() {
        MARKS.remove(h, holder).is_ok()
    } else {
        MARKS.set(h, holder, marks).is_ok()
    }
}
fn commit(
    h: &mut dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    hand: Hand,
    site: Surface,
    mut page: Page,
) {
    let holder = site.holder();
    let Ok(old) = MARKS.get_existing(h, holder) else {
        return;
    };
    let mut all = old.unwrap_or_default();
    let old = all.extract_if(.., |m| m.site == site).last();
    let old = old.map(|m| m.page);
    // Both stamps and editor pages are in world coordinates here. Preserve
    // the old preset and rotation if no pixel actually changed.
    let Some(wanted) = edit_sticks(&page, old.as_ref()) else {
        return;
    };
    let at = site.center();
    page.serial = 0;
    if page.pixels.iter().any(|v| *v > 0) {
        if all.len() >= LIMIT {
            say(h, p, "full", vec![]);
            return;
        }
        all.push(Mark {
            site: site.clone(),
            page: page.clone(),
        });
    }
    // Inventory writes are transactional. Save the chunk last so a refused
    // save rolls wear back and a refused slot write leaves the page alone.
    let saved = h.transaction(|h, _| {
        if !wanted.is_empty() {
            let held = match hand {
                Hand::Main => p.selected_slot(h).ok_or(())? as u32,
                Hand::Off => 40,
            };
            let slots = p.inventory_slots(h).ok_or(())?;
            let sticks = select_sticks(&wanted, held, &slots, |s| stick(h, s)).ok_or(())?;
            if !p.has_infinite_materials(h).ok_or(())? {
                for (slot, stick) in sticks {
                    let remaining = stick.hurt_and_break(h, l, 1, Some(p)).map_err(|_| ())?;
                    p.set_inventory_slot(h, slot, remaining).map_err(|_| ())?;
                }
            }
        }
        store(h, holder, all).then_some(()).ok_or(())
    });
    if saved.is_ok() {
        if page.pixels.iter().any(|v| *v > 0) {
            drawn(h, p, &site, old.as_ref(), &page);
        }
        // Track the new support even before the next residency query.
        lock(&SITES)
            .entry(h.dimension())
            .or_default()
            .insert(site.pos);
        sound(h, l, at, "minecraft:item.book.page_turn")
    } else {
        say(h, p, "changed", vec![])
    }
}
pub fn mark(h: &mut dyn ServerHost, l: LevelRef, p: PlayerRef, hand: Hand, pos: Pos, normal: Pos) {
    let Some((site, ink)) = target(h, l, p, hand, pos, normal) else {
        say(h, p, "unsuitable", vec![]);
        return;
    };
    let turns = surface_turn(site.kind, p.entity().rotation(h).map_or(180., |r| r[0]));
    let old = existing(h, &site);
    let mut page = old.clone().unwrap_or_else(|| Page::blank(site.kind, ink));
    if p.entity().is_shift_key_down(h) == Some(true) {
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        page.ink = ink;
        page.rotate_pixels((4 - turns) % 4);
        page.serial = serial;
        lock(&SESSIONS).insert(
            p.uuid(),
            Session {
                ink,
                surface_turn: turns,
                site,
                level: l,
                hand,
                old,
                serial,
            },
        );
        if let Some(down) = DOWN.get() {
            let _ = down.send(h, p, &page);
        }
    } else {
        left(p.uuid());
        page.cycle(ink);
        page.rotate_pixels(turns);
        commit(h, l, p, hand, site, page)
    }
}
pub fn save(h: &mut dyn ServerHost, l: LevelRef, p: PlayerRef, mut page: Page) {
    let session = {
        let mut sessions = lock(&SESSIONS);
        if sessions
            .get(&p.uuid())
            .is_none_or(|s| s.serial != page.serial)
        {
            return;
        }
        sessions.remove(&p.uuid()).unwrap()
    };
    let s = session.site;
    let same = page.valid()
        && page.kind == s.kind
        && l == session.level
        && target(h, l, p, session.hand, s.pos, NORMALS[s.face as usize])
            .is_some_and(|(now, ink)| now == s && ink == session.ink)
        && existing(h, &s) == session.old;
    if !same {
        say(h, p, "changed", vec![]);
        return;
    }
    page.rotate_pixels(session.surface_turn);
    page.preset = FREE;
    page.turn = 0;
    keep_color(h, p, session.hand, page.ink);
    commit(h, l, p, session.hand, s, page);
}

/// The color picked last in the window stays on the stick, also for quick marks.
fn keep_color(h: &mut dyn ServerHost, p: PlayerRef, hand: Hand, picked: u8) {
    let living = LivingRef::new(p.entity());
    let Some(mut stack) = living.hand_item(h, hand) else {
        return;
    };
    if recolor(h, &mut stack, picked) {
        let _ = living.set_hand_item(h, hand, Some(stack));
    }
}
fn recolor(h: &dyn Host, stack: &mut ItemStack, picked: u8) -> bool {
    // A color drawn with the other stick says nothing about this one.
    stick(h, stack) == Some(Stick::of(picked))
        && ink(h, stack) != Some(picked)
        && dip(stack, picked).is_some()
}

// Which chalk the new strokes wear down, whatever the number of colors. None means unchanged.
// Erasing pixels alone changes the drawing for free.
fn edit_sticks(page: &Page, old: Option<&Page>) -> Option<Vec<Stick>> {
    let mut sticks = Vec::new();
    let mut changed = false;
    for (i, &color) in page.pixels.iter().enumerate() {
        if color != old.map_or(0, |p| p.pixels[i]) {
            if color != 0 && !sticks.contains(&Stick::of(color)) {
                sticks.push(Stick::of(color));
            }
            changed = true;
        }
    }
    changed.then_some(sticks)
}

fn select_sticks<'a, T>(
    wanted: &[Stick],
    held: u32,
    slots: &'a [(u32, T)],
    stick: impl Fn(&T) -> Option<Stick>,
) -> Option<Vec<(u32, &'a T)>> {
    wanted
        .iter()
        .map(|&wanted| {
            slots
                .iter()
                .filter(|(slot, s)| (*slot < 36 || *slot == 40) && stick(s) == Some(wanted))
                .min_by_key(|(slot, _)| *slot != held)
                .map(|(slot, s)| (*slot, s))
        })
        .collect()
}
pub fn left(player: u128) {
    lock(&SESSIONS).remove(&player);
}
pub fn closed() {
    lock(&SESSIONS).clear();
    lock(&DIRTY).clear();
    lock(&SITES).clear();
    lock(&REINDEX).clear()
}

// Keep the event cheap. Check the actual support again on load and once
// per second to repair old saves and catch changes outside Level.setBlock.
type Locations = LazyLock<Mutex<HashMap<&'static str, HashSet<Pos>>>>;
static SITES: Locations = LazyLock::new(Default::default);
static DIRTY: Locations = LazyLock::new(Default::default);
static REINDEX: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);
pub fn reindex(dimension: &str) {
    lock(&REINDEX).insert(dimension.to_owned());
}
pub fn changed(e: &BlockChangedEvent) {
    if e.old.block() == e.new.block() {
        return;
    }
    let dimension = e.dimension.key().id();
    if lock(&SITES)
        .get(dimension)
        .is_some_and(|v| v.contains(&[e.pos.x, e.pos.y, e.pos.z]))
        || lock(&REINDEX).contains(dimension)
    {
        removed(e.dimension, e.pos);
    }
}
pub fn removed(level: LevelDimension, p: BlockPos) {
    lock(&DIRTY)
        .entry(level.key().id())
        .or_default()
        .insert([p.x, p.y, p.z]);
}

fn supported(h: &dyn Host, level: LevelRef, site: &Surface) -> Option<bool> {
    if level.block(h, site.pos)?.id(h) != site.block.as_str() {
        return Some(false);
    }
    if site.kind >= 3 {
        let facing = level.block_property(h, site.pos, "facing")?;
        if matches!(site.kind, POST | POST_LEFT)
            && (level.block_property(h, site.pos, "points")? == "left") != (site.kind == POST_LEFT)
        {
            return Some(false);
        }
        return Some(
            ["south", "west", "north", "east"]
                .iter()
                .position(|v| *v == facing)
                .is_some_and(|i| i + 2 == site.face as usize),
        );
    }
    level.block_face_sturdy(h, site.pos, FACES[site.face as usize], SupportType::Full)
}

fn purge(
    marks: &mut Vec<Mark>,
    removed: &HashSet<Pos>,
    mut valid: impl FnMut(&Surface) -> Option<bool>,
) {
    // A block replaced with the same material before the next tick is new.
    // Unknown support (e.g. unloaded chunk) is never evidence of removal.
    marks.retain(|m| !removed.contains(&m.site.pos) && valid(&m.site) != Some(false));
}

pub fn cleanup(h: &mut dyn ServerHost, l: LevelRef) {
    let dimension = h.dimension();
    let removed = lock(&DIRTY).remove(dimension).unwrap_or_default();
    let audit = lock(&REINDEX).remove(dimension) || l.game_time(h).is_some_and(|t| t % 20 == 0);
    if removed.is_empty() && !audit {
        return;
    }
    let chunk_of = |p: &Pos| [p[0] >> 4, p[2] >> 4];
    let mut chunks: HashSet<_> = removed.iter().map(chunk_of).collect();
    if audit && let Ok(rows) = h.query(&MARKS) {
        // Borrow pages for inspection. Clone a chunk only if a mark needs removing.
        let mut tracked = HashSet::new();
        for row in rows.iter().flatten() {
            for mark in row.value {
                let site = &mark.site;
                tracked.insert(site.pos);
                if supported(h, l, site) == Some(false) {
                    chunks.insert(chunk_of(&site.pos));
                }
            }
        }
        lock(&SITES).insert(dimension, tracked);
    }
    for chunk in chunks {
        let holder = Holder::Chunk(chunk);
        let Ok(Some(mut marks)) = MARKS.get_existing(h, holder) else {
            continue;
        };
        let before = marks.len();
        purge(&mut marks, &removed, |site| supported(h, l, site));
        if marks.len() == before {
            continue;
        }
        let faces: HashSet<_> = marks.iter().map(|m| (m.site.pos, m.site.face)).collect();
        if store(h, holder, marks) {
            // Also publish removal of the last drawing to current watchers.
            let _ = MARKS.sync_data(h, holder);
            if let Ok(Some(mut authors)) = AUTHORS.get_existing(h, holder) {
                authors.retain(|&(pos, face, _)| faces.contains(&(pos, face)));
                let _ = AUTHORS.set(h, holder, authors);
            }
        } else {
            lock(&DIRTY)
                .entry(dimension)
                .or_default()
                .extend(removed.iter().filter(|pos| chunk_of(pos) == chunk));
            reindex(dimension);
        }
    }
}

fn point(site: &Surface, u: f64, v: f64) -> [f64; 3] {
    let mut c = site.center();
    let n = NORMALS[site.face as usize].map(f64::from);
    let (depth, shift, height, width, tall) = match site.kind {
        POST => (0.253, -0.125, 0.0625, 0.75, 0.46875),
        POST_LEFT => (0.253, 0.125, 0.0625, 0.75, 0.46875),
        4 | 5 => (
            -0.408,
            if site.kind == 4 { -0.0625 } else { 0.0625 },
            0.,
            0.75,
            0.625,
        ),
        _ => (0.503, 0., 0., 1., 1.),
    };
    let x = (u - 0.5) * width + shift;
    let y = (0.5 - v) * tall + height;
    if n[1] != 0. {
        return [c[0] + x, c[1] + n[1] * depth, c[2] - y * n[1]];
    }
    c[0] += n[0] * depth + n[2] * x;
    c[1] += y;
    c[2] += n[2] * depth - n[0] * x;
    c
}
// Full blocks store light outside the clicked face. Signs are non-solid
// and receive light in their own cell, including wall-mounted arrows.
fn light_cell(site: &Surface) -> Pos {
    if site.kind >= 3 {
        site.pos
    } else {
        let n = NORMALS[site.face as usize];
        std::array::from_fn(|i| site.pos[i] + n[i])
    }
}
fn geometry(m: &Mark, alpha: u8, light: u8, style: Style) -> Vec<PipelineQuad> {
    let mut quads = vec![];
    let (w, h) = m.page.size();
    let mut rect = |x: usize, y: usize, width: usize, height: usize, col, uv| {
        let pt = |xx, yy| point(&m.site, xx as f64 / w as f64, yy as f64 / h as f64);
        let [a, b, c, d] = [
            pt(x, y),
            pt(x, y + height),
            pt(x + width, y + height),
            pt(x + width, y),
        ];
        quads.push(PipelineQuad::new([a, b, c, d], uv, col));
    };
    // Replace the sign's printed motif with wood before applying freehand strokes.
    if m.site.kind >= 3 {
        let uv = crate::stroke::board_uv(m.site.kind).map(|[u, v]| [u - 2., v]);
        rect(0, 0, w, h, shade(0xffffffff, light), uv);
    }
    m.page.runs(style, |x, y, len, c, src| {
        rect(
            x,
            y,
            len,
            1,
            pigment(c, alpha, light),
            crate::stroke::uv(src),
        )
    });
    quads
}
struct Visible {
    style: Style,
    alpha: u8,
    light: u8,
    mark: Mark,
    quads: Vec<PipelineQuad>,
}
static VISIBLE: Mutex<Vec<Visible>> = Mutex::new(Vec::new());
pub fn reset() {
    lock(&VISIBLE).clear()
}
pub fn client(h: &dyn ClientHost) {
    let (Some(cam), Some(level)) = (h.camera(), h.client_session().client_level()) else {
        reset();
        return;
    };
    let Ok(rows) = h.query(&MARKS) else {
        reset();
        return;
    };
    let alpha = opacity(h);
    let style = Style::read(h);
    let darken = level.get_sky_darken(h).unwrap_or(0);
    let mut next = Vec::new();
    let mut prev = lock(&VISIBLE);
    for row in rows.iter().flatten() {
        for m in row.value {
            if distance(cam.position, m.site.center()) > 48.
                || supported(h, level, &m.site) != Some(true)
            {
                continue;
            }
            let cell = light_cell(&m.site);
            let block = level.brightness(h, LightLayer::Block, cell).unwrap_or(0);
            let sky = level.brightness(h, LightLayer::Sky, cell).unwrap_or(0);
            let light = block.max(sky - darken).clamp(0, 15) as u8;
            let old = prev.iter().position(|v| {
                v.style == style && v.light == light && v.alpha == alpha && v.mark == *m
            });
            next.push(match old {
                Some(i) => prev.swap_remove(i),
                None => Visible {
                    mark: m.clone(),
                    light,
                    alpha,
                    style,
                    quads: geometry(m, alpha, light, style),
                },
            })
        }
    }
    next.sort_by(|a, b| {
        distance(cam.position, a.mark.site.center())
            .total_cmp(&distance(cam.position, b.mark.site.center()))
    });
    *prev = next;
}
pub fn draw(h: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
    let Some(cam) = h.camera() else { return };
    let pipeline = crate::stroke::pipeline(h);
    let mut plain = Vec::new();
    for v in lock(&VISIBLE).iter() {
        let s = &v.mark.site;
        let pos = point(s, 0.5, 0.5);
        // The extracted render camera already includes eye height.
        let dot: f64 = (0..3)
            .map(|i| (cam.position[i] - pos[i]) * NORMALS[s.face as usize][i] as f64)
            .sum();
        if dot <= 0. {
            continue;
        }
        if let Some(pipeline) = pipeline {
            if e.draw.pipeline_quads(pipeline, &v.quads).is_err() {
                break;
            }
        } else {
            // Keep marks readable when a resource pack or GPU rejects the shader.
            plain.clear();
            plain.extend(v.quads.iter().map(|q| {
                let color = if q.uv[0][0] < 0. {
                    shade(0xff805333, v.light)
                } else {
                    q.color
                };
                WorldQuad::new(q.corners, color, WorldDepth::Tested)
            }));
            if e.draw.quads(&plain).is_err() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(face: u8) -> Mark {
        let kind = match face {
            0 => 1,
            1 => 2,
            _ => 0,
        };
        let mut page = Page::blank(kind, 1);
        page.stamp(face, 0);
        Mark {
            site: Surface {
                pos: [-1, 50, -17],
                face,
                kind,
                block: "minecraft:stone".to_string(),
            },
            page,
        }
    }
    #[test]
    fn breaking_a_block_purges_all_its_faces_and_never_its_neighbors() {
        let mut all: Vec<_> = (0..6).map(sample).collect();
        all[0].page = Page::blank(1, GLOW);
        all[0].page.pixels[10] = GLOW;
        let pos = all[0].site.pos;
        let mut neighbor = sample(0);
        neighbor.site.pos[0] -= 1;
        all.push(neighbor.clone());
        let mut stale = all.clone();
        purge(&mut all, &HashSet::from([pos]), |_| Some(true));
        assert_eq!(all, [neighbor.clone()]);
        purge(&mut stale, &HashSet::new(), |s| {
            (s.pos == pos).then_some(false)
        });
        assert_eq!(stale, [neighbor]);
    }
    #[test]
    fn removing_the_last_mark_publishes_a_deletion_to_watchers() {
        let mut h = mod_api::testing::FakeHost::new();
        let mark = sample(1);
        let holder = mark.site.holder();
        assert!(store(&mut h, holder, vec![mark]));
        let updates = h.attachments.take_sync_changes();
        assert_eq!(updates.len(), 1);
        assert!(updates[0].value.is_some());
        assert!(store(&mut h, holder, vec![]));
        let updates = h.attachments.take_sync_changes();
        assert_eq!(updates.len(), 1);
        assert!(updates[0].value.is_none());
        assert!(
            MARKS
                .get_existing(&mut h.attachments, holder)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn a_drawing_turns_with_its_signpost_and_leaves_the_others_alone() {
        let mut h = mod_api::testing::FakeHost::new();
        let mut mark = sample(2);
        mark.site.kind = POST;
        mark.page = Page::blank(POST, 2);
        mark.page.pixels[7] = 2;
        let mut other = mark.clone();
        other.site.pos[1] += 1;
        let (pos, holder) = (mark.site.pos, mark.site.holder());
        assert!(store(&mut h, holder, vec![mark.clone(), other.clone()]));
        turn(&mut h, pos, true);
        let all = MARKS
            .get_existing(&mut h.attachments, holder)
            .unwrap()
            .unwrap();
        assert_eq!((all[0].site.kind, all[0].page.kind), (POST_LEFT, POST_LEFT));
        assert_eq!(all[0].page.pixels, mark.page.pixels);
        assert!(all[0].page.valid());
        assert_eq!(all[1], other);
        turn(&mut h, pos, false);
        assert_eq!(
            MARKS
                .get_existing(&mut h.attachments, holder)
                .unwrap()
                .unwrap(),
            [mark, other]
        );
    }
    #[test]
    fn separate_faces_and_negative_chunks() {
        let all: Vec<_> = (0..6).map(sample).collect();
        assert_eq!(all[0].site.holder(), Holder::Chunk([-1, -2]));
        for m in &all {
            let s = &m.site;
            let c = s.center();
            let p = point(s, 0.5, 0.5);
            for i in 0..3 {
                assert!((p[i] - c[i] - 0.503 * NORMALS[s.face as usize][i] as f64).abs() < 0.00001)
            }
        }
        let data = encode(&all).unwrap();
        let Some(Tag::ByteArray(bytes)) = data.get(&"v1".into()) else {
            panic!()
        };
        assert_eq!(decode(bytes), Some(all));
        assert!(decode(&bytes[..bytes.len() - 1]).is_none());
    }
    #[test]
    fn chalk_blends_without_dimming_glow_or_revealing_the_printed_sign() {
        for ink in 1..=5 {
            assert_eq!(pigment(ink, 255, 15), COLORS[ink as usize]);
            assert_eq!(pigment(ink, 204, 8) >> 24, 204);
            assert!(pigment(ink, 204, 4) < pigment(ink, 204, 15));
        }
        assert_eq!(pigment(6, 204, 0), pigment(6, 204, 15));
        let mut m = sample(2);
        m.page = Page::blank(3, 5);
        m.page.stamp(2, 0);
        m.site.kind = 3;
        let quads = geometry(&m, 204, 9, Style::Soft);
        assert_eq!(quads[0].color, shade(0xffffffff, 9));
        assert_eq!(
            quads[0].uv,
            [[-2., 1.], [-1.375, 1.], [-1.375, 0.], [-2., 0.]]
        );
        assert!(quads[1..].iter().all(|q| q.uv[0][0] >= 0.));
        assert!(quads[1..].iter().all(|q| q.color >> 24 == 204));
        assert_eq!(light_cell(&m.site), m.site.pos);
    }
    #[test]
    fn no_seams_inside_a_multicolor_line() {
        let mut page = Page::blank(3, 1);
        page.pixels[..6].copy_from_slice(&[1, 1, 1, 2, 2, 2]);
        let mut spans = Vec::new();
        page.runs(Style::Soft, |_, _, n, c, src| spans.push((n, c, src)));
        assert_eq!(spans.len(), 4);
        assert_eq!(spans[1], (2, 1, Style::Soft.source(1, 0, 2, 12)));
        assert_eq!(spans[2], (2, 2, Style::Soft.source(3, 0, 2, 12)));
    }
    #[test]
    fn sample_light_outside_each_block_face() {
        for (face, normal) in NORMALS.iter().enumerate() {
            let site = sample(face as u8).site;
            assert_eq!(
                light_cell(&site),
                std::array::from_fn(|i| site.pos[i] + normal[i])
            );
        }
    }
    #[test]
    fn wire_round_trip_and_sign_bounds() {
        let mut m = sample(2);
        m.site.kind = 3;
        m.page = Page::blank(3, 5);
        m.page.serial = 214;
        m.page.stamp(5, 2);
        let wire = encode_payload(&m.page, 4096).unwrap();
        assert_eq!(decode_payload::<Page>(&wire).unwrap(), m.page);
        assert!(decode_payload::<Page>(&wire[1..]).is_err());
        assert!(geometry(&m, 204, 15, Style::Soft).len() > 6);
        let [x, y, z] = point(&m.site, 0.5, 0.5);
        assert_eq!((x, y), (-0.625, 50.5625));
        assert!((z + 16.247).abs() < 0.00001);
    }
    #[test]
    fn horizontal_camera_rotation_round_trips() {
        for kind in [1, 2] {
            for yaw in [-180., -90., 0., 90., 180., 270., 360.] {
                let mut page = Page::blank(kind, 3);
                page.stamp(0, 0);
                page.pixels[0] = 6;
                let original = page.clone();
                let turns = surface_turn(kind, yaw);
                page.rotate_pixels(turns);
                if yaw == 0. {
                    assert_eq!(page.pixels.last(), Some(&6));
                }
                page.rotate_pixels((4 - turns) % 4);
                assert_eq!(page, original);
            }
        }
        assert_eq!(surface_turn(1, 90.), 3);
        assert_eq!(surface_turn(2, 90.), 1);
        assert_eq!(surface_turn(0, 0.), 0);
    }
    #[test]
    fn a_drawing_wears_each_kind_of_chalk_once_however_many_colors_it_has() {
        use Stick::{Glow, Plain};
        let mut old = Page::blank(1, 1);
        old.stamp(2, 0);
        let mut page = old.clone();
        page.ink = 4;
        page.rotate_pixels(3);
        page.rotate_pixels(1);
        assert_eq!(edit_sticks(&page, Some(&old)), None);
        page.pixels[0] = 4;
        page.pixels[1] = 2;
        assert_eq!(edit_sticks(&page, Some(&old)), Some(vec![Plain]));
        page.pixels[2] = GLOW;
        let wanted = edit_sticks(&page, Some(&old)).unwrap();
        assert_eq!(wanted, [Plain, Glow]);
        // Armor slot 38 doesn't count, and the stick in the hand goes first.
        let slots = [(0, Plain), (3, Plain), (38, Glow), (40, Glow)];
        assert_eq!(
            select_sticks(&wanted, 3, &slots, |&s| Some(s)).unwrap(),
            [(3, &Plain), (40, &Glow)]
        );
        assert!(select_sticks(&wanted, 3, &slots[..3], |&s| Some(s)).is_none());
        page.pixels.fill(0);
        assert_eq!(edit_sticks(&page, Some(&old)), Some(vec![]));
        assert_eq!(edit_sticks(&page, None), None);
    }
    #[test]
    fn each_preset_uses_one_stick() {
        for ink in 1..=GLOW {
            let mut page = Page::blank(0, ink);
            for _ in 0..FREE {
                let old = page.clone();
                page.cycle(ink);
                assert_eq!(edit_sticks(&page, Some(&old)), Some(vec![Stick::of(ink)]));
            }
        }
    }
    #[test]
    fn chalk_keeps_the_picked_color_and_its_wear() {
        use mod_api::prelude::ItemsHost;
        let mut h = mod_api::testing::FakeHost::new();
        let [plain, glow, other] = [
            "trailbound:chalk",
            "trailbound:glow_chalk",
            "minecraft:chalk",
        ]
        .map(|id| Identifier::parse(id).unwrap());
        h.registries
            .resolve_items([plain.clone(), glow.clone(), other.clone()])
            .unwrap();
        let [mut plain, mut glow, other] =
            [plain, glow, other].map(|id| ItemStack::of(h.item_key(&id).unwrap()));
        assert_eq!(ink(&h, &plain), Some(1));
        assert_eq!(ink(&h, &glow), Some(GLOW));
        assert_eq!(ink(&h, &other), None);
        plain.set_damage(7);
        assert!(!recolor(&h, &mut plain, 1), "a new stick is white already");
        for picked in [2, 3, 4, 5, 1] {
            assert!(recolor(&h, &mut plain, picked));
            assert_eq!(ink(&h, &plain), Some(picked));
            assert_eq!(ink(&h, &colored(&h, picked).unwrap()), Some(picked));
        }
        assert!(!recolor(&h, &mut plain, GLOW) && !recolor(&h, &mut glow, 2));
        assert_eq!((ink(&h, &plain), ink(&h, &glow)), (Some(1), Some(GLOW)));
        assert_eq!(plain.damage(), 7);
        assert_eq!(inks(&[Stick::Plain]), [1, 2, 3, 4, 5]);
        assert_eq!(inks(&[Stick::Glow]), [6]);
        assert_eq!(inks(&[Stick::Glow, Stick::Plain]), [1, 2, 3, 4, 5, 6]);
    }
    #[test]
    fn joining_in_needs_new_strokes_next_to_old_ones() {
        let mut old = Page::blank(0, 1);
        old.pixels[0] = 1;
        let mut new = old.clone();
        assert!(!adds_to(&old, &new));
        new.pixels[5] = 2;
        assert!(adds_to(&old, &new));
        new.pixels[0] = 0;
        assert!(!adds_to(&old, &new), "a new drawing in its place");
    }

    #[test]
    fn cycles_rotates_and_rejects_bad_pixels() {
        for kind in 0..=POST_LEFT {
            let mut p = Page::blank(kind, 1);
            for n in 0..=8 {
                p.cycle(3);
                assert_eq!(p.preset, n % 8);
                assert!(p.valid() && p.pixels.contains(&3));
            }
            let arrow = p.pixels.clone();
            p.stamp(0, 0);
            let original = p.pixels.clone();
            assert_eq!(arrow == original, kind != POST_LEFT);
            p.stamp(0, 1);
            assert_ne!(original, p.pixels);
            p.stamp(0, 4);
            assert_eq!(original, p.pixels);
            p.pixels[0] = 255;
            assert!(!p.valid());
            p.pixels.pop();
            assert!(!p.valid());
        }
    }
}
