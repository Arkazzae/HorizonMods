mod snare;
use crate::{mob_models, rng::Rng, spawn, species::Kind};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};
type Point = [f64; 3];

#[derive(Default, Clone, Copy)]
struct Brain {
    ready: bool,
    hunt: crate::burrow::Hunt,
    crawl: Option<crate::crawl::Crawl>,
    patrol_at: i64,
    drop_target: Option<(u32, i64)>,
    molt: Option<([i32; 3], u32, i64)>,
    strike: Option<Strike>,
    grip: Option<snare::Grip>,
    acting_until: i64,
    next_hit: i64,
    next_move: i64,
    released: bool,
    rest_until: i64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Melee,
    Grab,
    Projectile,
}

#[derive(Clone, Copy)]
struct Strike {
    target: u32,
    due: i64,
    hit: Hit,
    reach: f64,
}

fn contact(k: Kind, clip: &str) -> i64 {
    let model = crate::models::MODELS
        .iter()
        .find(|m| m.id == k.name())
        .unwrap();
    // Game clips place the contact key halfway through their duration.
    let index = model.clip(clip).expect("combat clip must be registered");
    (model.clips[index].seconds * 10.).round() as i64
}

pub(crate) fn face(h: &mut dyn ServerHost, e: EntityRef, pos: Point, to: Point) {
    let yaw = (pos[0] - to[0]).atan2(to[2] - pos[2]).to_degrees() as f32;
    e.set_rotation(h, yaw, 0.);
    let _ = e.set_body_yaw(h, yaw);
}

static MOBS: Mutex<BTreeMap<u32, (Kind, Brain)>> = Mutex::new(BTreeMap::new());
static SHOTS: Mutex<BTreeMap<u32, (Kind, u32)>> = Mutex::new(BTreeMap::new());
pub fn join(id: u32, key: &str) {
    if let Some(k) = Kind::from(key) {
        MOBS.lock().unwrap().insert(id, (k, Brain::default()));
    }
}
pub fn leave(id: u32) {
    MOBS.lock().unwrap().remove(&id);
    SHOTS.lock().unwrap().remove(&id);
}
pub fn reset() {
    MOBS.lock().unwrap().clear();
    SHOTS.lock().unwrap().clear();
}
pub(crate) fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}
pub(crate) fn animate(h: &mut dyn ServerHost, e: EntityRef, name: &str, now: i64) {
    let _ = mob_models::look(h, e, |look| {
        if look.clip != name || matches!(name, "attack" | "bite" | "grab" | "throw" | "call") {
            look.clip = name.to_owned();
            look.since = now;
        }
    });
}
pub(crate) fn stack(h: &dyn ServerHost, id: &str) -> Option<ItemStack> {
    ItemStack::new(h.item_key(&Identifier::parse(id).ok()?)?, 1)
}
fn hurt(h: &mut dyn ServerHost, k: Kind, attacker: EntityRef, victim: EntityRef) -> bool {
    if k.name() == "scorpion" && crate::field::blocked(h, attacker, victim) {
        return false;
    }
    let amount = if k.name() == "jellyfish" {
        1.
    } else {
        k.damage
    };
    if victim.hurt(
        h,
        "minecraft:mob_attack",
        amount,
        Some(attacker),
        Some(attacker),
    ) != Some(true)
    {
        return false;
    }
    let effect = match k.name() {
        "wicked_snowman" | "frostbite" => {
            victim.set_ticks_frozen(h, 165);
            Some("minecraft:slowness")
        }
        "scorpion" if !crate::field::stinger(h, attacker) => None,
        "jellyfish" | "scorpion" | "giant_centipede" => Some("minecraft:poison"),
        "quiet_one" => Some("minecraft:darkness"),
        "sulfur_salamander" => {
            victim.set_remaining_fire_ticks(h, 50);
            None
        }
        "vine_snatcher" => {
            if let (Some(a), Some(b)) = (attacker.position(h), victim.position(h)) {
                victim.push(h, [(a[0] - b[0]) * 0.12, 0.1, (a[2] - b[2]) * 0.12]);
            }
            Some("minecraft:slowness")
        }
        _ => None,
    };
    if let Some(key) = effect.and_then(|id| h.effect_key(id)) {
        let duration = if k.name() == "giant_centipede" {
            100
        } else {
            55
        };
        LivingRef::new(victim)
            .add_effect(h, &ActiveEffect::new(key, duration, 0, false, true, true));
    }
    true
}
pub fn impact(h: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    let shot = SHOTS.lock().unwrap().remove(&event.projectile);
    if crate::field::impact(h, event, shot.map(|(k, _)| k)).is_some() {
        return;
    }
    if let Some((kind, by)) = shot
        && let Some(source) = h.entity(by)
        && let Some(target) = event.entity.and_then(|id| h.entity(id))
        && target
            .kind(h)
            .is_some_and(|k| k.id(h).to_string() == "minecraft:player")
    {
        hurt(h, kind, source, target);
    }
}
fn throw(h: &mut dyn ServerHost, e: EntityRef, k: Kind, from: Point, to: Point) -> Option<()> {
    let delta = [
        to[0] - from[0],
        to[1] + 1. - from[1] - k.height * 0.8,
        to[2] - from[2],
    ];
    let range = delta[0].hypot(delta[2]);
    let yaw = (-delta[0]).atan2(delta[2]).to_degrees();
    let pitch = -(delta[1] + 0.013 * range * range).atan2(range).to_degrees();
    e.set_rotation(h, yaw as f32, pitch as f32);
    let id = Identifier::parse("minecraft:snowball").ok()?;
    let ammo = stack(
        h,
        if k.name() == "sulfur_salamander" {
            "minecraft:magma_cream"
        } else {
            "minecraft:snowball"
        },
    )?;
    let p = h.spawn_projectile_from_rotation(LivingRef::new(e), &id, &ammo, 0., 1.15, 0.6)?;
    SHOTS.lock().unwrap().insert(p.entity().id(), (k, e.id()));
    e.play_sound(h, "minecraft:entity.snowball.throw", 0.7, 1.);
    Some(())
}
pub(crate) fn glide(
    h: &mut dyn ServerHost,
    l: LevelRef,
    e: EntityRef,
    k: Kind,
    from: Point,
    to: Point,
    speed: f64,
) {
    let d = distance(from, to).max(0.1);
    let desired: Point = std::array::from_fn(|i| (to[i] - from[i]) * speed / d);
    let old = e.velocity(h).unwrap_or_default();
    let v: Point = std::array::from_fn(|i| old[i].clamp(-speed, speed) * 0.45 + desired[i] * 0.55);
    let ahead = std::array::from_fn(|i| (from[i] + v[i] * 7.).floor() as i32);
    if k.swims() && l.block(h, ahead) != h.block_key("minecraft:water") {
        return;
    }
    e.set_rotation(h, (-v[0]).atan2(v[2]).to_degrees() as f32, 0.);
    e.set_velocity(h, v);
}
struct Player {
    who: PlayerRef,
    entity: EntityRef,
    pos: Point,
    food: String,
    combat: bool,
    audible: bool,
    wet: bool,
}
pub(crate) fn accepts(k: Kind, item: &str) -> bool {
    accepts_base(k, item) || crate::compat::accepts_food(k, item)
}

