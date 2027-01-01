//! Family state follows the animal through chunk unloads. All deadlines use
//! game ticks (including time spent outside simulation distance).
mod boat;
mod care;
mod nests;
mod ride;
mod work;
use crate::{
    MOD_ID, achievements,
    species::Kind,
    wildlife::{animate, distance, face, glide, stack},
};
pub use care::{drops, interact, item};
use mod_api::*;
pub use nests::{block, wild_nest};
pub use ride::{client_tick, input};
use std::sync::OnceLock;
type Point = [f64; 3];
type Pos = [i32; 3];
type World<'a> = &'a mut dyn ServerHost;
const MINUTE: i64 = 1200;
const RAPTOR: &str = "friendsandfoes:feathered_raptor";
// Cancel the adult's 25% enlargement on top of the game's baby scaling.
const HATCHLING: f64 = 0.8;
const WHISTLE: &str = "friendsandfoes:keeper_whistle";
const EGG: &str = "friendsandfoes:raptor_egg";
const SADDLE: &str = "friendsandfoes:raptor_saddle";
const PACK: &str = "friendsandfoes:muskox_pack";
static HEART: OnceLock<ParticleKey> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = HEART.set(r.particle_key("minecraft:heart"));
    ride::register(r);
    care::register(r);
}

fn hearts(h: World, l: LevelRef, [x, y, z]: Point) {
    if let Some(&key) = HEART.get() {
        l.send_particles(
            h,
            &ParticleOptions::simple(key),
            None,
            [x, y + 1., z],
            [0.25; 3],
            0.015,
            6,
        );
    }
}

