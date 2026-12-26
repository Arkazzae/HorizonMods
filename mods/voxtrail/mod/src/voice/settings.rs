//! What a player sets for themselves, kept in the mod's own folder on their computer.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::MOD_ID;
use mod_api::{ClientHost, ConfigFileError, ConfigPath};
use voxtrail_audio::{settings::MixerFile, tuning::SAVE_TICKS};

pub use voxtrail_audio::settings::Settings;

const FILE: &str = "voxtrail/client.toml";

struct Store {
    now: Option<Arc<Settings>>,
    file: Option<MixerFile>,
    read: bool,
    /// The file is there but can't be read: what the player chose stays in it, and nothing is written over it.
    sealed: bool,
    /// Ticks until the file is written, if something changed.
    save_in: Option<u32>,
}

static STORE: Mutex<Store> = Mutex::new(Store {
    file: None,
    now: None,
    read: false,
    sealed: false,
    save_in: None,
});

fn store() -> MutexGuard<'static, Store> {
    STORE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The settings as they are now. Cheap, from any thread.
pub fn get() -> Arc<Settings> {
    store().now.get_or_insert_with(|| Arc::new(Settings::new())).clone()
}

pub fn read_only() -> bool {
    store().sealed
}

/// Changes them; they are saved on a later tick.
pub fn change(f: impl FnOnce(&mut Settings)) {
    let old = get();
    let mut new = (*old).clone();
    f(&mut new);
    if new != *old {
        let mut store = store();
        // Do not let a moving slider postpone a pending microphone mute.
        let urgent = new.muted != old.muted || store.save_in == Some(0);
        store.now = Some(Arc::new(new));
        store.save_in = (!store.sealed).then_some(if urgent { 0 } else { SAVE_TICKS });
    }
}

fn load(host: &dyn ClientHost) -> Option<(MixerFile, Settings, bool)> {
    let path = ConfigPath::new(FILE).ok()?;
    match host.config_files().read(&path) {
        Ok(bytes) => MixerFile::load(&bytes).map(|(doc, s)| (doc, s, false)),
        Err(ConfigFileError::NotFound) => {
            let legacy = ConfigPath::new("voice.txt").ok()?;
            let s = match host.data_files().read(&legacy) {
                Ok(bytes) => Settings::import_legacy(&bytes)?,
                Err(ConfigFileError::NotFound) => Settings::new(),
                Err(_) => return None,
            };
            Some((MixerFile::default(), s, true))
        }
        Err(_) => None,
    }
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if !std::mem::replace(&mut store().read, true) {
        if let Some((file, s, new)) = load(host) {
            super::keys::start_muted(s.muted);
            let mut store = store();
            store.now = Some(Arc::new(s));
            store.file = Some(file);
            store.save_in = new.then_some(0);
        } else {
            eprintln!("{MOD_ID}: cannot load {FILE} or legacy voice settings, keeping the microphone muted");
            super::keys::set_muted(true);
            // The missing mixer also holds the list of muted players.
            super::keys::set_deafened(true);
            let mut store = store();
            store.sealed = true;
            store.save_in = None;
        }
    }
    let due = {
        let mut state = store();
        match state.save_in {
            Some(0) => true,
            Some(ticks) => {
                state.save_in = Some(ticks - 1);
                false
            }
            None => false,
        }
    };
    if due {
        flush(host);
    }
}

pub fn flush(host: &dyn ClientHost) {
    let text = {
        let mut state = store();
        if state.save_in.take().is_none() {
            return;
        }
        let Some(s) = state.now.clone() else {
            return;
        };
        let Some(file) = state.file.as_mut() else {
            return;
        };
        file.save(&s)
    };
    let path = ConfigPath::new(FILE).unwrap();
    if let Err(e) = host.config_files().write(&path, text.as_bytes()) {
        eprintln!("{MOD_ID}: cannot save {FILE}: {e}");
        store().save_in = Some(SAVE_TICKS);
    }
}
