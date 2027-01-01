//! The Pot Hermit lives in a decorated pot, and is nothing but a pot while somebody is near. Whoever hits it gets pinched.
//! For a new pot it moves out of the old one and leaves it behind, with what it hid in there.
use super::herd::{Beast, Herd};
use crate::{
    Pos,
    achievements::earn,
    mob_models,
    mobs::{self, Home, Player, Point, Settler, animate, distance, free, name},
};
use mod_api::*;
use std::sync::OnceLock;

pub const ID: &str = "deepwild:pot_hermit";
pub const SETTLER: Settler = Settler { id: ID, home: Home::StormCaves, size: [0.9, 1.25], apart: 56., most: 1, above: 12 };
pub static HERD: Herd<Hermit> = Herd::new();
const POT: &str = "minecraft:decorated_pot";
/// The patterns of its pots. It always moves into the other one.
const PATTERNS: [&str; 2] = ["storm", "sun"];
/// The game time from which it takes another pot, and for how long it is happy with one.
const SETTLED: &str = "deepwild_settled_";
const HAPPY: i64 = 24_000;
/// Ticks of its clips. Going out of its pot takes as long as hiding in it.
const PEEKS: i64 = 100;
const STANDS: i64 = 14;
const DUCKS: i64 = 32;
const PINCHES: i64 = 12;
const SNAPS: i64 = 5;
/// How close somebody may come who walks, and who sneaks. It waits so long after they have gone.
const SHY: [f64; 2] = [6., 2.5];
const WAITS: i64 = 120;
/// How long it is cross with whoever hit it, how far its claws reach and what they do.
const CROSS: i64 = 160;
const REACH: f64 = 1.7;
const HURTS: f32 = 3.;
/// What the pot lets through.
const SHELL: f32 = 0.25;
/// It trusts whoever brings a pot, and comes that close. After it has moved it isn't shy for a while.
const TRUSTS: f64 = 9.;
const KEEPS: f64 = 2.4;
const PROUD: i64 = 200;

static DUST: OnceLock<ParticleKey> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = DUST.set(r.particle_key("minecraft:block"));
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Hide(i64),
    Peek(i64),
    Stand(i64),
    Roam(i64),
    Duck(i64),
    /// After whoever hit it, until this tick.
    Chase(u32, i64),
    /// The claws snap shut at the first of these ticks.
    Pinch(u32, [i64; 2], i64),
    /// Moves into the pot that stands there.
    Move(Pos, i64),
}
#[derive(Clone, Copy, Default)]
pub struct Hermit {
    act: Act,
    health: f32,
    /// Whom it goes after once it stands, and until when.
    foe: Option<(u32, i64)>,
    proud: i64,
}

fn has_pot(h: &dyn ServerHost, who: EntityRef) -> bool {
    let living = LivingRef::new(who);
    [Hand::Main, Hand::Off].into_iter().any(|hand| living.hand_item(h, hand).is_some_and(|stack| stack.item().id(h) == POT))
}
fn cell(pos: Point) -> Pos {
    [pos[0].floor() as i32, (pos[1] + 0.01).floor() as i32, pos[2].floor() as i32]
}
fn middle([x, y, z]: Pos) -> Point {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}
/// The pattern on its pot. A new one has a storm on it, or sometimes the sun.
fn pattern(h: &mut dyn ServerHost, e: EntityRef) -> usize {
    let mut now = usize::from(e.uuid(h).unwrap_or_default() % 3 == 0);
    let _ = mob_models::look(h, e, |look| {
        let worn = look.wears.as_ref().and_then(|wears| PATTERNS.iter().position(|name| wears.iter().any(|on| on == name)));
        now = worn.unwrap_or(now);
        look.wears = Some(vec![PATTERNS[now].into()]);
    });
    now
}
/// Puts a pot of the game there. It has the pattern in front and at the back, and plain bricks at its sides.
fn put(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: Pos, pattern: usize, along_x: bool) -> Option<()> {
    let (dimension, sherd) = (l.dimension().id(h)?.to_string(), format!("\"deepwild:{}_pottery_sherd\"", PATTERNS[pattern]));
    let facing = if along_x { "east" } else { "north" };
    let brick = "\"minecraft:brick\"";
    h.commands().run_command(&format!(
        "execute in {dimension} run setblock {x} {y} {z} {POT}[facing={facing}]{{sherds:{{back:{sherd},left:{brick},right:{brick},front:{sherd}}}}}"
    ));
    (name(h, l, [x, y, z])?.as_str() == POT).then_some(())
}
fn puff(h: &mut dyn ServerHost, l: LevelRef, at: Point, count: i32) {
    if let (Some(dust), Some(pot)) = (DUST.get(), h.block_state_id(POT)) {
        l.send_particles(h, &ParticleOptions::simple(*dust), Some(pot), [at[0], at[1] + 0.9, at[2]], [0.3, 0.35, 0.3], 0.05, count);
    }
}
/// Whether it looks along x, as a quarter turn of its pot.
fn lies_along_x(yaw: f32) -> bool {
    (yaw / 90.).round() as i32 % 2 != 0
}

