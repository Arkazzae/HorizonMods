//! The Ring Keeper: splinters of foreign rock that gravity holds together, on eight legs. It walks on floors, walls and
//! ceilings, leaps at whoever comes too close to the Ring, and falls apart when it has taken enough, but not for long.
use super::Beast;
use crate::{
    Pos,
    gravity::ways::{self, Cell, Node, V, add, cross, eased, long, mix, sub, trail, unit},
    mob_models,
    mobs::{self, Player, animate},
};
use mod_api::*;
use std::collections::HashMap;

pub const ID: &str = "deepwild:ring_keeper";
/// How high its body hangs over the rock, and the middle of its box over the feet of the box.
pub const HIGH: f64 = 0.84;
pub const MIDDLE: f64 = 0.75;
/// Nodes a second while it strolls and while it hunts.
const STROLLS: f64 = 2.2;
const HUNTS: f64 = 5.4;
/// How near somebody may come, how far it follows, and for how long it remembers them.
const SEES: f64 = 15.;
const FOLLOWS: f64 = 34.;
const REMEMBERS: i64 = 240;
/// A leap: between these distances, for so many ticks, and so often at most.
const LEAPS: [f64; 2] = [3.5, 10.];
const FLIES: i64 = 11;
const RESTS: i64 = 90;
/// A blow: how far it reaches, how hard it is, when it lands and when the next one may come.
const ARMS: f64 = 2.9;
const BLOW: f32 = 7.;
const LANDS: i64 = 4;
const AGAIN: i64 = 36;
/// Ticks after a leap before it can strike.
const STEADIES: i64 = 10;
/// Ticks in pieces, and until they have found each other.
const LIES: i64 = 70;
const MENDS: i64 = 30;
/// Nodes that one search looks at.
const EFFORT: usize = 1400;

