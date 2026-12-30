//! The microphone on the screen, the list of those who talk and the mark over their heads.

use std::sync::{Arc, Mutex, PoisonError};

use crate::MOD_ID;
use mod_api::{
    ClientHost, DrawContext, GuiDraw, GuiLayer, GuiLayerPlacement, RenderNameTagEvent, SubmitCustomGeometryEvent,
    WorldDepth, WorldQuad,
};
use voxtrail_audio::dsp::ear::Head;
use voxtrail_audio::packet::Effort;
use voxtrail_audio::screen::{Needle, Roll, STEPS};
use voxtrail_audio::tuning::{OFFLINE_TICKS, TROUBLE_TICKS};

use super::link::Status;
use super::{keys, link, mic, settings, speaker};

const LAYER: &str = "voxtrail:voice";
const HOTBAR: &str = "minecraft:hotbar";
/// Half of the fishing panel, which takes the hotbar's place.
const PANEL: f32 = 150.0;
/// The chat ends this far above the bottom of the screen.
const CHAT: f32 = 38.0;
const ROW: f32 = 11.0;
const ICON: f32 = 16.0;

pub const LIT: u32 = 0xFF60_D054;
pub const UNLIT: u32 = 0xFF32_343E;

/// What the microphone on the screen says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Talk,
    Whisper,
    Shout,
    Muted,
    Deafened,
    Offline,
    Trouble,
}

impl Sign {
    /// The picture, and the one that fills the microphone from below with the level of the voice.
    fn sprites(self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::Talk => ("talk", Some("talk_level")),
            Self::Whisper => ("whisper", Some("whisper_level")),
            Self::Shout => ("shout", Some("shout_level")),
            Self::Muted => ("muted", None),
            Self::Deafened => ("deafened", None),
            Self::Offline => ("offline", None),
            Self::Trouble => ("trouble", None),
        }
    }
}

/// Somebody who talks.
#[derive(Clone, Debug)]
pub struct Row {
    pub speaker: u32,
    pub player: u128,
    pub name: String,
    pub step: u8,
}

/// All that is drawn, made once per tick.
#[derive(Clone, Default)]
struct Picture {
    sign: Option<Sign>,
    step: u8,
    /// Everybody who talks; `list` and `marks` say where they are shown.
    rows: Vec<Row>,
    list: bool,
    marks: bool,
    /// The line of the chat is open and takes the lowest place.
    writing: bool,
}

struct State {
    picture: Arc<Picture>,
    needle: Needle,
    roll: Roll,
    /// Ticks for which there is no connection, and no microphone.
    waited: u32,
    failed: u32,
    /// Whose name tags were drawn since the last frame.
    tags: Vec<u32>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    f(state.get_or_insert_with(|| State {
        picture: Arc::default(),
        needle: Needle::default(),
        roll: Roll::default(),
        waited: 0,
        failed: 0,
        tags: Vec::new(),
    }))
}

/// Those who talk now, in the order they began.
pub fn rows() -> Vec<Row> {
    with(|state| state.picture.clone()).rows.clone()
}

pub fn client_tick(host: &dyn ClientHost) {
    let settings = settings::get();
    let on = settings.on;
    let (meter, status, held) = (mic::meter(), link::status(), keys::talk());
    let failing = mic::trouble().is_some();
    let writing = host.current_screen().is_some_and(|screen| screen.id == "chat");
    let talking = if on { speaker::talking() } else { Vec::new() };
    let camera = host.camera();
    let roll = with(|state| {
        state.needle.tick(if meter.open { meter.level } else { 0.0 });
        if let Some(camera) = camera.filter(|_| on) {
            let head = Head { at: camera.position, yaw: camera.yaw, pitch: camera.pitch };
            let partial = f64::from(camera.partial_tick.clamp(0.0, 1.0));
            state.roll.tick(&talking, &head, |id| speaker::mouth_in_sight(host, id, partial));
        } else {
            state.roll.0.clear();
        }
        state.waited = if status == Status::Connecting { state.waited.saturating_add(1) } else { 0 };
        state.failed = if failing { state.failed.saturating_add(1) } else { 0 };
        state.roll.clone()
    });
    let rows = roll.0.iter().filter_map(|line| {
        let who = link::who(line.speaker)?;
        Some(Row { speaker: line.speaker, player: who.player, name: who.name, step: line.needle.step() })
    });
    let rows = rows.collect();
    with(|state| {
        let sign = match status {
            _ if !on => None,
            Status::Off => held.then_some(Sign::Offline),
            _ if keys::deafened() => Some(Sign::Deafened),
            _ if keys::muted() => Some(Sign::Muted),
            Status::Connecting => (held || state.waited > OFFLINE_TICKS).then_some(Sign::Offline),
            // It isn't left there for good: some have no microphone and only listen.
            _ if failing => (held || state.failed < TROUBLE_TICKS).then_some(Sign::Trouble),
            _ if held || meter.open => Some(match meter.effort {
                _ if keys::whisper() => Sign::Whisper,
                Effort::Whisper => Sign::Whisper,
                Effort::Talk => Sign::Talk,
                Effort::Shout => Sign::Shout,
            }),
            _ => None,
        };
        // Off means off, except for what the player has to know: that nobody hears them.
        let sign = sign.filter(|sign| settings.icon || !matches!(sign, Sign::Talk | Sign::Whisper | Sign::Shout));
        state.picture = Arc::new(Picture {
            sign,
            step: state.needle.step(),
            rows,
            list: settings.list,
            marks: settings.marks,
            writing,
        });
    });
}