impl Hermit {
    fn hides(&self) -> bool {
        matches!(self.act, Act::Hide(_) | Act::Peek(_) | Act::Duck(_) | Act::Move(..))
    }
    fn duck(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
        if let Some(mob) = h.mob(e) {
            mob.stop(h);
        }
        animate(h, e, "duck", now);
        e.play_sound(h, "deepwild:entity.pot_hermit.hide", 1., 1.);
        Act::Duck(now + DUCKS)
    }
    fn stand(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
        animate(h, e, "stand", now);
        e.play_sound(h, "deepwild:entity.pot_hermit.stand", 1., 1.);
        Act::Stand(now + STANDS)
    }
    /// Leaves the old pot where it was, and what it hid in it jumps out.
    fn relocate(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, pos: Point, to: Pos, now: i64) -> Option<Act> {
        let (old, here) = (pattern(h, e), cell(pos));
        let along_x = lies_along_x(e.rotation(h)?[0]);
        // Somebody took the new pot away.
        if name(h, l, to)?.as_str() != POT {
            return None;
        }
        let air = h.block_state_id("minecraft:air")?;
        l.set_block(h, to, air, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS).ok()?;
        e.teleport_to(h, middle(to), None);
        let _ = mob_models::look(h, e, |look| look.wears = Some(vec![PATTERNS[1 - old].into()]));
        if free(h, l, here) {
            put(h, l, here, old, along_x);
        }
        let [x, y, z] = middle(here);
        for stack in l.roll_loot(h, "deepwild:gameplay/hermit_stash", [x, y, z], None, None).ok().flatten().unwrap_or_default() {
            let _ = l.spawn_item(h, x, y + 1.3, z, stack, 15);
        }
        puff(h, l, [x, y, z], 24);
        l.play_sound(h, "deepwild:entity.pot_hermit.move", [x, y + 1., z], SoundSource::Neutral, 1., 1.);
        self.proud = now + PROUD;
        Some(Self::stand(h, e, now))
    }
}

