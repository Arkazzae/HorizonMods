//! The keys of voice chat. They work while playing and over an inventory, but not while the player writes something.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::MOD_ID;
use mod_api::{ClientHost, KeyRegistration, Registrar};

use super::{settings, window};

/// Held right now, or switched on.
static TALK: AtomicBool = AtomicBool::new(false);
static WHISPER: AtomicBool = AtomicBool::new(false);
static MUTED: AtomicBool = AtomicBool::new(false);
static DEAFENED: AtomicBool = AtomicBool::new(false);
/// A letter went into a text field and its key is still down.
static WRITING: AtomicBool = AtomicBool::new(false);
/// Keys pressed over a screen since the last tick, a bit for each.
static PRESSED: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Talk,
    Whisper,
    Mute,
    Deafen,
    Window,
}

/// None of them does anything in the ordinary game, in Horizon or while riding. They work on screens as well, where R
/// repeats a recipe or a trade; B is the emote wheel and Z the zoom.
const KEYS: [(Key, &str, &str); 5] = [
    (Key::Talk, "voice_talk", "key.keyboard.v"),
    (Key::Whisper, "voice_whisper", "key.keyboard.grave.accent"),
    (Key::Mute, "voice_mute", "key.keyboard.m"),
    (Key::Deafen, "voice_deafen", "key.keyboard.n"),
    (Key::Window, "voice_window", "key.keyboard.h"),
];

/// Screens that are for writing alone. Fields on other screens are noticed by [`typed`].
const PAPER: [&str; 7] = ["chat", "sign_editor", "book_edit", "book_sign", "command_block", "block_editor", "options"];

/// The keys as the player has them now, and which were down a moment ago.
struct Bound {
    keys: Vec<(Key, String, u32)>,
    down: [bool; KEYS.len()],
}

static BOUND: Mutex<Bound> = Mutex::new(Bound { keys: Vec::new(), down: [false; KEYS.len()] });

/// The key to talk or the one to whisper is held.
pub fn talk() -> bool {
    TALK.load(Ordering::Relaxed)
}
/// The key to whisper is held; [`talk`] is true then as well.
pub fn whisper() -> bool {
    WHISPER.load(Ordering::Relaxed)
}
/// The microphone is switched off: it is closed, not just ignored.
pub fn muted() -> bool {
    MUTED.load(Ordering::Relaxed)
}
/// Hears nobody and isn't heard.
pub fn deafened() -> bool {
    DEAFENED.load(Ordering::Relaxed)
}

pub fn set_muted(on: bool) {
    MUTED.store(on, Ordering::Relaxed);
    settings::change(|s| s.muted = on);
}
pub fn set_deafened(on: bool) {
    DEAFENED.store(on, Ordering::Relaxed);
}
pub fn start_muted(on: bool) {
    MUTED.store(on, Ordering::Relaxed);
}

/// What is printed on a key, or nothing when the player took it off.
pub fn name(host: &dyn ClientHost, key: Key) -> Option<String> {
    let (_, id, _) = KEYS.iter().find(|(k, ..)| *k == key)?;
    host.mod_input_glyph(MOD_ID, id).map(|glyph| glyph.label().to_owned()).filter(|label| !label.is_empty())
}

pub fn register(registrar: &mut dyn Registrar) {
    for (_, id, key) in KEYS {
        let label = format!("hud.{MOD_ID}.key.{id}");
        let category = format!("hud.{MOD_ID}.voice.title");
        registrar.register_key_mapping(KeyRegistration::new(id, key).label(&label).category(&category));
    }
}

/// A letter was typed on a screen, `taken` when a text field got it. Belongs to `screen_char_typed_pre`.
pub fn typed(taken: bool) {
    if taken {
        WRITING.store(true, Ordering::Relaxed);
    }
}

/// A key was pressed on a screen, which may be too short for a tick to see. Belongs to `screen_key_pressed_pre`.
pub fn screen_key(name: &str, modifiers: u32) {
    let bound = BOUND.lock().unwrap_or_else(PoisonError::into_inner);
    for (i, (key, ..)) in KEYS.iter().enumerate() {
        if bound.keys.iter().any(|(k, n, m)| k == key && n == name && modifiers & m == *m) {
            PRESSED.fetch_or(1 << i, Ordering::Relaxed);
        }
    }
}

/// Once per frame: a word shouldn't lose its beginning to the length of a tick.
pub fn frame(host: &dyn ClientHost) {
    let held = |key: Key| {
        let bound = BOUND.lock().unwrap_or_else(PoisonError::into_inner);
        bound.keys.iter().find(|(k, ..)| *k == key).map(|(_, name, modifiers)| (name.clone(), *modifiers))
    };
    let down = |key: Key| held(key).is_some_and(|(name, modifiers)| pressed(host, &name, modifiers));
    let listens = listens(host);
    let whisper = listens && down(Key::Whisper);
    WHISPER.store(whisper, Ordering::Relaxed);
    TALK.store(whisper || (listens && down(Key::Talk)), Ordering::Relaxed);
}

fn pressed(host: &dyn ClientHost, name: &str, modifiers: u32) -> bool {
    host.is_key_down(name) && host.modifiers().bits & modifiers == modifiers
}

/// The keys mean the voice now, and not letters.
fn listens(host: &dyn ClientHost) -> bool {
    host.local_player().is_some()
        && host.window_focused()
        && !WRITING.load(Ordering::Relaxed)
        && host.current_screen().is_none_or(|screen| !PAPER.contains(&screen.id.as_str()))
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let keys: Vec<(Key, String, u32)> = KEYS
        .iter()
        .filter_map(|(key, id, _)| host.mod_key(MOD_ID, id).map(|(name, modifiers)| (*key, name, modifiers.bits)))
        .collect();
    let down = KEYS.map(|(key, ..)| keys.iter().any(|(k, name, m)| *k == key && pressed(host, name, *m)));
    let listens = listens(host);
    if !down.contains(&true) {
        WRITING.store(false, Ordering::Relaxed);
    }
    let pressed = PRESSED.swap(0, Ordering::Relaxed);
    let before = {
        let mut bound = BOUND.lock().unwrap_or_else(PoisonError::into_inner);
        bound.keys = keys;
        std::mem::replace(&mut bound.down, down)
    };
    for (i, (key, id, _)) in KEYS.into_iter().enumerate() {
        // A tap between two ticks is only a click; a held key clicks again and again.
        let mut fresh = down[i] || pressed & 1 << i != 0;
        while host.consume_click(MOD_ID, id) {
            fresh = true;
        }
        if !fresh || before[i] || !listens {
            continue;
        }
        match key {
            Key::Mute => set_muted(!muted()),
            Key::Deafen => set_deafened(!deafened()),
            Key::Window => window::toggle(host),
            _ => {}
        }
    }
}
