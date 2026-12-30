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
            let mut reader = Reader(b);
            let album = reader.album().ok_or(AttachmentError::Decode)?;
            // A longer save may belong to a newer catalog. Don't truncate it on the next catch.
            reader
                .0
                .is_empty()
                .then_some(album)
                .ok_or(AttachmentError::Decode)
        },
    }),
};
fn read(host: &mut dyn ServerHost, player: u128) -> Result<Album, AttachmentError> {
    // Opening the album or checking a milestone must never store a blank album.
    ALBUM
        .get_existing(host, Holder::Player(player))
        .map(Option::unwrap_or_default)
}

pub fn album(host: &mut dyn ServerHost, p: PlayerRef) -> Album {
    read(host, p.uuid()).unwrap_or_else(|e| {
        error(
            host,
            &format!("Cannot read fishing album for {:032x}: {e:?}", p.uuid()),
        );
        Album::default()
    })
}

/// A replacement may already contain the copied album. Never count the same catches twice.
fn preserve(current: &mut Album, original: &Album) -> bool {
    let mut changed = false;
    for (entry, &(count, best)) in current.entries.iter_mut().zip(&original.entries) {
        let next = (entry.0.max(count), entry.1.max(best));
        changed |= next != *entry;
        *entry = next;
    }
    changed
}

pub fn cloned(host: &mut dyn ServerHost, e: &PlayerCloneEvent<'_>) {
    let mut restore = || -> Result<(), AttachmentError> {
        let original = e.original.attachment(host, &ALBUM)?;
        let mut current = read(host, e.player)?;
        if preserve(&mut current, &original) {
            ALBUM.set(host, Holder::Player(e.player), current)?;
        }
        Ok(())
    };
    if let Err(err) = restore() {
        error(
            host,
            &format!(
                "Cannot preserve fishing album for {:032x}: {err:?}",
                e.player
            ),
        );
    }
}

/// Advancement criteria contain neither catch counts nor lengths. Report the
/// difference without manufacturing personal records or unlocking milestones.
pub fn check_history(host: &mut dyn ServerHost, p: PlayerRef, event: &str) {
    let Ok(a) = read(host, p.uuid()) else { return };
    let Ok(id) = Identifier::parse("angler:album") else {
        return;
    };
    let Some(progress) = p.advancement_progress(host, &id) else {
        return;
    };
    let missing = missing_entries(&a, &progress.criteria);
    if !missing.is_empty() {
        let message = format!(
            "Fishing album for {:032x} at {event} has zero catches for granted criteria {}",
            p.uuid(),
            missing.join(", ")
        );
        let _ = host
            .messages()
            .console_log("angler", ConsoleLevel::Warn, &message);
    }
}

fn missing_entries(a: &Album, criteria: &[CriterionProgress]) -> Vec<&'static str> {
    (0..crate::waters::LARVA)
        .filter(|&i| a.entries[i].0 == 0)
        .map(|i| crate::waters::species(i).id)
        .filter(|id| {
            criteria
                .iter()
                .any(|c| c.name == *id && c.obtained_at.is_some())
        })
        .collect()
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
pub fn screen(host: &mut dyn ServerHost, p: PlayerRef, kind: u8) -> Option<Writer> {
    let mut w = Writer(vec![kind]);
    let album = read(host, p.uuid())
        .map_err(|e| {
            error(
                host,
                &format!("Cannot open fishing album for {:032x}: {e:?}", p.uuid()),
            );
        })
        .ok()?;
    w.album(&album);
    w.0.extend(board(host, None).0);
    Some(w)
}
pub fn table(host: &dyn ServerHost) -> Writer {
    let mut w = Writer(vec![wire::RECORDS]);
    w.0.extend(board(host, None).0);
    w
}
/// Whether the species is new (None on a failed save), and the previous world record.
pub fn caught(
    host: &mut dyn ServerHost,
    p: PlayerRef,
    i: usize,
    mm: u16,
) -> (Option<bool>, Option<u16>) {
    let holder = Holder::Player(p.uuid());
    let fresh = read(host, p.uuid())
        .and_then(|mut a| {
            let fresh = a.add(i, mm);
            ALBUM.set(host, holder, a)?;
            Ok(fresh)
        })
        .map_err(|e| {
            error(
                host,
                &format!(
                    "Cannot record catch for {:032x} in fishing album: {e:?}",
                    p.uuid()
                ),
            );
        })
        .ok();
    let who = p.name(host).unwrap_or_else(|| p.uuid().to_string());
    (fresh, board(host, Some((i, who, mm))).1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copying_records_is_idempotent_and_preserves_both_highs() {
        let mut before = Album::default();
        before.add(2, 410);
        before.add(2, 400);
        before.add(4, 750);
        let mut after = Album::default();
        after.add(2, 440);
        after.add(5, 800);
        assert!(preserve(&mut after, &before));
        assert!(!preserve(&mut after, &before));
        assert_eq!(after.entries[2], (2, 440));
        assert_eq!(after.entries[4], (1, 750));
        assert_eq!(after.entries[5], (1, 800));
        assert_eq!(after.stage(), 1);
        let codec = ALBUM.codec.as_ref().unwrap();
        let mut saved = (codec.encode)(&after).unwrap();
        assert_eq!((codec.decode)(&saved).unwrap(), after);
        let Some(Tag::ByteArray(bytes)) = saved.get_mut(&"v1".into()) else {
            panic!()
        };
        bytes.extend([0; 6]);
        assert!((codec.decode)(&saved).is_err());
    }
    #[test]
    fn granted_criteria_only_identify_the_gap_in_their_owners_album() {
        let mut a = Album::default();
        let mut b = Album::default();
        let granted = [2, 4].map(|i| {
            CriterionProgress::new(
                crate::waters::species(i).id.to_owned(),
                Some("today".into()),
            )
        });
        b.add(2, 200);
        b.add(4, 250);
        assert_eq!(missing_entries(&a, &granted).len(), 2);
        assert!(missing_entries(&b, &granted).is_empty());
        assert_eq!(a, Album::default());
        a.add(2, 110);
        assert_eq!(
            missing_entries(&a, &granted),
            [crate::waters::species(4).id]
        );
    }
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
