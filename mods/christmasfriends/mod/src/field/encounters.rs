use super::*;
const SHELL: &str = "christmasfriends:centipede_molt";
const BUCKET: &str = "christmasfriends:jellyfish_bucket";
const STING: &str = "cff_sting_";
const CAUGHT: &str = "cff_caught_";
const CUT: &str = "cff_cut_";
const RIDE: &str = "cff_swim_";
const CRACK: &str = "cff_crack_";
const ARMOUR: &str = "cff_shell_";
const DIRECT: &str = "cff_direct_";

pub fn direct(h: World, e: EntityRef, to: Point, until: i64) {
    if let Some(tags) = e.tags(h) {
        for t in tags.iter().filter(|s| s.starts_with(DIRECT)) {
            e.remove_tag(h, t);
        }
    }
    let [x, y, z] = pos(to);
    e.add_tag(h, &format!("{DIRECT}{until}_{x}_{y}_{z}"));
}
fn destination(s: &str, now: i64) -> Option<Point> {
    let mut parts = s.strip_prefix(DIRECT)?.split('_');
    if parts.next()?.parse::<i64>().ok()? <= now {
        return None;
    }
    let mut n = || parts.next()?.parse::<i32>().ok();
    Some(center([n()?, n()?, n()?]))
}
pub fn distract(h: World, l: LevelRef, at: Point) {
    let now = l.game_time(h).unwrap_or_default();
    for e in near(h, l, at, 18.) {
        if e.kind(h)
            .is_some_and(|k| k.id(h).to_string() == "christmasfriends:quiet_one")
        {
            direct(h, e, at, now + 100);
            if let Some(m) = h.mob(e) {
                m.move_to(h, at, 1.15);
            }
        }
    }
}
pub fn dislodge(h: World, e: EntityRef) {
    if let Some(now) = e.level(h).and_then(|l| l.game_time(h)) {
        write(h, e, CRACK, now + 100);
        e.set_no_gravity(h, false);
        e.set_velocity(h, [0., -0.42, 0.]);
    }
}
pub fn blocked(h: World, attacker: EntityRef, target: EntityRef) -> bool {
    if LivingRef::new(target).is_blocking(h) != Some(true) {
        return false;
    }
    let (Some(a), Some(b), Some(look)) = (
        attacker.position(h),
        target.position(h),
        target.view_vector(h),
    ) else {
        return false;
    };
    if (a[0] - b[0]) * look[0] + (a[2] - b[2]) * look[2] <= 0. {
        return false;
    }
    if let Some(now) = attacker.level(h).and_then(|l| l.game_time(h)) {
        write(h, attacker, CAUGHT, now + 60);
        if let Some(m) = h.mob(attacker) {
            m.stop(h);
        }
    }
    true
}
pub fn stinger(h: &dyn Host, e: EntityRef) -> bool {
    let now = e.level(h).and_then(|l| l.game_time(h)).unwrap_or_default();
    read(&e.tags(h).unwrap_or_default(), STING) <= now
}
pub fn shed(h: World, l: LevelRef, p: Pos) {
    if grief(h, l)
        && matches!(id(h, l, p).as_str(), "minecraft:air" | "minecraft:cave_air")
        && l.has_collisions(
            h,
            [
                p[0] as f64 + 0.25,
                p[1] as f64 + 1.,
                p[2] as f64 + 0.25,
                p[0] as f64 + 0.75,
                p[1] as f64 + 1.1,
                p[2] as f64 + 0.75,
            ],
        ) == Some(true)
    {
        change(h, l, p, SHELL);
    }
}
pub fn collect(h: World, l: LevelRef, p: PlayerRef, c: &BlockClick<'_>) -> bool {
    if id(h, l, c.pos) != SHELL || !change(h, l, c.pos, "minecraft:air") {
        return false;
    }
    give(h, p.entity(), "christmasfriends:chitin_plate", 1);
    wear(h, p, c.hand);
    true
}
fn wear(h: World, p: PlayerRef, hand: Hand) {
    let living = LivingRef::new(p.entity());
    if p.is_creative(h) == Some(false)
        && let Some(l) = p.entity().level(h)
        && let Some(s) = living.hand_item(h, hand)
        && let Ok(next) = s.hurt_and_break(h, l, 1, Some(p))
    {
        let _ = living.set_hand_item(h, hand, next);
    }
}

const JELLY_COLOR: &str = "christmasfriends:jellyfish_variant";
pub fn jelly_color(uuid: u128, tags: &[String]) -> usize {
    tags.iter()
        .find_map(|tag| {
            tag.strip_prefix("cff_jelly_")?
                .parse::<usize>()
                .ok()
                .filter(|v| *v < 3)
        })
        .unwrap_or(match uuid % 6 {
            0 => 1,
            1 => 2,
            _ => 0,
        })
}

