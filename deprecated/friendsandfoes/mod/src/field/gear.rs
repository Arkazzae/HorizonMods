use super::*;
const BOOTS: &str = "friendsandfoes:centipede_boots";
const ROPE: &str = "friendsandfoes:vine_rope";
const WRAPS: &str = "friendsandfoes:steps";
const HORN: &str = "friendsandfoes:echo_horn";
const CHARGE: &str = "friendsandfoes:frost_charge";

fn data(s: &ItemStack) -> Compound {
    match s
        .components()
        .and_then(|c| c.as_nbt().get(&"minecraft:custom_data".into()))
    {
        Some(Tag::Compound(n)) => n.clone(),
        _ => Compound::new(),
    }
}
fn left(s: &ItemStack) -> i32 {
    match data(s).get(&WRAPS.into()) {
        Some(Tag::Int(n)) => *n,
        _ => 0,
    }
}
fn wrap(s: &mut ItemStack, n: i32) -> bool {
    let mut tag = data(s);
    if n > 0 {
        tag.insert(WRAPS.into(), Tag::Int(n));
    } else {
        tag.remove(&WRAPS.into());
    }
    s.apply_components(&Compound::from([(
        "minecraft:custom_data".into(),
        Tag::Compound(tag),
    )]))
    .is_ok()
}
pub fn quiet(h: &dyn Host, e: EntityRef) -> bool {
    LivingRef::new(e)
        .equipment(h, EquipmentSlot::Feet)
        .is_some_and(|s| left(&s) > 0)
}
static NOISE: Mutex<BTreeMap<u32, i64>> = Mutex::new(BTreeMap::new());
pub fn loud(e: EntityRef, now: i64) -> bool {
    NOISE
        .lock()
        .unwrap()
        .get(&e.id())
        .is_some_and(|&until| now < until)
}
pub fn vibration(h: World, event: &VanillaGameEventEvent<'_>) -> Flow {
    let sound = event
        .event
        .strip_prefix("minecraft:")
        .unwrap_or(event.event);
    if matches!(sound, "hit_ground" | "block_destroy" | "block_break") {
        if let Some(e) = event.cause.and_then(|id| h.entity(id))
            && LivingRef::new(e).player(h).is_some()
            && let Some(now) = e.level(h).and_then(|l| l.game_time(h))
        {
            NOISE.lock().unwrap().insert(e.id(), now + 12);
        }
        return Flow::Continue;
    }
    if sound != "step" {
        return Flow::Continue;
    }
    let Some(e) = event.cause.and_then(|id| h.entity(id)) else {
        return Flow::Continue;
    };
    let who = LivingRef::new(e);
    if let Some(mut feet) = who.equipment(h, EquipmentSlot::Feet) {
        let n = left(&feet);
        if n > 0
            && wrap(&mut feet, n - 1)
            && who.set_equipment(h, EquipmentSlot::Feet, Some(feet)) == Ok(true)
        {
            return Flow::Cancel;
        }
    }
    Flow::Continue
}

pub fn repair(host: HostSide<'_>, e: &mut AnvilUpdateEvent<'_>) {
    let h: &dyn Host = match host {
        HostSide::Server(h) => h,
        HostSide::Client(h) => h,
    };
    let u = &mut e.update;
    if u.left.item().id(h).to_string() != BOOTS {
        return;
    }
    let Some(s) = u
        .right
        .as_ref()
        .filter(|s| s.item().id(h).to_string() == "friendsandfoes:chitin_plate")
    else {
        return;
    };
    let n = u.left.damage().div_ceil(64).min(s.count());
    if n == 0 {
        return;
    }
    let mut output = u.left.clone();
    output.set_damage(output.damage().saturating_sub(64 * n));
    u.output = Some(output);
    u.xp_cost = n as i32;
    u.material_cost = n as i32;
}

