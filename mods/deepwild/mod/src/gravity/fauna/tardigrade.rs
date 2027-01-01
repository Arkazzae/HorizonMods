//! The Tardigrade rows through the air with its short legs. Hit it and it rolls up into a ball that hardly anything hurts
//! and that flies where it was hit. On a lead it pulls whoever floats behind it.
use super::{Beast, Wings, somewhere};
use crate::{
    achievements::earn,
    gravity::ways::{V, add, long, sub, unit},
    mobs::{self, Player, animate},
};
use mod_api::*;

pub const ID: &str = "deepwild:tardigrade";
const ROWS: f64 = 0.055;
const TOWS: f64 = 0.42;
/// What its hide lets through, unrolled and rolled up.
const HIDE: [f32; 2] = [0.5, 0.08];
/// Ticks: rolled up, and unrolling.
const CURLS: i64 = 90;
const OPENS: i64 = 24;
/// A lead is taut from here on, and how hard it pulls then.
const TAUT: f64 = 3.;
const PULLS: f64 = 0.018;

/// Whom it pulls. Their own game moves them, and that one doesn't know who holds a lead.
static PULLED: AttachmentType<Option<u32>> = AttachmentType {
    namespace: crate::ID,
    name: "pulled",
    default: || None,
    codec: Some(AttachmentCodec {
        encode: |who| Ok(who.iter().map(|who| ("who".into(), Tag::Int(*who as i32))).collect()),
        decode: |data| Ok(if let Some(Tag::Int(who)) = data.get(&"who".into()) { Some(*who as u32) } else { None }),
    }),
    copy_on_death: false,
    sync: true,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Swim(V, i64),
    Rest(i64),
    Curl(i64),
    Open(i64),
}
#[derive(Clone, Default)]
pub struct Tardigrade {
    act: Act,
    health: f32,
    wings: Wings,
    pulls: Option<u32>,
}

impl Tardigrade {
    pub fn skin(&self) -> f32 {
        HIDE[usize::from(matches!(self.act, Act::Curl(_)))]
    }
}

/// Where somebody looks.
fn look([yaw, pitch]: [f32; 2]) -> V {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()]
}

impl Beast for Tardigrade {
    const ID: &'static str = ID;
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        let at = e.position(h)?;
        let dice = mobs::mix(e, now);
        if self.act == Act::Start {
            super::settle_in(h, e);
            animate(h, e, "swim", now);
            self.act = Act::Rest(now);
            // What was saved says nothing about who is here now.
            let _ = PULLED.set(h, Holder::Entity(e.id()), None);
        }
        if hit {
            if !matches!(self.act, Act::Curl(_)) {
                animate(h, e, "curl", now);
            }
            self.act = Act::Curl(now + CURLS);
            self.wings.pushed(h, e);
        }
        let holder = match e.leash_holder(h) {
            Some(LeashHolder::Entity(holder)) => players.iter().find(|player| player.entity == holder),
            _ => None,
        };
        let pulls = holder.map(|holder| holder.entity.id());
        if pulls != self.pulls && PULLED.set(h, Holder::Entity(e.id()), pulls).is_ok() {
            self.pulls = pulls;
        }
        match self.act {
            Act::Start => {}
            Act::Curl(until) if now >= until => {
                animate(h, e, "uncurl", now);
                e.play_sound(h, "deepwild:entity.tardigrade.peek", 0.8, 1.);
                self.act = Act::Open(now + OPENS);
            }
            Act::Curl(_) => {
                // A ball goes on and on, and comes back from walls.
                let now = e.velocity(h)?;
                let Wings(was) = &mut self.wings;
                for i in 0..3 {
                    if was[i].abs() > 0.03 && now[i].abs() < 0.004 {
                        was[i] *= -0.7;
                    }
                }
                let keeps = was.map(|n| n * 0.985);
                self.wings.beat(h, e, keeps, 1.);
            }
            Act::Open(until) if now < until => {}
            _ if let Some(holder) = holder => {
                let floats = holder.entity.on_ground(h) == Some(false);
                let eyes = add(holder.pos, [0., 1.2, 0.], 1.);
                if floats {
                    // It swims ahead to where its rider looks.
                    let to = add(eyes, look(holder.entity.rotation(h)?), 7.);
                    self.wings.fly(h, e, at, to, TOWS, 0.12);
                    if now % 20 == 0 && long(sub(eyes, at)) > TAUT + 0.5 {
                        earn(h, holder.who, "deepwild:tug");
                    }
                } else if long(sub(eyes, at)) > 3.5 {
                    self.wings.fly(h, e, at, eyes, ROWS * 4., 0.1);
                } else {
                    self.wings.rest(h, e);
                }
                self.act = Act::Rest(now + 20);
                animate(h, e, "swim", now);
            }
            Act::Swim(to, until) if now < until => {
                if self.wings.fly(h, e, at, to, ROWS, 0.06) < 0.8 {
                    animate(h, e, "idle", now);
                    self.act = Act::Rest(now + 40 + i64::from(dice >> 25));
                }
            }
            Act::Rest(until) if now < until => {
                self.wings.rest(h, e);
            }
            _ => {
                self.act = match somewhere(h, l, at, dice, 9., 5.) {
                    Some(to) => {
                        animate(h, e, "swim", now);
                        Act::Swim(to, now + 240)
                    }
                    None => Act::Rest(now + 5),
                };
                if dice >> 26 == 0 {
                    e.play_sound(h, "deepwild:entity.tardigrade.ambient", 0.6, 1.);
                }
            }
        }
        Some(())
    }
}

/// How a tardigrade on a lead speeds up the player of this client, who floats behind it.
pub fn tow(h: &dyn ClientHost, me: EntityRef, at: V) -> Option<V> {
    let rows = h.query(&PULLED).ok()?;
    let beast = rows.iter().flatten().find(|row| *row.value == Some(me.id())).and_then(|row| match row.holder {
        AttachmentHolder::Entity(body) => body.position(h),
        _ => None,
    });
    let way = sub(beast?, add(at, [0., 0.9, 0.], 1.));
    let slack = (long(way) - TAUT).max(0.);
    Some(unit(way).map(|n| n * slack.min(4.) * PULLS))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_last_as_long_as_it_waits() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        assert_eq!((model.clips[model.clip("uncurl").unwrap()].seconds * 20.).round() as i64, OPENS);
    }
    #[test]
    fn a_ball_is_hard_to_hurt() {
        let ball = Tardigrade { act: Act::Curl(9), ..Tardigrade::default() };
        assert!(ball.skin() < 0.1 && Tardigrade::default().skin() > 0.4);
    }
}
