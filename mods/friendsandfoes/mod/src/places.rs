//! Places in a level and a tick that belongs to each, saved with the level.
use crate::MOD_ID;
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, ServerHost, Tag};

pub type Places = Vec<([i32; 3], i64)>;

pub const CODEC: AttachmentCodec<Places> = AttachmentCodec {
    encode: |all| {
        let row = |&([x, y, z], t): &([i32; 3], i64)| [x.into(), y.into(), z.into(), t].map(Tag::Long);
        Ok(Compound::from([(KEY.into(), Tag::List(all.iter().flat_map(row).collect()))]))
    },
    decode: |data| {
        let Some(Tag::List(all)) = data.get(&KEY.into()) else {
            return Err(AttachmentError::Decode);
        };
        if all.len() % 4 != 0 {
            return Err(AttachmentError::Decode);
        }
        all.chunks_exact(4)
            .map(|row| {
                let [Tag::Long(x), Tag::Long(y), Tag::Long(z), Tag::Long(t)] = row else {
                    return Err(AttachmentError::Decode);
                };
                Ok(([*x as i32, *y as i32, *z as i32], *t))
            })
            .collect()
    },
};
/// The name nests were saved under first.
const KEY: &str = "eggs";

pub type Store = AttachmentType<Places>;
pub const fn store(name: &'static str) -> Store {
    AttachmentType { namespace: MOD_ID, name, default: Vec::new, copy_on_death: false, sync: false, codec: Some(CODEC) }
}

fn taken(all: &Places, at: [f64; 3], now: i64, apart: f64, again: i64) -> bool {
    let near = |pos: [i32; 3]| (0..3).map(|i| (f64::from(pos[i]) - at[i]).powi(2)).sum::<f64>() < apart * apart;
    all.iter().any(|&(pos, tick)| now - tick < again && near(pos))
}
/// Whether nature may put something here, which it then remembers: nothing came closer than `apart` in the last `again`
/// ticks. What became of it doesn't matter, so killing it doesn't make room for the next.
pub fn claim(h: &mut dyn ServerHost, store: &'static Store, at: [f64; 3], now: i64, apart: f64, again: i64) -> bool {
    let mut all = store.get_existing(h, Holder::Level).ok().flatten().unwrap_or_default();
    if taken(&all, at, now, apart, again) {
        return false;
    }
    all.retain(|(_, tick)| now - tick < again);
    all.push((at.map(|v| v.floor() as i32), now));
    store.set(h, Holder::Level, all).is_ok()
}

#[cfg(test)]
#[test]
fn the_next_one_needs_room_or_time() {
    let all = vec![([0, 40, 0], 1000)];
    assert!(taken(&all, [60., 40., 60.], 1900, 96., 1000));
    assert!(!taken(&all, [70., 40., 70.], 1900, 96., 1000));
    assert!(!taken(&all, [0.; 3], 2000, 96., 1000));
}
