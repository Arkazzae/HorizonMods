//! The Shardling: a lump of the foreign rock that woke up. It pulls Loftite out of the rock without breaking it. Whoever
//! gives it some Loftite may win it over, and then it carries things in the circle of splinters around it.
use super::{Beast, Wings, air, somewhere};
use crate::{
    Pos,
    achievements::earn,
    gravity::ways::{SIX, V, add, long, step, sub},
    mobs::{self, Player, animate},
};
use mod_api::*;
use std::sync::OnceLock;

pub const ID: &str = "deepwild:shardling";
const WALKS: f64 = 0.08;
const FOLLOWS: f64 = 0.34;
/// How far it feels ore, and how near somebody has to be before a wild one bothers.
const FEELS: i32 = 5;
const WATCHED: f64 = 20.;
/// Ticks that it pulls, and until it does so again: wild and tame.
const DIGS: i64 = 60;
const RESTS: [i64; 2] = [2400, 300];
/// One in so many gifts wins it over.
const WINS: u32 = 3;
/// From here on a tame one comes along, and here it is simply there.
const NEAR: f64 = 4.;
const LOST: f64 = 26.;
const ORE: &str = "deepwild:loftite_ore";
const LOFTITE: &str = "deepwild:loftite";
/// Tag of a tame one, with whoever it belongs to.
const OWNED: &str = "deepwild.owner.";

/// What it carries, for everybody who sees it: the game only tells what players hold.
static CARRIED: AttachmentType<Compound> = AttachmentType {
    namespace: crate::ID,
    name: "carried",
    default: Compound::new,
    codec: Some(AttachmentCodec { encode: |all| Ok(all.clone()), decode: |all| Ok(all.clone()) }),
    copy_on_death: false,
    sync: true,
};
const HANDS: [(&str, Hand); 2] = [("main", Hand::Main), ("off", Hand::Off)];

/// What everybody sees when a gift didn't win it over, and when it did.
static SIGNS: OnceLock<[ParticleKey; 2]> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = SIGNS.set(["minecraft:smoke", "minecraft:heart"].map(|id| r.particle_key(id)));
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Rest(i64),
    Go(V, i64),
    /// On its way to ore.
    Seek(Pos, V, i64),
    Dig(Pos, i64),
}
#[derive(Clone, Default)]
pub struct Shardling {
    act: Act,
    /// It doesn't feel ore until then.
    full: i64,
    wings: Wings,
}

fn owner(h: &dyn Host, e: EntityRef) -> Option<u128> {
    let tags = e.tags(h)?;
    tags.iter().find_map(|tag| u128::from_str_radix(tag.strip_prefix(OWNED)?, 16).ok())
}

fn carries(h: &dyn Host, e: EntityRef, hand: Hand) -> Option<ItemStack> {
    LivingRef::new(e).hand_item(h, hand).filter(|stack| stack.count() > 0)
}
/// Tells everybody what it carries now.
fn show(h: &mut dyn ServerHost, e: EntityRef) -> Option<()> {
    let stacks = HANDS.into_iter().filter_map(|(name, hand)| Some((name.into(), Tag::Compound(carries(h, e, hand)?.to_nbt(h)?))));
    let all: Compound = stacks.collect();
    let holder = Holder::Entity(e.id());
    if CARRIED.get_existing(h, holder).ok()?.unwrap_or_default() != all {
        CARRIED.set(h, holder, all).ok()?;
    }
    Some(())
}

/// Ore with a free side, and the place in front of it.
fn feel(h: &dyn ServerHost, l: LevelRef, at: V) -> Option<(Pos, V)> {
    let ore = h.block_key(ORE)?;
    let middle = at.map(|n| n.floor() as i32);
    let span = || -FEELS..=FEELS;
    let all = span().flat_map(|a| span().flat_map(move |b| span().map(move |c| step(middle, [a, b, c]))));
    let found = all.filter(|pos| l.block_state(h, *pos).is_some_and(|state| state.block() == ore));
    let free = found.filter_map(|pos| {
        let side = SIX.into_iter().map(|side| step(pos, side)).find(|side| mobs::free(h, l, *side))?;
        let front = side.map(|n| f64::from(n) + 0.5);
        air(h, l, at, sub(front, at)).map(|front| (pos, front))
    });
    free.min_by(|a, b| long(sub(a.1, at)).total_cmp(&long(sub(b.1, at))))
}

