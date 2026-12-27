use super::*;
const CHARGE: &str = "christmasfriends:frost_charge";
const FROST: &str = "minecraft:frosted_ice";
static SHOTS: Mutex<BTreeMap<u32, Point>> = Mutex::new(BTreeMap::new());
pub fn reset() {
    SHOTS.lock().unwrap().clear();
}
pub fn leave(id: u32) {
    SHOTS.lock().unwrap().remove(&id);
}

// Only remember ice placed over source water. The level attachment survives
// chunk unloads and never replaces a player's subsequent construction.
static THAW: AttachmentType<Vec<(Pos, i64)>> = AttachmentType {
    namespace: crate::MOD_ID,
    name: "thaw",
    default: Vec::new,
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |list| {
            Ok(Compound::from([(
                "ice".into(),
                Tag::List(
                    list.iter()
                        .flat_map(|&([x, y, z], t)| {
                            [x as i64, y as i64, z as i64, t].map(Tag::Long)
                        })
                        .collect(),
                ),
            )]))
        },
        decode: |data| {
            let Some(Tag::List(vals)) = data.get(&"ice".into()) else {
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
pub fn tick(h: World, l: LevelRef, now: i64) {
    if now % 5 == 0
        && let Ok(Some(mut list)) = THAW.get_existing(h, Holder::Level)
    {
        let len = list.len();
        list.retain(|&(p, t)| {
            now < t
                || !l.is_loaded(h, p)
                || (id(h, l, p) == FROST && !change(h, l, p, "minecraft:water"))
        });
        if list.len() != len {
            let _ = THAW.set(h, Holder::Level, list);
        }
    }
    // A snowball normally passes through fluids. Trace its next tick against
    // both blocks and water so a direct hit on open water forms a bridge too.
    let pending = SHOTS.lock().unwrap().clone();
    for (eid, dir) in pending {
        let Some(shot) = h.entity(eid) else {
            leave(eid);
            continue;
        };
        if shot.level(h) != Some(l) {
            continue;
        }
        let (Some(a), Some(v)) = (shot.position(h), shot.velocity(h)) else {
            continue;
        };
        let b = std::array::from_fn(|i| a[i] + v[i]);
        if let Some(hit) = l.clip(h, a, b, ClipBlock::Collider, ClipFluid::Water)
            && !hit.miss
            && id(h, l, hit.block) == "minecraft:water"
        {
            freeze(h, l, hit.block, dir);
            leave(eid);
            shot.discard(h);
        }
    }
}
fn bridge(at: Pos, [dx, _, dz]: Point) -> [Pos; 15] {
    let (a, b) = if dx.abs() > dz.abs() {
        (dx.signum() as i32, 0)
    } else {
        (0, if dz < 0. { -1 } else { 1 })
    };
    std::array::from_fn(|i| {
        let (f, s) = (i as i32 / 3, i as i32 % 3 - 1);
        offset(at, [a * f - b * s, 0, b * f + a * s])
    })
}
fn freeze(h: World, l: LevelRef, at: Pos, dir: Point) {
    let Some(now) = l.game_time(h) else { return };
    let Ok(data) = THAW.get_existing(h, Holder::Level) else {
        return;
    };
    let mut list = data.unwrap_or_default();
    for [x, y, z] in bridge(at, dir) {
        for y in [y, y - 1, y + 1] {
            let p = [x, y, z];
            if id(h, l, p) == "minecraft:water"
                && l.block_property(h, p, "level").as_deref() == Some("0")
                && matches!(
                    id(h, l, [x, y + 1, z]).as_str(),
                    "minecraft:air" | "minecraft:cave_air"
                )
                && change(h, l, p, "minecraft:frosted_ice[age=0]")
            {
                list.push((p, now + 300));
                break;
            }
        }
    }
    if !list.is_empty() {
        let _ = THAW.set(h, Holder::Level, list);
    }
}
pub fn throw(h: World, p: PlayerRef, s: &ItemStack) -> Option<()> {
    let dir = p.entity().view_vector(h)?;
    let shot = h.spawn_projectile_from_rotation(
        LivingRef::new(p.entity()),
        &Identifier::parse("minecraft:snowball").ok()?,
        s,
        0.,
        1.4,
        0.2,
    )?;
    SHOTS.lock().unwrap().insert(shot.entity().id(), dir);
    p.entity()
        .play_sound(h, "minecraft:entity.snowball.throw", 0.9, 1.);
    Some(())
}
pub fn dispense(h: World, e: &DispenserActsEvent<'_>) -> Option<Dispensed> {
    if e.stack.item().id(h).to_string() != CHARGE {
        return None;
    }
    let l = h.level(e.dimension)?;
    let face = e.facing.normal();
    let dir = face.map(f64::from);
    let at = offset(e.pos, face);
    if id(h, l, at) == "minecraft:water" {
        freeze(h, l, at, dir)
    } else {
        let n = h.summon(
            e.dimension,
            "minecraft:snowball",
            center(at),
            Compound::new(),
        )?;
        let shot = h.entity(n)?;
        if !shot.set_velocity(h, dir.map(|x| x * 1.1)) {
            shot.discard(h);
            return Some((Some(e.stack.clone()), 1001));
        }
        SHOTS.lock().unwrap().insert(n, dir);
    }
    Some((e.stack.clone().shrink(1), 1000))
}
fn furnace(h: World, l: LevelRef, p: Pos, face: Pos) {
    if id(h, l, p) != "minecraft:furnace" {
        return;
    }
    let side = match face {
        [1, 0, 0] => "east",
        [-1, 0, 0] => "west",
        [0, 0, 1] => "south",
        [0, 0, -1] => "north",
        _ => return,
    };
    if l.block_property(h, p, "facing").as_deref() != Some(side) {
        return;
    }
    if let Some(be) = h.block_entity(l, p)
        && let Some(data) = be.data(h)
    {
        let key = if data.contains_key(&"BurnTime".into()) {
            "BurnTime"
        } else {
            "lit_time_remaining"
        };
        if !matches!(data.get(&key.into()),Some(Tag::Short(n)) if *n>0)
            && !matches!(data.get(&key.into()),Some(Tag::Int(n)) if *n>0)
        {
            let _ = be.merge_data(
                h,
                Compound::from([
                    (key.into(), Tag::Short(200)),
                    ("lit_total_time".into(), Tag::Short(200)),
                ]),
            );
        }
    }
}
pub fn impact(h: World, event: &ProjectileImpactEvent<'_>, kind: Option<Kind>) -> Option<()> {
    if event.kind != "minecraft:snowball" {
        return None;
    }
    let l = h.level(event.dimension)?;
    let charge = SHOTS.lock().unwrap().remove(&event.projectile);
    let at = event.block;
    if let Some(dir) = charge {
        freeze(h, l, pos(event.at), dir);
        return Some(());
    }
    if let Some(target) = event.entity.and_then(|n| h.entity(n)) {
        if event.entity_kind == "christmasfriends:icicle_lurker" {
            super::encounters::dislodge(h, target);
        }
        if kind?.name() == "frostbite" && LivingRef::new(target).is_blocking(h) == Some(true) {
            let dir = target.view_vector(h)?;
            let s = stack(h, CHARGE)?;
            let shot = h.spawn_projectile_from_rotation(
                LivingRef::new(target),
                &Identifier::parse("minecraft:snowball").ok()?,
                &s,
                0.,
                1.4,
                0.,
            )?;
            SHOTS.lock().unwrap().insert(shot.entity().id(), dir);
            return Some(());
        }
        return None;
    }
    super::encounters::distract(h, l, event.at);
    if !grief(h, l) {
        return None;
    }
    match kind?.name() {
        "wicked_snowman" => {
            let p = offset(at, [0, 1, 0]);
            if l.temperature_at(h, p)? < 0.15
                && matches!(id(h, l, p).as_str(), "minecraft:air" | "minecraft:cave_air")
                && l.has_collisions(
                    h,
                    [
                        at[0] as f64 + 0.4,
                        at[1] as f64 + 0.95,
                        at[2] as f64 + 0.4,
                        at[0] as f64 + 0.6,
                        at[1] as f64 + 1.,
                        at[2] as f64 + 0.6,
                    ],
                ) == Some(true)
            {
                change(h, l, p, "minecraft:snow[layers=1]");
            }
        }
        "sulfur_salamander" => furnace(h, l, at, event.face),
        _ => {}
    }
    None
}
#[test]
fn frost_bridge_is_three_wide_five_long_in_all_directions() {
    for d in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
        let cells = bridge([0, 8, 0], d.map(f64::from));
        assert_eq!(
            cells
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            15
        );
        assert!(cells.contains(&[4 * d[0], 8, 4 * d[2]]));
        assert!(cells.iter().all(|p| p[1] == 8));
    }
}
