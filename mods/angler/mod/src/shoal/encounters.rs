// A fish's task survives chunk unloads in its own tags. No global entity IDs
// are retained across saves. Times refer to level ticks, not the daylight cycle.
use super::{ACTIVE, Brain, Kind, Point, distance, swim};
use crate::{mob_models, rng::Rng};
use mod_api::*;
use std::sync::OnceLock;

const TASK: &str = "angler_task:";
const LURE: &str = "angler_boat_lure";
const BUCKET: &str = "angler:glow_fish_bucket";
const DAY: i64 = 24000;
const MINUTE: i64 = 1200;
static GLOW: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = GLOW.set(r.particle_key("minecraft:glow"));
}

fn sparkle(h: &mut dyn ServerHost, l: LevelRef, pos: Point) {
    if let Some(&key) = GLOW.get() {
        l.send_particles(
            h,
            &ParticleOptions::simple(key),
            None,
            pos,
            [0.09; 3],
            0.02,
            3,
        );
    }
}

fn night(h: &dyn Host, l: LevelRef) -> bool {
    l.day_time(h)
        .is_some_and(|t| (13000..23000).contains(&t.rem_euclid(DAY)))
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) enum Activity {
    #[default]
    Free,
    Fed(i64),
    Guard(i64, Point),
    Closed(i64),
    Cut(i64),
    Guide(i64, Point),
}

impl Activity {
    fn tag(self) -> Option<String> {
        Some(match self {
            Self::Free => return None,
            Self::Fed(t) => format!("{TASK}fed:{t}"),
            Self::Guard(t, [x, y, z]) => format!("{TASK}guard:{t}:{x}:{y}:{z}"),
            Self::Closed(t) => format!("{TASK}closed:{t}"),
            Self::Cut(t) => format!("{TASK}cut:{t}"),
            Self::Guide(t, [x, y, z]) => format!("{TASK}guide:{t}:{x}:{y}:{z}"),
        })
    }

    fn decode(tag: &str, name: &str, now: i64) -> Option<Self> {
        let mut fields = tag.strip_prefix(TASK)?.split(':');
        let task = fields.next()?;
        let t = fields.next()?.parse::<i64>().ok()?;
        if t <= now || t > now.saturating_add(DAY) {
            return None;
        }
        let mut point = || {
            let at: Point = [
                fields.next()?.parse().ok()?,
                fields.next()?.parse().ok()?,
                fields.next()?.parse().ok()?,
            ];
            at.iter().all(|v| v.abs() <= 30_000_000.).then_some(at)
        };
        match (name, task) {
            ("greenland_shark", "fed") => Some(Self::Fed(t)),
            ("wolffish", "guard") => Some(Self::Guard(t, point()?)),
            ("anglerfish", "closed") => Some(Self::Closed(t)),
            ("anglerfish", "cut") => Some(Self::Cut(t)),
            ("glow_fish", "guide") => Some(Self::Guide(t, point()?)),
            _ => None,
        }
    }

    pub(super) fn load(h: &mut dyn ServerHost, e: EntityRef, k: Kind, now: i64) -> Self {
        let tags = e.tags(h).unwrap_or_default();
        let state = tags
            .iter()
            .find_map(|s| Self::decode(s, k.name(), now))
            .unwrap_or_default();
        if state == Self::Free && tags.iter().any(|tag| tag.starts_with(TASK)) {
            state.save(h, e);
        }
        if k.name() == "anglerfish" {
            state.jaws(h, e);
        }
        state
    }

    fn jaws(self, h: &mut dyn ServerHost, e: EntityRef) {
        let _ = mob_models::look(h, e, |look| {
            look.wears = matches!(self, Self::Cut(_)).then(Vec::new);
            if matches!(self, Self::Closed(_)) {
                look.clip = "notice".into();
                look.still = Some(0.);
            } else if look.still.is_some() {
                look.clip.clear();
                look.still = None;
            }
        });
    }