pub fn closed() {
    *STATE.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Belongs to `register_gui_layers`. The game hides it with the rest of the screen on F1.
pub fn layers(layers: &mut Vec<GuiLayer>) {
    layers.push(GuiLayer { id: LAYER.into(), placement: GuiLayerPlacement::Above(HOTBAR.into()) });
}

/// Belongs to `gui_layer_draw`: the microphone beside the hotbar, and everybody who talks in the corner under the chat.
pub fn draw(host: &dyn ClientHost, layer: &str, draw: &mut dyn DrawContext) {
    if layer != LAYER {
        return;
    }
    let picture = with(|state| state.picture.clone());
    let rows: &[Row] = if picture.list { &picture.rows } else { &[] };
    if picture.sign.is_none() && rows.is_empty() {
        return;
    }
    let [w, h] = draw.size();
    let mut right = match host.hud_layer_bounds(HOTBAR) {
        Some([x, ..]) => x.min(w / 2.0 - 91.0),
        None => w / 2.0 - PANEL,
    };
    let mut bottom = h - if picture.writing { 16.0 } else { 3.0 };
    let mut top = h - CHAT;
    if right < ICON + 8.0 {
        // Something wide lies there: over it.
        (right, bottom, top) = (w / 2.0, h - 92.0, h - 92.0 - 3.0 * ROW);
    }
    let right = (right - 4.0 - ICON).floor();
    if let Some(sign) = picture.sign {
        let y = (bottom - ICON).floor() + if picture.writing { 0.0 } else { 1.0 };
        icon(draw, sign, picture.step, [right, y]);
    }
    let room = right - 8.0;
    let fits = (((bottom - top) / ROW).floor() as usize).max(1);
    let more = rows.len().saturating_sub(fits);
    let shown = if more > 0 { fits - 1 } else { rows.len() };
    let lines = shown + usize::from(more > 0);
    let mut y = (bottom - lines as f32 * ROW + 2.0).floor();
    for row in &rows[..shown] {
        speaking(draw, row, [4.0, y], room);
        y += ROW;
    }
    if more > 0 {
        draw.text(&format!("+{}", more + 1), [15.0, y], 0xFFFF_FFFF, true);
    }
}

fn icon(draw: &mut dyn DrawContext, sign: Sign, step: u8, [x, y]: [f32; 2]) {
    let (name, level) = sign.sprites();
    draw.sprite(&format!("{MOD_ID}:voice/{name}"), [0.0, 0.0, ICON, ICON], [x, y, ICON, ICON], None);
    if let Some(level) = level.filter(|_| step > 0) {
        let (up, full) = (f32::from(step), f32::from(STEPS));
        let from = [0.0, full - up, 4.0, up];
        draw.sprite(&format!("{MOD_ID}:voice/{level}"), from, [x + 6.0, y + 3.0 + full - up, 4.0, up], None);
    }
}

/// The level, the head and the name, no wider than `room`.
fn speaking(draw: &mut dyn DrawContext, row: &Row, [x, y]: [f32; 2], room: f32) {
    let name = cut(draw, &row.name, room - 15.0);
    let wide = if name.is_empty() { 13.0 } else { 16.0 + draw.text_width(&name) };
    draw.fill([x - 1.0, y - 1.0, wide, 10.0], 0x8000_0000);
    bar(draw, [x, y], row.step);
    head(draw, row.player, [x + 3.0, y]);
    draw.text(&name, [x + 13.0, y], 0xFFFF_FFFF, true);
}

/// How loud somebody is: two pixels wide, as high as a head.
pub fn bar(draw: &mut dyn DrawContext, [x, y]: [f32; 2], step: u8) {
    let up = (f32::from(step) * 8.0 / f32::from(STEPS)).round();
    draw.fill([x, y, 2.0, 8.0 - up], UNLIT);
    draw.fill([x, y + 8.0 - up, 2.0, up], LIT);
}

pub fn head(draw: &mut dyn DrawContext, player: u128, [x, y]: [f32; 2]) {
    let face = GuiDraw::PlayerFace {
        uuid: player,
        x: x as i32,
        y: y as i32,
        size: 8,
        hat: true,
        flip: false,
        color: 0xFFFF_FFFF,
    };
    let _ = draw.gui_paint(&[face]);
}

/// As much of a name as fits.
pub fn cut(draw: &dyn DrawContext, name: &str, room: f32) -> String {
    if draw.text_width(name) <= room {
        return name.to_owned();
    }
    let mut short: String = name.to_owned();
    while short.pop().is_some() {
        let dotted = format!("{}…", short.trim_end());
        if short.chars().count() > 1 && draw.text_width(&dotted) <= room {
            return dotted;
        }
    }
    String::new()
}

/// The mark over a head, a letter for each pixel: `#` the edge, `w` the speaker, `1` and `2` the waves.
const MARK: [&str; 9] = [
    "....##....",
    "...#w#.##.",
    "####w##2#.",
    "#wwww#1#2#",
    "#wwww#1#2#",
    "#wwww#1#2#",
    "####w##2#.",
    "...#w#.##.",
    "....##....",
];
/// Blocks in a pixel of a name tag.
const PIXEL: f64 = 0.025;

/// Belongs to `render_name_tag`. Whoever has their name shown can have a mark too: this keeps it off those who sneak
/// far away, are invisible, or are hidden with F1.
pub fn name_tag(_: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
    if event.visible && event.kind == "minecraft:player" {
        with(|state| {
            if state.picture.marks && !state.picture.rows.is_empty() && state.tags.len() < 64 {
                state.tags.push(event.entity_id);
            }
        });
    }
}

/// Belongs to `submit_custom_geometry`: a speaker over the name of everybody who talks.
pub fn shapes(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let (picture, tags) = with(|state| (state.picture.clone(), std::mem::take(&mut state.tags)));
    if tags.is_empty() {
        return;
    }
    let Some(camera) = host.camera() else { return };
    let (yaw, pitch) = (f64::from(camera.yaw).to_radians(), f64::from(camera.pitch).to_radians());
    let right = [-yaw.cos(), 0.0, -yaw.sin()];
    let up = [-yaw.sin() * pitch.sin(), pitch.cos(), yaw.cos() * pitch.sin()];
    let mut quads = Vec::new();
    // The number of a speaker is that of their body.
    for row in picture.rows.iter().filter(|row| tags.contains(&row.speaker)) {
        let Some(entity) = host.entity(row.speaker) else { continue };
        let (Some(feet), Some(now), Some(eye)) =
            (entity.position_at(host, event.view.partial_tick), entity.position(host), entity.eye_position(host))
        else {
            continue;
        };
        // A name hangs half a block over the head, and the head ends about 0.18 over the eyes.
        let base = [feet[0], feet[1] + (eye[1] - now[1]) + 0.68 + 2.0 * PIXEL, feet[2]];
        // Another player's pose isn't told here, only how high the eyes are.
        let sneaks = (1.0..1.45).contains(&(eye[1] - now[1]));
        let waves = u8::from(row.step > 0) + u8::from(row.step > STEPS / 2);
        for (color, [x, y, long]) in runs(waves) {
            let corner = |i: f64, j: f64| {
                let (i, j) = ((i - MARK[0].len() as f64 / 2.0) * PIXEL, (MARK.len() as f64 - j) * PIXEL);
                std::array::from_fn(|n| base[n] + right[n] * i + up[n] * j)
            };
            let [a, b, c, d] = [corner(x, y), corner(x, y + 1.0), corner(x + long, y + 1.0), corner(x + long, y)];
            for corners in [[a, b, c, d], [d, c, b, a]] {
                if !sneaks {
                    quads.push(WorldQuad::new(corners, color & 0x50FF_FFFF, WorldDepth::ThroughWalls));
                }
                quads.push(WorldQuad::new(corners, color, WorldDepth::Tested));
            }
        }
    }
    let _ = event.draw.quads(&quads);
}

/// The mark as strips of one colour: `[x, y, length]` in pixels.
fn runs(waves: u8) -> Vec<(u32, [f64; 3])> {
    let mut runs: Vec<(u32, [f64; 3])> = Vec::new();
    for (y, line) in MARK.iter().enumerate() {
        let mut last = '.';
        for (x, c) in line.chars().enumerate() {
            let color = match c {
                '#' => 0xFF16_141C,
                'w' => 0xFFF4_F6F8,
                '1' if waves > 0 => LIT,
                '2' if waves > 1 => LIT,
                _ => 0xFF50_545F,
            };
            if c == last {
                if let Some((_, [_, _, long])) = runs.last_mut().filter(|_| c != '.') {
                    *long += 1.0;
                }
            } else if c != '.' {
                runs.push((color, [x as f64, y as f64, 1.0]));
            }
            last = c;
        }
    }
    runs
}
