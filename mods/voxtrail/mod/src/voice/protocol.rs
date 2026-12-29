//! Both game payloads must be declared on clients, LAN hosts and dedicated servers.
use super::server;
use crate::MOD_ID;
use mod_api::{HandlerThread, PayloadCodec, PayloadId, PlayerRef, Registrar, ServerHost, ToClient, ToServer};
use std::sync::OnceLock;

/// What a client tells the server through the game's connection.
#[derive(PayloadCodec)]
pub enum FromClient {
    /// Wants to take part; the server answers with a [`Welcome`].
    Enter,
    Leave,
    /// Bodies of `Spoken`, packed, by a client without UDP. None at all when it has just lost it.
    Frames {
        session: i32,
        /// Packets the client had sent over UDP in this session by then.
        sent: i64,
        bodies: Vec<u8>,
    },
}

/// What the server tells a client through the game's connection.
#[derive(PayloadCodec)]
pub enum FromServer {
    Welcome(Welcome),
    /// All the others with voice chat.
    Everybody(Vec<Someone>),
    /// Bodies of `Heard`, packed.
    Frames(Vec<u8>),
}

#[derive(PayloadCodec)]
pub struct Welcome {
    pub session: i32,
    pub to_server: Vec<u8>,
    pub to_client: Vec<u8>,
    /// 0 when the server has no UDP.
    pub port: u16,
    /// Empty: where the player found the game.
    pub host: String,
}

#[derive(PayloadCodec)]
pub struct Someone {
    pub number: i32,
    pub player: Vec<u8>,
    pub name: String,
}

pub(super) static TO_SERVER: OnceLock<ToServer<FromClient>> = OnceLock::new();
static TO_CLIENT: OnceLock<ToClient<FromServer>> = OnceLock::new();

pub fn register(registrar: &mut dyn Registrar, receive: fn(FromServer)) {
    let mut payloads = registrar.payload_handlers();
    let mut view = payloads.registrar("1").executes_on(HandlerThread::Network);
    let to_server =
        view.play_to_server_typed::<FromClient>(PayloadId(format!("{MOD_ID}:voice_to_server")), |message, context| {
            if let Ok(player) = context.player() {
                server::receive(player.uuid(), message);
            }
            Ok(())
        });
    let to_client =
        view.play_to_client_typed::<FromServer>(PayloadId(format!("{MOD_ID}:voice_to_client")), move |message, _| {
            receive(message);
            Ok(())
        });
    let _ = TO_SERVER.set(to_server);
    let _ = TO_CLIENT.set(to_client);
}

/// For the server's end. False when it didn't go out: the engine throws messages away while too much of the world still
/// waits for the player, which happens to a slow computer after joining and after a death.
pub fn tell(host: &mut dyn ServerHost, player: PlayerRef, message: &FromServer) -> bool {
    TO_CLIENT.get().is_some_and(|way| way.send(host, player, message).is_ok())
}
