mod life;
use crate::{
    MOD_ID,
    achievements::{earn, step},
    mob_models,
    mob_rates::Rates,
    nbt,
    rng::Rng,
    transport,
};
use life::*;
use mod_api::*;
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
};

static LOADED: Mutex<BTreeMap<u32, Kind>> = Mutex::new(BTreeMap::new());
static HEART: OnceLock<ParticleKey> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = HEART.set(r.particle_key("minecraft:heart"));
}
pub fn join(id: u32, name: &str) {
    if let Some(kind) = Kind::from(name) {
        LOADED.lock().unwrap().insert(id, kind);
    }
}
pub fn leave(id: u32) {
    LOADED.lock().unwrap().remove(&id);
}
pub fn clear() {
    LOADED.lock().unwrap().clear();
}

impl State {
    fn encode(&self) -> Compound {
        let mut data = Compound::from([
            ("meals".into(), Tag::Long(self.meals)),
            ("next".into(), Tag::Long(self.next_meal)),
            ("grown".into(), Tag::Long(self.grown)),
            ("love".into(), Tag::Long(self.love)),
            ("rest".into(), Tag::Long(self.rest)),
            ("fur".into(), Tag::Long(self.fur)),
            ("stay".into(), Tag::Long(self.stay.into())),
            ("coat".into(), Tag::Long(self.genes.coat as i64)),
            ("pace".into(), Tag::Float(self.genes.pace.to_bits())),
        ]);
        if let Some(owner) = self.owner {
            data.insert("hi".into(), Tag::Long((owner >> 64) as i64));
            data.insert("lo".into(), Tag::Long(owner as i64));
        }
        data
    }
    fn decode(data: &Compound) -> Self {
        let num = |key| nbt::long(data, key).unwrap_or_default();
        let owner = nbt::long(data, "hi")
            .ok()
            .zip(nbt::long(data, "lo").ok())
            .map(|(h, l)| ((h as u64 as u128) << 64) | l as u64 as u128);
        Self {
            owner,
            meals: num("meals"),
            next_meal: num("next"),
            grown: num("grown"),
            love: num("love"),
            rest: num("rest"),
            fur: num("fur"),
            stay: num("stay") != 0,
            genes: Genes {
                coat: num("coat") as usize,
                pace: nbt::float(data, "pace")
                    .ok()
                    .filter(|x| (0.82..=1.18).contains(x))
                    .unwrap_or(1.),
            },
        }
    }
    fn save(self, host: &mut dyn ServerHost, e: EntityRef) -> Option<()> {
        CARE.set(host, Holder::Entity(e.id()), self).ok()
    }
}

static CARE: AttachmentType<State> = AttachmentType {
    namespace: MOD_ID,
    name: "care",
    default: State::default,
    codec: Some(AttachmentCodec {
        encode: |s| Ok(s.encode()),
        decode: |data| Ok(State::decode(data)),
    }),
    copy_on_death: false,
    sync: false,
};

pub fn state(host: &mut dyn ServerHost, e: EntityRef) -> Option<State> {
    if let Some(s) = CARE.get_existing(host, Holder::Entity(e.id())).ok()? {
        return Some(s);
    }
    let kind = Kind::from(&e.kind(host)?.id(host).to_string())?;
    let mut rng = Rng::new(e.uuid(host)? as u64);
    let mut s = State {
        genes: Genes::wild(kind, &mut rng),
        ..State::default()
    };
    if LivingRef::new(e).baby(host) == Some(true) {
        s.grown = e.level(host)?.game_time(host)? + 20 * MINUTE;
    }
    s.save(host, e)?;
    Some(s)
}