pub fn release(
    h: World,
    l: LevelRef,
    p: PlayerRef,
    c: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let at = offset(c.pos, c.hit.face);
    if !p.may_interact(h, at)? {
        return None;
    }
    let replace = matches!(
        id(h, l, at).as_str(),
        "minecraft:air" | "minecraft:cave_air"
    );
    if replace {
        if l.dimension().id(h)?.to_string() == "minecraft:the_nether"
            || !change(h, l, at, "minecraft:water")
        {
            return None;
        }
    } else if id(h, l, at) != "minecraft:water" {
        return None;
    }
    let mut place = center(at);
    place[1] -= 0.4;
    let mut data = Compound::from([("PersistenceRequired".into(), Tag::Byte(1))]);
    if let Some(Tag::Compound(meta)) = c
        .stack?
        .components()
        .and_then(|v| v.as_nbt().get(&"minecraft:custom_data".into()))
        && let Some(Tag::Byte(color @ 0..=2)) = meta.get(&JELLY_COLOR.into())
    {
        let tag = format!("cff_jelly_{color}");
        data.insert(
            "Tags".into(),
            Tag::List(vec![Tag::String(tag.as_str().into())]),
        );
    }
    let dim = l.dimension().id(h)?.to_string();
    let Some(jelly) = h.summon(&dim, "christmasfriends:jellyfish", place, data) else {
        if replace {
            change(h, l, at, "minecraft:air");
        }
        return None;
    };
    if !p.is_creative(h)? {
        let empty = stack(h, "minecraft:bucket")?;
        if LivingRef::new(p.entity()).set_hand_item(h, c.hand, Some(empty)) != Ok(true) {
            if let Some(e) = h.entity(jelly) {
                e.discard(h);
            }
            if replace {
                change(h, l, at, "minecraft:air");
            }
            return None;
        }
    }
    Some(InteractionResult::Consume)
}

pub fn interact(h: World, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let k = Kind::from(event.kind)?;
    if !matches!(
        k.name(),
        "jellyfish" | "narwhal" | "scorpion" | "vine_snatcher"
    ) {
        return None;
    }
    let e = h.entity(event.entity as u32)?;
    let p = h.players().acting_player()?;
    if p.is_spectator(h)? || !e.is_alive(h)? || e.distance_to_sqr(h, p.entity().position(h)?)? > 25.
    {
        return None;
    }
    let l = e.level(h)?;
    let now = l.game_time(h)?;
    let hand = LivingRef::new(p.entity());
    let s = hand.hand_item(h, event.hand)?;
    let tags = e.tags(h)?;
    match (k.name(), s.item().id(h).to_string().as_str()) {
        ("jellyfish", "minecraft:water_bucket") => {
            let mut out = stack(h, BUCKET)?;
            let color = jelly_color(e.uuid(h)?, &tags);
            let meta = Compound::from([(JELLY_COLOR.into(), Tag::Byte(color as i8))]);
            out.apply_components(&Compound::from([(
                "minecraft:custom_data".into(),
                Tag::Compound(meta),
            )]))
            .ok()?;
            if !hand.set_hand_item(h, event.hand, Some(out)).ok()? {
                return None;
            }
            if !e.discard(h) {
                let _ = hand.set_hand_item(h, event.hand, Some(s));
                return None;
            }
            p.entity()
                .play_sound(h, "minecraft:item.bucket.fill_fish", 1., 1.);
        }
        ("narwhal", "minecraft:salmon") if e.is_in_water(h)? && !e.is_vehicle(h)? => {
            if !p.entity().start_riding(h, e, false) {
                return None;
            }
            if take(h, p, event.hand, &s).is_none() {
                p.entity().stop_riding(h);
                return None;
            }
            write(h, e, RIDE, now + 1200);
            e.play_sound(h, "minecraft:entity.dolphin.play", 1., 0.7);
        }
        ("scorpion", "minecraft:shears")
            if read(&tags, CAUGHT) > now && read(&tags, STING) <= now =>
        {
            give(h, e, "christmasfriends:scorpion_sting", 1)?;
            write(h, e, STING, now + 6000);
            write(h, e, CAUGHT, 0);
            wear(h, p, event.hand);
        }
        ("vine_snatcher", "minecraft:shears")
            if read(&tags, CUT) <= now && read(&tags, "cff_grab_") > now =>
        {
            give(h, e, "minecraft:vine", 2)?;
            write(h, e, CUT, now + 200);
            if let Some(effect) = h.effect_key("minecraft:slowness") {
                hand.remove_effect(h, effect);
            }
            wear(h, p, event.hand);
            animate(h, e, "hide", now);
        }
        _ => return None,
    }
    Some(InteractionResult::Consume)
}

