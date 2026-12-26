// The mixer owns this document. Keep comments and settings written by newer versions.
use super::{LOUDEST, STRONGEST, Settings};
use toml_edit::{DocumentMut, Item, Table, value};

#[derive(Default)]
pub struct MixerFile(DocumentMut);

fn player_id(key: &str) -> Option<u128> {
    u128::from_str_radix(&key.replace('-', ""), 16).ok()
}

fn level(item: &Item, max: f32) -> Option<f32> {
    let v = item.as_float().or_else(|| item.as_integer().map(|n| n as f64))?;
    v.is_finite().then(|| v.clamp(0., max as f64) as f32)
}

// Use the shortest decimal that round-trips through the mixer’s f32 sliders.
fn slider(v: f32) -> Item {
    value(v.to_string().parse::<f64>().unwrap_or_default())
}

impl MixerFile {
    pub fn load(bytes: &[u8]) -> Option<(Self, Settings)> {
        let doc = std::str::from_utf8(bytes).ok()?.parse::<DocumentMut>().ok()?;
        // An existing zero-byte file can be a truncated save. Defaults belong to first launch only.
        if doc.is_empty() {
            return None;
        }
        let mut s = Settings::new();
        macro_rules! toggle {
            ($($key:ident),*) => { $(if let Some(item)=doc.get(stringify!($key)) {s.$key=item.as_bool()?;})* };
        }
        toggle!(
            on,
            push_to_talk,
            level_out,
            denoise,
            game_sounds,
            facing,
            icon,
            list,
            marks,
            muted,
            hinted
        );
        if let Some(item) = doc.get("microphone") {
            let name = item.as_str()?;
            s.microphone = (!name.is_empty()).then(|| name.to_owned());
        }
        if let Some(item) = doc.get("sensitivity") {
            s.sensitivity = level(item, 100.)?.round() as u8;
        }
        for (key, field, max) in [
            ("volume", &mut s.volume, LOUDEST),
            ("echo", &mut s.echo, 1.),
            ("game_echo", &mut s.game_echo, 1.),
            ("walls", &mut s.walls, 1.),
            ("disguise", &mut s.disguise, STRONGEST),
        ] {
            if let Some(item) = doc.get(key) {
                *field = level(item, max)?;
            }
        }
        if let Some(item) = doc.get("players") {
            let players = item.as_table_like()?;
            for (id, item) in players.iter() {
                // Both UUID spellings are valid, but a second entry must not undo an earlier mute.
                if s.players.insert(player_id(id)?, level(item, LOUDEST)?).is_some() {
                    return None;
                }
            }
        }
        Some((Self(doc), s))
    }

    pub fn save(&mut self, s: &Settings) -> String {
        let mut set = |key: &str, mut next: Item| {
            if let Some(old) = self.0.get(key).and_then(Item::as_value) {
                *next.as_value_mut().unwrap().decor_mut() = old.decor().clone();
            }
            self.0[key] = next;
        };
        macro_rules! toggle {
            ($($key:ident),*) => { $(set(stringify!($key),value(s.$key));)* };
        }
        toggle!(
            on,
            push_to_talk,
            level_out,
            denoise,
            game_sounds,
            facing,
            icon,
            list,
            marks,
            muted,
            hinted
        );
        set("microphone", value(s.microphone.as_deref().unwrap_or_default()));
        set("sensitivity", value(i64::from(s.sensitivity)));
        for (key, v) in [
            ("volume", s.volume),
            ("echo", s.echo),
            ("game_echo", s.game_echo),
            ("walls", s.walls),
            ("disguise", s.disguise),
        ] {
            set(key, slider(v));
        }
        if !s.players.is_empty() && !self.0.contains_key("players") {
            self.0["players"] = Item::Table(Table::new());
        }
        if let Some(players) = self.0.get_mut("players").and_then(Item::as_table_like_mut) {
            // Update in place to keep the player's UUID spelling, inline tables and comments.
            let mut added = s.players.clone();
            let mut removed = Vec::new();
            for (id, item) in players.iter_mut() {
                let Some(v) = player_id(id.get()).and_then(|key| added.remove(&key)) else {
                    removed.push(id.get().to_owned());
                    continue;
                };
                let mut next = slider(v);
                if let Some(old) = item.as_value() {
                    *next.as_value_mut().unwrap().decor_mut() = old.decor().clone();
                }
                *item = next;
            }
            for id in removed {
                players.remove(&id);
            }
            for (id, v) in added {
                players.insert(&format!("{id:032x}"), slider(v));
            }
        }
        self.0.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_mute_device_and_gain_survive_migration() {
        let old = Settings::read(b"muted=true\nmicrophone=Desk #2 = USB\nplayer.ff=1.5\necho=0.25");
        let text = MixerFile::default().save(&old);
        assert_eq!(MixerFile::load(text.as_bytes()).unwrap().1, old);
        assert!(MixerFile::load(b"muted = 'yes'").is_none());
        assert!(MixerFile::load(b"volume = nan").is_none());
    }

    #[test]
    fn truncated_or_ambiguous_mutes_are_not_first_launch() {
        for file in ["", "# truncated", "muted =", "muted = true\nmuted = false"] {
            assert!(MixerFile::load(file.as_bytes()).is_none());
        }
    }

    #[test]
    fn mixed_uuid_spellings_cannot_silently_unmute_a_player() {
        let file = b"[players]\n00000000-0000-0000-0000-0000000000ff = 0\n000000000000000000000000000000ff = 1";
        assert!(MixerFile::load(file).is_none());
    }

    #[test]
    fn player_overrides_survive_a_busy_server_and_another_mixer_edit() {
        let mut settings = Settings::new();
        settings.muted = true;
        settings.players = (0..501).map(|id| (id, 0.0)).collect();
        let text = MixerFile::default().save(&settings);
        assert_eq!(MixerFile::load(text.as_bytes()).unwrap().1, settings);
    }

    #[test]
    fn edits_keep_player_comments_and_only_remove_defaults() {
        let (mut doc, mut s) = MixerFile::load(b"[players] # friends\nff = 0 # Pat\n01 = 0.25").unwrap();
        s.players.remove(&1);
        s.players.insert(255, 0.5);
        let text = doc.save(&s);
        assert!(text.contains("[players] # friends") && text.contains("ff = 0.5 # Pat"));
        assert_eq!(MixerFile::load(text.as_bytes()).unwrap().1, s);

        let (mut doc, mut s) = MixerFile::load(b"players = { ff = 0 } # friends").unwrap();
        s.players.insert(128, 0.7);
        let text = doc.save(&s);
        assert!(text.contains("# friends"));
        assert_eq!(MixerFile::load(text.as_bytes()).unwrap().1, s);
    }

    #[test]
    fn mixer_keeps_comments_and_unknown_fields() {
        let (mut doc, mut s) = MixerFile::load(b"on = false # comment\nextra = 6\nvolume = 12").unwrap();
        assert_eq!(s.volume, LOUDEST);
        s.on = true;
        s.game_echo = 0.7;
        let text = doc.save(&s);
        assert!(text.lines().any(|line| line == "game_echo = 0.7"));
        assert!(text.contains("true # comment") && text.contains("extra = 6"));
    }
}
