//! Rivers for players who join the world of somebody else. Only the server can read the land a plan is made from, and the
//! seed would tell a guest the whole map, so it sends the currents of the chunks around each guest.
use super::current::{Tile, tile};
use super::world::{self, Later};
use std::collections::HashMap;
use std::sync::{PoisonError, RwLock};

/// Chunks around it that a guest keeps.
pub const KEPT: i32 = 12;

/// What a guest has heard. None in a world of its own.
static HEARD: RwLock<Option<HashMap<[i32; 2], Tile>>> = RwLock::new(None);

/// One bit for each column with water, then the words of those.
pub(super) fn pack(tile: &Tile) -> Vec<u8> {
    let Some(words) = tile else { return Vec::new() };
    let mut packed = vec![0; 32];
    for (i, word) in words.iter().enumerate().filter(|(_, word)| **word != 0) {
        packed[i / 8] |= 1 << (i % 8);
        packed.extend(word.to_le_bytes());
    }
    packed
}

/// None if a server sent something else.
pub(super) fn unpack(packed: &[u8]) -> Option<Tile> {
    if packed.is_empty() {
        return Some(None);
    }
    let (wet, words) = packed.split_at_checked(32)?;
    let count = wet.iter().map(|bits| bits.count_ones() as usize).sum::<usize>();
    if words.len() != count * 4 {
        return None;
    }
    let mut words = words.chunks_exact(4).map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]));
    let mut tile = Box::new([0; 256]);
    for i in (0..256).filter(|i| wet[i / 8] >> (i % 8) & 1 == 1) {
        tile[i] = words.next()?;
    }
    Some(Some(tile))
}

/// The currents of a chunk, ready to be sent.
pub fn packed(x: i32, z: i32) -> Result<Vec<u8>, Later> {
    world::ready(x, z).map(|patch| pack(&tile(patch.as_deref())))
}

/// Takes in what the server says about a chunk. False if that makes no sense.
pub fn hear(at: [i32; 2], packed: &[u8]) -> bool {
    let Some(tile) = unpack(packed) else { return false };
    HEARD.write().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(at, tile);
    true
}

/// What the server has said about a chunk.
pub(super) fn heard(at: [i32; 2]) -> Option<Tile> {
    HEARD.read().unwrap_or_else(PoisonError::into_inner).as_ref()?.get(&at).cloned()
}

pub(super) fn is_guest() -> bool {
    HEARD.read().unwrap_or_else(PoisonError::into_inner).is_some()
}

/// Forgets the chunks a guest has left behind.
pub(super) fn leave_behind(center: [i32; 2]) {
    if let Some(heard) = HEARD.write().unwrap_or_else(PoisonError::into_inner).as_mut() {
        heard.retain(|[x, z], _| (x - center[0]).abs().max((z - center[1]).abs()) <= 2 * KEPT);
    }
}

/// Forgets everything, when a player leaves the world.
pub fn forget() {
    *HEARD.write().unwrap_or_else(PoisonError::into_inner) = None;
}
