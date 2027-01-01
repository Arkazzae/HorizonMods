//! Sends the currents around each guest from the server to its game.
use crate::rivers::guests;
use mod_api::{LevelRef, PayloadCodec, PayloadId, Registrar, ServerHost, ToClient};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock, PoisonError};

/// Chunks around a guest that it is told about.
const NEAR: i32 = 8;
/// Chunks that are sent to one guest at a time.
const AT_ONCE: usize = 24;
/// Ticks between two looks at where the guests are.
pub const PAUSE: i64 = 10;

/// The currents of one chunk, packed by `pack`. Without water the list is empty.
#[derive(PayloadCodec)]
struct Currents {
    x: i32,
    z: i32,
    columns: Vec<u8>,
}

static DOWN: OnceLock<ToClient<Currents>> = OnceLock::new();
/// What each guest has been told.
static TOLD: Mutex<Option<HashMap<u128, HashSet<[i32; 2]>>>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel = view.play_to_client_typed::<Currents>(PayloadId("hydroflow:currents".into()), |told, _| {
        if guests::hear([told.x, told.z], &told.columns) { Ok(()) } else { Err("malformed currents".into()) }
    });
    let _ = DOWN.set(channel);
}

/// Tells every guest in the Overworld about the chunks that came near since the last time.
pub fn tell(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(channel) = DOWN.get() else { return };
    let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    let told = told.get_or_insert_default();
    let guests: Vec<_> = (level.online_players(host).unwrap_or_default().into_iter())
        .filter(|player| !player.is_singleplayer_owner(host))
        .filter_map(|player| Some((player, player.entity().position(host)?)))
        .collect();
    // Whoever left forgets, and so does a guest in another dimension.
    told.retain(|id, _| guests.iter().any(|(player, _)| player.uuid() == *id));
    for (player, [x, _, z]) in guests {
        let center = [x, z].map(|v| v.floor() as i32 >> 4);
        let far = |[x, z]: [i32; 2]| (x - center[0]).abs().max((z - center[1]).abs());
        let known = told.entry(player.uuid()).or_default();
        known.retain(|&at| far(at) <= guests::KEPT);
        let around = -NEAR..=NEAR;
        let mut missing: Vec<[i32; 2]> = around.clone().flat_map(|z| around.clone().map(move |x| [center[0] + x, center[1] + z])).collect();
        missing.retain(|at| !known.contains(at));
        missing.sort_unstable_by_key(|&at| far(at));
        for at in missing.into_iter().take(AT_ONCE) {
            let Ok(columns) = guests::packed(at[0], at[1]) else { continue };
            let currents = Currents { x: at[0], z: at[1], columns };
            if channel.send(host, player, &currents).is_ok() {
                known.insert(at);
            }
        }
    }
}

/// Forgets every guest, when the server stops.
pub fn close() {
    *TOLD.lock().unwrap_or_else(PoisonError::into_inner) = None;
}
