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
fn read(
    host: &mut (impl AttachmentStore + ?Sized),
    player: u128,
) -> Result<Album, AttachmentError> {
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

// Horizon saves advancements separately from player data. A successful attachment
// write updates the live player, but the next player save may still be pending.
fn album_path(player: u128) -> ConfigPath {
    ConfigPath::new(&format!("albums-v1/{player:032x}.dat")).unwrap()
}

// Adler-32 covers both the UUID and the album. A truncated file can otherwise
// have exactly the length of an older catalog and still pass the v1 decoder.
fn checksum(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u32, 0_u32);
    for &byte in bytes {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    b << 16 | a
}

fn snapshot(player: u128, a: &Album) -> Vec<u8> {
    let mut w = Writer(player.to_le_bytes().to_vec());
    w.album(a);
    w.u32(checksum(&w.0));
    w.0
}

fn load_snapshot(player: u128, file: Result<Vec<u8>, ConfigFileError>) -> Result<Album, String> {
    let bytes = match file {
        Err(ConfigFileError::NotFound) => return Ok(Album::default()),
        Err(e) => return Err(e.to_string()),
        Ok(bytes) => bytes,
    };
    let Some((bytes, sum)) = bytes.split_last_chunk::<4>() else {
        return Err("truncated snapshot".into());
    };
    if checksum(bytes) != u32::from_le_bytes(*sum) {
        return Err("damaged snapshot".into());
    }
    let Some(data) = bytes.strip_prefix(&player.to_le_bytes()) else {
        return Err("wrong owner or truncated header".into());
    };
    let mut r = Reader(data);
    r.album()
        .filter(|_| r.0.is_empty())
        .ok_or_else(|| "damaged or incompatible snapshot".into())
}

fn update(
    store: &mut (impl AttachmentStore + ?Sized),
    player: u128,
    saved: &Album,
    original: Option<&Album>,
    catch: Option<(usize, u16)>,
) -> Result<(Album, Option<bool>), AttachmentError> {
    let mut a = read(store, player)?;
    let mut changed = preserve(&mut a, saved);
    if let Some(old) = original {
        changed |= preserve(&mut a, old);
    }
    // Merge before incrementing. Otherwise a stale player file can swallow
    // another catch of a species that already appears in the snapshot.
    let fresh = catch.map(|(i, mm)| a.add(i, mm));
    if changed || fresh.is_some() {
        ALBUM.set(store, Holder::Player(player), a.clone())?;
    }
    Ok((a, fresh))
}

fn save_snapshot(
    player: u128,
    saved: Result<Album, String>,
    current: &Album,
    write: impl FnOnce(&[u8]) -> Result<(), ConfigFileError>,
) -> Result<(), String> {
    // Never replace a file we couldn't read, or create one for an empty album.
    if saved? != *current {
        write(&snapshot(player, current)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn reconcile(
    host: &mut dyn ServerHost,
    player: u128,
    original: Option<&Album>,
    catch: Option<(usize, u16)>,
) -> Result<(Album, Option<bool>), AttachmentError> {
    let path = album_path(player);
    let saved = load_snapshot(player, host.world_data_files().read(&path));
    let (a, fresh) = update(
        host,
        player,
        saved.as_ref().unwrap_or(&Album::default()),
        original,
        catch,
    )?;
    let result = save_snapshot(player, saved, &a, |bytes| {
        host.world_data_files().write(&path, bytes)
    });
    if let Err(e) = result {
        error(
            host,
            &format!("Cannot back up fishing album for {player:032x}: {e}"),
        );
        // The live attachment still belongs to the player. Defer the criterion
        // until welcome() reads a saved catch on the next login.
        return Ok((a, None));
    }
    Ok((a, fresh))
}

pub fn cloned(host: &mut dyn ServerHost, e: &PlayerCloneEvent<'_>) {
    let mut restore = || -> Result<(), AttachmentError> {
        let original = e.original.attachment(host, &ALBUM)?;
        reconcile(host, e.player, Some(&original), None)?;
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
    let a = match reconcile(host, p.uuid(), None, None) {
        Ok((a, _)) => a,
        Err(e) => {
            error(
                host,
                &format!(
                    "Cannot check fishing album for {:032x} at {event}: {e:?}",
                    p.uuid()
                ),
            );
            return;
        }
    };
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
    let fresh = reconcile(host, p.uuid(), None, Some((i, mm)))
        .map_err(|e| {
            error(
                host,
                &format!(
                    "Cannot record catch for {:032x} in fishing album: {e:?}",
                    p.uuid()
                ),
            );
        })
        .ok()
        .and_then(|(_, fresh)| fresh);
    let who = p.name(host).unwrap_or_else(|| p.uuid().to_string());
    (fresh, board(host, Some((i, who, mm))).1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stale_player_save_catches_up_without_sharing_or_recounting_fish() {
        let mut a = Attachments::default();
        let mut b = Attachments::default();
        let empty = Album::default();
        let ids = [2, 4, 5];
        let granted = ids.map(|i| {
            CriterionProgress::new(
                crate::waters::species(i).id.to_owned(),
                Some("today".into()),
            )
        });
        update(&mut a, 11, &empty, None, None).unwrap();
        assert!(a.to_nbt().is_empty());
        let stale = a.to_nbt();
        update(&mut b, 22, &empty, None, Some((2, 320))).unwrap();
        for (i, mm) in [(2, 250), (4, 620), (2, 235), (5, 800)] {
            update(&mut a, 11, &empty, None, Some((i, mm))).unwrap();
        }
        let full = read(&mut a, 11).unwrap();
        let bytes = snapshot(11, &full);
        // Simulate saved advancements and a player .dat that never reached disk.
        let mut rejoined = Attachments::from_nbt(stale.clone());
        let old = read(&mut rejoined, 11).unwrap();
        assert_eq!(missing_entries(&old, &granted).len(), 3);
        assert_eq!(old.stage(), 0);
        let saved = load_snapshot(11, Ok(bytes)).unwrap();
        for _ in 0..3 {
            // Login, travel out and back use the same UUID.
            let (now, fresh) = update(&mut rejoined, 11, &saved, None, None).unwrap();
            assert!(fresh.is_none());
            assert_eq!(now, full);
            assert_eq!(now.entries[2], (2, 250));
            assert_eq!(now.stage(), 1);
            assert!(missing_entries(&now, &granted).is_empty());
        }
        // Exercise the SDK's raw and decoded attachment copy paths.
        let disk = Attachments::from_nbt(rejoined.to_nbt());
        for mut respawn in [
            disk.copy_on_death().unwrap(),
            rejoined.copy_on_death().unwrap(),
        ] {
            assert_eq!(read(&mut respawn, 11).unwrap(), full);
            update(&mut respawn, 11, &saved, Some(&full), None).unwrap();
            assert_eq!(read(&mut respawn, 11).unwrap(), full);
        }
        let mut stale = Attachments::from_nbt(stale);
        let (now, fresh) = update(&mut stale, 11, &saved, None, Some((2, 260))).unwrap();
        assert_eq!(fresh, Some(false));
        assert_eq!(now.entries[2], (3, 260));
        assert_eq!(read(&mut b, 22).unwrap().entries[2], (1, 320));
        assert_eq!(read(&mut b, 22).unwrap().stage(), 0);
    }

    #[test]
    fn a_failed_backup_keeps_the_live_album_for_a_retry_and_skips_unreadable_files() {
        let mut player = Attachments::default();
        let old = Album::default();
        let (a, _) = update(&mut player, 11, &old, None, Some((4, 600))).unwrap();
        assert!(
            save_snapshot(11, Ok(old.clone()), &a, |_| Err(ConfigFileError::Io(
                "full".into()
            )))
            .is_err()
        );
        assert!(save_snapshot(11, Err("unreadable".into()), &a, |_| panic!()).is_err());
        let (retry, _) = update(&mut player, 11, &old, None, None).unwrap();
        let mut bytes = vec![];
        save_snapshot(11, Ok(old), &retry, |data| {
            bytes.extend_from_slice(data);
            Ok(())
        })
        .unwrap();
        assert_eq!(load_snapshot(11, Ok(bytes)).unwrap().entries[4], (1, 600));
        save_snapshot(11, Ok(a), &retry, |_| panic!()).unwrap();
    }

    #[test]
    fn snapshots_refuse_other_players_and_damaged_or_incompatible_data() {
        let mut a = Album::default();
        a.add(2, 200);
        let mut bytes = snapshot(11, &a);
        assert_ne!(album_path(11), album_path(22));
        assert!(load_snapshot(22, Ok(bytes.clone())).is_err());
        assert!(load_snapshot(11, Ok(bytes[..16 + 24 * 6 + 4].to_vec())).is_err());
        bytes[28] ^= 1;
        assert!(load_snapshot(11, Ok(bytes)).is_err());
        let mut future = snapshot(11, &a);
        future.truncate(future.len() - 4);
        future.extend([0; 6]);
        future.extend(checksum(&future).to_le_bytes());
        assert!(load_snapshot(11, Ok(future)).is_err());
        assert!(load_snapshot(11, Err(ConfigFileError::Io("denied".into()))).is_err());
        assert_eq!(
            load_snapshot(11, Err(ConfigFileError::NotFound)),
            Ok(Album::default())
        );
    }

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