fn ride(h: World, l: LevelRef, e: EntityRef, at: Point, now: i64, tags: &[String]) -> bool {
    let Some(rider) = e.passengers(h).and_then(|v| v.first().copied()) else {
        return false;
    };
    if now >= read(tags, RIDE) {
        rider.stop_riding(h);
        return false;
    }
    let low = rider.air_supply(h).is_some_and(|v| v < 90);
    let mut dir = rider.view_vector(h).unwrap_or([0.; 3]);
    if low {
        dir = [0., 1., 0.];
        if grief(h, l) {
            for dy in 1..=3 {
                let p = offset(pos(at), [0, dy, 0]);
                if id(h, l, p) == "minecraft:ice" {
                    change(h, l, p, "minecraft:air");
                    break;
                }
            }
        }
    }
    if !low && dir[1] > 0. && id(h, l, offset(pos(at), [0, 1, 0])) != "minecraft:water" {
        dir[1] = 0.;
    }
    if low && e.is_in_water(h) == Some(false) {
        dir = [0., -0.08, 0.];
    }
    e.set_velocity(h, dir.map(|v| v * 0.42));
    if let Some([yaw, _]) = rider.rotation(h) {
        e.set_rotation(h, yaw, 0.);
        let _ = e.set_body_yaw(h, yaw);
    }
    true
}
pub fn step(
    h: World,
    l: LevelRef,
    e: EntityRef,
    k: Kind,
    now: i64,
    at: Point,
    released: &mut bool,
) -> bool {
    if !matches!(
        k.name(),
        "jellyfish"
            | "narwhal"
            | "quiet_one"
            | "echo_bat"
            | "icicle_lurker"
            | "vine_snatcher"
            | "scorpion"
    ) {
        return false;
    }
    let tags = e.tags(h).unwrap_or_default();
    match k.name() {
        "narwhal" => return ride(h, l, e, at, now, &tags),
        "jellyfish" if (now + e.id() as i64) % 20 == 0 => {
            for other in near(h, l, at, 1.4) {
                if other
                    .kind(h)
                    .is_some_and(|key| key.id(h).to_string() == "minecraft:drowned")
                    && let Some(slow) = h.effect_key("minecraft:slowness")
                {
                    LivingRef::new(other)
                        .add_effect(h, &ActiveEffect::new(slow, 45, 1, false, true, true));
                }
            }
        }
        "quiet_one" | "echo_bat" => {
            if let Some(goal) = tags.iter().find_map(|s| destination(s, now)) {
                if k.flies() {
                    crate::wildlife::glide(h, l, e, k, at, goal, 0.22);
                } else if let Some(m) = h.mob(e) {
                    m.move_to(h, goal, 1.1);
                }
                return true;
            }
        }
        "icicle_lurker" => {
            if read(&tags, CRACK) > now {
                *released = true;
                for delta in [0, -1] {
                    let p = offset(pos(at), [0, delta, 0]);
                    if id(h, l, p) == "minecraft:pointed_dripstone" {
                        if read(&tags, ARMOUR) <= now {
                            give(h, e, "minecraft:ice", 2 + e.id() % 2);
                            write(h, e, ARMOUR, now + 600);
                        }
                        write(h, e, CRACK, 0);
                        e.set_velocity(h, [0.25, 0.45, 0.25]);
                        break;
                    }
                }
            }
            if read(&tags, ARMOUR) > 0 {
                if read(&tags, ARMOUR) <= now
                    && l.brightness(h, LightLayer::Block, pos(at)) == Some(0)
                {
                    for dy in 2..=6 {
                        let p = offset(pos(at), [0, dy, 0]);
                        if matches!(id(h, l, p).as_str(), "minecraft:air" | "minecraft:cave_air") {
                            continue;
                        }
                        let next = [at[0], p[1] as f64 - k.height, at[2]];
                        if l.has_collisions(
                            h,
                            [
                                next[0] - 0.38,
                                next[1],
                                next[2] - 0.38,
                                next[0] + 0.38,
                                p[1] as f64,
                                next[2] + 0.38,
                            ],
                        ) == Some(false)
                            && e.teleport_to(h, next, None)
                        {
                            write(h, e, ARMOUR, 0);
                            *released = false;
                            e.set_no_gravity(h, true);
                            e.set_velocity(h, [0.; 3]);
                        }
                        break;
                    }
                } else if let Some(m) = h.mob(e)
                    && let Some(p) = l
                        .online_players(h)
                        .and_then(|v| v.first().copied())
                        .and_then(|p| p.entity().position(h))
                {
                    m.move_to(h, [2. * at[0] - p[0], at[1], 2. * at[2] - p[2]], 1.);
                }
                return true;
            }
        }
        "scorpion" if read(&tags, CAUGHT) > now => return true,
        "vine_snatcher" if read(&tags, CUT) > now => return true,
        _ => {}
    }
    false
}

#[test]
fn bucket_color_survives_a_new_uuid_and_rejects_bad_tags() {
    for color in 0..3 {
        for uuid in 0..6 {
            assert_eq!(jelly_color(uuid, &[format!("cff_jelly_{color}")]), color);
        }
    }
    assert_eq!(jelly_color(0, &["cff_jelly_3".into()]), 1);
    assert_eq!(jelly_color(1, &["cff_jelly_-1".into()]), 2);
    assert_eq!(jelly_color(2, &[]), 0);
}
