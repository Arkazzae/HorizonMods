use super::*;
const NEST: &str = "christmasfriends:raptor_nest";
const DAY: i64 = 24000;
static INCUBATING: AttachmentType<Vec<(Pos, i64)>> = AttachmentType {
    namespace: MOD_ID,
    name: "nests",
    default: Vec::new,
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |all| {
            Ok(Compound::from([(
                "eggs".into(),
                Tag::List(
                    all.iter()
                        .flat_map(|&([x, y, z], t)| {
                            [
                                Tag::Long(x as i64),
                                Tag::Long(y as i64),
                                Tag::Long(z as i64),
                                Tag::Long(t),
                            ]
                        })
                        .collect(),
                ),
            )]))
        },
        decode: |data| {
            let Some(Tag::List(vals)) = data.get(&"eggs".into()) else {
                return Err(AttachmentError::Decode);
            };
            if vals.len() % 4 != 0 {
                return Err(AttachmentError::Decode);
            }
            vals.chunks_exact(4)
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
pub fn wild_nest(h: World, l: LevelRef, at: Point) {
    if !work::grief(h, l) {
        return;
    }
    let pos = at.map(|n| n.floor() as i32);
    for (dx, dz) in [(2, 1), (-1, 2), (-2, -1), (1, -2)] {
        let spot = shift(pos, dx, 0, dz);
        if block_id(h, l, spot) == "minecraft:air"
            && matches!(
                block_id(h, l, shift(spot, 0, -1, 0)).as_str(),
                "minecraft:grass_block"
                    | "minecraft:dirt"
                    | "minecraft:podzol"
                    | "minecraft:moss_block"
            )
        {
            change(h, l, spot, "christmasfriends:raptor_nest[facing=west]");
            break;
        }
    }
}
fn warm(h: &dyn Host, l: LevelRef, pos: Pos) -> bool {
    block_id(h, l, shift(pos, 0, -1, 0)) == "minecraft:moss_block"
        && (1..=6).any(|dy| block_id(h, l, shift(pos, 0, dy, 0)).ends_with("_leaves"))
}
pub fn block(h: World, event: &RightClickBlockEvent<'_>) -> Option<InteractionResult> {
    let click = event.click;
    let p = h.player(click.player)?;
    let l = p.entity().level(h)?;
    let base = click.pos;
    if p.is_spectator(h)? || !p.may_build(h)? || !p.may_interact(h, base)? {
        return None;
    }
    if block_id(h, l, base) == NEST {
        if click.stack.is_some() {
            return None;
        }
        let egg = stack(h, EGG)?;
        if change(h, l, base, "minecraft:air") {
            let _ = p.give_stack(h, egg);
            if let Ok(Some(mut list)) = INCUBATING.get_existing(h, Holder::Level) {
                list.retain(|(pos, _)| *pos != base);
                let _ = INCUBATING.set(h, Holder::Level, list);
            }
        }
        return Some(InteractionResult::Consume);
    }
    let egg = click.stack?;
    if egg.item().id(h).to_string() != EGG {
        return None;
    }
    let pos = shift(base, 0, 1, 0);
    if !p.may_interact(h, pos)? || !warm(h, l, pos) || block_id(h, l, pos) != "minecraft:air" {
        return None;
    }
    let mut list = INCUBATING
        .get_existing(h, Holder::Level)
        .ok()?
        .unwrap_or_default();
    list.retain(|(at, _)| *at != pos);
    list.push((pos, l.game_time(h)? + DAY));
    if !change(h, l, pos, "christmasfriends:raptor_nest[facing=north]") {
        return None;
    }
    if INCUBATING.set(h, Holder::Level, list).is_err() || !consume(h, p, click.hand, egg.clone()) {
        change(h, l, pos, "minecraft:air");
        return None;
    }
    Some(InteractionResult::Consume)
}
pub(super) fn tick(h: World, l: LevelRef, now: i64) {
    let Ok(Some(mut nests)) = INCUBATING.get_existing(h, Holder::Level) else {
        return;
    };
    let old_len = nests.len();
    nests.retain(|&(pos, due)| {
        if !l.is_loaded(h, pos) {
            return true;
        }
        if block_id(h, l, pos) != NEST
            || l.block_property(h, pos, "facing").as_deref() == Some("west")
        {
            return false;
        }
        if now < due - MINUTE || !warm(h, l, pos) {
            return true;
        }
        if now < due {
            if l.block_property(h, pos, "facing").as_deref() != Some("south") {
                change(h, l, pos, "christmasfriends:raptor_nest[facing=south]");
            }
            return true;
        }
        let mut at = center(pos);
        at[1] += 0.2;
        if !change(h, l, pos, "minecraft:air") {
            return true;
        }
        if spawn_young(h, l, RAPTOR, at, now, None).is_none() {
            change(h, l, pos, "christmasfriends:raptor_nest[facing=south]");
            return true;
        }
        hearts(h, l, at);
        false
    });
    if nests.len() != old_len {
        let _ = INCUBATING.set(h, Holder::Level, nests);
    }
}

#[test]
fn egg_deadlines_survive_negative_coordinates_and_reload() {
    let eggs = vec![([-18, -4, 115], 24000), ([4096, 74, -2048], i64::MAX)];
    let codec = INCUBATING.codec.as_ref().unwrap();
    let data = (codec.encode)(&eggs).unwrap();
    assert_eq!((codec.decode)(&data).unwrap(), eggs);
    let broken = Compound::from([("eggs".into(), Tag::List(vec![Tag::Long(9)]))]);
    assert!((codec.decode)(&broken).is_err());
}
