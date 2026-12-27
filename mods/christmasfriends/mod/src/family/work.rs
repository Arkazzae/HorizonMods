use super::*;
pub(super) fn grief(h: &dyn Host, l: LevelRef) -> bool {
    l.game_rule(h, "minecraft:mob_griefing") != Ok(Some(GameRuleValue::Bool(false)))
}
pub(super) fn find(
    h: &dyn Host,
    l: LevelRef,
    p: Pos,
    r: i32,
    dy: std::ops::RangeInclusive<i32>,
    test: impl Fn(&str) -> bool,
) -> Option<Pos> {
    find_at(h, l, p, r, dy, |b, _| test(b))
}
fn find_at(
    h: &dyn Host,
    l: LevelRef,
    p: Pos,
    r: i32,
    dy: std::ops::RangeInclusive<i32>,
    test: impl Fn(&str, Pos) -> bool,
) -> Option<Pos> {
    for d in 0..=r {
        for x in -d..=d {
            for z in -d..=d {
                if x.abs().max(z.abs()) != d || x * x + z * z > r * r {
                    continue;
                }
                for y in dy.clone() {
                    let at = shift(p, x, y, z);
                    if l.is_loaded(h, at) && test(&block_id(h, l, at), at) {
                        return Some(at);
                    }
                }
            }
        }
    }
    None
}
fn lit(h: &dyn Host, l: LevelRef, q: Pos) -> bool {
    let name = block_id(h, l, q);
    (name == "minecraft:candle" || name.ends_with("_candle"))
        && l.block_property(h, q, "lit").as_deref() == Some("true")
}
fn apiary(h: &dyn Host, l: LevelRef, p: Pos) -> Option<(Pos, Pos)> {
    l.block_entities(h, shift(p, -10, -6, -10), shift(p, 11, 7, 11))?
        .into_iter()
        .filter(|b| matches!(b.id.as_str(), "minecraft:beehive" | "minecraft:bee_nest"))
        .find_map(|b| {
            let candle = find_at(h, l, b.pos, 4, -3..=3, |name, q| {
                (name == "minecraft:candle" || name.ends_with("_candle"))
                    && l.block_property(h, q, "lit").as_deref() == Some("true")
            })?;
            Some((b.pos, candle))
        })
}
pub(super) fn hive(h: &dyn Host, l: LevelRef, p: Pos) -> Option<Pos> {
    apiary(h, l, p).map(|(hive, _)| hive)
}