impl Beast for Hermit {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        matches!(self.act, Act::Start | Act::Pinch(..) | Act::Move(..))
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        let mob = h.mob(e)?;
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        let mix = mobs::mix(e, now);
        if hit {
            let foes = players.iter().filter(|p| p.prey && distance(p.pos, pos) < 8.);
            self.foe = foes.min_by(|a, b| distance(a.pos, pos).total_cmp(&distance(b.pos, pos))).map(|p| (p.entity.id(), now + CROSS));
            self.proud = 0;
        }
        let guest = players.iter().filter(|p| distance(p.pos, pos) < TRUSTS && has_pot(h, p.entity)).min_by(|a, b| distance(a.pos, pos).total_cmp(&distance(b.pos, pos)));
        let scared = now >= self.proud && guest.is_none() && players.iter().any(|p| distance(p.pos, pos) < SHY[usize::from(p.quiet)]);
        self.act = match self.act {
            Act::Start => {
                mob.set_no_ai(h, true);
                mob.set_navigation_ticks(h, true);
                pattern(h, e);
                animate(h, e, "hide", now);
                Act::Hide(now + 40)
            }
            Act::Move(to, until) => {
                if now < until {
                    self.act
                } else {
                    self.relocate(h, e, l, pos, to, now).unwrap_or_else(|| {
                        rest(h, e, 0);
                        Act::Hide(now + WAITS)
                    })
                }
            }
            _ if hit && self.foe.is_some() && self.hides() => Self::stand(h, e, now),
            Act::Stand(until) if now < until => self.act,
            Act::Stand(_) => {
                animate(h, e, "", now);
                self.foe.take().map_or(Act::Roam(now + 30), |(foe, until)| Act::Chase(foe, until))
            }
            Act::Duck(until) if now < until => self.act,
            Act::Duck(_) => {
                animate(h, e, "hide", now);
                Act::Hide(now + WAITS)
            }
            Act::Hide(until) => {
                if guest.is_some() {
                    Self::stand(h, e, now)
                } else if scared {
                    Act::Hide(now + WAITS + i64::from(mix >> 8 & 63))
                } else if now < until {
                    self.act
                } else {
                    animate(h, e, "peek", now);
                    e.play_sound(h, "deepwild:entity.pot_hermit.peek", 0.7, 1.);
                    Act::Peek(now + PEEKS)
                }
            }
            Act::Peek(until) => {
                if scared {
                    animate(h, e, "hide", now);
                    e.play_sound(h, "deepwild:entity.pot_hermit.hide", 1., 1.);
                    Act::Hide(now + WAITS)
                } else if guest.is_some() || now >= until {
                    Self::stand(h, e, now)
                } else {
                    self.act
                }
            }
            Act::Pinch(foe, [snap, over], until) => {
                if now == snap
                    && let Some(p) = players.iter().find(|p| p.entity.id() == foe && p.prey && distance(p.pos, pos) < REACH + 0.5)
                {
                    e.play_sound(h, "deepwild:entity.pot_hermit.pinch", 1., 1.);
                    p.entity.hurt(h, "minecraft:mob_attack", HURTS, Some(e), Some(e));
                }
                if now < over { self.act } else { Act::Chase(foe, until) }
            }
            Act::Roam(_) | Act::Chase(..) if self.foe.is_some() => {
                let (foe, until) = self.foe.take()?;
                Act::Chase(foe, until)
            }
            Act::Chase(foe, until) => match players.iter().find(|p| p.entity.id() == foe && p.prey) {
                Some(p) if now < until && distance(p.pos, pos) < 14. => {
                    if distance(p.pos, pos) < REACH {
                        mob.stop(h);
                        mobs::face(h, e, pos, p.pos);
                        // The same clip twice has to start anew.
                        let _ = mob_models::look(h, e, |look| (look.clip, look.since) = ("pinch".into(), now));
                        Act::Pinch(foe, [now + SNAPS, now + PINCHES + 6], until)
                    } else {
                        animate(h, e, "", now);
                        mob.move_to(h, p.pos, 1.5);
                        self.act
                    }
                }
                _ => Self::duck(h, e, now),
            },
            Act::Roam(until) => {
                animate(h, e, "", now);
                if let Some(guest) = guest {
                    if distance(guest.pos, pos) > KEEPS {
                        mob.move_to(h, guest.pos, 1.);
                    } else {
                        mob.stop(h);
                        mobs::face(h, e, pos, guest.pos);
                    }
                    Act::Roam(now + 30)
                } else if scared {
                    Self::duck(h, e, now)
                } else if now < until {
                    self.act
                } else if mix % 7 == 0 {
                    Self::duck(h, e, now)
                } else {
                    let way = f64::from(mix >> 8 & 1023) / 1024. * std::f64::consts::TAU;
                    let far = 2. + f64::from(mix >> 18 & 3);
                    mob.move_to(h, [pos[0] + way.cos() * far, pos[1], pos[2] + way.sin() * far], 0.8);
                    Act::Roam(now + 80 + i64::from(mix >> 20 & 63))
                }
            }
        };
        Some(())
    }
}

