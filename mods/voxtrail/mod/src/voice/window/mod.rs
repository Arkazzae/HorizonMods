//! In-game settings, opened with the voice menu key.

mod pages;
mod paint;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::MOD_ID;
use mod_api::{ClientHost, DrawContext, ModToast, SoundPlay, Text};
use voxtrail_audio::screen::Needle;
use voxtrail_audio::settings::{LOUDEST, STRONGEST, Settings};
use voxtrail_audio::tuning::RANGE;

use super::keys::{self, Key};
use super::link::Status;
use super::speaker::Stage;
use super::{link, mic, server, settings, speaker};

const GAP: f32 = 10.0;
const HIGH: f32 = 20.0;
/// From one row to the next, as in the game's options.
const PITCH: f32 = 24.0;

const WHITE: u32 = 0xFFFF_FFFF;
const GREY: u32 = 0xFFB3_C6CD;
const YELLOW: u32 = 0xFFFF_D640;

const STAGES: [(Stage, &str); 6] = [
    (Stage::Here, "here"),
    (Stage::Hut, "hut"),
    (Stage::Cave, "cave"),
    (Stage::Cathedral, "cathedral"),
    (Stage::Water, "water"),
    (Stage::Radio, "radio"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Page {
    #[default]
    Microphone,
    Sound,
    Players,
    Other,
    Host,
}

impl Page {
    const ALL: [Self; 5] = [Self::Microphone, Self::Sound, Self::Players, Self::Other, Self::Host];

    /// Part of the key of its name.
    fn id(self) -> &'static str {
        match self {
            Self::Microphone => "microphone",
            Self::Sound => "sound",
            Self::Players => "players",
            Self::Other => "other",
            Self::Host => "host",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Button {
    On,
    Microphone,
    Mode,
    LevelOut,
    Denoise,
    MuteMe,
    MuteAll,
    GameSounds,
    Facing,
    Place,
    Listen,
    MutePlayer(u128),
    ShowIcon,
    ShowList,
    ShowMarks,
    Reset,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Slider {
    Sensitivity,
    Volume,
    Echo,
    GameEcho,
    Walls,
    Disguise,
    Player(u128),
    /// Of the world that the player hosts.
    Range,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    Slider(Slider, [f32; 4]),
    /// Where on the handle it was taken.
    Scroller(f32),
}

/// Something in the window, where it was drawn last.
#[derive(Clone, Debug)]
enum Part {
    Tab(Page),
    Heading(String),
    Button(Button, String),
    /// Only a picture on the button.
    Icon(Button, &'static str),
    Slider(Slider, String, f32),
    Meter,
    Player {
        player: u128,
        name: String,
        step: u8,
    },
    Note(String, u32),
}

#[derive(Clone, Debug)]
struct Placed {
    rect: [f32; 4],
    part: Part,
    active: bool,
    tip: Option<String>,
}

#[derive(Default)]
struct Ui {
    page: Page,
    scroll: f32,
    /// How far the page can go, and the place it is seen through.
    longest: f32,
    list: [f32; 4],
    scroller: Option<[f32; 4]>,
    drag: Option<Drag>,
    parts: Vec<Placed>,
    place: usize,
    needle: Needle,
    /// The microphones there are.
    devices: Vec<String>,
    /// How loud players were before they were muted here.
    before: BTreeMap<u128, f32>,
    /// The button that resets everything was pressed once.
    sure: bool,
}

impl Ui {
    /// Puts the top of the scroller's handle at `y`.
    fn scroll_to(&mut self, y: f32) {
        if let Some([_, _, _, high]) = self.scroller {
            self.scroll = ((y - self.list[1]) / (self.list[3] - high).max(1.0) * self.longest).clamp(0.0, self.longest);
        }
    }
}

static UI: Mutex<Option<Ui>> = Mutex::new(None);
/// The page that was open last, and the place of the test: whoever tries a slider in the game comes back to it.
static LAST: Mutex<(Page, usize)> = Mutex::new((Page::Microphone, 0));
/// Asked for by a click, done on the next tick or frame, which are allowed to.
static CLOSE: AtomicBool = AtomicBool::new(false);

fn lock() -> MutexGuard<'static, Option<Ui>> {
    UI.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn shows_meter() -> bool {
    lock().as_ref().is_some_and(|ui| ui.page == Page::Microphone)
}

fn is_open(host: &dyn ClientHost) -> bool {
    lock().is_some() && host.mod_screen() == Some(MOD_ID)
}

pub fn toggle(host: &mut dyn ClientHost) {
    if is_open(host) {
        host.mod_screen_close(MOD_ID);
    } else if host.current_screen().is_none() {
        open(host);
    }
}

fn open(host: &mut dyn ClientHost) {
    if !host.mod_screen_open(MOD_ID) {
        return;
    }
    settings::change(|s| s.hinted = true);
    let (page, place) = *LAST.lock().unwrap_or_else(PoisonError::into_inner);
    *lock() = Some(Ui { page, place, ..Ui::default() });
    CLOSE.store(false, Ordering::Relaxed);
}

/// Belongs to `screen_closing`.
pub fn closing() {
    if let Some(ui) = lock().take() {
        *LAST.lock().unwrap_or_else(PoisonError::into_inner) = (ui.page, ui.place);
        speaker::test(None);
        server::keep_range();
    }
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if is_open(host) {
        let (level, devices) = (mic::meter().level, mic::devices());
        if let Some(ui) = lock().as_mut() {
            ui.needle.tick(level);
            ui.devices = devices;
        }
    }
    if CLOSE.swap(false, Ordering::Relaxed) && is_open(host) {
        host.mod_screen_close(MOD_ID);
    }
    hint(host);
}

/// Tells once which keys to press, in the first world where anybody can hear it.
fn hint(host: &mut dyn ClientHost) {
    // Let the game's join notices clear before showing the voice keys.
    static TICKS: AtomicU16 = AtomicU16::new(0);
    let now = settings::get();
    if now.hinted
        || !now.on
        || !link::has_peers()
        || !matches!(link::status(), Status::Udp | Status::Tunnel)
        || host.current_screen().is_some()
    {
        TICKS.store(0, Ordering::Relaxed);
        return;
    }
    if TICKS.fetch_add(1, Ordering::Relaxed) < 160 {
        return;
    }
    let Some(window) = keys::name(host, Key::Window) else { return };
    let text = match keys::name(host, Key::Talk) {
        Some(talk) if now.push_to_talk => say(host, "hint.hold", &[&talk, &window]),
        _ => say(host, "hint.voice", &[&window]),
    };
    let toast = ModToast::new(Text::literal(say(host, "hint", &[]))).description(Text::literal(text));
    settings::change(|s| s.hinted = true);
    let _ = host.add_toast(toast.display_time(6000).token("voice"));
}

fn say(host: &dyn ClientHost, key: &str, with: &[&str]) -> String {
    let mut text = host.translate(&format!("hud.{MOD_ID}.voice.{key}")).unwrap_or_else(|| key.to_owned());
    for (i, word) in with.iter().enumerate() {
        text = text.replace(&format!("%{}$s", i + 1), word);
    }
    text
}

fn inside([x, y, w, h]: [f32; 4], [mx, my]: [f32; 2]) -> bool {
    mx >= x && my >= y && mx < x + w && my < y + h
}

/// Belongs to `screen_render_post`.
pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
    if host.mod_screen() != Some(MOD_ID) {
        return;
    }
    // Out of the lock while the game is called.
    let Some(mut ui) = lock().take() else { return };
    match ui.drag {
        Some(Drag::Slider(slider, rect)) => slide(slider, rect, mouse[0]),
        Some(Drag::Scroller(at)) => ui.scroll_to(mouse[1] - at),
        None => {}
    }
    paint::paint(host, draw, &mut ui, mouse);
    *lock() = Some(ui);
}

/// Belongs to `screen_mouse_button_pressed_pre`: whether the window took it.
pub fn pressed(host: &dyn ClientHost, mouse: [f32; 2], button: i32, shift: bool) -> bool {
    if !is_open(host) {
        return false;
    }
    if button != 0 {
        return true;
    }
    let hit = {
        let mut guard = lock();
        let Some(ui) = guard.as_mut() else { return true };
        if let Some([x, y, w, h]) = ui.scroller.filter(|[x, _, w, _]| inside([*x, ui.list[1], *w, ui.list[3]], mouse)) {
            // Beside the handle: it comes to the pointer.
            let at = if inside([x, y, w, h], mouse) { mouse[1] - y } else { h / 2.0 };
            ui.drag = Some(Drag::Scroller(at));
            return true;
        }
        let hit = ui.parts.iter().rev().find(|p| {
            let fixed = matches!(p.part, Part::Button(Button::Done, _) | Part::Tab(..));
            p.active && (fixed || inside(ui.list, mouse)) && inside(p.rect, mouse)
        });
        let hit = hit.map(|p| (p.rect, p.part.clone()));
        if let Some((rect, Part::Slider(slider, ..))) = hit {
            ui.drag = Some(Drag::Slider(slider, rect));
        }
        // Anything else than the same button again means no.
        ui.sure &= matches!(hit, Some((_, Part::Button(Button::Reset, _))));
        hit
    };
    match hit {
        Some((rect, Part::Slider(slider, ..))) => slide(slider, rect, mouse[0]),
        Some((_, Part::Button(button, _) | Part::Icon(button, _))) => {
            click(host);
            push(button, shift);
        }
        Some((_, Part::Tab(page))) => {
            click(host);
            if let Some(ui) = lock().as_mut() {
                (ui.page, ui.scroll) = (page, 0.0);
            }
        }
        _ => {}
    }
    true
}

/// Belongs to `screen_mouse_button_released_pre`.
pub fn released(host: &dyn ClientHost, mouse: [f32; 2]) {
    let drag = {
        let mut guard = lock();
        let Some(ui) = guard.as_mut() else { return };
        let drag = ui.drag.take();
        if let Some(Drag::Scroller(at)) = drag {
            ui.scroll_to(mouse[1] - at);
        }
        drag
    };
    if let Some(Drag::Slider(slider, rect)) = drag {
        slide(slider, rect, mouse[0]);
        click(host);
        if slider == Slider::Range {
            server::keep_range();
        }
    }
}

/// Belongs to `screen_mouse_scrolled_pre`.
pub fn scrolled(host: &dyn ClientHost, lines: f64) -> bool {
    if !is_open(host) {
        return false;
    }
    if let Some(ui) = lock().as_mut() {
        ui.scroll = (ui.scroll - lines as f32 * PITCH / 2.0).clamp(0.0, ui.longest);
    }
    true
}

fn click(host: &dyn ClientHost) {
    host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
}

fn slide(slider: Slider, [x, _, w, _]: [f32; 4], mouse: f32) {
    let value = ((mouse - (x + 4.0)) / (w - 8.0)).clamp(0.0, 1.0);
    let hundredths = (value * 100.0).round() / 100.0;
    // What goes over "as it is" goes in steps of five, so that this is easy to find again.
    let fives = |most: f32| (value * most * 20.0).round() / 20.0;
    if slider == Slider::Range {
        let [least, most] = RANGE;
        return server::set_range(((least + value * (most - least)) * 10.0).round() / 10.0);
    }
    settings::change(|s| match slider {
        Slider::Sensitivity => s.sensitivity = (value * 100.0).round() as u8,
        Slider::Volume => s.volume = fives(LOUDEST),
        Slider::Echo => s.echo = hundredths,
        Slider::GameEcho => s.game_echo = hundredths,
        Slider::Walls => s.walls = hundredths,
        Slider::Disguise => s.disguise = fives(STRONGEST),
        Slider::Player(player) => set_loudness(s, player, fives(LOUDEST)),
        Slider::Range => {}
    });
}

fn set_loudness(s: &mut Settings, player: u128, loud: f32) {
    if loud == 1.0 {
        s.players.remove(&player);
    } else {
        s.players.insert(player, loud);
    }
}

fn push(button: Button, back: bool) {
    match button {
        Button::On => settings::change(|s| s.on = !s.on),
        Button::Microphone => {
            let devices = lock().as_ref().map(|ui| ui.devices.clone()).unwrap_or_default();
            let all = pages::choices(&settings::get(), &devices);
            settings::change(|s| {
                let at = all.iter().position(|name| *name == s.microphone).unwrap_or(0);
                s.microphone = all[turn(at, all.len(), back)].clone();
            });
        }
        Button::Mode => settings::change(|s| s.push_to_talk = !s.push_to_talk),
        Button::LevelOut => settings::change(|s| s.level_out = !s.level_out),
        Button::Denoise => settings::change(|s| s.denoise = !s.denoise),
        Button::MuteMe => keys::set_muted(!keys::muted()),
        Button::MuteAll => keys::set_deafened(!keys::deafened()),
        Button::GameSounds => settings::change(|s| s.game_sounds = !s.game_sounds),
        Button::Facing => settings::change(|s| s.facing = !s.facing),
        Button::ShowIcon => settings::change(|s| s.icon = !s.icon),
        Button::ShowList => settings::change(|s| s.list = !s.list),
        Button::ShowMarks => settings::change(|s| s.marks = !s.marks),
        Button::Place => {
            let place = lock().as_mut().map(|ui| {
                ui.place = turn(ui.place, STAGES.len(), back);
                ui.place
            });
            if let Some(place) = place.filter(|_| speaker::testing().is_some()) {
                speaker::test(Some(STAGES[place].0));
            }
        }
        Button::Listen => {
            let place = lock().as_ref().map_or(0, |ui| ui.place);
            speaker::test(speaker::testing().is_none().then_some(STAGES[place].0));
        }
        Button::MutePlayer(player) => {
            let loud = settings::get().players.get(&player).copied().unwrap_or(1.0);
            let new = {
                let mut guard = lock();
                let Some(ui) = guard.as_mut() else { return };
                if loud > 0.0 {
                    ui.before.insert(player, loud);
                    0.0
                } else {
                    ui.before.remove(&player).unwrap_or(1.0)
                }
            };
            settings::change(|s| set_loudness(s, player, new));
        }
        Button::Reset => {
            // The first press only asks.
            let asked = lock().as_mut().is_some_and(|ui| {
                ui.sure = !ui.sure;
                !ui.sure
            });
            if asked {
                settings::change(|s| *s = s.reset());
            }
        }
        Button::Done => CLOSE.store(true, Ordering::Relaxed),
    }
}

/// The next one of `of`, or the one before.
fn turn(at: usize, of: usize, back: bool) -> usize {
    (at + if back { of - 1 } else { 1 }) % of
}
