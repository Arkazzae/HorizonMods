//! The Jerboa sleeps by day and buries seeds at night. Where the sand is wet, one of them comes up. Whoever gives it seeds
//! gets something that it once dug up.
use super::*;

const SHY: f64 = 4.5;
/// Ticks for a hole, and how long it leaves wet sand alone.
const DIGS: i64 = 48;
const RESTS: i64 = 900;
/// How long it takes until it wants to swap seeds again.
const SATED: i64 = 2400;
/// It plants nothing where so many plants stand within this distance.
const GARDEN: usize = 6;
const NEAR: i32 = 3;
const FINDS: &str = "deepwild:gameplay/jerboa_digging";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Roam(i64),
    Sleep,
    /// `true` if it digs for whoever fed it.
    Dig(i64, bool),
}
#[derive(Clone, Copy, Default)]
pub struct Jerboa {
    act: Act,
    /// It plants again from then on, and it is hungry again.
    plants: i64,
    hungry: i64,
    /// It is wide awake until then.
    awake: i64,
}

impl Jerboa {
    fn hops(&mut self, h: &mut dyn ServerHost, b: &Body, from: Option<Point>) {
        b.shows(h, "");
        let far = if from.is_some() { 8. } else { 3. + f64::from(b.mix >> 20 & 3) };
        let to = b.stroll(h, from, far);
        b.mob.move_to(h, to, if from.is_some() { 1.35 } else { 0.85 });
        self.act = Act::Roam(b.now + if from.is_some() { 30 } else { 35 + i64::from(b.mix >> 22 & 63) });
    }
    fn digs(&mut self, h: &mut dyn ServerHost, b: &Body, gift: bool) {
        b.mob.stop(h);
        b.shows(h, "dig");
        self.act = Act::Dig(b.now + DIGS, gift);
    }
}
/// The ground under its feet, if it is of this kind.
fn soil(h: &dyn ServerHost, b: &Body, wanted: impl Fn(&str) -> bool) -> Option<Pos> {
    let [x, y, z] = block(b.pos);
    mobs::name(h, b.l, [x, y - 1, z]).filter(|name| wanted(name)).map(|_| [x, y, z])
}
/// Wet sand around with room for a plant.
fn damp(h: &dyn ServerHost, b: &Body) -> Option<Point> {
    around(b.pos, b.mix).find_map(|at| {
        let (at, soil) = ground(h, b.l, block(at), 6)?;
        (soil == "deepwild:wet_sand" && plants(h, b.l, at) < GARDEN).then(|| middle(at))
    })
}
/// How many of the plants of the oasis stand around a point.
fn plants(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) -> usize {
    let near = (-NEAR..=NEAR).flat_map(|a| (-NEAR..=NEAR).map(move |c| [x + a, y, z + c]));
    near.filter(|at| mobs::name(h, l, *at).is_some_and(|name| name.starts_with("deepwild:p"))).count()
}
/// A seed comes up: papyrus or a prickly pear, unless enough of them stand there.
fn sprout(h: &mut dyn ServerHost, b: &Body) -> Option<()> {
    let at = soil(h, b, |name| matches!(name, "deepwild:wet_sand" | "deepwild:sprouting_sand"))?;
    if plants(h, b.l, at) >= GARDEN || !free(h, b.l, at) {
        return None;
    }
    let plant = if b.mix >> 12 & 1 == 0 { "deepwild:papyrus" } else { "deepwild:prickly_pear[ripe=false]" };
    let state = h.block_state_id(plant)?;
    b.l.set_block(h, at, state, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS).ok()?;
    b.l.play_sound(h, "minecraft:item.crop.plant", middle(at), SoundSource::Blocks, 0.8, 1.1);
    Some(())
}

