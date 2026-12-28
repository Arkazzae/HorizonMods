//! Per-level deadlines for blocks with a temporary state. Refreshing a
//! position replaces its deadline. Save deadlines across chunk unloads.
use mod_api::*;
type Entry = ([i32; 3], i64);

static DEADLINES: AttachmentType<Vec<Entry>> = AttachmentType {
    namespace: crate::ID,
    name: "block_timers",
    default: Vec::new,
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |rows| {
            Ok(Compound::from([(
                "blocks".into(),
                Tag::List(
                    rows.iter()
                        .flat_map(|&([x, y, z], t)| {
                            [x as i64, y as i64, z as i64, t].map(Tag::Long)
                        })
                        .collect(),
                ),
            )]))
        },
        decode: |data| {
            let Some(Tag::List(vals)) = data.get(&"blocks".into()) else {
                return Err(AttachmentError::Decode);
            };
            vals.chunks(4)
                .map(|row| {
                    let [Tag::Long(x), Tag::Long(y), Tag::Long(z), Tag::Long(t)] = row else {
                        return Err(AttachmentError::Decode);
                    };
                    Ok(([*x as i32, *y as i32, *z as i32], *t))
                })
                .collect()
        },
    }),
};

pub fn arm(h: &mut dyn ServerHost, l: LevelRef, pos: [i32; 3], ticks: i64) -> Result<(), ()> {
    let end = l.game_time(h).ok_or(())? + ticks;
    let mut rows = DEADLINES
        .get_existing(h, Holder::Level)
        .map_err(|_| ())?
        .unwrap_or_default();
    rows.retain(|(p, _)| *p != pos);
    rows.push((pos, end));
    DEADLINES.set(h, Holder::Level, rows).map_err(|_| ())
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef, advance: fn(&str) -> Option<(String, i64)>) {
    let Some(now) = l.game_time(h).filter(|n| n % 5 == 0) else {
        return;
    };
    let Ok(Some(mut rows)) = DEADLINES.get_existing(h, Holder::Level) else {
        return;
    };
    let mut changed = false;
    rows.retain_mut(|(pos, end)| {
        if *end > now || !l.is_loaded(h, *pos) {
            return true;
        }
        let Some(current) = l.block_state(h, *pos).and_then(|s| h.block_state_string(s)) else {
            return true;
        };
        if let Some((next, delay)) = advance(&current) {
            let Some(state) = h.block_state_id(&next) else {
                return true;
            };
            if l.set_block(h, *pos, state, BlockUpdateFlags::CLIENTS)
                .is_err()
            {
                return true;
            }
            if delay > 0 {
                *end = now + delay;
                changed = true;
                return true;
            }
        }
        changed = true;
        false
    });
    if changed {
        let _ = DEADLINES.set(h, Holder::Level, rows);
    }
}

#[test]
fn deadlines_survive_a_level_reload() {
    let codec = DEADLINES.codec.as_ref().unwrap();
    let entries = vec![([-120, -23, 76], 12345678910), ([0, 5, -11], 2500)];
    let saved = (codec.encode)(&entries).unwrap();
    assert_eq!((codec.decode)(&saved).unwrap(), entries);
}