impl Beast for Shardling {
    const ID: &'static str = ID;
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let at = e.position(h)?;
        let middle = add(at, [0., 0.45, 0.], 1.);
        let dice = mobs::mix(e, now);
        if self.act == Act::Start {
            super::settle_in(h, e);
            animate(h, e, "idle", now);
            self.act = Act::Rest(now + 20);
            self.full = now + 60;
        }
        if now % 20 == 0 {
            show(h, e);
        }
        let owned = owner(h, e);
        let master = owned.and_then(|owned| players.iter().find(|player| player.who.uuid() == owned));
        if let Some(master) = master {
            let far = long(sub(master.pos, at));
            if far > LOST {
                e.teleport_to(h, add(master.pos, [0., 0.5, 0.], 1.), None);
                self.act = Act::Rest(now + 10);
            } else if far > NEAR && !matches!(self.act, Act::Dig(..) | Act::Seek(..)) {
                self.wings.fly(h, e, at, add(master.pos, [0., 0.6, 0.], 1.), FOLLOWS, 0.15);
                over(h, e, &mut self.wings);
                animate(h, e, "walk", now);
                self.act = Act::Rest(now + 10);
                return Some(());
            }
        }
        match self.act {
            Act::Start => {}
            Act::Dig(ore, until) => {
                self.wings.rest(h, e);
                if now % 15 == 0 {
                    e.play_sound(h, "deepwild:entity.shardling.dig", 0.5, 1.);
                }
                if now >= until {
                    if mobs::name(h, l, ore).as_deref() == Some(ORE)
                        && let Some(rock) = h.block_state_id("deepwild:noctite")
                        && let Some(stack) = mobs::stack(h, LOFTITE, 1 + dice % 2)
                    {
                        let _ = l.set_block(h, ore, rock, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS);
                        // A tame one brings it along, or it would be gone in the air.
                        let [x, y, z] = master.map_or(middle, |master| master.pos);
                        let _ = l.spawn_item(h, x, y, z, stack, 0);
                        e.play_sound(h, "deepwild:entity.shardling.give", 0.8, 1.);
                    }
                    self.full = now + RESTS[usize::from(owned.is_some())];
                    self.act = Act::Rest(now + 30);
                    animate(h, e, "idle", now);
                }
            }
            Act::Seek(ore, front, until) => {
                let far = self.wings.fly(h, e, middle, front, WALKS * 1.5, 0.12);
                if far < 0.5 {
                    mobs::face(h, e, at, ore.map(|n| f64::from(n) + 0.5));
                    animate(h, e, "dig", now);
                    self.act = Act::Dig(ore, now + DIGS);
                } else if now >= until {
                    self.full = now + 200;
                    self.act = Act::Rest(now);
                }
            }
            Act::Go(to, until) if now < until => {
                if self.wings.fly(h, e, at, to, WALKS, 0.1) < 0.5 {
                    animate(h, e, "idle", now);
                    self.act = Act::Rest(now + 40 + i64::from(dice >> 25));
                }
                over(h, e, &mut self.wings);
            }
            Act::Rest(until) if now < until => {
                self.wings.rest(h, e);
            }
            _ => {
                let watched = owned.is_some() || players.iter().any(|player| long(sub(player.pos, at)) < WATCHED);
                if now >= self.full
                    && watched
                    && let Some((ore, front)) = feel(h, l, middle)
                {
                    animate(h, e, "walk", now);
                    self.act = Act::Seek(ore, front, now + 200);
                    return Some(());
                }
                if now >= self.full {
                    self.full = now + 100;
                }
                self.act = Act::Rest(now + 10);
                // It keeps to the ground, or to what is left of it.
                if let Some(to) = somewhere(h, l, middle, dice, 6., 1.8) {
                    let down = (0..8).find(|n| !mobs::free(h, l, [to[0], to[1] - f64::from(*n), to[2]].map(|n| n.floor() as i32)));
                    if let Some(down) = down {
                        let floor = (to[1] - f64::from(down)).floor() + 1.2;
                        animate(h, e, "walk", now);
                        self.act = Act::Go([to[0], floor, to[2]], now + 160);
                    }
                }
                if dice >> 27 == 0 {
                    e.play_sound(h, "deepwild:entity.shardling.ambient", 0.5, 1.);
                }
            }
        }
        Some(())
    }
}
/// Lifts it over what is in its way.
fn over(h: &mut dyn ServerHost, e: EntityRef, wings: &mut Wings) {
    if e.horizontal_collision(h) == Some(true) {
        let [x, _, z] = wings.0;
        wings.beat(h, e, [x, 0.16, z], 1.);
    }
}