fn accepts_base(k: Kind, item: &str) -> bool {
    match k.name() {
        "penguin" | "seal" => matches!(item, "minecraft:salmon" | "minecraft:cod"),
        "ptarmigan" => item == "minecraft:wheat_seeds",
        "muskox" => item == "minecraft:wheat",
        "capybara" => item == "minecraft:melon_slice",
        "feathered_raptor" => item == "minecraft:chicken",
        "fennec" => item == "minecraft:rabbit",
        "thieving_monkey" => matches!(item, "minecraft:apple" | "minecraft:cocoa_beans"),
        "candle_bee" => matches!(
            item,
            "minecraft:dandelion" | "minecraft:poppy" | "minecraft:sunflower"
        ),
        _ => false,
    }
}

const FEED_INTERVAL: i64 = 1200;
const FED_TAG: &str = "cff_fed_";

// Feeding and returning loot both buy a minute of peace, including time
// the monkey spends in an unloaded chunk.
fn feeding_deadline(tags: &[String], now: i64) -> Option<i64> {
    tags.iter()
        .filter_map(|s| s.strip_prefix(FED_TAG)?.parse::<i64>().ok())
        .filter(|t| (0..=now).contains(t))
        .max()
        .map(|t| t.saturating_add(FEED_INTERVAL))
        .filter(|&until| now < until)
}

