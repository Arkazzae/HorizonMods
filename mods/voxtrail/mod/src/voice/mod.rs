//! Voice chat in the game. The rules are in `voxtrail_audio`; here are the sockets, the sound card and the
//! hooks.
//!
//! How a voice travels, one file per station:
//!
//! ```text
//! mic ─► link ─► server ─► link ─► speaker
//!                                     ▲
//!                                    room ─► sounds
//! ```
//!
//! **Threads.** The game thread only copies values in and out of the statics of these files. Capturing, sending,
//! receiving with mixing, and the rays each have a thread of their own, which ends when the player leaves the world.
//! Nothing here may wait for another thread while it runs in a hook, and no lock is held while the host is called.

mod crypt;
pub mod hud;
pub mod keys;
pub mod link;
pub mod mic;
mod mimic;
pub mod room;
pub mod server;
pub mod settings;
pub mod sounds;
pub mod speaker;
pub mod window;

use mod_api::{ClientHost, PlayerRef, Registrar};

pub fn register(registrar: &mut dyn Registrar) {
    let _ = registrar.register_setting(
        mod_api::SettingSpec::toggle("postman_echo", "setting.voxtrail.postman_echo", false)
            .tooltip("setting.voxtrail.postman_echo.tip"),
    );
    keys::register(registrar);
    link::register(registrar);
}

pub fn client_tick(host: &mut dyn ClientHost) {
    settings::client_tick(host);
    keys::client_tick(host);
    mic::client_tick(host);
    speaker::client_tick(host);
    mimic::tick(host);
    window::client_tick(host);
    // The rest must not bring back there what `client_left` has closed.
    if host.local_player().is_none() {
        return;
    }
    link::client_tick(host);
    room::client_tick(host);
    hud::client_tick(host);
}

/// The player left the world: the microphone closes, the threads end.
pub fn client_left() {
    mimic::clear();
    window::closing();
    mic::closed();
    link::closed();
    speaker::closed();
    room::closed();
    hud::closed();
}

/// Where a player's mouth is.
pub fn mouth(host: &dyn mod_api::Host, player: PlayerRef) -> Option<[f64; 3]> {
    player.entity().eye_position(host).map(|[x, y, z]| [x, y - 0.15, z])
}