fn block_id(h: &dyn Host, l: LevelRef, at: Pos) -> String {
    l.block(h, at)
        .map(|id| id.id(h).to_string())
        .unwrap_or_default()
}
/// Goes by the game's tag, which other mods extend with their own ice.
pub fn ice(h: &dyn Host, l: LevelRef, at: Pos) -> bool {
    l.block(h, at)
        .is_some_and(|b| h.block_in_tag(b, "minecraft:ice") == Some(true))
}
fn change(h: World, l: LevelRef, at: Pos, id: &str) -> bool {
    let Some(state) = h.block_state_id(id) else {
        return false;
    };
    l.set_block(
        h,
        at,
        state,
        BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
    ) == Ok(true)
}
fn shift([x, y, z]: Pos, dx: i32, dy: i32, dz: i32) -> Pos {
    [x + dx, y + dy, z + dz]
}
fn center([x, y, z]: Pos) -> Point {
    [x as f64 + 0.5, y as f64, z as f64 + 0.5]
}
fn near(h: &dyn Host, l: LevelRef, at: Point, r: f64) -> Vec<EntityRef> {
    l.entities_in(h, at.map(|v| v - r), at.map(|v| v + r))
        .unwrap_or_default()
        .into_iter()
        .filter(|e| {
            e.is_alive(h) == Some(true) && e.distance_to_sqr(h, at).is_some_and(|d| d <= r * r)
        })
        .collect()
}
fn kind(h: &dyn Host, e: EntityRef) -> String {
    e.kind(h).map(|i| i.id(h).to_string()).unwrap_or_default()
}
fn consume(h: World, p: PlayerRef, hand: Hand, held: ItemStack) -> bool {
    p.is_creative(h) == Some(true)
        || LivingRef::new(p.entity()).set_hand_item(h, hand, held.shrink(1)) == Ok(true)
}
fn tagged(tags: &[String], key: &str) -> bool {
    tags.iter().any(|v| v == key)
}
fn read<T: std::str::FromStr>(tags: &[String], key: &str) -> Option<T> {
    tags.iter().find_map(|s| s.strip_prefix(key)?.parse().ok())
}
fn active(tags: &[String], key: &str, now: i64) -> bool {
    read::<i64>(tags, key).is_some_and(|t| t > now)
}
fn write(h: World, e: EntityRef, key: &str, v: impl std::fmt::Display) {
    if let Some(tags) = e.tags(h) {
        for old in tags.iter().filter(|s| s.starts_with(key)) {
            e.remove_tag(h, old);
        }
    }
    e.add_tag(h, &format!("{key}{v}"));
}
fn owner(tags: &[String]) -> Option<u128> {
    read(tags, "cff_owner_")
}
fn young(tags: &[String], now: i64) -> bool {
    active(tags, "cff_grown_", now)
}
fn family(name: &str) -> bool {
    matches!(
        name,
        "seal"
            | "fennec"
            | "penguin"
            | "muskox"
            | "ptarmigan"
            | "capybara"
            | "candle_bee"
            | "thieving_monkey"
            | "feathered_raptor"
    )
}
pub fn protected(h: &dyn Host, e: EntityRef, k: Kind) -> bool {
    k.id == RAPTOR
        && e.tags(h).is_some_and(|t| {
            owner(&t).is_some()
                || young(
                    &t,
                    e.level(h).and_then(|l| l.game_time(h)).unwrap_or_default(),
                )
        })
}
fn tame(name: &str, food: &str, baby: bool) -> bool {
    matches!(
        (name, food),
        ("seal", "minecraft:cod") | ("thieving_monkey", "minecraft:cocoa_beans")
    ) || baby
        && matches!(
            (name, food),
            ("fennec", "minecraft:rabbit") | ("feathered_raptor", "minecraft:chicken")
        )
}
fn breed(name: &str, food: &str, tamed: bool) -> bool {
    match name {
        "seal" => food == "minecraft:salmon",
        "thieving_monkey" => food == "minecraft:apple",
        "feathered_raptor" => tamed && food == "minecraft:chicken",
        _ => family(name),
    }
}
fn suitable(h: &dyn Host, l: LevelRef, name: &str, at: Pos) -> bool {
    let ground = shift(at, 0, -1, 0);
    match name {
        "penguin" => ice(h, l, ground),
        "seal" => {
            block_id(h, l, at) != "minecraft:water"
                && work::find(h, l, at, 4, -2..=0, |b| b == "minecraft:water").is_some()
        }
        "candle_bee" => work::hive(h, l, at).is_some(),
        _ => true,
    }
}
fn pair(
    h: World,
    l: LevelRef,
    e: EntityRef,
    k: Kind,
    p: PlayerRef,
    now: i64,
    at: Point,
) -> Option<()> {
    if !suitable(h, l, k.name(), e.block_position(h)?) {
        return None;
    }
    write(h, e, "cff_love_", now + 600);
    hearts(h, l, at);
    for other in near(h, l, at, 6.) {
        if other == e || kind(h, other) != k.id {
            continue;
        }
        let Some(tags) = other.tags(h) else { continue };
        if !active(&tags, "cff_love_", now)
            || active(&tags, "cff_rest_", now)
            || young(&tags, now)
            || owner(&tags).is_some_and(|id| id != p.uuid())
            || !suitable(h, l, k.name(), other.block_position(h)?)
        {
            continue;
        }
        let parent = other.uuid(h);
        let result = match k.name() {
            "feathered_raptor" => {
                let egg = stack(h, EGG)?;
                p.give_stack(h, egg).ok()?;
                true
            }
            "penguin" => {
                write(h, e, "cff_brood_", now + MINUTE);
                true
            }
            _ => spawn_young(h, l, k.id, at, now, parent).is_some(),
        };
        if !result {
            return None;
        }
        for parent in [other, e] {
            write(h, parent, "cff_love_", 0);
            write(h, parent, "cff_rest_", now + 5 * MINUTE);
        }
        let dest = other.position(h)?;
        hearts(h, l, dest);
        let kind = format!("{}_spawn_egg", k.id);
        achievements::step(h, p, "friendsandfoes:pairs", &kind);
        break;
    }
    Some(())
}
pub fn fed(
    h: World,
    l: LevelRef,
    e: EntityRef,
    k: Kind,
    p: PlayerRef,
    food: &str,
    now: i64,
) -> bool {
    if !family(k.name()) {
        return false;
    }
    let tags = e.tags(h).unwrap_or_default();
    let baby = young(&tags, now) || LivingRef::new(e).baby(h) == Some(true);
    let Some(at) = e.position(h) else { return baby };
    let own = owner(&tags);
    if own.is_some_and(|id| id != p.uuid()) {
        return baby;
    }
    if own.is_none() && tame(k.name(), food, baby) {
        write(h, e, "cff_owner_", p.uuid());
        LivingRef::new(e).set_tamed(h, true);
        animate(h, e, "", now);
        hearts(h, l, at);
    } else if own.is_some() && k.name() == "thieving_monkey" && food == "minecraft:cocoa_beans" {
        work::cocoa(h, l, e, p);
    }
    if !baby
        && k.name() == "penguin"
        && !active(&tags, "cff_trip_", now)
        && boat::board(h, l, e, now).is_some()
    {
        achievements::earn(h, p, "friendsandfoes:captain");
        return false;
    }
    if !baby && !active(&tags, "cff_rest_", now) && breed(k.name(), food, own.is_some()) {
        pair(h, l, e, k, p, now, at);
    }
    baby
}
fn spawn_young(
    h: World,
    l: LevelRef,
    id: &str,
    at: Point,
    now: i64,
    parent: Option<u128>,
) -> Option<EntityRef> {
    let dim = l.dimension().id(h)?.to_string();
    let data = Compound::from([
        ("NoAI".into(), Tag::Byte(1)),
        ("Age".into(), Tag::Int(-24000)),
        ("PersistenceRequired".into(), Tag::Byte(1)),
    ]);
    let eid = h.summon(&dim, id, at, data)?;
    let e = h.entity(eid)?;
    write(h, e, "cff_grown_", now + 20 * MINUTE);
    if let Some(uuid) = parent {
        write(h, e, "cff_parent_", uuid)
    }
    h.mob(e)?.set_baby(h, true);
    Some(e)
}
pub fn tick(h: World, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    ride::tick(h, l, now);
    boat::tick(h, l, now);
    if now % 20 == 0 {
        nests::tick(h, l, now)
    }
}