fn insert(h: World, l: LevelRef, p: Pos, beans: &ItemStack) -> bool {
    let Some(b) = h.block_entity(l, p) else {
        return false;
    };
    if b.lock(h).is_some()
        || b.data(h)
            .is_none_or(|d| d.contains_key(&"LootTable".into()))
    {
        return false;
    }
    for i in 0..27 {
        let next = match b.item_slot(h, i) {
            Ok(None) => beans.clone(),
            Ok(Some(mut s)) if s.is_stackable_with(beans) && s.count() + beans.count() <= 64 => {
                if s.grow(beans.count()).is_err() {
                    continue;
                }
                s
            }
            _ => continue,
        };
        return h
            .transaction(|h, tx| match b.set_item_slot(h, tx, i, Some(next)) {
                Ok(true) => Ok(()),
                _ => Err(()),
            })
            .is_ok();
    }
    false
}
pub(super) fn cocoa(h: World, l: LevelRef, e: EntityRef, p: PlayerRef) -> Option<()> {
    if !grief(h, l) || !p.may_build(h)? {
        return None;
    }
    let pos = e.block_position(h)?;
    let cocoa = find_at(h, l, pos, 3, 0..=6, |b, q| {
        b == "minecraft:cocoa" && l.block_property(h, q, "age").as_deref() == Some("2")
    })?;
    if !p.may_interact(h, cocoa)? {
        return None;
    }
    let direction = l.block_property(h, cocoa, "facing")?;
    let mut beans = stack(h, "minecraft:cocoa_beans")?;
    beans.grow(1).ok()?;
    if !change(
        h,
        l,
        cocoa,
        &format!("minecraft:cocoa[age=0,facing={direction}]"),
    ) {
        return None;
    }
    e.play_sound(h, "minecraft:block.crop.break", 0.7, 1.);
    if let Some(at) = find(h, l, pos, 4, -1..=1, |b| b == "minecraft:barrel")
        && p.may_interact(h, at)?
        && insert(h, l, at, &beans)
    {
        return Some(());
    }
    let [x, y, z] = center(cocoa);
    let _ = l.spawn_item(h, x, y, z, beans, 10);
    Some(())
}
fn target(tags: &[String], key: &str) -> Option<Pos> {
    let s = tags.iter().find_map(|s| s.strip_prefix(key))?;
    let mut values = s.split(',').map(|s| s.parse().ok());
    Some([values.next()??, values.next()??, values.next()??])
}
fn write_pos(h: World, e: EntityRef, key: &str, [x, y, z]: Pos) {
    write(h, e, key, format!("{x},{y},{z}"));
}
pub(super) fn search(h: World, e: EntityRef, now: i64) -> Option<()> {
    let l = e.level(h)?;
    let pos = e.block_position(h)?;
    if active(&e.tags(h)?, "cff_sniff_", now) {
        return None;
    }
    // Brushable blocks already have block entities. No 33³ block sweep.
    let at = l
        .block_entities(h, shift(pos, -16, -16, -16), shift(pos, 17, 17, 17))?
        .into_iter()
        .filter(|b| block_id(h, l, b.pos) == "minecraft:suspicious_sand")
        .map(|b| b.pos)
        .filter_map(|at| Some((e.distance_to_sqr(h, center(at))?, at)))
        .filter(|(d, _)| *d <= 256.)
        .min_by(|a, b| a.0.total_cmp(&b.0))?
        .1;
    write_pos(h, e, "cff_sand_", at);
    write(h, e, "cff_sniff_", now + 400);
    animate(h, e, "notice", now);
    Some(())
}
pub(super) fn retrieve(
    h: World,
    l: LevelRef,
    e: EntityRef,
    p: PlayerRef,
    now: i64,
    tags: &[String],
) -> bool {
    let Some(pos) = e.position(h) else {
        return false;
    };
    if !active(tags, "cff_fetch_", now) {
        if (now + e.id() as i64) % 20 != 0
            || LivingRef::new(p.entity())
                .hand_item(h, Hand::Main)
                .is_some()
        {
            return false;
        }
        let Some(hit) = p.entity().pick_with_fluids(h, 8., true) else {
            return false;
        };
        if hit.miss || hit.world_border || block_id(h, l, hit.block) != "minecraft:water" {
            return false;
        }
        write_pos(h, e, "cff_dive_", hit.block);
        write(h, e, "cff_fetch_", now + 400);
    }
    let Some(site) = target(tags, "cff_dive_") else {
        return false;
    };
    if active(tags, "cff_bring_", now) {
        return false;
    }
    let point = center(site);
    if distance(pos, point) > 18. {
        return false;
    }
    // Entity::is_in_water is only defined for living entities. Floating
    // drops can bob slightly above the surface between two server ticks.
    let Some((item, to)) = near(h, l, point, 16.)
        .into_iter()
        .filter_map(|o| {
            let s = h.item_entity(o)?;
            let at = o.position(h)?;
            if distance(at, point) > 16.
                || distance(at, pos) > 16.
                || s.pickup_delay(h)? > 0
                || s.target(h).is_some_and(|id| id != p.uuid())
                || (s.owner(h) != Some(p.entity()) && s.target(h) != Some(p.uuid()))
            {
                return None;
            }
            let [x, y, z] = at;
            let wet = [y, y - 0.25].into_iter().any(|height| {
                block_id(h, l, [x, height, z].map(|v| v.floor() as i32)) == "minecraft:water"
            });
            wet.then_some((o, at))
        })
        .min_by(|a, b| distance(pos, a.1).total_cmp(&distance(pos, b.1)))
    else {
        return false;
    };
    if distance(pos, to) < 1.5 {
        if let Some(dest) = p.entity().position(h) {
            if !item.teleport_to(h, dest, None) {
                return false;
            }
            write(h, e, "cff_fetch_", 0);
            write(h, e, "cff_bring_", now + 40);
            e.play_sound(h, "minecraft:entity.dolphin.play", 1., 1.);
        }
    } else if let Some(k) = Kind::from("christmasfriends:seal") {
        glide(h, l, e, k, pos, to, 0.3);
    }
    true
}
fn sow(h: World, l: LevelRef, e: EntityRef, pos: Pos) -> Option<()> {
    let here = center(pos);
    for entity in near(h, l, here, 5.) {
        let Some(item) = h.item_entity(entity) else {
            continue;
        };
        if item.target(h).is_some()
            || item.pickup_delay(h)? != 0
            || !LivingRef::new(e).has_line_of_sight(h, entity)?
        {
            continue;
        }
        let s = item.stack(h)?;
        let name = match s.item().id(h).to_string().as_str() {
            "minecraft:wheat_seeds" => "minecraft:wheat",
            "minecraft:beetroot_seeds" => "minecraft:beetroots",
            "minecraft:melon_seeds" => "minecraft:melon_stem",
            "minecraft:pumpkin_seeds" => "minecraft:pumpkin_stem",
            _ => continue,
        };
        let eye = e.eye_position(h)?;
        let at = find_at(h, l, pos, 5, -1..=0, |id, at| {
            if id != "minecraft:farmland" {
                return false;
            }
            let q = shift(at, 0, 1, 0);
            let [x, y, z] = center(q);
            block_id(h, l, q) == "minecraft:air"
                && l.line_of_sight(h, eye, [x, y + 0.15, z]) == Some(true)
        })?;
        let crop = shift(at, 0, 1, 0);
        if change(h, l, crop, name) {
            let consumed = match s.shrink(1) {
                None => entity.discard(h),
                Some(next) => item.set_stack(h, next) == Ok(true),
            };
            if !consumed {
                change(h, l, crop, "minecraft:air");
            } else {
                e.play_sound(h, "minecraft:item.crop.plant", 0.6, 1.);
            }
        }
        break;
    }
    Some(())
}
fn flower(id: &str) -> bool {
    matches!(
        id,
        "minecraft:dandelion"
            | "minecraft:poppy"
            | "minecraft:cornflower"
            | "minecraft:oxeye_daisy"
            | "minecraft:sunflower"
            | "minecraft:allium"
    )
}
fn pollinate(
    h: World,
    l: LevelRef,
    e: EntityRef,
    pos: Pos,
    k: Kind,
    now: i64,
    tags: &[String],
) -> Option<()> {
    if l.day_time(h)?.rem_euclid(24000) < 13000 {
        return None;
    }
    // Check the three remembered cells each visit. Scan the volume only on
    // acquiring a route and after one of its endpoints is changed.
    let route = target(tags, "cff_hive_")
        .zip(target(tags, "cff_candle_"))
        .zip(target(tags, "cff_flower_"));
    let (hive, flowers) = match route {
        Some(((hive, candle), flowers))
            if lit(h, l, candle)
                && matches!(
                    block_id(h, l, hive).as_str(),
                    "minecraft:beehive" | "minecraft:bee_nest"
                )
                && flower(&block_id(h, l, flowers))
                && e.distance_to_sqr(h, center(hive))? < 196. =>
        {
            (hive, flowers)
        }
        _ => {
            if active(tags, "cff_scan_", now) {
                return None;
            }
            write(h, e, "cff_scan_", now + 80);
            let (hive, candle) = apiary(h, l, pos)?;
            let flowers = find(h, l, pos, 5, -2..=2, flower)?;
            write_pos(h, e, "cff_hive_", hive);
            write_pos(h, e, "cff_candle_", candle);
            write_pos(h, e, "cff_flower_", flowers);
            (hive, flowers)
        }
    };
    let loaded = tagged(tags, "cff_pollen");
    let at = if loaded { hive } else { flowers };
    let mut to = center(at);
    to[1] += 1.;
    let from = e.position(h)?;
    glide(h, l, e, k, from, to, 0.23);
    if distance(from, to) < 1.5 {
        if loaded {
            e.remove_tag(h, "cff_pollen");
        } else {
            e.add_tag(h, "cff_pollen");
        }
    }
    if loaded && (now + e.id() as i64) % 40 == 0 {
        for dy in 1..=4 {
            let at = shift(pos, 0, -dy, 0);
            let block = block_id(h, l, at);
            if block == "minecraft:air" {
                continue;
            }
            let max = match block.as_str() {
                "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => 7,
                "minecraft:beetroots" => 3,
                _ => break,
            };
            let age = l.block_property(h, at, "age")?.parse::<u8>().ok()?;
            if age < max {
                change(h, l, at, &format!("{block}[age={}]", age + 1));
            }
            break;
        }
    }
    Some(())
}
fn graze(h: World, l: LevelRef, e: EntityRef, pos: Pos, now: i64) -> Option<()> {
    let at = find(h, l, pos, 3, 0..=0, |b| {
        matches!(b, "minecraft:short_grass" | "minecraft:fern")
    })?;
    let [x, y, z] = center(at);
    if !l.line_of_sight(h, e.eye_position(h)?, [x, y + 0.2, z])? {
        return None;
    }
    let s = stack(h, "minecraft:wheat_seeds")?;
    if change(h, l, at, "minecraft:air") {
        let _ = l.spawn_item(h, x, y + 0.2, z, s, 10);
        animate(h, e, "graze", now);
    }
    Some(())
}
pub(super) fn step(
    h: World,
    l: LevelRef,
    e: EntityRef,
    k: Kind,
    now: i64,
    tags: &[String],
) -> bool {
    let Some(pos) = e.block_position(h) else {
        return false;
    };
    let phase = now + e.id() as i64;
    match k.name() {
        "ptarmigan" if phase % 60 == 0 && grief(h, l) => {
            sow(h, l, e, pos);
        }
        "candle_bee" if grief(h, l) => {
            return pollinate(h, l, e, pos, k, now, tags).is_some();
        }
        "capybara"
            if phase % 60 == 0
                && read::<i64>(tags, "cff_fed_")
                    .is_some_and(|t| (0..MINUTE).contains(&(now - t)))
                && grief(h, l) =>
        {
            return graze(h, l, e, pos, now).is_some();
        }
        "fennec" if active(tags, "cff_sniff_", now) && !tagged(tags, "cff_sit") => {
            if let Some(at) = target(tags, "cff_sand_")
                && let Some(mob) = h.mob(e)
                && let Some(from) = e.position(h)
            {
                let to = center(at);
                if distance(from, to) > 1.9 {
                    mob.move_to(h, to, 1.2);
                } else {
                    mob.stop(h);
                    face(h, e, from, to);
                    write(h, e, "cff_sniff_", 0);
                    e.add_tag(h, "cff_sit");
                    LivingRef::new(e).set_in_sitting_pose(h, true);
                    animate(h, e, "rest", now);
                }
                return true;
            }
        }
        "muskox" => {
            if e.leashable(h) != Some(true) {
                e.set_leashable(h, true);
            }
            if tagged(tags, "cff_pack") && block_id(h, l, pos) == "minecraft:powder_snow" {
                e.set_ticks_frozen(h, 0);
                if let Some([x, y, z]) = e.velocity(h) {
                    e.set_velocity(h, [x, y.max(0.18), z]);
                }
            }
            if let Some(LeashHolder::Entity(who)) = e.leash_holder(h)
                && let Some(at) = who.position(h)
                && let Some(mob) = h.mob(e)
            {
                if e.distance_to_sqr(h, at).is_some_and(|d| d > 4.) {
                    mob.move_to(h, at, 1.);
                }
                return true;
            }
        }
        _ => {}
    }
    false
}
