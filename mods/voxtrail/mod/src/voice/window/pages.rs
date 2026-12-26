//! What stands on each page of the window, from the top.

use mod_api::{ClientHost, DrawContext};
use voxtrail_audio::packet::Effort;
use voxtrail_audio::reach::reach;
use voxtrail_audio::settings::{LOUDEST, STRONGEST, Settings};
use voxtrail_audio::tuning::RANGE;

use super::super::keys::{self, Key};
use super::super::link::Status;
use super::super::server::{self, Entrance};
use super::super::{hud, link, settings, speaker};
use super::{Button, GAP, GREY, HIGH, PITCH, Page, Part, Placed, STAGES, Slider, Ui, WHITE, YELLOW, say};

/// Height of a line of text and what is left free below a paragraph.
const LINE: f32 = 10.0;
const BELOW: f32 = 6.0;

/// The page as it grows, `y` counted from its beginning.
struct Sheet<'a> {
    host: &'a dyn ClientHost,
    draw: &'a dyn DrawContext,
    now: &'a Settings,
    left: f32,
    wide: f32,
    y: f32,
    all: Vec<Placed>,
}

/// Which part of a row.
#[derive(Clone, Copy)]
enum Side {
    Whole,
    Left,
    Right,
}

impl Sheet<'_> {
    fn say(&self, key: &str) -> String {
        say(self.host, key, &[])
    }

    fn label(&self, key: &str, value: &str) -> String {
        format!("{}: {value}", self.say(key))
    }

    fn toggle(&self, key: &str, on: bool) -> String {
        self.label(key, &switch(self.host, on))
    }

    fn rect(&self, side: Side) -> [f32; 4] {
        let half = ((self.wide - GAP) / 2.0).floor();
        match side {
            Side::Whole => [self.left, self.y, self.wide, HIGH],
            Side::Left => [self.left, self.y, half, HIGH],
            Side::Right => [self.left + self.wide - half, self.y, half, HIGH],
        }
    }

    /// Something in this row, with what it says when the mouse rests on it.
    fn put(&mut self, side: Side, part: Part, active: bool, tip: Option<String>) {
        let rect = self.rect(side);
        self.all.push(Placed { rect, part, active, tip });
    }

    fn button(&mut self, side: Side, button: Button, label: String, tip: Option<String>) {
        self.put(side, Part::Button(button, label), true, tip);
    }

    /// A switch whose tip is the text `<key>.tip`.
    fn switch(&mut self, side: Side, button: Button, key: &str, on: bool) {
        let (label, tip) = (self.toggle(key, on), self.say(&format!("{key}.tip")));
        self.button(side, button, label, Some(tip));
    }

    /// A slider from 0 to `most`, 1 is 100%. The tip is the text `<key>.tip`.
    fn slider(&mut self, side: Side, slider: Slider, key: &str, value: f32, most: f32) {
        let label = if value > 0.0 { self.label(key, &percent(value)) } else { self.toggle(key, false) };
        let tip = self.say(&format!("{key}.tip"));
        self.put(side, Part::Slider(slider, label, value / most), true, Some(tip));
    }

    fn next_row(&mut self) {
        self.y += PITCH;
    }

    fn heading(&mut self, key: &str) {
        let (rect, part) = ([self.left, self.y + 3.0, self.wide, 9.0], Part::Heading(self.say(key)));
        self.all.push(Placed { rect, part, active: true, tip: None });
        self.y += 16.0;
    }

    fn note(&mut self, text: &str, color: u32) {
        for line in wrap(self.draw, text, self.wide) {
            let rect = [self.left, self.y, self.wide, 9.0];
            self.all.push(Placed { rect, part: Part::Note(line, color), active: true, tip: None });
            self.y += LINE;
        }
        self.y += BELOW;
    }
}

/// The page that is open, and how long it is.
pub(super) fn parts(
    host: &dyn ClientHost,
    draw: &dyn DrawContext,
    ui: &Ui,
    [left, wide]: [f32; 2],
) -> (Vec<Placed>, f32) {
    let now = settings::get();
    let mut sheet = Sheet { host, draw, now: &now, left, wide, y: 4.0, all: Vec::new() };
    match ui.page {
        Page::Microphone => microphone(&mut sheet, ui),
        Page::Sound => sound(&mut sheet, ui),
        Page::Players => players(&mut sheet),
        Page::Other => other(&mut sheet, ui),
        Page::Host => host_page(&mut sheet),
    }
    // What stands free under the last row is more than the page needs.
    (sheet.all, sheet.y - 2.0)
}