/// Which way is up for a keeper. Everybody who sees it needs to know.
static UP: AttachmentType<[i8; 3]> = AttachmentType {
    namespace: crate::ID,
    name: "keeper_up",
    default: || [0, 8, 0],
    codec: Some(AttachmentCodec {
        encode: |up| Ok(Compound::from([("up".into(), Tag::List(up.iter().map(|n| Tag::Byte(*n)).collect()))])),
        decode: |data| match data.get(&"up".into()) {
            Some(Tag::List(up)) if let [Tag::Byte(x), Tag::Byte(y), Tag::Byte(z)] = up[..] => Ok([x, y, z]),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: true,
};
/// Which way is up for the keepers around.
pub fn ups(h: &dyn ClientHost) -> HashMap<u32, V> {
    let Ok(rows) = h.query(&UP) else { return HashMap::new() };
    let ups = rows.iter().flatten().filter_map(|row| match row.holder {
        AttachmentHolder::Entity(body) => Some((body.id(), unit(row.value.map(f64::from)))),
        _ => None,
    });
    ups.collect()
}

/// What a block is to its feet.
pub fn cell(h: &dyn Host, state: BlockState) -> Cell {
    let boxes = match h.block_states().collision(state) {
        Some(StateCollision::Fixed(boxes)) => boxes,
        Some(StateCollision::Contextual(_)) => return Cell::Shut,
        _ => return Cell::Rock,
    };
    if boxes.is_empty() { Cell::Free } else { Cell::Rock }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    /// Strolls, or stands until this tick.
    Roam(i64),
    Hunt,
    /// In the air since this tick, to this node.
    Leap(i64, V, Node),
    Strike(i64),
    Broken(i64),
    Mend(i64),
}
#[derive(Clone, Default)]
pub struct Keeper {
    act: Act,
    /// The way it walks and how much of it lies behind it.
    way: Vec<Node>,
    along: f64,
    speed: f64,
    at: V,
    up: V,
    health: f32,
    /// Whom it hunts, whom everybody sees it hunt, and since when it hasn't seen them.
    prey: Option<u32>,
    shown: Option<u32>,
    lost: i64,
    leapt: i64,
    struck: i64,
    searched: i64,
    /// It has already fallen apart once.
    mended: bool,
    sent: [i8; 3],
}

pub fn rock(h: &dyn ServerHost, l: LevelRef) -> impl FnMut(Pos) -> Cell {
    move |at| l.block_state(h, at).map_or(Cell::Shut, |state| cell(h, state))
}

impl Keeper {
    /// Somebody broke something it guards.
    pub fn disturb(&mut self, at: V, by: u32, now: i64) {
        if long(sub(self.at, at)) < FOLLOWS {
            (self.prey, self.lost) = (Some(by), now);
        }
    }
    fn still(&self) -> bool {
        self.along >= self.way.len().saturating_sub(1) as f64
    }
    /// Takes a new way without a jerk: the last nodes stay, since the trail is smoothed over them.
    fn go(&mut self, h: &dyn ServerHost, l: LevelRef, to: V, near: f64) {
        if self.way.is_empty() {
            return;
        }
        let now = self.along as usize;
        let next = (now + 1).min(self.way.len() - 1);
        let first = now.saturating_sub(2);
        let more = ways::find(&mut rock(h, l), self.way[next], to, near, EFFORT);
        let mut way = self.way[first..next].to_vec();
        way.extend(more);
        self.along -= first as f64;
        self.way = way;
    }
    /// Somebody may have taken the rock away from under it.
    fn hold_on(&mut self, h: &dyn ServerHost, l: LevelRef) {
        let mut look = rock(h, l);
        let node = self.way.get((self.along + 0.5) as usize);
        if node.is_some_and(|node| !ways::fits(&mut look, *node))
            && let Some(node) = ways::nearest(&mut look, self.at, 5)
        {
            (self.way, self.along) = (vec![node], 0.);
        }
    }
    fn walk(&mut self, pace: f64) {
        let pace = if self.still() { 0. } else { pace };
        self.speed += (pace - self.speed) * 0.3;
        self.along = (self.along + self.speed / 20.).min(self.way.len().saturating_sub(1) as f64);
        if !self.way.is_empty() {
            let (at, up) = trail(&self.way, self.along);
            self.at = mix(self.at, at, 0.6);
            self.up = unit(mix(self.up, up, 0.6));
        }
    }
    /// Whoever it may hunt: the closest one in sight, or the one it already knows.
    fn notice<'a>(&mut self, h: &dyn ServerHost, e: EntityRef, now: i64, players: &'a [Player]) -> Option<&'a Player> {
        let far = |player: &Player| mobs::distance(player.pos, self.at);
        let sees = |player: &&Player| player.prey && LivingRef::new(e).has_line_of_sight(h, player.entity) == Some(true);
        let known = players.iter().find(|player| player.prey && Some(player.entity.id()) == self.prey && far(player) < FOLLOWS);
        if let Some(known) = known {
            if sees(&known) {
                self.lost = now;
            }
            return (now - self.lost < REMEMBERS).then_some(known);
        }
        let range = |player: &Player| if player.quiet { SEES / 2. } else { SEES };
        let near = players.iter().filter(|player| far(player) < range(player)).filter(sees);
        near.min_by(|a, b| far(a).total_cmp(&far(b)))
    }
    /// A free line through the air to a place next to somebody.
    fn landing(&self, h: &dyn ServerHost, l: LevelRef, to: V) -> Option<Node> {
        let mut look = rock(h, l);
        let node = ways::nearest(&mut look, to, 2)?;
        let [from, to] = [add(self.at, self.up, HIGH), add(ways::ground(node), ways::up(node), HIGH)];
        let free = (0..=16).all(|i| look(mix(from, to, f64::from(i) / 16.).map(|n| n.floor() as i32)) == Cell::Free);
        free.then_some(node)
    }
}

impl Beast for Keeper {
    const ID: &'static str = ID;
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        let dice = mobs::mix(e, now);
        if self.act == Act::Start {
            super::settle_in(h, e);
            if now % 10 != 0 {
                return None;
            }
            let middle = add(e.position(h)?, [0., MIDDLE, 0.], 1.);
            let node = ways::nearest(&mut rock(h, l), middle, 4)?;
            (self.way, self.along) = (vec![node], 0.);
            (self.at, self.up) = (ways::ground(node), ways::up(node));
            self.mended = health < LivingRef::new(e).max_health(h)? / 2.;
            animate(h, e, "idle", now);
            self.act = Act::Roam(now + 20);
        }
        if !self.mended && health < LivingRef::new(e).max_health(h)? / 2. && !matches!(self.act, Act::Leap(..)) {
            self.mended = true;
            self.act = Act::Broken(now + LIES);
            self.speed = 0.;
            animate(h, e, "broken", now);
            e.play_sound(h, "deepwild:entity.ring_keeper.death", 1., 1.3);
        }
        let prey = self.notice(h, e, now, players);
        if now % 10 == 0 && matches!(self.act, Act::Roam(_) | Act::Hunt) {
            self.hold_on(h, l);
        }
        match self.act {
            Act::Start => {}
            Act::Broken(until) if now >= until => {
                animate(h, e, "mend", now);
                e.play_sound(h, "deepwild:entity.ring_keeper.mend", 1., 1.);
                self.act = Act::Mend(now + MENDS);
            }
            Act::Mend(until) if now >= until => {
                animate(h, e, "idle", now);
                self.act = Act::Roam(now);
            }
            Act::Broken(_) | Act::Mend(_) => {}
            Act::Leap(since, from, node) => {
                let t = ((now - since) as f64 / FLIES as f64).min(1.);
                let (to, up) = (ways::ground(node), ways::up(node));
                // Halfway it is clear of both walls.
                let arc = add(self.up, up, 1.).map(|n| n * 0.5 * (std::f64::consts::PI * t).sin());
                self.at = add(mix(from, to, t), arc, 0.5);
                self.up = unit(mix(self.up, add(up, cross(up, unit(sub(to, from))), 0.01), eased(t, 1.5)));
                if t >= 1. {
                    (self.way, self.along, self.at) = (vec![node], 0., to);
                    self.up = up;
                    self.act = Act::Hunt;
                    // Whoever is quick can still step aside.
                    self.struck = now - AGAIN + STEADIES;
                    animate(h, e, "idle", now);
                    e.play_sound(h, "deepwild:entity.ring_keeper.step", 1., 0.8);
                }
            }
            Act::Strike(since) => {
                self.walk(0.);
                if now - since == LANDS {
                    let body = add(self.at, self.up, HIGH);
                    for player in players.iter().filter(|player| player.prey) {
                        let chest = add(player.pos, [0., 0.9, 0.], 1.);
                        if long(sub(chest, body)) < ARMS + 0.5 {
                            player.entity.hurt(h, "minecraft:mob_attack", BLOW, Some(e), Some(e));
                        }
                    }
                    e.play_sound(h, "deepwild:entity.ring_keeper.strike", 1., 1.);
                } else if now - since > LANDS * 3 {
                    animate(h, e, "idle", now);
                    self.act = Act::Hunt;
                }
            }
            Act::Roam(_) | Act::Hunt if let Some(player) = prey => {
                if self.shown.is_none() {
                    e.play_sound(h, "deepwild:entity.ring_keeper.wake", 1., 1.);
                    self.lost = now;
                }
                self.prey = Some(player.entity.id());
                self.act = Act::Hunt;
                self.walk(HUNTS);
                let chest = add(player.pos, [0., 0.9, 0.], 1.);
                let way = sub(add(self.at, self.up, HIGH), chest);
                let gap = long(way);
                let sees = self.lost == now;
                if gap < ARMS {
                    self.way.truncate(self.along.ceil() as usize + 1);
                    if now - self.struck >= AGAIN {
                        self.struck = now;
                        self.act = Act::Strike(now);
                        animate(h, e, "strike", now);
                    }
                } else if sees
                    && (LEAPS[0]..LEAPS[1]).contains(&gap)
                    && now - self.leapt >= RESTS
                    && let Some(node) = self.landing(h, l, add(chest, unit(way), 1.9))
                    && long(sub(ways::ground(node), chest)) < ARMS
                {
                    self.leapt = now;
                    self.act = Act::Leap(now, self.at, node);
                    animate(h, e, "leap", now);
                    e.play_sound(h, "deepwild:entity.ring_keeper.leap", 1., 1.);
                } else if now - self.searched >= 12 || self.still() && now - self.searched >= 5 {
                    self.searched = now;
                    self.go(h, l, chest, 1.6);
                }
            }
            Act::Roam(_) | Act::Hunt => {
                if self.prey.take().is_some() {
                    self.act = Act::Roam(now + 30);
                }
                if hit {
                    // It doesn't know who did it, so it goes somewhere else.
                    self.act = Act::Roam(now);
                }
                self.walk(STROLLS);
                if let Act::Roam(until) = self.act
                    && self.still()
                    && now >= until
                {
                    let way = |shift: u32| f64::from(dice >> shift & 31) - 15.5;
                    self.go(h, l, add(self.at, [way(0), way(9) * 0.7, way(18)], 0.9), 1.);
                    self.act = Act::Roam(now + 60 + i64::from(dice >> 24 & 127));
                }
            }
        }
        if self.shown != self.prey {
            let prey = self.prey;
            self.shown = prey;
            let _ = mob_models::look(h, e, |look| {
                look.prey = prey;
                look.skin = if prey.is_some() { "angry" } else { "" }.into();
            });
        }
        if self.speed > 0.6 && now % if self.speed > 3. { 4 } else { 7 } == 0 {
            e.play_sound(h, "deepwild:entity.ring_keeper.step", 0.35, 0.9 + f32::from(dice as u8) / 900.);
        }
        let middle = add(self.at, self.up, HIGH);
        e.teleport_to(h, sub(middle, [0., MIDDLE, 0.]), None);
        let sent = self.up.map(|n| (n * 8.).round() as i8);
        if sent != self.sent && UP.set(h, Holder::Entity(e.id()), sent).is_ok() {
            self.sent = sent;
        }
        Some(())
    }
}