pub fn feed(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let k = Kind::from(event.kind)?;
    let p = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    if p.is_spectator(h)?
        || !e.is_alive(h)?
        || distance(e.position(h)?, p.entity().position(h)?) > 5.
    {
        return None;
    }
    let hand = LivingRef::new(p.entity());
    let held = hand.hand_item(h, event.hand)?;
    let food = held.item().id(h).to_string();
    if !accepts(k, &food) {
        return None;
    }
    let level = e.level(h)?;
    let now = level.game_time(h)?;
    let tags = e.tags(h)?;
    let exchange = k.name() == "thieving_monkey" && crate::theft::has(h, e.id());
    if !exchange && feeding_deadline(&tags, now).is_some() {
        return Some(InteractionResult::Consume);
    }
    if !p.is_creative(h)? {
        hand.set_hand_item(h, event.hand, held.shrink(1)).ok()?;
    }
    for tag in tags.iter().filter(|s| s.starts_with(FED_TAG)) {
        e.remove_tag(h, tag);
    }
    e.add_tag(h, &format!("{FED_TAG}{now}"));
    if k.name() == "thieving_monkey"
        && let Some((_, brain)) = MOBS.lock().unwrap().get_mut(&e.id())
    {
        brain.next_hit = now.saturating_add(FEED_INTERVAL);
    }
    if exchange {
        crate::theft::give_back(h, level, e, p);
        return Some(InteractionResult::Consume);
    }
    LivingRef::new(e).heal(h, 4.);
    if let Some(mob) = h.mob(e) {
        mob.set_persistence_required(h);
    }
    e.play_sound(h, "minecraft:entity.generic.eat", 1., 1.);
    if crate::family::fed(h, level, e, k, p, &food, now) {
        return Some(InteractionResult::Consume);
    }
    let reward = match k.name() {
        "ptarmigan" => Some("minecraft:egg"),
        "muskox" => Some("minecraft:brown_wool"),
        "candle_bee" => Some("minecraft:honeycomb"),
        _ => None,
    };
    if let Some(item) = reward.and_then(|s| stack(h, s)) {
        let _ = p.give_stack(h, item);
    }
    Some(InteractionResult::Consume)
}
pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(k) = Kind::from(event.kind) else {
        return;
    };
    event.drops.clear();
    if k.name() == "thieving_monkey" {
        if let Some(pos) = h.entity(event.entity).and_then(|e| e.position(h)) {
            for item in crate::theft::empty(h, event.entity) {
                event
                    .drops
                    .push(ItemDrop::new(item, pos, [0., 0.15, 0.], 10));
            }
        }
        return;
    }
    if k.name() == "biting_present"
        && h.is_loaded("furnitureanddecor")
        && let Some(e) = h.entity(event.entity)
        && let (Some(level), Some(pos)) = (e.level(h), e.position(h))
        && let Ok(Some(loot)) = level.roll_loot(h, "furnitureanddecor:treasure", pos, None, None)
        && !loot.is_empty()
    {
        event.drops.extend(
            loot.into_iter()
                .map(|stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10)),
        );
        return;
    }
    let loot = match k.name() {
        "biting_present" => "minecraft:emerald",
        "ptarmigan" | "feathered_raptor" => "minecraft:feather",
        "muskox" => "minecraft:leather",
        "wicked_snowman" | "frostbite" => "minecraft:snowball",
        "vine_snatcher" => "minecraft:vine",
        "scorpion" | "giant_centipede" => "minecraft:spider_eye",
        "sulfur_salamander" => "minecraft:magma_cream",
        "echo_bat" => "minecraft:phantom_membrane",
        "quiet_one" => "minecraft:sculk",
        "jellyfish" => "minecraft:slime_ball",
        _ => return,
    };
    if let Some(at) = h.entity(event.entity).and_then(|e| e.position(h))
        && let Some(item) = stack(h, loot)
    {
        event
            .drops
            .push(ItemDrop::new(item, at, [0., 0.15, 0.], 10));
    }
}

impl Brain {
    fn begin(&mut self, k: Kind, target: u32, now: i64, clip: &str, hit: Hit, reach: f64) {
        let delay = contact(k, clip);
        self.strike = Some(Strike {
            target,
            due: now + delay,
            hit,
            reach,
        });
        self.acting_until = now + delay * 2;
    }

