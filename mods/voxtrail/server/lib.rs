//! Dedicated servers forward voice packets without capturing or decoding audio.
mod achievements;
mod voice {
    mod crypt;
    pub mod protocol;
    pub mod server;
}

use mod_api::*;

const MOD_ID: &str = "voxtrail";

#[derive(Default)]
struct Voxtrail;

#[mod_api::horizon_mod]
impl Hooks for Voxtrail {
    fn data_pack_files(&self, _: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        achievements::root(event);
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        // Declare both directions. Only a client receives replies.
        voice::protocol::register(registrar, |_| {});
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            voice::server::tick(host, event.level);
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        voice::server::closed();
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        voice::server::joined(host, event.player);
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        voice::server::left(event.player);
    }
}