/// Until when it is happy with its pot.
fn settled(h: &dyn ServerHost, e: EntityRef) -> i64 {
    let tags = e.tags(h).unwrap_or_default();
    tags.iter().filter_map(|tag| tag.strip_prefix(SETTLED)?.parse().ok()).max().unwrap_or(0)
}
fn rest(h: &mut dyn ServerHost, e: EntityRef, until: i64) {
    for tag in e.tags(h).unwrap_or_default().iter().filter(|tag| tag.starts_with(SETTLED)) {
        e.remove_tag(h, tag);
    }
    if until > 0 {
        e.add_tag(h, &format!("{SETTLED}{until}"));
    }
}

/// A new pot: it stands beside the old one, and the hermit moves over.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != ID {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    let pos = e.position(h)?;
    let from = who.entity().position(h)?;
    if who.is_spectator(h)? || !e.is_alive(h)? || distance(pos, from) > 6. {
        return None;
    }
    match event.stack?.item().id(h).to_string().as_str() {
        // A bone tames the wolf that it is to the game.
        "minecraft:bone" => return Some(InteractionResult::Fail),
        POT => {}
        _ => return None,
    }
    let l = e.level(h)?;
    let now = l.game_time(h)?;
    let act = HERD.with(e.id(), |own| own.act)?;
    let calm = matches!(act, Act::Hide(_) | Act::Peek(_) | Act::Stand(_) | Act::Roam(_));
    let here = cell(pos);
    // On either side of it as the player sees it, or else before or behind it.
    let sideways = (pos[0] - from[0]).abs() < (pos[2] - from[2]).abs();
    let sides = if sideways { [[1, 0], [-1, 0], [0, 1], [0, -1]] } else { [[0, 1], [0, -1], [1, 0], [-1, 0]] };
    let mut beside = sides.into_iter().map(|[x, z]| [here[0] + x, here[1], here[2] + z]);
    let to = beside.find(|at| free(h, l, *at) && free(h, l, [at[0], at[1] + 1, at[2]]) && !free(h, l, [at[0], at[1] - 1, at[2]]));
    let (true, true, Some(to)) = (calm, now >= settled(h, e), to) else {
        e.play_sound(h, "deepwild:entity.pot_hermit.refuse", 1., 1.);
        return Some(InteractionResult::Fail);
    };
    let other = 1 - pattern(h, e);
    put(h, l, to, other, !sideways)?;
    if !who.is_creative(h)? {
        let living = LivingRef::new(who.entity());
        let left = living.hand_item(h, event.hand)?.shrink(1);
        let _ = living.set_hand_item(h, event.hand, left);
    }
    let mob = h.mob(e)?;
    mob.stop(h);
    mob.set_persistence_required(h);
    // Its pot stands like a block from now on.
    let yaw = if sideways { if from[2] > pos[2] { 0. } else { 180. } } else if from[0] > pos[0] { -90. } else { 90. };
    e.teleport_to(h, middle(here), Some([yaw, 0.]));
    let _ = e.set_body_yaw(h, yaw);
    if !matches!(act, Act::Hide(_)) {
        animate(h, e, "duck", now);
    }
    l.play_sound(h, "minecraft:block.decorated_pot.place", middle(to), SoundSource::Blocks, 1., 1.);
    rest(h, e, now + HAPPY);
    HERD.with(e.id(), |own| own.act = Act::Move(to, now + DUCKS + 8));
    earn(h, who, "deepwild:hermit");
    Some(InteractionResult::SuccessServer)
}

pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    if e.kind == ID && HERD.with(e.entity as u32, |own| own.hides()) == Some(true) {
        e.container.set_new_damage(e.container.new_damage() * SHELL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_last_as_long_as_the_hermit_waits() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        let ticks = |name| (model.clips[model.clip(name).unwrap()].seconds * 20.).round() as i64;
        assert_eq!(["peek", "stand", "duck", "pinch"].map(ticks), [PEEKS, STANDS, DUCKS, PINCHES]);
        assert!(SNAPS < PINCHES);
    }

    #[test]
    fn a_pot_stands_the_way_the_hermit_looks() {
        assert_eq!([0., 180., -90., 90., 270., 44., -50.].map(lies_along_x), [false, false, true, true, true, false, true]);
    }
}
