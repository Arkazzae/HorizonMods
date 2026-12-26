// The mixer owns this document. Keep comments and settings written by newer versions.
use super::{LOUDEST, MOST_PLAYERS, STRONGEST, Settings};
use toml_edit::{DocumentMut, Item, Table, value};

#[derive(Default)]
pub struct MixerFile(DocumentMut);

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
            if players.len() > MOST_PLAYERS {
                return None;
            }
            for (id, item) in players.iter() {
                let key = u128::from_str_radix(&id.replace('-', ""), 16).ok()?;
                s.players.insert(key, level(item, LOUDEST)?);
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
        if !s.players.is_empty() || self.0.contains_key("players") {
            let mut players = Table::new();
            for (id, v) in &s.players {
                players[&format!("{id:032x}")] = slider(*v);
            }
            self.0["players"] = Item::Table(players);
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