fn microphone(s: &mut Sheet, ui: &Ui) {
    let now = s.now;
    s.button(Side::Left, Button::On, s.toggle("title", now.on), None);
    let tip = say(s.host, "mute.tip", &[&key_name(s.host, Key::Mute)]);
    s.button(Side::Right, Button::MuteMe, s.toggle("mute", keys::muted()), Some(tip));
    s.next_row();

    let system = s.say("microphone.system");
    let chosen = s.label("microphone", now.microphone.as_deref().unwrap_or(&system));
    s.put(Side::Whole, Part::Button(Button::Microphone, chosen), choices(now, &ui.devices).len() > 1, None);
    s.next_row();
    s.put(Side::Whole, Part::Meter, true, None);
    s.next_row();

    let talk = keys::name(s.host, Key::Talk);
    let mode = match &talk {
        _ if !now.push_to_talk => s.say("mode.voice"),
        Some(key) => say(s.host, "mode.hold", &[key]),
        None => s.say("mode.hold_unbound"),
    };
    let unbound = (now.push_to_talk && talk.is_none()).then(|| s.say("mode.unbound"));
    s.button(Side::Left, Button::Mode, s.label("mode", &mode), unbound);
    let sensitivity = f32::from(now.sensitivity) / 100.0;
    let label = s.label("sensitivity", &percent(sensitivity));
    let tip = s.say("sensitivity.tip");
    s.put(Side::Right, Part::Slider(Slider::Sensitivity, label, sensitivity), !now.push_to_talk, Some(tip));
    s.next_row();

    s.switch(Side::Left, Button::LevelOut, "level_out", now.level_out);
    s.switch(Side::Right, Button::Denoise, "denoise", now.denoise);
    s.next_row();
    test(s, ui);
}

fn sound(s: &mut Sheet, ui: &Ui) {
    let now = s.now;
    let volume = s.label("volume", &percent(now.volume));
    s.put(Side::Left, Part::Slider(Slider::Volume, volume, now.volume / LOUDEST), true, None);
    let tip = say(s.host, "deafen.tip", &[&key_name(s.host, Key::Deafen)]);
    s.button(Side::Right, Button::MuteAll, s.toggle("deafen", keys::deafened()), Some(tip));
    s.next_row();

    s.slider(Side::Left, Slider::Echo, "echo", now.echo, 1.0);
    s.slider(Side::Right, Slider::Disguise, "disguise", now.disguise, STRONGEST);
    s.next_row();
    s.slider(Side::Left, Slider::Walls, "walls", now.walls, 1.0);
    s.switch(Side::Right, Button::Facing, "facing", now.facing);
    s.next_row();
    s.switch(Side::Left, Button::GameSounds, "game_sounds", now.game_sounds);
    let label = s.label("game_echo", &percent(now.game_echo));
    let tip = s.say("game_echo.tip");
    s.put(Side::Right, Part::Slider(Slider::GameEcho, label, now.game_echo), now.game_sounds, Some(tip));
    s.next_row();
    test(s, ui);
}

/// One's own voice in another place: beside the sliders that change how that sounds.
fn test(s: &mut Sheet, ui: &Ui) {
    s.heading("test");
    let stage = s.say(&format!("stage.{}", STAGES[ui.place].1));
    s.button(Side::Left, Button::Place, s.label("test.place", &stage), None);
    let testing = speaker::testing().is_some();
    let listen = s.say(if testing { "test.stop" } else { "test.start" });
    let tip = s.say("test.tip");
    let can = testing || s.now.on && !keys::muted() && !keys::deafened();
    s.put(Side::Right, Part::Button(Button::Listen, listen), can, Some(tip));
    s.next_row();
}

