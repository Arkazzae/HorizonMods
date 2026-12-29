//! Separate world settings, personal travel data and inventory archives.
use crate::{
    Bad, INVALID, Result,
    config::{Place, Settings},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const IO: Bad = Bad(
    "Could not read or save Essentials data. Check the world folder.",
    "Błąd danych Essentials. Sprawdź katalog świata.",
);
pub const STALE: Bad = Bad(
    "This preview expired or the data changed. Open it again.",
    "Podgląd wygasł lub dane się zmieniły. Otwórz ponownie.",
);
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn read<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match File::open(path) {
        Ok(file) => serde_json::from_reader(std::io::BufReader::new(file)).map_err(|_| IO),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(_) => Err(IO),
    }
}
// The world has a single writer. Never expose a partial document to the next load.
pub fn write(path: &Path, data: &impl Serialize) -> Result {
    let bytes = serde_json::to_vec(data).map_err(|_| IO)?;
    fs::create_dir_all(path.parent().ok_or(IO)?).map_err(|_| IO)?;
    let tmp = path.with_extension("tmp");
    {
        let mut file = File::create(&tmp).map_err(|_| IO)?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| IO)?;
    }
    fs::rename(tmp, path).map_err(|_| IO)
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub polish: bool,
    pub quiet: bool,
    pub homes: BTreeMap<String, Place>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Record {
    pub time: u64,
    pub actor: String,
    pub action: String,
    pub revision: u64,
    pub before: Option<Settings>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Book {
    world: String,
    version: u32,
    revision: u64,
    settings: Settings,
    history: Vec<Record>,
}
impl Default for Book {
    fn default() -> Self {
        Self {
            version: 1,
            world: format!(
                "{:x}-{:x}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos(),
                std::process::id()
            ),
            revision: 0,
            settings: Settings::default(),
            history: vec![],
        }
    }
}
pub struct Store {
    pub dir: PathBuf,
    book: Book,
}
impl Store {
    #[cfg(test)]
    pub fn open(dir: PathBuf) -> Result<Self> {
        Self::open_world(dir, false)
    }
    pub fn open_world(dir: PathBuf, trailbound: bool) -> Result<Self> {
        let file = dir.join("settings.json");
        let mut book: Book = read(&file)?;
        if book.version != 1 {
            return Err(IO);
        }
        let new_world = !file.try_exists().map_err(|_| IO)?;
        if new_world && trailbound {
            book.settings.trailbound_defaults();
        }
        book.settings.validate()?;
        if new_world {
            write(&file, &book)?;
        }
        Ok(Self { dir, book })
    }
    pub fn world(&self) -> &str {
        &self.book.world
    }
    pub fn settings(&self) -> &Settings {
        &self.book.settings
    }
    pub fn revision(&self) -> u64 {
        self.book.revision
    }
    pub fn history(&self) -> &[Record] {
        &self.book.history
    }
    pub fn profile(&self, id: u128) -> Result<Profile> {
        read(&self.dir.join(format!("players/{id:032x}.json")))
    }
    pub fn save_profile(&self, id: u128, profile: &Profile) -> Result {
        write(&self.dir.join(format!("players/{id:032x}.json")), profile)
    }
    pub fn apply(
        &mut self,
        revision: u64,
        settings: Settings,
        actor: String,
        action: String,
    ) -> Result {
        if self.revision() != revision {
            return Err(STALE);
        }
        settings.validate()?;
        let mut next = self.book.clone();
        let before = Some(std::mem::replace(&mut next.settings, settings));
        next.history.push(Record {
            time: now(),
            actor,
            action,
            revision,
            before,
        });
        next.revision = revision.checked_add(1).ok_or(INVALID)?;
        if next.history.len() > 20 {
            next.history.remove(0);
        }
        write(&self.dir.join("settings.json"), &next)?;
        self.book = next;
        Ok(())
    }
    pub fn audit(&self, actor: String, action: String) -> Result {
        let path = self.dir.join("activity.json");
        let mut events: Vec<Record> = read(&path)?;
        events.push(Record {
            time: now(),
            actor,
            action,
            revision: self.revision(),
            before: None,
        });
        if events.len() > 200 {
            events.drain(..events.len() - 200);
        }
        write(&path, &events)
    }
    pub fn activity(&self) -> Result<Vec<Record>> {
        read(&self.dir.join("activity.json"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crystal_travel_defaults_only_apply_when_creating_settings() {
        let dir = std::env::temp_dir().join(format!(
            "essentials-travel-{}-{}",
            std::process::id(),
            now()
        ));
        let plain = dir.join("plain");
        let paired = dir.join("paired");
        Store::open(plain.clone()).unwrap();
        let db = Store::open_world(plain, true).unwrap();
        assert_eq!(db.settings(), &Settings::default());

        let mut db = Store::open_world(paired.clone(), true).unwrap();
        let mut rules = db.settings().clone();
        assert_eq!(rules.commands["home"].cooldown, 600);
        assert!(rules.allows(1, "player", "home"));
        for key in ["tpa", "tpahere"] {
            assert!(rules.allows(1, "admin", key));
            assert!(!rules.allows(1, "player", key));
            assert!(!rules.allows(1, "moderator", key));
        }
        assert!(rules.allows(1, "player", "tpaccept"));
        rules.edit("home.cooldown", "45").unwrap();
        rules
            .roles
            .get_mut("player")
            .unwrap()
            .insert("tpa".into(), true);
        db.apply(0, rules.clone(), "host".into(), "custom".into())
            .unwrap();
        for installed in [true, false] {
            let reopened = Store::open_world(paired.clone(), installed).unwrap();
            assert_eq!(reopened.settings(), &rules);
            assert!(reopened.settings().allows(1, "player", "tpa"));
        }
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn conflicts_failed_writes_and_world_reopen() {
        let dir = std::env::temp_dir().join(format!("essentials-{}-{}", std::process::id(), now()));
        let mut db = Store::open(dir.clone()).unwrap();
        let mut first = db.settings().clone();
        first.homes = 7;
        first.members.entry(u128::MAX).or_default().role = Some("moderator".into());
        db.apply(0, first.clone(), "a".into(), "limit".into())
            .unwrap();
        assert_eq!(
            db.apply(0, Settings::default(), "b".into(), "other".into()),
            Err(STALE)
        );
        let mut db = Store::open(dir.clone()).unwrap();
        assert_eq!(db.settings(), &first);
        fs::create_dir(dir.join("settings.tmp")).unwrap();
        assert_eq!(
            db.apply(1, Settings::default(), "a".into(), "undo".into()),
            Err(IO)
        );
        assert_eq!(db.settings(), &first);
        fs::write(dir.join("settings.json"), b"broken").unwrap();
        assert!(Store::open(dir.clone()).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