    fn step(
        &mut self,
        h: &mut dyn ServerHost,
        l: LevelRef,
        e: EntityRef,
        k: Kind,
        now: i64,
        players: &[Player],
    ) -> Option<()> {
        let pos = e.position(h)?;
        let mob = h.mob(e)?;
        let name = k.name();
        let mut rng = Rng::new(now as u64 ^ (e.id() as u64).rotate_left(29));
        if !self.ready {
            mob.set_no_ai(h, true);
            mob.set_navigation_ticks(h, true);
            self.released = k.hangs() && e.on_ground(h) == Some(true);
            e.set_no_gravity(h, k.flies() || k.swims() || (k.hangs() && !self.released));
            let supported = k.hangs()
                && (self.released
                    || l.collision_boxes(
                        h,
                        [
                            pos[0] - 0.2,
                            pos[1] - 0.1,
                            pos[2] - 0.2,
                            pos[0] + 0.2,
                            pos[1],
                            pos[2] + 0.2,
                        ],
                    )
                    .is_some_and(|v| !v.is_empty()));
            let rooted = name == "vine_snatcher" && supported;
            if name == "vine_snatcher" {
                self.released = rooted;
                e.set_no_gravity(h, true);
                e.set_velocity(h, [0.; 3]);
            }
            let uuid = e.uuid(h).unwrap_or_default();
            let variants = crate::models::MODELS.iter().find(|m| m.id == name)?.skins;
            let dimension = l.dimension().id(h).map(|id| id.to_string());
            let skin = match (dimension.as_deref(), name) {
                (_, "jellyfish") => {
                    variants[crate::field::jelly_color(uuid, &e.tags(h).unwrap_or_default())]
                }
                (_, "biting_present") => {
                    let tags = e.tags(h).unwrap_or_default();
                    variants
                        .iter()
                        .copied()
                        .find(|skin| {
                            tags.iter().any(|tag| {
                                tag.strip_prefix("furnitureanddecor.paper.") == Some(*skin)
                            })
                        })
                        .unwrap_or(variants[0])
                }
                (Some("minecraft:the_end"), "quiet_one") => "silver",
                (Some("minecraft:the_nether"), "sulfur_salamander") => "cherry",
                (Some("minecraft:the_nether"), "scorpion") => "walnut",
                _ => {
                    variants[match uuid % 6 {
                        0 => 1,
                        1 => 2,
                        _ => 0,
                    }]
                }
            };
            let mut sprout = false;
            let _ = mob_models::look(h, e, |look| {
                sprout = rooted && !look.rooted;
                look.rooted = rooted;
                look.grip = None;
                look.crawl = None;
                look.skin = skin.into();
                look.clip.clear();
            });
            if name == "biting_present"
                && e.tags(h)
                    .unwrap_or_default()
                    .iter()
                    .any(|t| t == "furnitureanddecor.unwrap")
            {
                e.remove_tag(h, "furnitureanddecor.unwrap");
                animate(h, e, "reveal", now);
                self.acting_until = now + 20;
                l.play_sound(
                    h,
                    "friendsandfoes:entity.biting_present.unfold",
                    pos,
                    SoundSource::Hostile,
                    1.,
                    1.,
                );
            }
            if sprout {
                self.rest_until = now + 65;
                animate(h, e, "grow", now);
            }
            if k.hangs() && !self.released {
                e.set_velocity(h, [0.; 3]);
            }
            if name == "thieving_monkey" {
                self.next_hit = e
                    .tags(h)
                    .and_then(|tags| feeding_deadline(&tags, now))
                    .unwrap_or_default();
            }
            self.patrol_at = now + 35;
            self.ready = true;
        }
        if crate::family::step(h, l, e, k, now) {
            return Some(());
        }
        if crate::field::step(h, l, e, k, now, pos) {
            self.strike = None;
            if name == "vine_snatcher" {
                self.grip = None;
                snare::aim(h, e, pos, None);
            }
            return Some(());
        }
        let wet = e.is_in_water(h) == Some(true);
        if k.swims() {
            e.set_no_gravity(h, wet);
            if !wet {
                if now % 40 < 5 {
                    e.hurt(h, "minecraft:dry_out", 1., None, None);
                }
                return Some(());
            }
        }
        if name == "giant_centipede" {
            use crate::burrow::Action;
            let below = [
                pos[0].floor() as i32,
                (pos[1] - 0.1).floor() as i32,
                pos[2].floor() as i32,
            ];
            let soil = !wet
                && e.on_ground(h) == Some(true)
                && l.block(h, below)
                    .is_some_and(|b| crate::burrow::soft(&b.id(h).to_string()));
            if let Some(mut route) = self.crawl {
                let prey = players.iter().find(|p| {
                    p.combat
                        && p.audible
                        && !p.wet
                        && (pos[0] - p.pos[0]).hypot(pos[2] - p.pos[2])
                            < if route.side == 2 { 1.8 } else { 3. }
                        && (0.0..=8.).contains(&(pos[1] - p.pos[1]))
                        && LivingRef::new(e).has_line_of_sight(h, p.entity) == Some(true)
                });
                if !wet
                    && prey.is_none()
                    && now < self.patrol_at
                    && let Some(v) = route.step(h, l, pos, k)
                {
                    e.set_velocity(h, v);
                    e.set_fall_distance(h, 0.);
                    if self.crawl != Some(route) {
                        self.crawl = Some(route);
                        let _ = mob_models::look(h, e, |look| look.crawl = Some(route));
                    }
                    return Some(());
                }
                if route.side == 2
                    && let Some(p) = prey
                {
                    let ceiling = route.planes[2];
                    self.molt = Some((
                        [pos[0].floor() as i32, ceiling - 1, pos[2].floor() as i32],
                        p.entity.id(),
                        now + 60,
                    ));
                }
                self.crawl = None;
                self.drop_target = prey.map(|p| (p.entity.id(), now + 23));
                self.patrol_at = now + 65;
                mob.set_navigation_ticks(h, true);
                e.set_no_gravity(h, false);
                e.set_velocity(h, [0.; 3]);
                let _ = mob_models::look(h, e, |look| look.crawl = None);
            }
            if self.drop_target.is_some_and(|(_, until)| now > until) {
                self.drop_target = None;
            }
            let target = players
                .iter()
                .filter(|p| {
                    p.combat
                        && (p.audible
                            || self.drop_target.is_some_and(|(id, _)| id == p.entity.id()))
                        && !p.wet
                        && (p.pos[1] - pos[1]).abs() < 3.
                })
                .map(|p| (p, distance(p.pos, pos)))
                .filter(|(_, r)| *r <= 16.)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let sound = target.map(|(p, r)| {
                (
                    p.entity.id(),
                    p.pos,
                    r,
                    LivingRef::new(e).has_line_of_sight(h, p.entity) == Some(true),
                )
            });
            match self.hunt.tick(now, soil, sound) {
                Action::Listen => {
                    mob.stop(h);
                    if !wet && now >= self.patrol_at && e.on_ground(h) == Some(true) {
                        self.patrol_at = now + 55;
                        let yaw = e.rotation(h).map_or(0., |v| v[0]);
                        if let Some(mut route) = crate::crawl::Crawl::start(h, l, pos, yaw, k)
                            && let Some(v) = route.step(h, l, pos, k)
                        {
                            self.crawl = Some(route);
                            self.patrol_at = now + 300;
                            mob.set_navigation_ticks(h, true);
                            e.set_no_gravity(h, true);
                            e.set_velocity(h, v);
                            e.set_rotation(h, route.yaw(), 0.);
                            let _ = e.set_body_yaw(h, route.yaw());
                            let _ = mob_models::look(h, e, |look| {
                                look.crawl = Some(route);
                                look.clip.clear()
                            });
                            return Some(());
                        }
                    }
                    animate(h, e, "", now);
                }
                Action::Follow(at, dig) => {
                    if now >= self.next_move {
                        mob.set_navigation_ticks(h, true);
                        // Aim short of the noise so the head, not the tail, reaches it.
                        let range = (pos[0] - at[0]).hypot(pos[2] - at[2]).max(1.0);
                        let goal = [
                            at[0] + (pos[0] - at[0]) / range,
                            at[1],
                            at[2] + (pos[2] - at[2]) / range,
                        ];
                        mob.move_to(h, goal, 1.0);
                        self.next_move = now + 10;
                        if dig {
                            l.play_sound(
                                h,
                                "minecraft:block.gravel.step",
                                pos,
                                SoundSource::Hostile,
                                0.85,
                                0.72,
                            );
                        }
                    }
                    animate(h, e, if dig { "dig" } else { "" }, now);
                }
                Action::Strike(_, dig) => {
                    self.drop_target = None;
                    mob.stop(h);
                    mob.set_navigation_ticks(h, false);
                    if let Some([_, vy, _]) = e.velocity(h) {
                        e.set_velocity(h, [0., vy, 0.]);
                    }
                    if let Some((player, _)) = target {
                        mob.look_at(h, player.pos);
                        let yaw = (pos[0] - player.pos[0])
                            .atan2(player.pos[2] - pos[2])
                            .to_degrees() as f32;
                        e.set_rotation(h, yaw, 0.);
                        let _ = e.set_body_yaw(h, yaw);
                    }
                    animate(h, e, if dig { "attack" } else { "bite" }, now);
                    l.play_sound(
                        h,
                        if dig {
                            "minecraft:block.gravel.break"
                        } else {
                            "minecraft:entity.silverfish.ambient"
                        },
                        pos,
                        SoundSource::Hostile,
                        1.,
                        0.66,
                    );
                }
                Action::Hit(id) => {
                    mob.set_navigation_ticks(h, true);
                    if let Some(p) = players.iter().find(|p| {
                        p.combat
                            && p.entity.id() == id
                            && distance(pos, p.pos) <= 2.45
                            && LivingRef::new(e).has_line_of_sight(h, p.entity) == Some(true)
                    }) {
                        let hit = hurt(h, k, e, p.entity);
                        if hit
                            && let Some((spot, target, expires)) = self.molt.take()
                            && target == id
                            && now <= expires
                            && LivingRef::new(p.entity).is_blocking(h) != Some(true)
                        {
                            crate::field::shed(h, l, spot);
                        }
                    }
                }
                Action::Wait => {
                    if self.hunt.winding_up() && e.on_ground(h) == Some(true) {
                        e.set_velocity(h, [0.; 3]);
                    }
                }
            }
            return Some(());
        }
        if let Some(grip) = &mut self.grip {
            let victim = players.iter().find(|p| p.entity.id() == grip.target);
            if now < self.acting_until
                && let Some(p) = victim
                && let Some(eye) = snare::focus(h, e, pos, p, self.released)
            {
                face(h, e, pos, eye);
                snare::aim(h, e, pos, Some(eye));
                let (impulse, in_jaws) = grip.pull(pos, eye, self.released);
                p.entity.push(h, impulse);
                let elapsed = now - grip.since;
                if elapsed == snare::FIRST_BITE {
                    animate(h, e, "hold", now);
                }
                if in_jaws && matches!(elapsed, snare::FIRST_BITE | snare::SECOND_BITE) {
                    if hurt(h, k, e, p.entity) {
                        e.play_sound(h, "minecraft:entity.generic.eat", 0.8, 0.78);
                    }
                    self.next_hit = self.acting_until + snare::RECOVERY;
                }
                return Some(());
            }
            self.grip = None;
            crate::field::grab_until(h, e, 0);
            snare::aim(h, e, pos, None);
            if now >= self.acting_until && self.next_hit > now {
                self.acting_until = self.next_hit;
            } else {
                animate(h, e, "hide", now);
            }
        }

        if let Some(strike) = self.strike {
            if strike.hit == Hit::Grab {
                let target = players.iter().find(|p| p.entity.id() == strike.target);
                let eye = target.and_then(|p| snare::focus(h, e, pos, p, self.released));
                snare::aim(h, e, pos, eye);
                if now < strike.due {
                    return Some(());
                }
                self.strike = None;
                if let (Some(p), Some(point)) = (target, eye) {
                    face(h, e, pos, point);
                    if LivingRef::new(p.entity).is_blocking(h) != Some(true) {
                        self.acting_until = strike.due + snare::DURATION;
                        self.grip = Some(snare::Grip {
                            target: strike.target,
                            since: strike.due,
                            previous_eye: point,
                        });
                        return Some(());
                    }
                }
                snare::aim(h, e, pos, None);
                crate::field::grab_until(h, e, 0);
                animate(h, e, "hide", now);
                return Some(());
            }
            if now < strike.due {
                return Some(());
            }
            self.strike = None;
            // Do not redirect a committed swing if the target stepped aside.
            if let Some(p) = players
                .iter()
                .find(|p| p.entity.id() == strike.target && p.combat && (!k.swims() || p.wet))
            {
                let near = distance(pos, p.pos) <= strike.reach;
                if near && LivingRef::new(e).has_line_of_sight(h, p.entity) == Some(true) {
                    if strike.hit == Hit::Projectile {
                        throw(h, e, k, pos, p.pos);
                    } else {
                        hurt(h, k, e, p.entity);
                    }
                }
            }
        }
        if now < self.acting_until {
            return Some(());
        }
        if self.acting_until != 0 {
            self.acting_until = 0;
            animate(h, e, "", now);
        }
        let hostile = !k.peaceful || name == "jellyfish";
        let nearest = players
            .iter()
            .filter(|p| {
                !hostile
                    || p.combat
                        && (!k.swims() || p.wet)
                        && (name != "quiet_one" || p.audible || distance(pos, p.pos) < 1.6)
            })
            .map(|p| (p, distance(p.pos, pos)))
            .filter(|(_, r)| *r < 18.)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let seen =
            nearest.filter(|(p, _)| LivingRef::new(e).has_line_of_sight(h, p.entity) == Some(true));
        if name == "vine_snatcher" {
            mob.stop(h);
            e.set_velocity(h, [0.; 3]);
            if now < self.rest_until || now < self.next_hit {
                return Some(());
            }
            let prey = players
                .iter()
                .filter_map(|p| {
                    let eye = snare::focus(h, e, pos, p, self.released)?;
                    Some((p, eye))
                })
                .min_by(|a, b| distance(pos, a.1).total_cmp(&distance(pos, b.1)));
            if let Some((p, eye)) = prey {
                mob.look_at(h, eye);
                face(h, e, pos, eye);
                snare::aim(h, e, pos, Some(eye));
                animate(h, e, "grab", now);
                self.begin(k, p.entity.id(), now, "grab", Hit::Grab, snare::RADIUS);
                crate::field::grab_until(h, e, now + contact(k, "grab") + snare::DURATION);
                self.next_hit = now + snare::RECOVERY;
            } else {
                animate(
                    h,
                    e,
                    if seen.is_some_and(|(_, r)| r < 6.) {
                        "reveal"
                    } else {
                        "hide"
                    },
                    now,
                );
            }
            return Some(());
        }
        if let Some((p, r)) = seen {
            if !hostile
                && (accepts(k, &p.food)
                    || (name == "echo_bat" && p.food == "deepwild:echo_blossom"))
                && r < 10.
            {
                mob.look_at(h, p.pos);
                if r > 2. {
                    if k.flies() {
                        glide(h, l, e, k, pos, p.pos, 0.18)
                    } else if now >= self.next_move {
                        mob.move_to(h, p.pos, 0.85);
                        self.next_move = now + 15;
                    }
                } else {
                    mob.stop(h);
                }
                animate(h, e, "", now);
                return Some(());
            }
            if name == "thieving_monkey"
                && p.combat
                && r < 8.
                && now >= self.next_hit
                && !crate::theft::has(h, e.id())
            {
                if r > 1.8 {
                    if now >= self.next_move {
                        mob.move_to(h, p.pos, 1.1);
                        self.next_move = now + 12;
                    }
                } else {
                    if crate::theft::steal(h, e, p.who, &mut rng) {
                        animate(h, e, "grab", now);
                    }
                    self.next_move = now + 8;
                    self.next_hit = now + 1200;
                }
                return Some(());
            }
            if hostile {
                let reach = if name == "jellyfish" {
                    1.25
                } else {
                    k.width * 0.5 + 1.55
                };
                if r <= reach {
                    if now >= self.next_hit {
                        let clip = match name {
                            "echo_bat" => "call",
                            "jellyfish" => "idle",
                            _ => "attack",
                        };
                        if name == "jellyfish" {
                            hurt(h, k, e, p.entity);
                        } else {
                            mob.stop(h);
                            face(h, e, pos, p.pos);
                            if let Some([_, vy, _]) = e.velocity(h) {
                                e.set_velocity(h, [0., vy, 0.]);
                            }
                            animate(h, e, clip, now);
                            if name == "biting_present" {
                                l.play_sound(
                                    h,
                                    "friendsandfoes:entity.biting_present.bite",
                                    pos,
                                    SoundSource::Hostile,
                                    1.,
                                    1.,
                                );
                            }
                            self.begin(k, p.entity.id(), now, clip, Hit::Melee, reach + 0.35);
                        }
                        self.next_hit = now + 32;
                    }
                    return Some(());
                }
                let ranged = matches!(name, "frostbite" | "wicked_snowman" | "sulfur_salamander");
                if ranged && r < 14. {
                    mob.stop(h);
                    mob.look_at(h, p.pos);
                    if now >= self.next_hit {
                        face(h, e, pos, p.pos);
                        animate(h, e, "throw", now);
                        self.begin(k, p.entity.id(), now, "throw", Hit::Projectile, 16.);
                        self.next_hit = now + 55;
                    } else if self.next_hit - now < 30 {
                        animate(h, e, "", now)
                    }
                    return Some(());
                }
                if name != "jellyfish" {
                    if now + 19 < self.next_hit {
                        return Some(());
                    }
                    animate(h, e, "", now);
                    if k.swims() || k.flies() {
                        glide(h, l, e, k, pos, p.pos, 0.21)
                    } else if now >= self.next_move {
                        if name == "feathered_raptor" && r < 5. {
                            mob.jump(h);
                            animate(h, e, "jump", now);
                            self.acting_until = now + 9;
                        }
                        mob.move_to(h, p.pos, 1.05);
                        self.next_move = now + 10;
                    }
                    return Some(());
                }
            } else if r < 4.
                && matches!(name, "fennec" | "ptarmigan" | "thieving_monkey")
                && now >= self.next_move
            {
                let to = [
                    pos[0] + (pos[0] - p.pos[0]) * 2.,
                    pos[1],
                    pos[2] + (pos[2] - p.pos[2]) * 2.,
                ];
                mob.move_to(h, to, 1.25);
                self.next_move = now + 20;
                return Some(());
            }
        }
        if k.swims() || k.flies() {
            let phase = (now / 50) as u64;
            let mut wave = Rng::new(phase ^ (e.id() as u64).rotate_left(11));
            let to = [
                pos[0] + wave.range(-3., 3.) as f64,
                pos[1] + wave.range(-0.9, 0.9) as f64,
                pos[2] + wave.range(-3., 3.) as f64,
            ];
            glide(
                h,
                l,
                e,
                k,
                pos,
                to,
                if name == "jellyfish" { 0.035 } else { 0.1 },
            );
            animate(
                h,
                e,
                if k.swims() && name != "jellyfish" {
                    "walk"
                } else {
                    ""
                },
                now,
            );
        } else if now >= self.next_move {
            let idle = match name {
                "capybara" if wet => "bathe",
                "muskox" | "ptarmigan" | "capybara" => "graze",
                "fennec" => "dig",
                "seal" => "rest",
                "wicked_snowman" | "scorpion" => "hide",
                _ => "",
            };
            if !idle.is_empty() && rng.chance(0.33) {
                mob.stop(h);
                animate(h, e, idle, now);
                self.rest_until = now + 60;
            } else {
                let to = [
                    pos[0] + rng.range(-5., 5.) as f64,
                    pos[1],
                    pos[2] + rng.range(-5., 5.) as f64,
                ];
                mob.move_to(h, to, 0.64);
                self.rest_until = 0;
            }
            self.next_move = now + 65;
        }
        if !k.swims() && now >= self.rest_until {
            animate(h, e, "", now)
        }
        Some(())
    }
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    spawn::tick(h, l, now);
    // No lock spans a call into the host. A hit can cause a synchronous removal.
    let jobs: Vec<_> = MOBS
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, (_, b))| {
            !b.ready
                || b.crawl.is_some()
                || b.grip.is_some()
                || b.strike.is_some_and(|s| s.due == now || s.hit == Hit::Grab)
                || (now + i64::from(**id)) % 5 == 0
        })
        .map(|(&id, &pair)| (id, pair))
        .collect();
    if jobs.is_empty() {
        return;
    }
    let peaceful = l.difficulty(h) == Some("peaceful");
    let listening = jobs
        .iter()
        .any(|(_, (k, _))| matches!(k.name(), "giant_centipede" | "quiet_one"));
    let players: Vec<_> = l
        .online_players(h)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| {
            let e = p.entity();
            if p.is_spectator(h)? || !e.is_alive(h)? {
                return None;
            }
            let food = LivingRef::new(e)
                .hand_item(h, Hand::Main)
                .map(|s| s.item().id(h).to_string())
                .unwrap_or_default();
            let pos = e.position(h)?;
            let audible = listening
                && (crate::field::loud(e, now)
                    || !crate::field::quiet(h, e)
                        && e.previous_position(h).is_some_and(|old| {
                            crate::burrow::footstep(
                                e.on_ground(h) == Some(true),
                                e.is_shift_key_down(h) != Some(false)
                                    || e.is_crouching(h) == Some(true),
                                [pos[0] - old[0], 0., pos[2] - old[2]],
                            )
                        }));
            Some(Player {
                audible,
                who: p,
                entity: e,
                pos,
                combat: !peaceful && !p.is_creative(h)?,
                wet: e.is_in_water(h) == Some(true),
                food,
            })
        })
        .collect();
    for (id, (k, mut state)) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        if peaceful && !k.peaceful && !crate::family::protected(h, e, k) {
            e.discard(h);
            continue;
        }
        state.step(h, l, e, k, now, &players);
        if let Some((_, b)) = MOBS.lock().unwrap().get_mut(&id) {
            *b = state
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reloading_a_monkey_preserves_the_original_deadline() {
        let tags = ["cff_fed_100".to_owned()];
        assert_eq!(feeding_deadline(&tags, 100), Some(1300));
        assert_eq!(feeding_deadline(&tags, 1299), Some(1300));
        assert_eq!(feeding_deadline(&tags, 1300), None);
        assert_eq!(feeding_deadline(&tags, 24000), None);
    }

    #[test]
    fn only_the_latest_valid_feeding_sets_the_deadline() {
        let tags = [
            "cff_fed_0",
            "cff_fed_55",
            "cff_fed_bad",
            "cff_fed_200",
            "pet",
        ]
        .map(String::from);
        assert_eq!(feeding_deadline(&tags, 60), Some(1255));
        assert_eq!(feeding_deadline(&[], 60), None);
    }

    #[test]
    fn standalone_diet_uses_vanilla_fish() {
        for id in ["friendsandfoes:penguin", "friendsandfoes:seal"] {
            let k = Kind::from(id).unwrap();
            for food in ["minecraft:cod", "minecraft:salmon"] {
                assert!(accepts_base(k, food));
                assert!(accepts(k, food));
            }
            assert!(!accepts(k, "other:vendace"));
        }
    }

    #[test]
    fn impacts_land_on_the_contact_frame() {
        for k in crate::species::SPECIES {
            if k.peaceful || k.name() == "giant_centipede" {
                continue;
            }
            let key = match k.name() {
                "echo_bat" => "call",
                "vine_snatcher" => "grab",
                _ => "attack",
            };
            let mut b = Brain::default();
            b.begin(k, 7, 100, key, Hit::Melee, 2.);
            let s = b.strike.unwrap();
            assert_eq!(s.target, 7);
            assert_eq!(s.due - 100, (b.acting_until - 100) / 2);
            assert!((6..=15).contains(&(s.due - 100)), "{}", k.id);
            if matches!(
                k.name(),
                "frostbite" | "sulfur_salamander" | "wicked_snowman"
            ) {
                assert!((12..=20).contains(&contact(k, "throw")));
            }
        }
    }
}