/// A gift of Loftite may win it over. A tame one takes what its owner holds and gives it back to an empty hand.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.hand != Hand::Main {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    let (at, from) = (e.position(h)?, who.entity().position(h)?);
    if who.is_spectator(h)? || !e.is_alive(h)? || long(sub(at, from)) > 6. {
        return None;
    }
    let now = e.level(h)?.game_time(h)?;
    let (body, mine) = (LivingRef::new(e), LivingRef::new(who.entity()));
    let held = mine.hand_item(h, Hand::Main).filter(|stack| stack.count() > 0);
    match owner(h, e) {
        None => {
            let stack = held.filter(|stack| stack.item().id(h) == LOFTITE)?;
            if !who.is_creative(h)? {
                mine.set_hand_item(h, Hand::Main, stack.shrink(1)).ok()?;
            }
            let won = mobs::mix(e, now) % WINS == 0;
            e.play_sound(h, "deepwild:entity.shardling.take", 1., 1.);
            if won {
                e.add_tag(h, &format!("{OWNED}{:032x}", who.uuid()));
                h.mob(e)?.set_persistence_required(h);
                earn(h, who, "deepwild:pet_rock");
            }
            if let (Some(signs), Some(level)) = (SIGNS.get(), e.level(h)) {
                let sign = ParticleOptions::simple(signs[usize::from(won)]);
                level.send_particles(h, &sign, None, add(at, [0., 0.9, 0.], 1.), [0.3; 3], 0.02, 7);
            }
        }
        Some(owned) if owned == who.uuid() => {
            let hands = HANDS.map(|(_, hand)| hand);
            if let Some(stack) = held {
                let free = hands.into_iter().find(|hand| carries(h, e, *hand).is_none())?;
                body.set_hand_item(h, free, Some(stack)).ok()?;
                mine.set_hand_item(h, Hand::Main, None).ok()?;
                e.play_sound(h, "deepwild:entity.shardling.take", 1., 1.);
            } else {
                let last = hands.into_iter().rev().find(|hand| carries(h, e, *hand).is_some())?;
                let stack = body.hand_item(h, last)?;
                body.set_hand_item(h, last, None).ok()?;
                mine.set_hand_item(h, Hand::Main, Some(stack)).ok()?;
                e.play_sound(h, "deepwild:entity.shardling.give", 1., 1.);
            }
        }
        Some(_) => return None,
    }
    show(h, e);
    Some(InteractionResult::Consume)
}

/// Draws what it carries in the circle around it. Belongs to `render_living_post`.
pub fn carried(h: &dyn ClientHost, e: &mut RenderLivingPostEvent<'_>) {
    if e.entity.kind != ID {
        return;
    }
    let Ok(rows) = h.query(&CARRIED) else { return };
    let mine = |holder: &AttachmentHolder| matches!(holder, AttachmentHolder::Entity(body) if body.id() == e.entity.id);
    let Some(all) = rows.iter().flatten().find(|row| mine(&row.holder)).map(|row| row.value.clone()) else { return };
    for ((name, _), side) in HANDS.into_iter().zip([0., 180.]) {
        let Some(Tag::Compound(stack)) = all.get(&name.into()) else { continue };
        let Some(stack) = ItemStack::from_nbt(h, stack) else { continue };
        let turn = e.entity.age * 2. + side;
        let (sin, cos) = turn.to_radians().sin_cos();
        e.draw.push();
        e.draw.translate([cos * 0.72, 0.5 + 0.06 * (e.entity.age * 0.1 + side).sin(), sin * 0.72]);
        e.draw.rotate_about([0., 1., 0.], -turn, [0.; 3]);
        e.draw.scale([0.8; 3]);
        e.draw.item(&stack, ItemDisplayContext::Ground, None, e.entity.id as i32);
        e.draw.pop();
    }
}
