//! What a player sets for themselves, kept in the mod's own folder on their computer.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::MOD_ID;
use mod_api::{ClientHost, ConfigFileError, ConfigPath};
use voxtrail_audio::tuning::SAVE_TICKS;

pub use voxtrail_audio::settings::Settings;

const FILE: &str = "voice.txt";

struct Store {
    now: Option<Arc<Settings>>,
    read: bool,
    /// The file is there but can't be read: what the player chose stays in it, and nothing is written over it.
    sealed: bool,
    /// Ticks until the file is written, if something changed.
    save_in: Option<u32>,
}

static STORE: Mutex<Store> = Mutex::new(Store { now: None, read: false, sealed: false, save_in: None });

fn store() -> MutexGuard<'static, Store> {
    STORE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The settings as they are now. Cheap, from any thread.
pub fn get() -> Arc<Settings> {
    store().now.get_or_insert_with(|| Arc::new(Settings::new())).clone()
}

/// Changes them; they are saved on a later tick.
pub fn change(f: impl FnOnce(&mut Settings)) {
    let old = get();
    let mut new = (*old).clone();
    f(&mut new);
    if new != *old {
        let mut store = store();
        store.now = Some(Arc::new(new));
        store.save_in = (!store.sealed).then_some(SAVE_TICKS);
    }
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let Ok(path) = ConfigPath::new(FILE) else { return };
    if !std::mem::replace(&mut store().read, true) {
        match host.data_files().read(&path) {
            Ok(file) => {
                let read = Settings::read(&file);
                super::keys::start_muted(read.muted);
                store().now = Some(Arc::new(read));
            }
            Err(ConfigFileError::NotFound) => {}
            Err(error) => {
                eprintln!("{MOD_ID}: voice settings can't be read: {error}");
                super::keys::set_muted(true);
                let mut store = store();
                (store.sealed, store.save_in) = (true, None);
            }
        }
    }
    let due = {
        let mut store = store();
        match store.save_in {
            Some(0) => {
                store.save_in = None;
                store.now.clone()
            }
            left => {
                store.save_in = left.map(|t| t - 1);
                None
            }
        }
    };
    if let Some(settings) = due {
        if let Err(error) = host.data_files().write(&path, settings.write().as_bytes()) {
            eprintln!("{MOD_ID}: voice settings can't be written: {error}");
        }
    }
}
