//! The tame larva. It crawls after whoever raised it, eats cobblestone that lies around or is handed to it, and now and
//! then spits out what was in there.
use super::{Act, BUGS, Bug, Cue, HATCHING, Kind, Move, Scene, flat};
use crate::mobs::{self, Point, distance};
use mod_api::*;

const OWNER: &str = "deepwild_owner_";
const STAYS: &str = "deepwild_stays";
const GUT: &str = "deepwild_gut_";
const LOOT: &str = "deepwild:gameplay/larva_stones";
const FOOD: [&str; 2] = ["minecraft:cobblestone", "minecraft:cobbled_deepslate"];
/// How many stones it holds and takes in one bite, how long it digests one, and in how many of a hundred it finds something.
const HOLDS: u32 = 64;
const BITE: u32 = 16;
const DIGESTS: i64 = 80;
const FINDS: u32 = 18;
/// So far it goes for a stone, when it follows and when it was told to stay.
const SEEKS: [f64; 2] = [8., 2.5];

pub static CHEW: Move = Move { clip: "chew", lasts: 24, cues: &[(2, Cue::Sound("chew"))] };
pub static SPIT: Move = Move { clip: "spit", lasts: 20, cues: &[(10, Cue::Sound("spit")), (11, Cue::Cough)] };

#[derive(Clone, Copy, Debug, Default)]
pub struct Pet {
    pub owner: Option<u128>,
    stays: bool,
    /// Stones in its gut.
    gut: u32,
}
impl Pet {
    pub fn load(tags: &[String]) -> Self {
        let after = |start: &str| tags.iter().find_map(|tag| tag.strip_prefix(start));
        Self {
            owner: after(OWNER).and_then(|id| id.parse().ok()),
            stays: tags.iter().any(|tag| tag == STAYS),
            gut: after(GUT).and_then(|n| n.parse().ok()).unwrap_or(0),
        }
    }
    fn tags(self) -> Vec<String> {
        let owner = self.owner.map(|id| format!("{OWNER}{id}"));
        let stays = self.stays.then(|| STAYS.to_owned());
        let gut = (self.gut > 0).then(|| format!("{GUT}{}", self.gut));
        owner.into_iter().chain(stays).chain(gut).collect()
    }
    fn save(self, h: &mut dyn ServerHost, e: EntityRef) {
        for tag in e.tags(h).unwrap_or_default() {
            if tag == STAYS || tag.starts_with(OWNER) || tag.starts_with(GUT) {
                e.remove_tag(h, &tag);
            }
        }
        for tag in self.tags() {
            e.add_tag(h, &tag);
        }
    }
}

/// An egg that got royal jelly.
pub fn raise(h: &mut dyn ServerHost, l: LevelRef, at: Point, owner: u128) -> Option<()> {
    let dimension = l.dimension().id(h)?;
    let tags = Pet { owner: Some(owner), ..Pet::default() }.tags().into_iter().chain([HATCHING.to_owned()]);
    let nbt = Compound::from([
        ("Tags".into(), Tag::List(tags.map(|tag| Tag::String(tag.as_str().into())).collect::<Vec<_>>().into())),
        ("PersistenceRequired".into(), Tag::Byte(1)),
    ]);
    h.summon(&dimension.to_string(), Kind::Pet.id(), at, nbt);
    Some(())
}

/// A stone in the hand feeds it, an empty hand tells it to stay or to come along.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != Kind::Pet.id() {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    if who.is_spectator(h)? || !e.is_alive(h)? {
        return None;
    }
    let mut bug = *BUGS.lock().unwrap().get(&e.id())?;
    let now = e.level(h)?.game_time(h)?;
    match event.stack {
        Some(stack) if FOOD.contains(&&*stack.item().id(h).to_string()) && bug.pet.gut < HOLDS => {
            let bite = stack.count().min(BITE).min(HOLDS - bug.pet.gut);
            if !who.is_creative(h)? {
                LivingRef::new(who.entity()).set_hand_item(h, event.hand, stack.clone().shrink(bite)).ok()?;
            }
            bug.pet.owner = bug.pet.owner.or(Some(who.uuid()));
            swallow(h, e, &mut bug, bite, now);
        }
        None if event.hand == Hand::Main && bug.pet.owner == Some(who.uuid()) => {
            bug.pet.stays = !bug.pet.stays;
            e.play_sound(h, "deepwild:entity.brood_pet.ambient", 1., if bug.pet.stays { 0.8 } else { 1.2 });
            if let Some(mob) = h.mob(e) {
                mob.stop(h);
            }
        }
        _ => return None,
    }
    bug.pet.save(h, e);
    *BUGS.lock().unwrap().get_mut(&e.id())? = bug;
    Some(InteractionResult::SuccessServer)
}