fn apply(host: &mut dyn ServerHost, e: EntityRef, kind: Kind, s: State, now: i64) {
    let Some(mob) = host.mob(e) else { return };
    mob.set_no_ai(host, true);
    mob.set_navigation_ticks(host, true);
    mob.set_persistence_required(host);
    let living = LivingRef::new(e);
    if living.baby(host) != Some(s.grown > now) {
        mob.set_baby(host, s.grown > now);
    }
    let full = living.health(host) >= living.max_health(host);
    if s.owner.is_some() && living.is_tamed(host) != Some(true) {
        living.set_tamed(host, true);
    }
    let wanted = if kind == Kind::Husky { 16.0 } else { 24.0 };
    if living.attribute_base(host, "minecraft:max_health") != Some(wanted) {
        living.set_attribute_base(host, "minecraft:max_health", wanted);
        if full {
            living.set_health(host, wanted as f32);
        }
    }
    let _ = mob_models::look(host, e, |look| {
        // Old reindeer saves contain an unused dog coat index.
        let coats = kind.coats();
        look.skin = coats.get(s.genes.coat).unwrap_or(&coats[0]).to_string();
    });
}

fn hearts(host: &mut dyn ServerHost, level: LevelRef, [x, y, z]: [f64; 3]) {
    if let Some(&key) = HEART.get() {
        level.send_particles(
            host,
            &ParticleOptions::simple(key),
            None,
            [x, y + 1.4, z],
            [0.35; 3],
            0.02,
            6,
        );
    }
}
fn tell(host: &mut dyn ServerHost, p: PlayerRef, key: &str) {
    let _ = p.action_bar(
        host,
        Text::translate(format!("message.{MOD_ID}.{key}"), Vec::new()),
    );
}
fn give(host: &mut dyn ServerHost, p: PlayerRef, item: &str, count: u32) -> Option<()> {
    let key = host.item_key(&Identifier::parse(item).ok()?)?;
    p.give_stack(host, ItemStack::new(key, count)?).ok()
}
fn herd(host: &dyn ServerHost, level: LevelRef, kind: Kind, pos: [f64; 3]) -> usize {
    level
        .entities_in(host, pos.map(|v| v - 12.), pos.map(|v| v + 12.))
        .map_or(LIMIT, |all| {
            all.iter()
                .filter(|e| {
                    e.kind(host)
                        .is_some_and(|k| k.id(host).to_string() == kind.id())
                })
                .count()
        })
}
fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

/// One more coat for the achievement. Its criteria count from 1.
fn raised(host: &mut dyn ServerHost, owner: PlayerRef, husky: State) {
    let coat = husky.genes.coat + 1;
    step(host, owner, "snowbound:coats", &coat.to_string());
}

pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let kind = Kind::from(event.kind)?;
    let p = host.players().acting_player()?;
    let e = host.entity(event.entity as u32)?;
    let level = e.level(host)?;
    let pos = e.position(host)?;
    let now = level.game_time(host)?;
    let hand = LivingRef::new(p.entity());
    let stack = hand.hand_item(host, event.hand);
    let item = stack
        .as_ref()
        .map(|s| s.item().id(host).to_string())
        .unwrap_or_default();
    if matches!(item.as_str(), "minecraft:lead" | "minecraft:name_tag") {
        return None;
    }
    let done = Some(InteractionResult::Consume);
    if event.hand != Hand::Main
        || p.is_spectator(host)?
        || p.entity().is_alive(host) != Some(true)
        || distance(pos, p.entity().position(host)?) > 6.
        || transport::holds(e.id())
    {
        return done;
    }
    let mut s = state(host, e)?;
    let deer = kind == Kind::Reindeer;
    let mut consume = false;
    if kind.accepts(&item) {
        let living = LivingRef::new(e);
        let hurt = living.health(host)? < living.max_health(host)?;
        match s.feed(
            kind,
            p.uuid(),
            &item,
            now,
            hurt,
            herd(host, level, kind, pos),
        ) {
            Err(key) => {
                tell(host, p, key);
                return done;
            }
            Ok(key) => {
                s.save(host, e)?;
                if key == "heal" {
                    living.heal(
                        host,
                        if item == "foodandfestivities:husky_ration" {
                            10.
                        } else {
                            8.
                        },
                    );
                }
                if matches!(key, "love" | "tamed") {
                    hearts(host, level, pos);
                }
                if key == "tamed" && !deer {
                    earn(host, p, "snowbound:husky");
                    raised(host, p, s);
                }
                e.play_sound(
                    host,
                    if deer {
                        "minecraft:entity.generic.eat"
                    } else {
                        "snowbound:entity.husky.eat"
                    },
                    1.,
                    1.,
                );
                tell(host, p, key);
                consume = true;
            }
        }
    } else if deer && s.grown <= now && item == "minecraft:bucket" {
        give(host, p, "minecraft:milk_bucket", 1)?;
        e.play_sound(host, "snowbound:entity.reindeer.milk", 1., 1.);
        consume = true;
    } else if item.is_empty() {
        if deer
            && s.grown <= now
            && s.fur <= now
            && p.entity().is_shift_key_down(host) != Some(true)
        {
            let mut rng = Rng::new(now as u64 ^ e.id() as u64);
            give(host, p, "snowbound:reindeer_fur", 1 + rng.below(3) as u32)?;
            s.fur = now + 5 * MINUTE + rng.below(3 * MINUTE as usize) as i64;
            s.save(host, e)?;
        } else if s.owner == Some(p.uuid()) {
            s.stay = !s.stay;
            s.save(host, e)?;
            tell(host, p, if s.stay { "stay" } else { "follow" });
        }
    }
    if consume && !p.is_creative(host)? {
        hand.set_hand_item(host, event.hand, stack.and_then(|s| s.shrink(1)))
            .ok()?;
    }
    apply(host, e, kind, s, now);
    done
}

fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: Kind,
    pos: [f64; 3],
) -> Option<EntityRef> {
    let dimension = level.dimension().id(host)?.to_string();
    let data = Compound::from([
        ("NoAI".into(), Tag::Byte(1)),
        ("PersistenceRequired".into(), Tag::Byte(1)),
    ]);
    let id = host.summon(&dimension, kind.id(), pos, data)?;
    host.entity(id)
}

fn wild(host: &mut dyn ServerHost, level: LevelRef, now: i64) {
    if level
        .dimension()
        .id(host)
        .is_none_or(|id| id.to_string() != "minecraft:overworld")
    {
        return;
    }
    let rates = Rates::read(host, "snowbound");
    for player in level.online_players(host).unwrap_or_default() {
        let Some([x, y, z]) = player.entity().position(host) else {
            continue;
        };
        if player.is_spectator(host) != Some(false) {
            continue;
        }
        let mut rng = Rng::new(now as u64 ^ player.uuid() as u64);
        // An animal above its usual rate joins the extra rounds.
        for round in 0..rates.rounds() {
            let angle = rng.range(0., std::f32::consts::TAU) as f64;
            let (x, z) = (
                (x + angle.cos() * 32.).floor() as i32,
                (z + angle.sin() * 32.).floor() as i32,
            );
            if !level.is_loaded(host, [x, y as i32, z]) {
                continue;
            }
            let kind = if rng.chance(0.5) {
                Kind::Husky
            } else {
                Kind::Reindeer
            };
            if round >= rates.tries(kind.id(), rng.next_u64()) {
                continue;
            }
            let area = [x as f64, y, z as f64];
            let Some(near) = level.entities_in(host, area.map(|v| v - 64.), area.map(|v| v + 64.))
            else {
                continue;
            };
            if near
                .iter()
                .filter(|e| {
                    e.kind(host)
                        .is_some_and(|k| k.id(host).to_string() == kind.id())
                })
                .count()
                >= 4
            {
                continue;
            }
            for dx in [0, 3] {
                let x = x + dx;
                if !level.is_loaded(host, [x, y as i32, z]) {
                    continue;
                }
                for h in (y as i32 - 10..=y as i32 + 10).rev() {
                    let Some(block) = level.block(host, [x, h, z]) else {
                        continue;
                    };
                    if !matches!(
                        block.id(host).to_string().as_str(),
                        "minecraft:snow_block" | "minecraft:snow"
                    ) {
                        continue;
                    }
                    if level.can_see_sky(host, [x, h + 1, z]) != Some(true) {
                        break;
                    }
                    let pos = [x as f64 + 0.5, h as f64 + 1., z as f64 + 0.5];
                    if level
                        .collision_boxes(
                            host,
                            [
                                pos[0] - 0.6,
                                pos[1],
                                pos[2] - 0.6,
                                pos[0] + 0.6,
                                pos[1] + 2.,
                                pos[2] + 0.6,
                            ],
                        )
                        .is_some_and(|b| b.is_empty())
                    {
                        spawn(host, level, kind, pos);
                    }
                    break;
                }
            }
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(now) = level.game_time(host) else {
        return;
    };
    if now % 10 != 0 {
        return;
    }
    if now % 1200 == 0 {
        wild(host, level, now);
    }
    // Summons synchronously fire join hooks. Never hold the list while calling the host.
    let loaded = LOADED.lock().unwrap().clone();
    let mut loving = Vec::new();
    for (id, kind) in loaded {
        let Some(e) = host.entity(id) else { continue };
        if e.level(host) != Some(level) || e.is_alive(host) != Some(true) {
            continue;
        }
        let (Some(pos), Some(mob), Some(s)) = (e.position(host), host.mob(e), state(host, e))
        else {
            continue;
        };
        apply(host, e, kind, s, now);
        if transport::holds(id)
            || !matches!(e.leash_holder(host), None | Some(LeashHolder::Unleashed))
        {
            mob.stop(host);
            continue;
        }
        if s.love > now {
            loving.push((e, kind, pos, s));
            continue;
        }
        if let Some(owner) = s.owner {
            if !s.stay
                && let Some(p) = host.player(owner)
                && p.entity().level(host) == Some(level)
                && let Some(to) = p.entity().position(host)
                && distance(to, pos) > 3.
            {
                mob.move_to(host, to, 1.1);
            } else {
                mob.stop(host);
            }
        } else if (now / 10 + i64::from(id)) % 16 == 0 {
            let mut rng = Rng::new(now as u64 ^ u64::from(id));
            mob.move_to(
                host,
                [
                    pos[0] + rng.range(-5., 5.) as f64,
                    pos[1],
                    pos[2] + rng.range(-5., 5.) as f64,
                ],
                0.65,
            );
        }
    }
    while let Some((a, kind, at, mut first)) = loving.pop() {
        let Some(i) = loving
            .iter()
            .position(|(_, k, p, s)| *k == kind && s.owner == first.owner && distance(at, *p) < 8.)
        else {
            continue;
        };
        let (b, _, there, mut second) = loving.swap_remove(i);
        if distance(at, there) > 2.4 {
            if let Some(m) = host.mob(a) {
                m.move_to(host, there, 0.7);
            }
            if let Some(m) = host.mob(b) {
                m.move_to(host, at, 0.7);
            }
            continue;
        }
        if herd(host, level, kind, at) >= LIMIT {
            continue;
        }
        let mut rng = Rng::new(now as u64 ^ u64::from(a.id()));
        let Some(child) = first.mate(&mut second, now, &mut rng) else {
            continue;
        };
        let Some(e) = spawn(host, level, kind, at) else {
            continue;
        };
        if child
            .save(host, e)
            .and_then(|_| first.save(host, a))
            .and_then(|_| second.save(host, b))
            .is_none()
        {
            e.discard(host);
            continue;
        }
        apply(host, e, kind, child, now);
        hearts(host, level, at);
        if kind == Kind::Husky
            && let Some(owner) = child.owner.and_then(|id| host.player(id))
        {
            raised(host, owner, child);
        }
    }
}
#[test]
fn saves_family_across_reload() {
    let s = State {
        owner: Some(u128::MAX - 99),
        meals: 4,
        next_meal: 500,
        grown: 2000,
        love: 0,
        rest: 7,
        fur: 100,
        stay: true,
        genes: Genes {
            pace: 1.04,
            coat: 6,
        },
    };
    let mut legacy = s.encode();
    legacy.insert("nose".into(), Tag::Long(1));
    let restored = State::decode(&legacy);
    assert_eq!(restored, s);
    assert!(!restored.encode().contains_key(&"nose".into()));
}