#[derive(Default, Clone, Copy)]
struct Climb {
    start: f64,
    paid: u32,
    lift: f64,
}
static CLIMBS: Mutex<BTreeMap<u32, Climb>> = Mutex::new(BTreeMap::new());
static JUMPS: Mutex<BTreeMap<u32, i64>> = Mutex::new(BTreeMap::new());
pub fn wearing_boots(h: &dyn Host, p: EntityRef) -> bool {
    LivingRef::new(p)
        .equipment(h, EquipmentSlot::Feet)
        .is_some_and(|s| s.item().id(h).to_string() == BOOTS)
}
pub fn jump(h: &dyn Host, p: PlayerRef, pressed: bool) {
    if pressed
        && wearing_boots(h, p.entity())
        && let Some(now) = p.entity().level(h).and_then(|l| l.game_time(h))
    {
        JUMPS.lock().unwrap().insert(p.entity().id(), now);
    }
}
pub fn leave(id: u32) {
    NOISE.lock().unwrap().remove(&id);
    CLIMBS.lock().unwrap().remove(&id);
    JUMPS.lock().unwrap().remove(&id);
}
pub fn player(h: World, p: PlayerRef) {
    let e = p.entity();
    if e.on_ground(h) == Some(true) {
        if wearing_boots(h, p.entity())
            && let Some([_, y, _]) = e.position(h)
        {
            CLIMBS.lock().unwrap().insert(
                e.id(),
                Climb {
                    start: y,
                    paid: 0,
                    lift: 0.,
                },
            );
        } else {
            CLIMBS.lock().unwrap().remove(&e.id());
        }
        return;
    }
    let Some(sent) = JUMPS.lock().unwrap().get(&e.id()).copied() else {
        return;
    };
    if !e
        .level(h)
        .and_then(|l| l.game_time(h))
        .is_some_and(|now| (0..=2).contains(&(now - sent)))
    {
        return;
    }
    let who = LivingRef::new(e);
    if p.is_spectator(h) != Some(false) || e.vehicle(h).is_some() {
        return;
    }
    let Some(s) = who
        .equipment(h, EquipmentSlot::Feet)
        .filter(|s| s.item().id(h).to_string() == BOOTS)
    else {
        return;
    };
    let (Some(l), Some([x, y, z]), Some([vx, vy, vz])) = (e.level(h), e.position(h), e.velocity(h))
    else {
        return;
    };
    if l.has_collisions(
        h,
        [x - 0.38, y + 0.1, z - 0.38, x + 0.38, y + 1.55, z + 0.38],
    ) != Some(true)
    {
        return;
    }
    let Some(mut climb) = CLIMBS.lock().unwrap().get(&e.id()).copied() else {
        return;
    };
    let remain = (climb.start + 5. - y).min(5. - climb.lift);
    if remain < 0.01 || vy > 0.22 || y < climb.start - 0.5 {
        return;
    }
    climb.lift += remain.min(0.19);
    let required = (((y - climb.start).max(climb.lift) + 0.01).ceil() as u32).min(5);
    if climb.paid < required && p.is_creative(h) == Some(false) {
        let Ok(next) = s.hurt_and_break(h, l, (required - climb.paid) as i32, Some(p)) else {
            return;
        };
        if who.set_equipment(h, EquipmentSlot::Feet, next) != Ok(true) {
            return;
        }
    }
    // Three blocks up. A jump alone does not get there.
    if required > 3 && climb.paid <= 3 {
        earn(h, p, "friendsandfoes:climb");
    }
    climb.paid = required.max(climb.paid);
    CLIMBS.lock().unwrap().insert(e.id(), climb);
    e.set_fall_distance(h, 0.);
    p.set_velocity(h, [vx, remain.min(0.19), vz]);
}

pub fn block(h: World, event: &RightClickBlockEvent<'_>) -> Option<InteractionResult> {
    let c = event.click;
    let s = c.stack?;
    let p = h.player(c.player)?;
    let l = p.entity().level(h)?;
    if p.is_spectator(h)? || !p.may_build(h)? || !p.may_interact(h, c.pos)? {
        return None;
    }
    let held = s.item().id(h).to_string();
    if held == "friendsandfoes:jellyfish_bucket" {
        return super::encounters::release(h, l, p, c);
    }
    if held == "minecraft:shears" && super::encounters::collect(h, l, p, c) {
        return Some(InteractionResult::Consume);
    }
    if held != ROPE {
        return None;
    }
    let mut target = if id(h, l, c.pos) == ROPE {
        c.pos
    } else {
        offset(c.pos, c.hit.face)
    };
    for _ in 0..128 {
        match id(h, l, target).as_str() {
            ROPE => target[1] -= 1,
            "minecraft:air" | "minecraft:cave_air" => {
                if p.may_interact(h, target)? && change(h, l, target, ROPE) {
                    take(h, p, c.hand, s)?;
                }
                break;
            }
            _ => break,
        }
    }
    Some(InteractionResult::Consume)
}