/// Seeds in the hand of a player.
pub fn fed(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != Jerboa::SETTLER.id {
        return None;
    }
    let seeds = event.stack.is_some_and(|stack| {
        let id = stack.item().id(h).to_string();
        id.starts_with("minecraft:") && id.ends_with("_seeds")
    });
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    if !seeds || who.is_spectator(h)? || !e.is_alive(h)? || distance(e.position(h)?, who.entity().position(h)?) > 6. {
        return None;
    }
    let now = e.level(h)?.game_time(h)?;
    if Jerboa::herd().lock().unwrap().get(&e.id())?.mind.hungry > now {
        return None;
    }
    if who.is_creative(h) == Some(false) {
        let living = LivingRef::new(who.entity());
        let left = living.hand_item(h, event.hand).and_then(|stack| stack.shrink(1));
        let _ = living.set_hand_item(h, event.hand, left);
    }
    h.mob(e)?.stop(h);
    animate(h, e, "dig", now);
    e.play_sound(h, "deepwild:entity.jerboa.squeak", 1., 1.1);
    let mut herd = Jerboa::herd().lock().unwrap();
    let mind = &mut herd.get_mut(&e.id())?.mind;
    (mind.act, mind.hungry, mind.awake) = (Act::Dig(now + DIGS, true), now + SATED, now + 600);
    Some(InteractionResult::Success)
}

impl Animal for Jerboa {
    const SETTLER: Settler =
        Settler { id: "deepwild:jerboa", biome: super::super::ID, size: [0.45, 0.6], apart: 40., most: 2, above: 12 };
    fn herd() -> &'static Herd<Self> {
        static HERD: Herd<Jerboa> = Mutex::new(BTreeMap::new());
        &HERD
    }
    fn busy(&self) -> bool {
        self.act == Act::Start
    }
    fn seat(h: &dyn ServerHost, l: LevelRef, floor @ [x, y, z]: Pos, _: i32) -> Option<Point> {
        is_sand(&mobs::name(h, l, [x, y - 1, z])?).then(|| middle(floor))
    }
    fn step(&mut self, h: &mut dyn ServerHost, b: &Body, players: &[Player]) -> Option<()> {
        let digs_for_somebody = matches!(self.act, Act::Dig(_, true));
        if self.act != Act::Start
            && !digs_for_somebody
            && let Some(from) = b.threat(players, if b.now < self.awake { 0. } else { SHY }).map(|p| p.pos).or(b.hit.then_some(b.pos))
        {
            if !matches!(self.act, Act::Roam(_)) {
                b.says(h, "jerboa.squeak", 0.8);
            }
            self.awake = if b.hit { b.now } else { self.awake };
            self.hops(h, b, Some(from));
            return Some(());
        }
        match self.act {
            Act::Start => {
                b.wakes(h, "ash", 4);
                self.plants = b.now + i64::from(b.mix >> 9 & 511);
                self.act = Act::Roam(b.now + 20);
            }
            Act::Roam(until) if b.now < until => {}
            Act::Sleep if !super::super::plants::is_night() => {}
            Act::Dig(until, _) if b.now < until => {
                if b.now % 10 < 5 {
                    b.says(h, "jerboa.dig", 0.6);
                }
            }
            Act::Dig(_, gift) => {
                if gift {
                    let loot = b.l.roll_loot(h, FINDS, b.pos, None, None).ok().flatten().unwrap_or_default();
                    let [x, y, z] = b.pos;
                    for stack in loot {
                        let _ = b.l.spawn_item(h, x, y + 0.3, z, stack, 5);
                    }
                    b.says(h, "jerboa.squeak", 0.8);
                } else {
                    sprout(h, b);
                }
                self.hops(h, b, None);
            }
            Act::Roam(_) if b.now >= self.awake && !super::super::plants::is_night() => {
                b.mob.stop(h);
                b.shows(h, "sleep");
                self.act = Act::Sleep;
            }
            Act::Roam(_) if b.now >= self.plants && soil(h, b, |name| name == "deepwild:wet_sand").is_some() => {
                self.plants = b.now + RESTS + i64::from(b.mix >> 9 & 1023);
                self.digs(h, b, false);
            }
            Act::Roam(_)
                if b.now >= self.plants
                    && let Some(to) = damp(h, b) =>
            {
                b.shows(h, "");
                b.mob.move_to(h, to, 0.95);
                self.act = Act::Roam(b.now + 60);
            }
            // Every now and then it only looks for old seeds.
            Act::Roam(_) if b.mix.is_multiple_of(7) && soil(h, b, is_sand).is_some() => self.digs(h, b, false),
            _ => self.hops(h, b, None),
        }
        Some(())
    }
    fn splash(&mut self, h: &mut dyn ServerHost, b: &Body) -> bool {
        b.mob.stop(h);
        b.shows(h, "");
        self.act = if self.act == Act::Start { self.act } else { Act::Roam(b.now + 20) };
        self.act != Act::Start
    }
}