    fn save(self, h: &mut dyn ServerHost, e: EntityRef) -> bool {
        let old = e.tags(h).unwrap_or_default();
        let tag = self.tag();
        if let Some(new) = &tag
            && !old.contains(new)
            && !e.add_tag(h, new)
        {
            return false;
        }
        for previous in old
            .iter()
            .filter(|s| s.starts_with(TASK) && Some(*s) != tag.as_ref())
        {
            e.remove_tag(h, previous);
        }
        true
    }
}

fn stack(h: &dyn Host, id: &str) -> Option<ItemStack> {
    ItemStack::new(h.item_key(&Identifier::parse(id).ok()?)?, 1)
}

fn boat(id: &str) -> bool {
    id.starts_with("minecraft:") && (id.ends_with("_boat") || id.ends_with("_raft"))
}

fn variant_index(uuid: u128, tags: &[String]) -> usize {
    tags.iter()
        .find_map(|s| {
            s.strip_prefix("angler_variant:")
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|v| *v < 3)
        })
        .unwrap_or(match uuid % 6 {
            0 => 1,
            1 => 2,
            _ => 0,
        })
}

pub(super) fn variant(h: &mut dyn ServerHost, e: EntityRef, kind: Kind) -> usize {
    let tags = if kind.name() == "glow_fish" {
        e.tags(h).unwrap_or_default()
    } else {
        Vec::new()
    };
    variant_index(e.uuid(h).unwrap_or_default(), &tags)
}

pub fn interact(h: &mut dyn ServerHost, ev: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if !matches!(
        ev.kind,
        "angler:wolffish" | "angler:anglerfish" | "angler:glow_fish"
    ) && !boat(ev.kind)
    {
        return None;
    }
    let p = h.players().acting_player()?;
    let e = h.entity(u32::try_from(ev.entity).ok()?)?;
    let level = e.level(h)?;
    let now = level.game_time(h)?;
    let at = e.position(h)?;
    if p.is_spectator(h)?
        || !e.is_alive(h)?
        || p.entity().level(h)? != level
        || distance(p.entity().position(h)?, at) > 5.
    {
        return None;
    }
    let actor = LivingRef::new(p.entity());
    let held = actor.hand_item(h, ev.hand)?;
    let creative = p.is_creative(h)?;
    let item = held.item().id(h).to_string();
    if ev.kind == "angler:glow_fish" && item == "minecraft:water_bucket" {
        let mut full = stack(h, BUCKET)?;
        let index = variant(h, e, Kind::from(ev.kind)?);
        let variant = Compound::from([("angler:variant".into(), Tag::Byte(index as i8))]);
        full.apply_components(&Compound::from([(
            "minecraft:custom_data".into(),
            Tag::Compound(variant),
        )]))
        .ok()?;
        if !actor.set_hand_item(h, ev.hand, Some(full)).ok()? {
            return None;
        }
        if !e.discard(h) {
            let _ = actor.set_hand_item(h, ev.hand, Some(held));
            return None;
        }
        p.entity()
            .play_sound(h, "minecraft:item.bucket.fill_fish", 1., 1.);
        return Some(InteractionResult::Consume);
    }
    let shears = item == "minecraft:shears";
    let next = if boat(ev.kind) {
        let fitted = e.tags(h)?.iter().any(|t| t == LURE);
        if !(shears && fitted && p.is_secondary_use_active(h)?
            || !fitted && item == "angler:glowing_lure")
        {
            return None;
        }
        None
    } else {
        let kind = Kind::from(ev.kind)?;
        let old = Activity::load(h, e, kind, now);
        Some(match (kind.name(), item.as_str(), old) {
            ("wolffish", "minecraft:cod", Activity::Free) => Activity::Guard(now + DAY, at),
            ("anglerfish", "minecraft:glow_berries", Activity::Free) => Activity::Closed(now + 100),
            ("anglerfish", "minecraft:shears", Activity::Closed(_)) => Activity::Cut(now + 6000),
            _ => return None,
        })
    };
    // Tags aren't journalled by the inventory transaction. Apply them last so
    // a refused hand or inventory write cannot leave a free lure behind.
    h.transaction(|h, _| {
        if shears {
            let lure = stack(h, "angler:glowing_lure").ok_or(())?;
            p.give_stack(h, lure).map_err(|_| ())?;
        } else if !creative && actor.set_hand_item(h, ev.hand, held.shrink(1)) != Ok(true) {
            return Err(());
        }
        let changed = match next {
            Some(state) => state.save(h, e),
            None if shears => e.remove_tag(h, LURE),
            None => e.add_tag(h, LURE),
        };
        changed.then_some(()).ok_or(())
    })
    .ok()?;
    if !creative && shears {
        actor.hurt_and_break(
            h,
            if ev.hand == Hand::Main {
                EquipmentSlot::MainHand
            } else {
                EquipmentSlot::OffHand
            },
            1,
        );
    }
    if let Some(state) = next {
        if ev.kind == "angler:anglerfish" {
            state.jaws(h, e);
        }
        if let Some((_, brain)) = ACTIVE.lock().unwrap().get_mut(&e.id()) {
            brain.activity = state;
            brain.bite = None;
            brain.finish = None;
        }
        if let Some(mob) = h.mob(e) {
            mob.set_persistence_required(h);
        }
    }
    e.play_sound(
        h,
        if shears {
            "minecraft:entity.sheep.shear"
        } else if next.is_some() {
            "minecraft:entity.generic.eat"
        } else {
            "minecraft:block.chain.place"
        },
        0.8,
        1.,
    );
    Some(InteractionResult::Consume)
}

