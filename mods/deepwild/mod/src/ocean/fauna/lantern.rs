//! The Lanternfish hides its dark body below the one thing in sight that shines: a bud, like those of the kelp around it.
//! Whoever comes to pick it finds the teeth.
use super::swim;
use crate::{
    mobs::{self, Player, Point, animate, distance, shielded},
    ocean::noise::swirl,
    storm::herd::Beast,
};
use mod_api::*;

pub const ID: &str = "deepwild:lantern_fish";
/// How near somebody has to come, and from where on it gives up.
const LURES: f64 = 5.2;
const GIVES_UP: f64 = 15.;
const BITE: f32 = 7.;
const REACH: f64 = 2.3;
/// Ticks: from the jump to the bite, of the whole jump, and until the next one.
const CLOSES: i64 = 9;
const JUMPS: i64 = 22;
const RESTS: i64 = 34;
/// After this many bites it goes back into the dark.
const BITES: u8 = 3;
const LEAVES: i64 = 120;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Lurk,
    Hunt(u32, i64),
    /// It jumps at somebody since then.
    Snap(u32, i64, bool),
    Leave(i64),
}
#[derive(Clone, Copy, Default)]
pub struct Lantern {
    act: Act,
    bites: u8,
    health: f32,
    v: Point,
    goal: Point,
}
impl Beast for Lantern {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        true
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        let health = LivingRef::new(e).health(h)?;
        let thinks = (now + i64::from(e.id())) % 5 == 0;
        if self.act == Act::Start {
            swim::wake(h, e);
            self.health = health;
            self.act = Act::Lurk;
            animate(h, e, "lurk", now);
        }
        let hit = health < std::mem::replace(&mut self.health, health);
        let near = players.iter().filter(|p| p.prey).map(|p| (p, distance(p.pos, pos))).min_by(|a, b| a.1.total_cmp(&b.1));
        if near.is_none_or(|(_, far)| far > 56.) && !thinks {
            return None;
        }
        if !swim::is_afloat(h, e) {
            return Some(());
        }
        let middle = [pos[0], pos[1] + 0.6, pos[2]];
        let sees = |h: &dyn ServerHost, p: &Player| LivingRef::new(e).has_line_of_sight(h, p.entity) == Some(true);
        let mut turn = 0.06;
        match self.act {
            Act::Start => {}
            Act::Lurk => {
                if thinks {
                    // It only drifts a little, like a bud on its stem.
                    let spot = [pos[0] / 9., now as f64 / 300., pos[2] / 9.].map(|v| v as f32);
                    let way = [1, 2, 3].map(|salt| f64::from(swirl(e.id() + salt, spot)) * 0.02);
                    self.goal = swim::clear_way(h, l, middle, way, 1.4, e.id()).unwrap_or_default();
                }
                if let Some((p, far)) = near
                    && (far < LURES || hit && far < GIVES_UP)
                    && sees(h, p)
                {
                    self.bites = 0;
                    self.act = self.snap(h, e, p, now);
                }
            }
            Act::Snap(prey, since, done) => {
                let target = players.iter().find(|p| p.entity.id() == prey);
                if let Some(p) = target {
                    let aim = [p.pos[0], p.pos[1] + 0.4, p.pos[2]];
                    self.goal = swim::way(pos, aim).map(|v| v * if now - since < CLOSES { 0.62 } else { 0.1 });
                    turn = 0.34;
                    if !done && now - since >= CLOSES {
                        self.act = Act::Snap(prey, since, true);
                        if distance(pos, aim) < REACH && p.prey {
                            if !shielded(h, e, p.entity) {
                                p.entity.hurt(h, "minecraft:mob_attack", BITE, Some(e), Some(e));
                            }
                            self.bites += 1;
                        }
                    }
                }
                if now - since > JUMPS {
                    animate(h, e, "swim", now);
                    self.act = if self.bites >= BITES || target.is_none() { self.leave(h, e, now) } else { Act::Hunt(prey, now + RESTS) };
                }
            }
            Act::Hunt(prey, until) => {
                let Some(p) = players.iter().find(|p| p.entity.id() == prey && p.prey && distance(p.pos, pos) < GIVES_UP) else {
                    self.act = self.leave(h, e, now);
                    return Some(());
                };
                if thinks {
                    // It circles before it comes again.
                    let to = swim::way(pos, p.pos);
                    let far = distance(pos, p.pos);
                    let inward = if far > 5. { 0.9 } else { -0.5 };
                    let way = [to[2] + to[0] * inward, to[1] * 0.6, -to[0] + to[2] * inward];
                    self.goal = swim::clear_way(h, l, middle, way.map(|v| v / swim::length(way).max(0.1)), 2., e.id()).unwrap_or_default().map(|v| v * 0.16);
                }
                turn = 0.14;
                if now >= until && distance(pos, p.pos) < 8. && sees(h, p) {
                    self.act = self.snap(h, e, p, now);
                }
            }
            Act::Leave(until) => {
                if thinks {
                    let away = near.map_or([0.; 3], |(p, _)| swim::way(p.pos, pos));
                    let spot = [pos[0] / 20., pos[1] / 20., pos[2] / 20.].map(|v| v as f32);
                    let way = [away[0] + f64::from(swirl(e.id(), spot)), away[1] * 0.3, away[2] + f64::from(swirl(e.id() + 1, spot))];
                    self.goal = swim::clear_way(h, l, middle, way.map(|v| v / swim::length(way).max(0.1)), 2.4, e.id()).unwrap_or_default().map(|v| v * 0.2);
                }
                if hit && let Some((p, _)) = near.filter(|(_, far)| *far < 8.) {
                    self.bites = BITES - 1;
                    self.act = self.snap(h, e, p, now);
                } else if now >= until {
                    self.act = Act::Lurk;
                    animate(h, e, "lurk", now);
                }
            }
        }
        if thinks && mobs::mix(e, now).is_multiple_of(150) {
            e.play_sound(h, "deepwild:entity.lantern_fish.ambient", 1., 1.);
        }
        let goal = self.goal;
        swim::drive(h, l, e, pos, &mut self.v, goal, turn);
        Some(())
    }
}
impl Lantern {
    fn snap(&self, h: &mut dyn ServerHost, e: EntityRef, p: &Player, now: i64) -> Act {
        animate(h, e, "snap", now);
        e.play_sound(h, "deepwild:entity.lantern_fish.bite", 1., 1.);
        if let Some(pos) = e.position(h) {
            swim::turn_to(h, e, swim::way(pos, p.pos));
        }
        Act::Snap(p.entity.id(), now, false)
    }
    fn leave(&self, h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
        animate(h, e, "swim", now);
        Act::Leave(now + LEAVES)
    }
}
