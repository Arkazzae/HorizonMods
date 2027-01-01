//! Places in a level and a tick that belongs to each, saved with the level.
use mod_api::{AttachmentCodec, AttachmentError, Compound, Tag};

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