fn wreck(h: &dyn Host, l: LevelRef, origin: [i32; 3]) -> Option<Point> {
    if !night(h, l) {
        return None;
    }
    let from = origin.map(|v| v as f64 + 0.5);
    let [cx, _, cz] = origin.map(|v| v.div_euclid(16));
    let mut nearest = None;
    let mut best = 64.;
    let water = h.block_key("minecraft:water")?;
    // Use real hull bounds, not /locate's chunk corner at y=0. Only inspect
    // loaded chunks once on release so guides never trigger world generation.
    let mut checked = std::collections::BTreeSet::new();
    for x in cx - 4..=cx + 4 {
        for z in cz - 4..=cz + 4 {
            let Some(starts) = l.structure_starts(h, [x, z]) else {
                continue;
            };
            for start in starts {
                if !start.structure.starts_with("minecraft:shipwreck")
                    || !checked.insert(start.chunk)
                {
                    continue;
                }
                for piece in start.pieces {
                    let Some(Tag::IntArray(bb)) = piece.get(&"BB".into()) else {
                        continue;
                    };
                    let [x0, y0, z0, x1, y1, z1] = bb.as_slice() else {
                        continue;
                    };
                    // Aim for the near side of the hull and stop in open water.
                    for x in [x0 - 1, (x0 + x1) / 2, x1 + 1] {
                        for z in [z0 - 1, (z0 + z1) / 2, z1 + 1] {
                            for y in [y1 + 1, (y0 + y1) / 2, *y0] {
                                let cell = [x, y, z];
                                let target = cell.map(|v| v as f64 + 0.5);
                                let d = distance(from, target);
                                if d <= best
                                    && l.is_loaded(h, cell)
                                    && l.block(h, cell) == Some(water)
                                {
                                    best = d;
                                    nearest = Some(target);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    nearest
}

pub fn release(h: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<()> {
    let p = h.player(click.player)?;
    let actor = LivingRef::new(p.entity());
    let held = actor.hand_item(h, click.hand)?;
    if held.item().id(h) != BUCKET || p.is_spectator(h)? {
        return None;
    }
    let l = p.entity().level(h)?;
    let at = std::array::from_fn(|i| click.pos[i] + click.hit.face[i]);
    if !l.is_loaded(h, at) || l.block(h, at)? != h.block_key("minecraft:water")? {
        return None;
    }
    let pos = at.map(|n| n as f64 + 0.5);
    if distance(p.entity().position(h)?, pos) > 6. {
        return None;
    }
    let water = stack(h, "minecraft:water_bucket")?;
    let mut data = Compound::from([
        ("NoAI".into(), Tag::Byte(1)),
        ("NoGravity".into(), Tag::Byte(1)),
        ("PersistenceRequired".into(), Tag::Byte(1)),
    ]);
    let mut tags = Vec::new();
    if let Some(Tag::Compound(meta)) = held
        .components()
        .and_then(|c| c.as_nbt().get(&"minecraft:custom_data".into()))
        && let Some(Tag::Byte(index @ 0..=2)) = meta.get(&"angler:variant".into())
    {
        tags.push(Tag::String(
            format!("angler_variant:{index}").as_str().into(),
        ));
    }
    if let Some(to) = wreck(h, l, at) {
        let task = Activity::Guide(l.game_time(h)? + 2400, to).tag()?;
        tags.push(Tag::String(task.as_str().into()));
    }
    if !tags.is_empty() {
        data.insert("Tags".into(), Tag::List(tags));
    }
    let dimension = l.dimension().id(h)?.to_string();
    h.transaction(|h, _| {
        if actor.set_hand_item(h, click.hand, Some(water)) != Ok(true) {
            return Err(());
        }
        h.summon(&dimension, "angler:glow_fish", pos, data)
            .ok_or(())
    })
    .ok()?;
    p.entity()
        .play_sound(h, "minecraft:item.bucket.empty_fish", 1., 1.);
    Some(())
}

fn mining_factor(ground: bool, under: bool, submerged: f32) -> f32 {
    let gravity = if ground { 1. } else { 5. };
    if under {
        gravity / submerged.clamp(0.2, 1.)
    } else {
        gravity
    }
}

pub fn mine(h: &dyn Host, event: &mut PlayerBreakSpeedEvent) {
    let Some(e) = h.entity(event.player) else {
        return;
    };
    if e.is_in_water(h) != Some(true) {
        return;
    }
    let player = LivingRef::new(e);
    if player
        .hand_item(h, Hand::Main)
        .is_some_and(|s| s.item().id(h) == "angler:diver_pickaxe")
    {
        let speed = player
            .attribute_value(h, "minecraft:submerged_mining_speed")
            .unwrap_or(0.2);
        event.new_speed *= mining_factor(
            e.on_ground(h) == Some(true),
            e.is_under_water(h) == Some(true),
            speed as f32,
        );
    }
}

fn raw_fish(id: &str) -> bool {
    matches!(
        id,
        "minecraft:cod" | "minecraft:salmon" | "minecraft:tropical_fish" | "minecraft:pufferfish"
    ) || (id.starts_with("angler:")
        && id != "angler:precooked_trout"
        && (super::SPECIES.iter().any(|k| k.id == id)
            || (0..crate::waters::BASE).any(|i| crate::waters::species(i).id == id)))
}
fn bait(name: &str, item: &str) -> bool {
    match name {
        "greenland_shark" => raw_fish(item),
        "anglerfish" => matches!(item, "angler:blind_fish" | "minecraft:glow_berries"),
        _ => false,
    }
}
fn nearby(
    h: &dyn Host,
    l: LevelRef,
    center: Point,
    r: f64,
    accept: impl Fn(EntityRef) -> bool,
) -> Option<(EntityRef, Point)> {
    l.entities_in(h, center.map(|v| v - r), center.map(|v| v + r))?
        .into_iter()
        .filter_map(|e| {
            if !accept(e) {
                return None;
            }
            let at = e.position(h)?;
            let d = distance(center, at);
            (d <= r).then_some((e, at, d))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(e, at, _)| (e, at))
}

fn hunt_bait(
    h: &mut dyn ServerHost,
    l: LevelRef,
    e: EntityRef,
    pos: Point,
    k: Kind,
) -> Option<bool> {
    let name = k.name();
    let water = h.block_key("minecraft:water")?;
    let (drop, at) = nearby(h, l, pos, 12., |other| {
        let Some(item) = h.item_entity(other) else {
            return false;
        };
        if item.target(h).is_some() {
            return false;
        }
        let Some(stack) = item.stack(h) else {
            return false;
        };
        if !bait(name, &stack.item().id(h).to_string()) {
            return false;
        }
        let Some(pt) = other.position(h) else {
            return false;
        };
        // is_in_water only reports living entities. Floating stacks may bob a
        // fraction of a block above a source.
        let [x, y, z] = pt;
        [y, y - 0.25]
            .into_iter()
            .any(|dy| l.block(h, [x, dy, z].map(|v| v.floor() as i32)) == Some(water))
            && l.line_of_sight(h, pos, pt) == Some(true)
    })?;
    if name == "anglerfish" {
        // Only the nearest available anglerfish leaves its hiding place.
        let (first, _) = nearby(h, l, at, 12., |fish| {
            fish.kind(h).is_some_and(|key| key.id(h) == k.id)
                && fish.is_alive(h) == Some(true)
                && fish.is_in_water(h) == Some(true)
                && !fish
                    .tags(h)
                    .unwrap_or_default()
                    .iter()
                    .any(|s| s.starts_with(TASK))
                && fish
                    .position(h)
                    .is_some_and(|p| l.line_of_sight(h, p, at) == Some(true))
        })?;
        if first != e {
            return None;
        }
    }
    if distance(pos, at) > 0.85 + k.width * 0.5 {
        swim(h, l, e, pos, [at[0], at[1] - 0.3, at[2]], 0.2);
        return Some(false);
    }
    let item = h.item_entity(drop)?;
    let held = item.stack(h)?;
    let berries = held.item().id(h) == "minecraft:glow_berries";
    let success = match held.shrink(1) {
        Some(rest) => item.set_stack(h, rest).ok()?,
        None => drop.discard(h),
    };
    if !success {
        return None;
    }
    e.play_sound(h, "minecraft:entity.generic.eat", 1., 0.75);
    Some(berries || name == "greenland_shark")
}

impl Brain {
    pub(super) fn special(
        &mut self,
        h: &mut dyn ServerHost,
        l: LevelRef,
        now: i64,
        e: EntityRef,
        k: Kind,
        pos: Point,
    ) -> bool {
        match self.activity {
            Activity::Fed(t) if now < t => {
                // A five-second head start. The next tooth roll stays locked for a minute.
                return now < t - MINUTE + 100;
            }
            Activity::Guard(t, home) if now < t => {
                self.home = Some(home);
                let drowned = nearby(h, l, home, 8., |other| {
                    other
                        .kind(h)
                        .is_some_and(|key| key.id(h) == "minecraft:drowned")
                        && other.is_alive(h) == Some(true)
                        && LivingRef::new(e).has_line_of_sight(h, other) == Some(true)
                });
                if let Some((enemy, at)) = drowned {
                    if distance(pos, at) > 1.65 {
                        swim(h, l, e, pos, at, 0.23);
                    } else if now >= self.cooldown {
                        enemy.hurt(h, "minecraft:mob_attack", k.damage, Some(e), Some(e));
                        self.cooldown = now + 25;
                        self.finish = Some(now + 10);
                        let _ = mob_models::look(h, e, |look| {
                            look.clip = "attack".into();
                            look.since = now;
                        });
                    }
                } else if distance(pos, home) > 1.4 {
                    swim(h, l, e, pos, home, 0.13);
                } else {
                    e.set_velocity(h, [0.; 3]);
                }
                return true;
            }
            Activity::Closed(t) if now < t => {
                e.set_velocity(h, [0.; 3]);
                return true;
            }
            Activity::Cut(t) if now < t => return false,
            Activity::Guide(t, to) if now < t && night(h, l) && distance(pos, to) > 2. => {
                if !swim(h, l, e, pos, to, 0.18) {
                    let [x, y, z] = pos;
                    swim(h, l, e, pos, [x, y + 2., z], 0.1);
                }
                sparkle(h, l, pos);
                self.home = Some(pos);
                return true;
            }
            Activity::Free => {}
            _ => {
                self.activity = Activity::Free;
                self.activity.save(h, e);
                if k.name() == "anglerfish" {
                    self.activity.jaws(h, e);
                }
            }
        }
        if matches!(k.name(), "greenland_shark" | "anglerfish")
            && let Some(swallowed) = hunt_bait(h, l, e, pos, k)
        {
            if swallowed {
                self.activity = if k.name() == "anglerfish" {
                    self.finish = None;
                    let closed = Activity::Closed(now + 100);
                    closed.jaws(h, e);
                    closed
                } else {
                    e.set_velocity(h, [0.; 3]);
                    let mut rng = Rng::new(now as u64 ^ (e.id() as u64).rotate_left(29));
                    if rng.chance(0.25)
                        && let Some(tooth) = stack(h, "angler:shark_tooth")
                    {
                        let _ = l.spawn_item(h, pos[0], pos[1], pos[2], tooth, 10);
                    }
                    Activity::Fed(now + MINUTE)
                };
                self.activity.save(h, e);
            }
            return true;
        }
        if night(h, l)
            && let Some((_, [x, y, z])) = nearby(h, l, pos, 12., |other| {
                other
                    .kind(h)
                    .is_some_and(|key| boat(&key.id(h).to_string()))
                    && other
                        .tags(h)
                        .is_some_and(|tags| tags.iter().any(|t| t == LURE))
            })
        {
            let below = [x, y - 1.25, z];
            if distance(pos, below) > 1.25 {
                swim(h, l, e, pos, below, 0.14);
            }
            sparkle(h, l, below);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bucket_colour_survives_a_new_uuid_and_an_active_guide_task() {
        for variant in 0..3 {
            let tags = [
                String::from("angler_task:guide:1200:10:50:30"),
                format!("angler_variant:{variant}"),
            ];
            for uuid in 0..6 {
                assert_eq!(variant_index(uuid, &tags), variant);
            }
        }
        assert_eq!(variant_index(0, &["angler_variant:80".to_owned()]), 1);
    }
    #[test]
    fn temporary_behaviour_survives_reload_until_the_exact_deadline() {
        for (kind, state) in [
            ("greenland_shark", Activity::Fed(1200)),
            ("wolffish", Activity::Guard(1200, [-10.5, 26., 154.])),
            ("anglerfish", Activity::Closed(1200)),
            ("anglerfish", Activity::Cut(1200)),
            ("glow_fish", Activity::Guide(1200, [8., 63., 8.])),
        ] {
            let tag = state.tag().unwrap();
            assert_eq!(Activity::decode(&tag, kind, 1199), Some(state));
            assert_eq!(Activity::decode(&tag, kind, 1200), None);
            assert_eq!(Activity::decode(&tag, "blind_fish", 1000), None);
        }
        assert_eq!(
            Activity::decode("angler_task:guard:100:0:NaN:2", "wolffish", 0),
            None
        );
    }
    #[test]
    fn predators_only_consume_their_own_bait() {
        for id in [
            "minecraft:salmon",
            "minecraft:cod",
            "angler:vendace",
            "angler:wolffish",
        ] {
            assert!(bait("greenland_shark", id));
            assert!(!bait("anglerfish", id));
        }
        for id in [
            "minecraft:cooked_salmon",
            "angler:precooked_trout",
            "angler:glowing_lure",
            "other:cod",
        ] {
            assert!(!bait("greenland_shark", id));
            assert!(!bait("anglerfish", id));
        }
        assert!(bait("anglerfish", "angler:blind_fish"));
        assert!(bait("anglerfish", "minecraft:glow_berries"));
    }
    #[test]
    fn diver_tool_only_reverses_vanilla_penalties() {
        for (ground, under, affinity) in [
            (true, true, 0.2),
            (false, true, 0.2),
            (false, true, 1.),
            (false, false, 0.2),
        ] {
            let base = 6.;
            let current =
                base * (if under { affinity } else { 1. }) * (if ground { 1. } else { 0.2 });
            assert!((current * mining_factor(ground, under, affinity) - base).abs() < 0.0001);
        }
    }
    #[test]
    fn cutting_the_lure_removes_only_the_bulb() {
        let model = Kind::from("angler:anglerfish").unwrap().model();
        assert_eq!(model.shown(0).iter().filter(|v| !**v).count(), 1);
        assert!(model.shown(model.default_options()).iter().all(|v| *v));
        assert!(!model.shown(0)[model.bone("lure").unwrap()]);
    }
}