fn players(s: &mut Sheet) {
    if s.host.local_player().is_none() {
        return s.note(&s.say("players.title"), GREY);
    }
    let mut everybody = link::everybody();
    everybody.sort_by_key(|(_, who)| who.name.to_lowercase());
    if everybody.is_empty() {
        s.note(&s.say("players.none"), GREY);
    }
    let talking = hud::rows();
    for (speaker, who) in everybody {
        let (player, volume) = (who.player, s.now.players.get(&who.player).copied().unwrap_or(1.0));
        let step = talking.iter().find(|row| row.speaker == speaker).map_or(0, |row| row.step);
        s.put(Side::Left, Part::Player { player, name: who.name, step }, true, None);
        let [x, y, w, _] = s.rect(Side::Right);
        let (icon, about) = if volume > 0.0 { ("sound", "player.mute") } else { ("sound_off", "player.unmute") };
        let tip = Some(s.say(about));
        let slider = Part::Slider(Slider::Player(player), percent(volume), volume / LOUDEST);
        s.all.push(Placed { rect: [x, y, w - HIGH - 4.0, HIGH], part: slider, active: true, tip: None });
        let mute = Part::Icon(Button::MutePlayer(player), icon);
        s.all.push(Placed { rect: [x + w - HIGH, y, HIGH, HIGH], part: mute, active: true, tip });
        s.next_row();
    }
}

fn other(s: &mut Sheet, ui: &Ui) {
    let now = s.now;
    s.heading("screen");
    s.switch(Side::Left, Button::ShowIcon, "icon", now.icon);
    s.switch(Side::Right, Button::ShowList, "list", now.list);
    s.next_row();
    s.switch(Side::Left, Button::ShowMarks, "marks", now.marks);
    s.next_row();

    s.heading("reset.heading");
    let label = s.say(if ui.sure { "reset.sure" } else { "reset" });
    let tip = s.say("reset.tip");
    s.put(Side::Whole, Part::Button(Button::Reset, label), now.reset() != *now, Some(tip));
    s.next_row();
}

/// For whoever runs the world.
fn host_page(s: &mut Sheet) {
    let Some(server) = s.host.client_session().client_server() else { return s.note(&s.say("host.title"), GREY) };
    if !server.integrated_local {
        return s.note(&s.say("host.guest"), GREY);
    }
    let range = server::range();
    let label = s.label("range", &percent(range));
    s.put(Side::Whole, Part::Slider(Slider::Range, label, (range - RANGE[0]) / (RANGE[1] - RANGE[0])), true, None);
    s.next_row();
    let blocks = [Effort::Whisper, Effort::Talk, Effort::Shout].map(|effort| {
        let blocks = reach(effort, range).round();
        blocks.to_string()
    });
    s.note(&say(s.host, "range.about", &blocks.each_ref().map(String::as_str)), GREY);

    s.heading("port");
    let (key, color, port) = match server::entrance() {
        Entrance::Alone => ("port.alone", GREY, 0),
        Entrance::Open(port) => ("port.open", WHITE, port),
        Entrance::Shut => ("port.shut", YELLOW, 0),
    };
    s.note(&say(s.host, key, &[&port.to_string()]), color);
    s.note(&say(s.host, "port.file", &[server::FILE]), GREY);
}

/// How the line to the others is. On the title screen there are no others.
pub(super) fn status(host: &dyn ClientHost) -> (String, u32) {
    let (key, color) = match link::status() {
        _ if !settings::get().on => ("status.disabled", YELLOW),
        _ if host.local_player().is_none() => ("status.title", GREY),
        Status::Off => ("status.off", GREY),
        Status::Connecting => ("status.connecting", YELLOW),
        Status::Udp => ("status.direct", GREY),
        Status::Tunnel => ("status.tunnel", GREY),
    };
    (say(host, key, &[]), color)
}

fn key_name(host: &dyn ClientHost, key: Key) -> String {
    keys::name(host, key).unwrap_or_else(|| "-".into())
}

fn switch(host: &dyn ClientHost, on: bool) -> String {
    let (key, fallback) = if on { ("options.on", "ON") } else { ("options.off", "OFF") };
    host.translate(key).unwrap_or_else(|| fallback.to_owned())
}

fn percent(value: f32) -> String {
    format!("{}%", (value * 100.0).round())
}

/// Microphones to choose from: the system's own choice, all there are, and the chosen one even when it is gone.
pub(super) fn choices(now: &Settings, devices: &[String]) -> Vec<Option<String>> {
    let mut all: Vec<Option<String>> = vec![None];
    all.extend(devices.iter().cloned().map(Some));
    if !all.contains(&now.microphone) {
        all.push(now.microphone.clone());
    }
    all
}

pub(super) fn wrap(draw: &dyn DrawContext, text: &str, wide: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match lines.last_mut() {
            Some(line) if draw.text_width(&format!("{line} {word}")) <= wide => *line = format!("{line} {word}"),
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}
