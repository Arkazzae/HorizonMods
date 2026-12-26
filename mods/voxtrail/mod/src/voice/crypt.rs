//! Seals and opens voice packets: ChaCha20-Poly1305, one key per direction and session, the nonce from the counter.

use chacha20poly1305::aead::rand_core::RngCore;
use chacha20poly1305::aead::{AeadInPlace, OsRng};
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce, Tag};
use voxtrail_audio::packet::{HEADER, Header};

const TAG: usize = 16;

/// Bytes from the system's own randomness. `None` when it has none to give.
pub fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    OsRng.try_fill_bytes(&mut bytes).ok()?;
    Some(bytes)
}

pub struct Key(ChaCha20Poly1305);

impl Key {
    pub fn new(bytes: &[u8; 32]) -> Self {
        Self(ChaCha20Poly1305::new(bytes.into()))
    }

    /// A whole packet around the body that `write` appends. A counter must never be used twice with one key.
    pub fn seal(&self, header: Header, write: impl FnOnce(&mut Vec<u8>)) -> Option<Vec<u8>> {
        let front = header.write();
        let mut packet = Vec::with_capacity(160);
        packet.extend_from_slice(&front);
        write(&mut packet);
        let tag = self.0.encrypt_in_place_detached(&nonce(header.counter), &front, &mut packet[HEADER..]).ok()?;
        packet.extend_from_slice(&tag);
        Some(packet)
    }

    /// The body of a packet, if it was sealed with this key and nobody has touched it since.
    pub fn open<'a>(&self, header: Header, packet: &'a mut [u8]) -> Option<&'a [u8]> {
        let (front, rest) = packet.split_at_mut_checked(HEADER)?;
        let (body, tag) = rest.split_at_mut_checked(rest.len().checked_sub(TAG)?)?;
        self.0.decrypt_in_place_detached(&nonce(header.counter), front, body, Tag::from_slice(tag)).ok()?;
        Some(body)
    }
}

fn nonce(counter: u64) -> Nonce {
    let mut nonce = Nonce::default();
    nonce[4..].copy_from_slice(&counter.to_le_bytes());
    nonce
}
