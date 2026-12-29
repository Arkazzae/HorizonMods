use crate::{
    rules::Album,
    wire::{self, Reader, Writer},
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

pub struct Board(pub [(String, u16); crate::waters::TOTAL]);
impl Default for Board {
    fn default() -> Self {
        Self(std::array::from_fn(|_| Default::default()))
    }
}
impl Board {
    fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        for (who, n) in &self.0 {
            w.text(who);
            w.u16(*n)
        }
        w.0
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut b = Self::default();
        let mut r = Reader(bytes);
        for (i, row) in b.0.iter_mut().enumerate() {
            if crate::waters::legacy_length(i) && r.0.is_empty() {
                break;
            }
            *row = (r.text()?, r.u16()?)
        }
        Some(b)
    }
    fn load(file: Result<Vec<u8>, ConfigFileError>) -> Result<Self, String> {
        match file {
            Ok(bytes) => Self::decode(&bytes).ok_or_else(|| "damaged file".into()),
            Err(ConfigFileError::NotFound) => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
}
fn error(host: &dyn ServerHost, message: &str) {
    let _ = host
        .messages()
        .console_log("angler", ConsoleLevel::Error, message);
}
static RECORDS: Mutex<Option<Board>> = Mutex::new(None);
pub fn reset() {
    *RECORDS.lock().unwrap() = None
}
/// Enters a catch, if there is one. A new record comes back with the length it beat.
fn board(host: &dyn ServerHost, entry: Option<(usize, String, u16)>) -> (Vec<u8>, Option<u16>) {
    let mut guard = RECORDS.lock().unwrap();
    let path = ConfigPath::new("records-v1.dat").unwrap();
    if guard.is_none() {
        match Board::load(host.world_data_files().read(&path)) {
            Ok(rows) => *guard = Some(rows),
            // Stay unloaded, so that no catch replaces the file and the next call retries.
            Err(e) => {
                error(
                    host,
                    &format!("Unable to read world records, keeping records-v1.dat: {e}"),
                );
                return (Board::default().encode(), None);
            }
        }
    }
    let rows = guard.as_mut().unwrap();
    let mut beaten = None;
    if let Some((i, name, mm)) = entry
        && mm > rows.0[i].1
    {
        beaten = Some(rows.0[i].1);
        rows.0[i] = (name, mm);
    }
    let bytes = rows.encode();
    if beaten.is_some() && host.world_data_files().write(&path, &bytes).is_err() {
        error(host, "Unable to save world records");
    }
    (bytes, beaten)
}
pub fn screen(host: &mut dyn ServerHost, p: PlayerRef, kind: u8) -> Writer {
    let mut w = Writer(vec![kind]);
    w.album(&album(host, p));
    w.0.extend(board(host, None).0);
    w
}
pub fn table(host: &dyn ServerHost) -> Writer {
    let mut w = Writer(vec![wire::RECORDS]);
    w.0.extend(board(host, None).0);
    w
}
/// Whether the species is new in the album, and the length it beat when it is a record.
pub fn caught(host: &mut dyn ServerHost, p: PlayerRef, i: usize, mm: u16) -> (bool, Option<u16>) {
    let holder = Holder::Player(p.uuid());
    let fresh = match ALBUM.get(host, holder) {
        Ok(mut a) => {
            let fresh = a.add(i, mm);
            if ALBUM.set(host, holder, a).is_err() {
                error(host, "Unable to save fishing album");
            }
            fresh
        }
        Err(e) => {
            error(
                host,
                &format!("Unable to read fishing album, keeping the saved one: {e:?}"),
            );
            false
        }
    };
    let who = p.name(host).unwrap_or_else(|| p.uuid().to_string());
    (fresh, board(host, Some((i, who, mm))).1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_saves_keep_the_original_indices() {
        let mut b = Board::default();
        b.0[23] = ("Jan".into(), 550);
        let mut old = b.encode();
        old.truncate(old.len() - 3 * (crate::waters::TOTAL - crate::waters::BASE));
        assert_eq!(Board::decode(&old).unwrap().0, b.0);
        let mut a = Album::default();
        a.add(23, 550);
        let mut w = Writer::new();
        w.album(&a);
        assert_eq!(Reader(&w.0[..24 * 6]).album(), Some(a.clone()));
        assert!(Reader(&w.0[..23 * 6]).album().is_none());
        let n = crate::waters::VANILLA_START;
        assert_eq!(n, 29);
        a.add(n - 1, 190);
        let mut w = Writer::new();
        w.album(&a);
        assert_eq!(Reader(&w.0[..n * 6]).album(), Some(a));
        b.0[n - 1] = ("Ewa".into(), 190);
        let mut old = b.encode();
        old.truncate(old.len() - 3 * (crate::waters::TOTAL - n));
        assert_eq!(Board::decode(&old).unwrap().0, b.0);
    }
    #[test]
    fn only_a_missing_file_starts_an_empty_board() {
        let mut b = Board::default();
        b.0[2] = ("Ola".into(), 300);
        let bytes = b.encode();
        assert_eq!(Board::load(Ok(bytes.clone())).ok().unwrap().0, b.0);
        assert!(Board::load(Err(ConfigFileError::NotFound)).is_ok());
        assert!(Board::load(Ok(bytes[..43].to_vec())).is_err());
        assert!(Board::load(Ok(Vec::new())).is_err());
        assert!(Board::load(Err(ConfigFileError::Io("denied".into()))).is_err());
    }
    #[test]
    fn persistence() {
        let mut b = Board::default();
        b.0[crate::waters::TOTAL - 1] = ("Żaneta".into(), 660);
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