fn swallow(h: &mut dyn ServerHost, e: EntityRef, bug: &mut Bug, stones: u32, now: i64) {
    if bug.pet.gut == 0 {
        bug.trick = now + DIGESTS;
    }
    bug.pet.gut += stones;
    LivingRef::new(e).heal(h, 2.);
    if let Some(mob) = h.mob(e) {
        mob.stop(h);
    }
    crate::mobs::animate(h, e, "chew", now);
    (bug.act, bug.since) = (Act::Do(&CHEW), now);
}

/// The nearest stone that it could eat.
fn stone(s: &Scene<'_>, pos: Point, far: f64) -> Option<(ItemEntityRef, ItemStack, Point)> {
    let around = s.l.entities_in(s.h, pos.map(|n| n - far), pos.map(|n| n + far))?;
    let stones = around.into_iter().filter_map(|e| {
        let item = s.h.item_entity(e)?;
        let stack = item.stack(s.h).filter(|stack| FOOD.contains(&&*stack.item().id(s.h).to_string()))?;
        Some((item, stack, e.position(s.h)?))
    });
    stones.min_by(|a, b| distance(a.2, pos).total_cmp(&distance(b.2, pos)))
}

/// What it coughs up.
pub fn cough(s: &mut Scene<'_>, bug: &Bug) {
    let yaw = f64::from(bug.yaw).to_radians();
    let [x, y, z] = [bug.pos[0] - yaw.sin() * 0.6, bug.pos[1] + 0.3, bug.pos[2] + yaw.cos() * 0.6];
    for ore in s.l.roll_loot(s.h, LOOT, [x, y, z], None, None).ok().flatten().unwrap_or_default() {
        let _ = s.l.spawn_item(s.h, x, y, z, ore, 10);
    }
}

pub fn step(s: &mut Scene<'_>, bug: &mut Bug) {
    if bug.pet.gut > 0 && s.now >= bug.trick {
        bug.trick = s.now + DIGESTS;
        bug.pet.gut -= 1;
        bug.pet.save(s.h, s.e);
        if (s.dice >> 7) % 100 < FINDS {
            return s.start(bug, &SPIT);
        }
    }
    if bug.pet.gut + BITE <= HOLDS
        && let Some((item, stack, at)) = stone(s, bug.pos, SEEKS[usize::from(bug.pet.stays)])
    {
        if flat(bug.pos, at) > 1.6 {
            return s.walk(bug, at, 1.2);
        }
        let bite = stack.count().min(BITE);
        let left = match stack.shrink(bite) {
            Some(rest) => item.set_stack(s.h, rest).is_ok(),
            None => item.entity().discard(s.h),
        };
        if left {
            s.face(bug, at);
            swallow(s.h, s.e, bug, bite, s.now);
            bug.pet.save(s.h, s.e);
        }
        return;
    }
    if bug.pet.stays {
        s.mob.stop(s.h);
        return;
    }
    let owner = s.foes.iter().find(|foe| Some(foe.player.who.uuid()) == bug.pet.owner).map(|foe| foe.player.pos);
    match owner {
        Some(to) if distance(to, bug.pos) > 16. => catch_up(s, to),
        Some(to) if distance(to, bug.pos) > 4. => s.walk(bug, to, 1.3),
        _ => s.stroll(bug),
    }
}

/// Appears next to its owner, as a wolf does.
fn catch_up(s: &mut Scene<'_>, to: Point) {
    let [x, y, z] = to.map(|v| v.floor() as i32);
    let place = (0..8).map(|i| i + (s.dice >> 9 & 7) as i32).find_map(|i| {
        let way = f64::from(i) * std::f64::consts::FRAC_PI_4;
        let pos = [x + (way.cos() * 2.).round() as i32, y, z + (way.sin() * 2.).round() as i32];
        let below = [pos[0], y - 1, pos[2]];
        let floor = s.l.block_face_sturdy(s.h, below, BlockFace::Up, SupportType::Full) == Some(true);
        (floor && mobs::free(s.h, s.l, pos)).then_some(pos)
    });
    if let Some([x, y, z]) = place {
        s.e.teleport_to(s.h, [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5], None);
    }
}

#[test]
fn a_tame_larva_remembers_who_raised_it() {
    let pet = Pet { owner: Some(u128::MAX - 7), stays: true, gut: 12 };
    let back = Pet::load(&pet.tags());
    assert_eq!((back.owner, back.stays, back.gut), (pet.owner, true, 12));
    let new = Pet::load(&[HATCHING.to_owned()]);
    assert_eq!((new.owner, new.stays, new.gut), (None, false, 0));
}
