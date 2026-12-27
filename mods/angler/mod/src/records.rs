use crate::{
    rules::Album,
    wire::{Reader, Writer},
};
use mod_api::*;
use std::sync::Mutex;
static ALBUM: AttachmentType<Album> = AttachmentType {
    namespace: "angler",
    name: "album",
    default: Album::default,
    copy_on_death: true,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |a| {
            let mut w = Writer::new();
            w.album(a);
            Ok([("v1".into(), Tag::ByteArray(w.0))].into_iter().collect())
        },
        decode: |data| {
            let Some(Tag::ByteArray(b)) = data.get(&"v1".into()) else {
                return Err(AttachmentError::Decode);
            };
            Reader(b).album().ok_or(AttachmentError::Decode)
        },
    }),
};
pub fn album(host: &mut dyn ServerHost, p: PlayerRef) -> Album {
    ALBUM
        .get(host, Holder::Player(p.uuid()))
        .unwrap_or_default()
}

#[derive(Default)]
struct Board([(String, u16); 24]);
impl Board {
    fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        for (who, n) in &self.0 {
            w.text(who);
            w.u16(*n)
        }
        w.0
    }
    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut b = Self::default();
        let mut r = Reader(bytes);
        for row in &mut b.0 {
            *row = (r.text()?, r.u16()?)
        }
        Some(b)
    }
}
static RECORDS: Mutex<Option<Board>> = Mutex::new(None);
pub fn reset() {
    *RECORDS.lock().unwrap() = None
}
fn board(host: &dyn ServerHost, entry: Option<(usize, String, u16)>) -> (Vec<u8>, bool) {
    let mut guard = RECORDS.lock().unwrap();
    let path = ConfigPath::new("records-v1.dat").unwrap();
    let rows = guard.get_or_insert_with(|| {
        host.world_data_files()
            .read(&path)
            .ok()
            .and_then(|bytes| Board::decode(&bytes))
            .unwrap_or_default()
    });
    let mut best = false;
    if let Some((i, name, mm)) = entry
        && mm > rows.0[i].1
    {
        rows.0[i] = (name, mm);
        best = true;
    }
    let bytes = rows.encode();
    if best && host.world_data_files().write(&path, &bytes).is_err() {
        let _ = host.messages().console_log(
            "angler",
            ConsoleLevel::Error,
            "Unable to save world records",
        );
    }
    (bytes, best)
}
pub fn screen(host: &mut dyn ServerHost, p: PlayerRef, kind: u8) -> Writer {
    let mut w = Writer(vec![kind]);
    w.album(&album(host, p));
    w.0.extend(board(host, None).0);
    w
}
pub fn caught(host: &mut dyn ServerHost, p: PlayerRef, i: usize, mm: u16) -> (bool, bool) {
    let mut a = album(host, p);
    let fresh = a.add(i, mm);
    if ALBUM.set(host, Holder::Player(p.uuid()), a).is_err() {
        let _ = host.messages().console_log(
            "angler",
            ConsoleLevel::Error,
            "Unable to save fishing album",
        );
    }
    let who = p.name(host).unwrap_or_else(|| p.uuid().to_string());
    let best = board(host, Some((i, who, mm))).1;
    (fresh, best)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistence() {
        let mut b = Board::default();
        b.0[crate::catalog::FISH.len() - 1] = ("Żaneta".into(), 660);
        let bytes = b.encode();
        assert_eq!(Board::decode(&bytes).unwrap().0, b.0);
        assert!(Board::decode(&bytes[..43]).is_none());
        let mut a = Album::default();
        a.add(5, 820);
        let mut w = Writer::new();
        w.album(&a);
        assert_eq!(Reader(&w.0).album(), Some(a))
    }
}
