//! What a player sets for themselves, and how it is written down: one line for each thing, so that a broken line
//! costs only itself.

use std::collections::BTreeMap;
#[path = "client_toml.rs"]
mod client_toml;
pub use client_toml::MixerFile;

/// Loudness of all voices or of one player: twice as loud at most.
pub const LOUDEST: f32 = 2.0;
/// Everything that changes a voice: twice as much of it at most.
pub const STRONGEST: f32 = 2.0;
/// Lines of other versions that are kept, and no rubbish.
const MOST_UNKNOWN: usize = 50;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Voice chat is on at all.
    pub on: bool,
    /// Name of the microphone; `None` is the system's own choice.
    pub microphone: Option<String>,
    /// Hold a key to talk; otherwise the voice itself opens the microphone.
    pub push_to_talk: bool,
    /// 0 to 100, how quiet a voice still counts when it opens the microphone by itself.
    pub sensitivity: u8,
    /// Level out quiet and loud microphones.
    pub level_out: bool,
    /// Take the noise of the room out of one's own voice.
    pub denoise: bool,
    /// Loudness of all voices, 0 to 2.
    pub volume: f32,
    /// Strength of the echo of rooms, 0 to 1, for voices.
    pub echo: f32,
    /// Independent reverb strength for game sounds, 0 to 1.
    pub game_echo: f32,
    /// How much of what walls take away from a sound is taken away, 0 to 1.
    pub walls: f32,
    /// Walls and rooms change the game's sounds too.
    pub game_sounds: bool,
    /// Whoever speaks with their back to the listener is quieter and duller.
    pub facing: bool,
    /// How much water and radio filters change a voice, 0 to 2.
    pub disguise: f32,
    /// Loudness of single players by UUID, 0 to 2; 0 is muted.
    pub players: BTreeMap<u128, f32>,
    /// On the screen: the microphone, the list of those who talk and the mark over their heads.
    pub icon: bool,
    pub list: bool,
    pub marks: bool,
    /// The microphone was muted when the game ended, and stays it.
    pub muted: bool,
    /// The player has been told which keys to press.
    pub hinted: bool,
    /// Lines of the file that this version doesn't know. They are written back as they were.
    pub unknown: Vec<String>,
}

impl Settings {
    pub const fn new() -> Self {
        Self {
            on: true,
            microphone: None,
            push_to_talk: true,
            sensitivity: 50,
            level_out: true,
            denoise: true,
            volume: 1.0,
            echo: 0.7,
            game_echo: 0.7,
            walls: 1.0,
            game_sounds: true,
            facing: true,
            disguise: 1.0,
            players: BTreeMap::new(),
            icon: true,
            list: true,
            marks: true,
            muted: false,
            hinted: false,
            unknown: Vec::new(),
        }
    }

    /// As in a new game, except for what isn't a matter of taste: which microphone there is, how loud each friend's is,
    /// whether it is muted, and what the player has said about their own voice.
    #[must_use]
    pub fn reset(&self) -> Self {
        Self {
            microphone: self.microphone.clone(),
            players: self.players.clone(),
            muted: self.muted,
            hinted: self.hinted,
            unknown: self.unknown.clone(),
            ..Self::new()
        }
    }

    /// Import the old line-based format. An unreadable capture switch must never turn on a microphone.
    pub fn import_legacy(file: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(file).ok()?;
        let mut switches = std::collections::BTreeSet::new();
        for line in text.lines() {
            let (key, value) = line.split_once('=').unwrap_or((line, ""));
            if matches!(key.trim(), "on" | "muted" | "push_to_talk") {
                if !switches.insert(key.trim()) {
                    return None;
                }
                value.trim().parse::<bool>().ok()?;
            }
        }
        if text.trim().is_empty() {
            return None;
        }
        Some(Self::read(file))
    }