fn chamber(h: &dyn Host, l: LevelRef, origin: Pos, r: i32) -> Option<Point> {
    // Probe outward in shells. Ignore the chamber the player is already in.
    let mut best = None;
    let mut nearest = r * r + 1;
    for x in (-r..=r).step_by(3) {
        for z in (-r..=r).step_by(3) {
            for y in (-r..=r).step_by(3) {
                let d = x * x + y * y + z * z;
                if d < 16 || d >= nearest {
                    continue;
                }
                let at = offset(origin, [x, y, z]);
                if !l.is_loaded(h, at) {
                    continue;
                }
                let [a, b, c] = center(at);
                if l.has_collisions(h, [a - 1., b - 1., c - 1., a + 1., b + 1., c + 1.])
                    == Some(false)
                    && matches!(
                        id(h, l, at).as_str(),
                        "minecraft:air" | "minecraft:cave_air"
                    )
                    && l.brightness(h, LightLayer::Sky, at) == Some(0)
                {
                    nearest = d;
                    best = Some([a, b, c]);
                }
            }
        }
    }
    best
}
struct Echo {
    dim: String,
    due: i64,
    point: Point,
}
static ECHOES: Mutex<Vec<Echo>> = Mutex::new(Vec::new());
pub fn reset() {
    NOISE.lock().unwrap().clear();
    CLIMBS.lock().unwrap().clear();
    JUMPS.lock().unwrap().clear();
    ECHOES.lock().unwrap().clear();
}
pub fn tick(h: World, l: LevelRef, now: i64) {
    if ECHOES.lock().unwrap().is_empty() {
        return;
    }
    let Some(dim) = l.dimension().id(h) else {
        return;
    };
    let due: Vec<_> = ECHOES
        .lock()
        .unwrap()
        .extract_if(.., |q| q.due <= now && q.dim == dim.to_string())
        .collect();
    for echo in due {
        l.play_sound(
            h,
            "minecraft:block.amethyst_block.chime",
            echo.point,
            SoundSource::Blocks,
            2.,
            0.6,
        );
    }
}
fn horn(h: World, p: PlayerRef, custom: bool) -> Option<()> {
    let e = p.entity();
    let l = e.level(h)?;
    let at = e.position(h)?;
    let now = l.game_time(h)?;
    if l.brightness(h, LightLayer::Sky, pos(at))? != 0 || read(&e.tags(h)?, "cff_echo_") > now {
        return None;
    }
    let bats: Vec<_> = near(h, l, at, 12.)
        .into_iter()
        .filter(|b| {
            b.kind(h)
                .is_some_and(|k| k.id(h).to_string() == "friendsandfoes:echo_bat")
        })
        .collect();
    if !custom && bats.is_empty() {
        return None;
    }
    write(h, e, "cff_echo_", now + if custom { 600 } else { 100 });
    if custom {
        e.play_sound(h, "minecraft:item.goat_horn.sound.0", 0.9, 1.);
    }
    let point = chamber(h, l, pos(at), 24)?;
    ECHOES.lock().unwrap().push(Echo {
        dim: l.dimension().id(h)?.to_string(),
        due: now + 12,
        point,
    });
    for bat in bats {
        animate(h, bat, "call", now);
        bat.play_sound(h, "minecraft:entity.bat.ambient", 1., 0.7);
        super::encounters::direct(h, bat, point, now + 120);
    }
    Some(())
}
pub fn item(h: World, e: &ItemClick<'_>) -> Option<InteractionResult> {
    let p = h.player(e.player)?;
    if p.is_spectator(h)? {
        return None;
    }
    let s = e.stack;
    match s.item().id(h).to_string().as_str() {
        "minecraft:goat_horn" => {
            horn(h, p, false);
            return None;
        }
        HORN => {
            horn(h, p, true);
        }
        CHARGE => {
            super::cold::throw(h, p, s)?;
            take(h, p, e.hand, s)?;
        }
        "friendsandfoes:silent_wraps" => {
            let living = LivingRef::new(p.entity());
            let mut boots = living.equipment(h, EquipmentSlot::Feet)?;
            if left(&boots) == 0
                && wrap(&mut boots, 128)
                && living.set_equipment(h, EquipmentSlot::Feet, Some(boots)) == Ok(true)
            {
                take(h, p, e.hand, s)?;
            }
        }
        _ => return None,
    }
    Some(InteractionResult::Consume)
}
