//! Places where nature put something, and when: saved with the level, so that the next one needs room or time.
use crate::{ID, mobs::Point};
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, ServerHost, Tag};

pub type Haunts = Vec<([i32; 3], i64)>;
pub type Store = AttachmentType<Haunts>;
const KEY: &str = "all";

pub const fn store(name: &'static str) -> Store {
    AttachmentType { namespace: ID, name, default: Vec::new, copy_on_death: false, sync: false, codec: Some(CODEC) }
}
const CODEC: AttachmentCodec<Haunts> = AttachmentCodec {
    encode: |all| {
        let row = |&([x, y, z], t): &([i32; 3], i64)| [x.into(), y.into(), z.into(), t].map(Tag::Long);
        Ok(Compound::from([(KEY.into(), Tag::List(all.iter().flat_map(row).collect()))]))
    },
    decode: |data| {
        let Some(Tag::List(all)) = data.get(&KEY.into()) else { return Err(AttachmentError::Decode) };
        let row = |row: &[Tag]| match row {
            [Tag::Long(x), Tag::Long(y), Tag::Long(z), Tag::Long(t)] => Ok(([*x as i32, *y as i32, *z as i32], *t)),
            _ => Err(AttachmentError::Decode),
        };
        all.chunks(4).map(row).collect()
    },
};

fn taken(all: &Haunts, at: Point, now: i64, apart: f64, again: i64) -> bool {
    let near = |pos: [i32; 3]| (0..3).map(|i| (f64::from(pos[i]) - at[i]).powi(2)).sum::<f64>() < apart * apart;
    all.iter().any(|&(pos, tick)| now - tick < again && near(pos))
}
/// Whether nature may put something here, which it then remembers: nothing came closer than `apart` in the last `again`
/// ticks. What became of it doesn't matter, so killing it doesn't make room for the next.
pub fn claim(h: &mut dyn ServerHost, store: &'static Store, at: Point, now: i64, apart: f64, again: i64) -> bool {
    let mut all = store.get_existing(h, Holder::Level).ok().flatten().unwrap_or_default();
    if taken(&all, at, now, apart, again) {
        return false;
    }
    all.retain(|(_, tick)| now - tick < again);
    all.push((at.map(|v| v.floor() as i32), now));
    store.set(h, Holder::Level, all).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_one_needs_room_or_time() {
        let all = vec![([0, 40, 0], 1000)];
        assert!(taken(&all, [60., 40., 60.], 1900, 96., 1000));
        assert!(!taken(&all, [70., 40., 70.], 1900, 96., 1000));
        assert!(!taken(&all, [0.; 3], 2000, 96., 1000));
    }

    #[test]
    fn places_survive_a_save() {
        let all = vec![([-5, 40, 1_000_000], 1000), ([7, -60, 3], 90_000)];
        assert_eq!((CODEC.decode)(&(CODEC.encode)(&all).unwrap()).unwrap(), all);
    }
}