pub fn step(h: World, l: LevelRef, e: EntityRef, k: Kind, now: i64, loaded: bool) -> bool {
    if !family(k.name()) {
        return false;
    }
    let Some(tags) = e.tags(h) else { return false };
    let Some(mob) = h.mob(e) else { return false };
    let baby = young(&tags, now);
    if let Some(t) = read::<i64>(&tags, "cff_grown_") {
        if LivingRef::new(e).baby(h) != Some(baby) {
            mob.set_baby(h, baby);
        }
        if k.id == RAPTOR && (loaded || !baby) {
            let id = Identifier::parse("friendsandfoes:hatchling").unwrap();
            let living = LivingRef::new(e);
            if baby {
                let modifier = AttributeModifier::new(
                    id,
                    HATCHLING - 1.,
                    AttributeOperation::AddMultipliedTotal,
                );
                living.add_attribute_modifier(
                    h,
                    "minecraft:scale",
                    modifier,
                    ModifierLifetime::Transient,
                );
            } else {
                living.remove_attribute_modifier(h, "minecraft:scale", &id);
            }
        }
        if !baby {
            e.remove_tag(h, &format!("cff_grown_{t}"));
        }
    }
    if let Some(t) = read::<i64>(&tags, "cff_brood_") {
        mob.stop(h);
        let parent = e.uuid(h);
        if now >= t
            && let Some(at) = e.position(h)
            && spawn_young(h, l, k.id, at, now, parent).is_some()
        {
            e.remove_tag(h, &format!("cff_brood_{t}"));
        }
        return true;
    }
    if k.name() == "penguin" && boat::aboard(h, l, e, &tags, now) {
        return true;
    }
    if e.is_vehicle(h) == Some(true) {
        return true;
    }
    if !baby && work::step(h, l, e, k, now, &tags) {
        return true;
    }
    if let Some(id) = owner(&tags) {
        if tagged(&tags, "cff_sit") {
            mob.stop(h);
            if matches!(k.name(), "seal" | "fennec") {
                animate(h, e, "rest", now);
            }
            return true;
        }
        if let Some(p) = h.player(id)
            && p.entity().level(h) == Some(l)
            && p.is_spectator(h) == Some(false)
            && let Some(at) = p.entity().position(h)
        {
            if k.name() == "seal" && work::retrieve(h, l, e, p, now, &tags) {
                return true;
            }
            if e.distance_to_sqr(h, at).is_some_and(|d| d > 6.25) {
                if k.name() == "seal"
                    && e.is_in_water(h) == Some(true)
                    && let Some(pos) = e.position(h)
                {
                    glide(h, l, e, k, pos, at, 0.28);
                } else {
                    mob.move_to(h, at, 1.15);
                }
            } else {
                mob.stop(h);
                mob.look_at(h, at);
            }
        }
        return true;
    }
    if baby {
        if let (Some(uuid), Some(at)) = (read::<u128>(&tags, "cff_parent_"), e.position(h))
            && let Some(target) = near(h, l, at, 16.)
                .into_iter()
                .find(|p| p.uuid(h) == Some(uuid))
            && let Some(dest) = target.position(h)
            && distance(dest, at) > 2.
        {
            if k.flies() {
                glide(h, l, e, k, at, dest, 0.15)
            } else {
                mob.move_to(h, dest, 1.);
            }
        }
        return true;
    }
    false
}
pub fn reset() {
    boat::reset();
    ride::reset();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nine_families_use_their_own_diets_and_four_pet_rules() {
        let ids = [
            "seal",
            "fennec",
            "penguin",
            "muskox",
            "ptarmigan",
            "capybara",
            "candle_bee",
            "thieving_monkey",
            "feathered_raptor",
        ];
        let foods = [
            "salmon",
            "rabbit",
            "cod",
            "wheat",
            "wheat_seeds",
            "melon_slice",
            "poppy",
            "apple",
            "chicken",
        ];
        assert_eq!(
            crate::species::SPECIES
                .iter()
                .filter(|k| family(k.name()))
                .count(),
            9
        );
        for (name, food) in ids.into_iter().zip(foods) {
            let k = Kind::from(&format!("{MOD_ID}:{name}")).unwrap();
            let food = format!("minecraft:{food}");
            assert!(crate::wildlife::accepts(k, &food), "{name}");
            assert!(breed(name, &food, true));
        }
        assert!(!breed("seal", "minecraft:cod", true));
        assert!(!breed("thieving_monkey", "minecraft:cocoa_beans", true));
        assert!(!breed("feathered_raptor", "minecraft:chicken", false));
        for (name, food, young_only) in [
            ("seal", "cod", false),
            ("fennec", "rabbit", true),
            ("thieving_monkey", "cocoa_beans", false),
            ("feathered_raptor", "chicken", true),
        ] {
            let food = format!("minecraft:{food}");
            assert!(tame(name, &food, true));
            assert_eq!(tame(name, &food, false), !young_only);
            assert!(!tame(name, "minecraft:potato", true));
        }
    }

    #[test]
    fn owner_and_life_stage_survive_loading_at_the_boundary() {
        let tags = vec![
            format!("cff_owner_{}", u128::MAX),
            "cff_grown_24000".into(),
            "cff_rest_25200".into(),
        ];
        assert_eq!(owner(&tags), Some(u128::MAX));
        assert!(young(&tags, 23999));
        assert!(!young(&tags, 24000));
        assert!(active(&tags, "cff_rest_", 24000));
        assert!(!active(&tags, "cff_rest_", 25200));
    }

    #[test]
    fn adult_raptor_carries_the_rider_on_the_saddle_and_keeps_hatchling_size() {
        let kind = Kind::from(RAPTOR).unwrap();
        let model = crate::models::all().find(|m| m.id == kind.name()).unwrap();
        let pad = model.bones[model.bone("saddle").unwrap()].cubes[0];
        let unit = model.scale / 16.;
        let [x, y, z] = crate::species::RAPTOR_SEAT;
        // The pad rises and falls a fraction of a texel at rest.
        assert!((y - pad.to[1] * unit).abs() < unit);
        for (i, seat) in [(0, x), (2, z)] {
            let middle = (pad.from[i] + pad.to[i]) * 0.5 * unit;
            assert!((seat - middle).abs() < unit);
        }
        assert!((1.8..2.).contains(&kind.height));
        assert!((model.scale as f64 * HATCHLING - 0.97).abs() < 0.001);
        assert!((kind.width * HATCHLING - 0.91).abs() < 0.001);
        assert!((kind.height * HATCHLING - 1.46).abs() < 0.001);
    }

    #[test]
    fn tack_follows_the_body_only_when_worn() {
        for (id, gear) in [("feathered_raptor", "saddle"), ("muskox", "pack")] {
            let model = crate::models::all().find(|m| m.id == id).unwrap();
            let bone = model.bone(gear).unwrap();
            assert_eq!(
                model.bones[bone].parent,
                Some(model.bone("body").unwrap() as u16)
            );
            assert!(!model.shown(model.default_options())[bone]);
            assert!(model.shown(model.option(gear).unwrap())[bone]);
            assert_eq!(model.mesh().len(), model.quads);
        }
    }
}