    /// Reads whatever can be read. Everything else keeps its default.
    pub fn read(file: &[u8]) -> Self {
        let mut new = Self::new();
        let mut game_echo = None;
        for line in String::from_utf8_lossy(file).lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=').map(|(k, v)| (k.trim(), v.trim())) else {
                continue;
            };
            match key {
                "on" => switch(value, &mut new.on),
                "microphone" => new.microphone = (!value.is_empty()).then(|| value.to_owned()),
                "push_to_talk" => switch(value, &mut new.push_to_talk),
                "sensitivity" => {
                    if let Some(v) = number(value, 100.0) {
                        new.sensitivity = v.round() as u8;
                    }
                }
                "level_out" => switch(value, &mut new.level_out),
                "denoise" => switch(value, &mut new.denoise),
                "volume" => new.volume = number(value, LOUDEST).unwrap_or(new.volume),
                "echo" => new.echo = number(value, 1.0).unwrap_or(new.echo),
                "game_echo" => game_echo = number(value, 1.0).or(game_echo),
                "walls" => new.walls = number(value, 1.0).unwrap_or(new.walls),
                "game_sounds" => switch(value, &mut new.game_sounds),
                "facing" => switch(value, &mut new.facing),
                "disguise" => new.disguise = number(value, STRONGEST).unwrap_or(new.disguise),
                "icon" => switch(value, &mut new.icon),
                "list" => switch(value, &mut new.list),
                "marks" => switch(value, &mut new.marks),
                "muted" => switch(value, &mut new.muted),
                "hinted" => switch(value, &mut new.hinted),
                _ => match key.strip_prefix("player.") {
                    Some(id) => {
                        let id = u128::from_str_radix(&id.replace('-', ""), 16).ok();
                        if let (Some(id), Some(v)) = (id, number(value, LOUDEST)) {
                            new.players.insert(id, v);
                        }
                    }
                    None if new.unknown.len() < MOST_UNKNOWN && is_name(key) => new.unknown.push(line.to_owned()),
                    None => {}
                },
            }
        }
        // Old settings had one slider for both. In particular, keep reverb off if it was off.
        new.game_echo = game_echo.unwrap_or(new.echo);
        new
    }

    pub fn write(&self) -> String {
        let mut lines = vec![
            "# Voxtrail".to_owned(),
            format!("on = {}", self.on),
            format!("microphone = {}", self.microphone.as_deref().unwrap_or_default().replace(['\n', '\r'], " ")),
            format!("push_to_talk = {}", self.push_to_talk),
            format!("sensitivity = {}", self.sensitivity),
            format!("level_out = {}", self.level_out),
            format!("denoise = {}", self.denoise),
            format!("volume = {}", self.volume),
            format!("echo = {}", self.echo),
            format!("game_echo = {}", self.game_echo),
            format!("walls = {}", self.walls),
            format!("game_sounds = {}", self.game_sounds),
            format!("facing = {}", self.facing),
            format!("disguise = {}", self.disguise),
            format!("icon = {}", self.icon),
            format!("list = {}", self.list),
            format!("marks = {}", self.marks),
            format!("muted = {}", self.muted),
            format!("hinted = {}", self.hinted),
        ];
        lines.extend(self.players.iter().map(|(id, v)| format!("player.{id:032x} = {v}")));
        lines.extend(self.unknown.iter().cloned());
        lines.join("\n") + "\n"
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

fn is_name(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.'))
}

fn switch(value: &str, to: &mut bool) {
    *to = value.parse().unwrap_or(*to);
}

fn number(value: &str, most: f32) -> Option<f32> {
    value.parse().ok().filter(|v: &f32| v.is_finite()).map(|v| v.clamp(0.0, most))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed() -> Settings {
        Settings {
            on: false,
            microphone: Some("Zażółć = USB #2".into()),
            push_to_talk: false,
            sensitivity: 7,
            level_out: false,
            denoise: false,
            volume: 1.35,
            echo: 0.0,
            game_echo: 0.8,
            walls: 0.4,
            game_sounds: false,
            facing: false,
            disguise: 1.6,
            players: BTreeMap::from([(1, 0.0), (u128::MAX, 1.95)]),
            icon: false,
            list: false,
            marks: false,
            muted: true,
            hinted: true,
            unknown: vec!["from_the_future = 3".into()],
        }
    }

    #[test]
    fn damaged_capture_flags_cannot_open_a_legacy_microphone() {
        for damaged in ["", "muted = tru", "muted", "on = no", "push_to_talk = 0", "muted=true\nmuted=false"] {
            assert!(Settings::import_legacy(damaged.as_bytes()).is_none());
        }
        assert!(Settings::import_legacy(b"muted = true\nvolume = loud").unwrap().muted);
        assert!(Settings::import_legacy(b"muted = false\n\xff").is_none());
    }

    #[test]
    fn game_echo_inherits_the_old_slider_until_set_separately() {
        assert_eq!(Settings::read(b"echo = 0").game_echo, 0.0);
        assert_eq!(Settings::read(b"game_echo = 0.9\necho = 0").game_echo, 0.9);
        assert_eq!(Settings::read(b"echo = 0.2\ngame_echo = NaN").game_echo, 0.2);
    }

    #[test]
    fn comes_back_as_it_was() {
        assert_eq!(Settings::read(changed().write().as_bytes()), changed());
        assert_eq!(Settings::read(Settings::new().write().as_bytes()), Settings::new());
        assert_eq!(Settings::read(b""), Settings::new());
    }

    #[test]
    fn a_reset_keeps_what_is_not_a_matter_of_taste() {
        let (old, new) = (changed(), changed().reset());
        assert_eq!((new.on, new.volume, new.echo, new.push_to_talk, new.list), (true, 1.0, 0.7, true, true));
        assert_eq!((&new.microphone, &new.players, &new.unknown), (&old.microphone, &old.players, &old.unknown));
        assert!(new.muted, "no reset opens a microphone");
    }

    #[test]
    fn a_broken_line_costs_only_itself() {
        let file = b"on = false\nvolume = loud\nsensitivity = -5\necho = NaN\n\xff\xfe\x00 = \x01\nplayer.xyz = 1\n\
            player.0000000000000000000000000000002a = 9\nno sense\n= \nmuted = true";
        let read = Settings::read(file);
        assert_eq!((read.on, read.volume, read.sensitivity, read.echo), (false, 1.0, 0, 0.7));
        assert_eq!(read.players, BTreeMap::from([(42, LOUDEST)]));
        assert!(read.muted);
        assert!(read.unknown.is_empty());
    }

    /// The game can go down in the middle of anything: every beginning of the file has to be readable.
    #[test]
    fn half_a_file_is_half_the_settings() {
        let file = changed().write().into_bytes();
        for end in 0..file.len() {
            let read = Settings::read(&file[..end]);
            assert!(read.volume <= LOUDEST && read.sensitivity <= 100);
        }
        assert!(!Settings::read(&file[..60]).on);
    }

    #[test]
    fn a_name_cannot_smuggle_in_a_line() {
        let s = Settings { microphone: Some("Mic\non = false".into()), ..Settings::new() };
        assert!(Settings::read(s.write().as_bytes()).on);
    }
}
