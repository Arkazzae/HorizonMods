//! What a scolopendra does. It rests folded under a roof and passes for a row of crystals. When somebody comes close, it
//! walks over the rock until it is above them, lets its head down in front of their face and feels for them. Whoever
//! stands still is left alone. Whoever moves is wound up in its body and bitten, until somebody hits its head.
use super::{
    body::{self, BITES, Body, LOOKS, Mood, Run, TIMES, bitten},
    trail::{BODY, Key, Trail, V, add, cross, dot, key, long, mix, sub, unit},
    ways::{Cell, DOWN, Rock, Seat, line},
};
use crate::{
    Pos, crystal,
    mobs::{Player, distance, effect, shielded},
};
use mod_api::*;
use std::collections::HashMap;

/// Blocks from which it notices somebody who walks and somebody who is quiet, and where it loses them.
const WAKES: f64 = 9.;
const WAKES_FOR_QUIET: f64 = 4.;
const LOSES: f64 = 26.;
/// Ticks in which its legs come out, and for which it feels around.
const UNFOLDS: i64 = 30;
const FEELS: i64 = 98;
/// How long it stays rigid when something moves while it walks away.
const LISTENS: i64 = 30;
/// Longer than this it follows nobody.
const PATIENCE: i64 = 600;
/// Blocks per tick.
const FOLLOWS: f64 = 0.2;
const SNEAKS: f64 = 0.13;
const LOWERS: f64 = 0.075;
const LEAVES: f64 = 0.135;
const FLEES: f64 = 0.4;
const RECOILS: f64 = 0.26;
/// How far somebody has to move in a tick to be felt. Sneaking is slower than that.
const FELT: f64 = 0.1;
/// Somebody who is this fast is away before it closes around them.
const DODGE: i64 = 6;
const BITE: f32 = 4.;
/// Ticks in which it hunts nobody: after it felt nobody, after a meal, after a blow, and after it lost somebody.
const CALM: [i64; 4] = [600, 700, 300, 160];
const UP: V = [0., 1., 0.];
const UNDER: V = [0., -1., 0.];
/// How many seats it looks at for a way.
const FAR: usize = 2600;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Rest,
    Wake,
    Stalk,
    Lower,
    Feel,
    /// Back to the roof, and then after the prey again or away from it.
    Back { again: bool },
    Leave,
    Listen,
    Pull,
    Coil,
    Hold,
    Loosen,
    Stroll,
}

#[derive(Clone, Copy)]
struct Prey {
    id: u32,
    /// Where its eyes and its feet were when the way to it was laid.
    eye: V,
    feet: V,
    /// Its feet a tick ago.
    last: V,
    /// From its eyes to the head, flat.
    way: V,
}

#[derive(Clone, Default)]
pub(super) struct Hunter {
    pub body: Body,
    act: Act,
    prey: Option<Prey>,
    /// The black crystals that it comes back to.
    home: V,
    /// It hunts nobody before this tick.
    calm: i64,
    /// When it goes for a walk, or may look for another way.
    due: i64,
    since: i64,
    /// Where on the trail it left the rock.
    corner: f64,
    bites: i64,
    /// How often it stopped on its way to listen.
    stops: u8,
    health: f32,
    settled: bool,
}

/// The blocks around, as it feels them.
fn rock(h: &dyn ServerHost, l: LevelRef) -> Rock<impl FnMut(Pos) -> Cell + '_> {
    let mut known = HashMap::new();
    Rock::new(move |pos| {
        let Some(state) = l.block_state(h, pos) else { return Cell::Shut };
        *known.entry(state).or_insert_with(|| match h.block_states().collision(state) {
            Some(StateCollision::Fixed(boxes)) if boxes.is_empty() => Cell::Free,
            Some(StateCollision::Fixed(boxes)) if boxes == [[0., 0., 0., 1., 1., 1.]] => Cell::Solid,
            _ => Cell::Shut,
        })
    })
}

fn flat(v: V) -> V {
    unit([v[0], 0., v[2]])
}
/// A direction between two others, turned around the height.
fn turned(from: V, to: V, t: f64) -> V {
    let [a, b] = [from, to].map(|v| v[0].atan2(v[2]));
    let gap = (b - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    let (sin, cos) = (a + gap * t).sin_cos();
    [sin, 0., cos]
}
/// From 0 to 1, the same for the same numbers.
fn dice(seed: i64, cell: Pos) -> f64 {
    let mut n = seed as u32;
    for v in cell {
        n = (n ^ v as u32).wrapping_mul(0x9E37_79B9).rotate_left(13);
    }
    f64::from(n ^ n >> 15) / f64::from(u32::MAX)
}

impl Prey {
    /// A place in front of it: how far, and how high above its eyes.
    fn spot(&self, d: f64, h: f64) -> V {
        add(add(self.eye, self.way, d), UP, h)
    }
    /// From the roof down to the face, upside down, or from the ground up to it. `travel` is how the head arrives, and
    /// `room` how far it can go on that way before it meets rock.
    fn approach(&self, from: Key, travel: V, room: f64) -> Vec<Key> {
        let Self { eye, way, .. } = *self;
        let gap = sub(from.at, eye);
        let (away, high) = (gap[0].hypot(gap[2]), gap[1]);
        // The back turns away from the face on the way, however the head got here.
        let start = if travel[0].hypot(travel[2]) < 0.3 { way } else { flat(travel.map(|v| -v)) };
        if from.back[1] > 0. {
            return vec![
                key(self.spot((away + 1.9) / 2., (high + 0.45).min(-0.95)), turned(start, way, 0.5)),
                key(self.spot(1.8, -0.68), way),
                key(self.spot(1.68, -0.42), unit(add(UP, way, 0.7))),
                key(self.spot(1.4, -0.33), UP),
            ];
        }
        let face = key(self.spot(1.5, 0.33_f64.min(high)), UNDER);
        if high < 1.25 {
            return vec![face];
        }
        // It leaves the roof in a bow that goes on the way it came, and turns to the face while it hangs.
        let on = start.map(|v| -v);
        let tight = ((high - 0.8) / 1.6).clamp(0.3, 1.);
        let bow = |far: f64, down: f64, back: V| key(add(add(from.at, on, (far * tight).min(room)), UP, -down * tight), back);
        let mut keys = vec![bow(0.5, 0.22, unit(add(UNDER, start, 0.5))), bow(0.85, 0.75, unit(add(start, UNDER, 0.35)))];
        let (top, low) = (high - 1.35, 1.25);
        let steps = ((top - low) / 0.6).floor().max(0.) as i32;
        let hangs = add(from.at, on, room.min(0.95));
        for n in 0..=steps {
            let t = if steps > 0 { f64::from(n) / f64::from(steps) } else { 1. };
            if top > low {
                let [x, _, z] = mix(hangs, self.spot(1.9, 0.), t);
                keys.push(key([x, self.eye[1] + top + (low - top) * t, z], turned(start, way, t)));
            }
        }
        keys.extend([key(self.spot(1.9, 0.74), way), key(self.spot(1.72, 0.37), unit(add(UNDER, way, 0.5))), face]);
        keys
    }
    /// Twice around it and up in front of its face. Closer where the rock leaves less room, and straight to the face
    /// where there is none.
    fn coil(&self, rock: &mut Rock<impl FnMut(Pos) -> Cell>) -> Vec<Key> {
        const ROUND: [[f64; 3]; 16] = [
            [0.5, 1.5, 0.86],
            [1.25, 1.2, 0.72],
            [2., 1.12, 0.55],
            [2.8, 1.1, 0.4],
            [3.6, 1.1, 0.16],
            [4.4, 1.12, -0.14],
            [5.2, 1.18, -0.48],
            [6., 1.24, -0.74],
            [6.8, 1.2, -0.86],
            [7.6, 1.12, -0.92],
            [8.4, 1.1, -0.96],
            [9.2, 1.1, -1.],
            [10., 1.1, -1.02],
            [10.8, 1.14, -1.],
            [11.6, 1.24, -0.95],
            [12.2, 1.36, -0.78],
        ];
        let right = cross(self.way, UP);
        let mut tight = 0;
        let mut keys: Vec<Key> = ROUND
            .iter()
            .map(|&[a, r, h]| {
                let out = unit(add(self.way.map(|v| v * a.cos()), right, a.sin()));
                let axis = add(self.eye, UP, h);
                let mut room = r + 0.35;
                while room > 0.9 && !rock.clear(axis, add(axis, out, room)) {
                    room -= 0.15;
                }
                tight += i32::from(room <= 0.9);
                key(add(axis, out, room - 0.35), out)
            })
            .collect();
        if tight > 7 {
            return vec![key(self.spot(1.5, 0.33), UNDER)];
        }
        keys.extend([
            key(self.spot(1.8, -0.68), self.way),
            key(self.spot(1.68, -0.42), unit(add(UP, self.way, 0.7))),
            key(self.spot(1.4, -0.33), UP),
        ]);
        keys
    }
}

impl Hunter {
    /// Whether every tick counts.
    pub fn busy(&self) -> bool {
        self.act != Act::Rest || !self.settled
    }
    fn head(&self, now: i64) -> f64 {
        self.body.run.at(now as f64)
    }
    /// The middle of the feet of its box, which is around the head.
    pub fn place(&self, now: i64) -> V {
        let stand = self.body.trail.stand(self.head(now));
        add(add(add(stand.at, stand.back, 0.35), stand.way, 0.3), UP, -0.35)
    }
    pub fn middle(&self, now: i64) -> V {
        self.body.trail.at(self.head(now)).at
    }

    fn begin(&mut self, act: Act, now: i64) {
        (self.act, self.since) = (act, now);
        let mood = match act {
            Act::Rest => Mood::Rest,
            Act::Wake => Mood::Wake,
            // Whoever was hit runs all the way.
            Act::Leave if self.body.hit => Mood::Free,
            Act::Stalk | Act::Back { .. } | Act::Leave | Act::Stroll => Mood::Walk,
            Act::Lower => Mood::Hang,
            Act::Feel => Mood::Feel,
            Act::Listen => Mood::Freeze,
            Act::Pull => Mood::Pull,
            Act::Coil => Mood::Coil,
            Act::Hold => Mood::Hold,
            Act::Loosen => Mood::Free,
        };
        if self.body.mood != mood {
            (self.body.mood, self.body.since) = (mood, now);
        }
        self.body.prey = self.prey.filter(|_| mood.holds()).map(|p| p.id);
    }
    /// Stops where it is.
    fn stop(&mut self, now: i64) {
        self.body.run = Run::stay(self.head(now));
    }
    fn back(&mut self, by: f64, pace: f64, now: i64) {
        let s = self.head(now);
        self.body.run = Run { from: s, to: s - by, pace, since: now };
    }
    /// Goes on from where the head is now.
    fn go(&mut self, keys: &[Key], pace: f64, now: i64) {
        let s = self.head(now);
        let trail = &mut self.body.trail;
        let head = trail.at(s).at;
        // What is right at the head would make it turn on the spot.
        let near = keys.iter().take_while(|k| long(sub(k.at, head)) < 0.7).count().min(keys.len().saturating_sub(1));
        trail.cut(s);
        trail.extend(&keys[near..]);
        // Around corners the body needs more of it than it is long.
        trail.forget(s - BODY - 5.);
        self.body.run = Run { from: s, to: trail.end().max(s), pace, since: now };
    }

    /// Finds the rock that a new or a loaded one is on, and lays its body along it.
    fn settle(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, now: i64) -> Option<()> {
        h.mob(e)?.set_no_ai(h, true);
        e.set_no_gravity(h, true);
        let at = add(e.position(h)?, UP, 0.35);
        self.health = LivingRef::new(e).health(h)?;
        let mut rock = rock(h, l);
        let seat = rock.nearest(at, UNDER, 3).or_else(|| rock.nearest(at, UNDER, 7));
        let way = seat.and_then(|from| {
            rock.way(from, 1500, |_, seat, steps| {
                let gap = sub(seat.at(), from.at());
                let far = long(gap);
                (far < 13.5).then(|| far.min(12.4) + if seat.back == from.back { 3. } else { 0. } - gap[1].abs() * 0.5 - steps as f64 * 0.1)
            })
        });
        let keys = match way {
            Some(mut way) if way.len() > 1 => {
                way.reverse();
                line(&way)
            }
            _ => vec![key(add(at, [0., 0., 1.], -BODY), UP), key(at, UP)],
        };
        self.body.trail = Trail::new(&keys);
        self.body.run = Run::stay(self.body.trail.end());
        let hue = crystal::near(h, l, at.map(|v| v.floor() as i32)).unwrap_or_default();
        self.body.hue = crystal::HUES.iter().position(|name| *name == hue).unwrap_or_default() as u8;
        self.body.mob = e.id();
        self.home = at;
        self.due = now + 300 + (dice(now, [e.id() as i32, 0, 0]) * 600.) as i64;
        self.settled = true;
        self.begin(Act::Rest, now);
        Some(())
    }

    pub fn step(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, now: i64, players: &[Player]) -> Option<()> {
        if !self.settled {
            return self.settle(h, l, e, now);
        }
        let health = LivingRef::new(e).health(h)?;
        let hit = health < self.health - 0.01;
        self.health = health;
        let age = now - self.since;
        let done = self.body.run.done(now);
        let found = self.prey.and_then(|prey| players.iter().find(|p| p.prey && p.entity.id() == prey.id));
        let moved = match (&mut self.prey, found) {
            (Some(prey), Some(p)) => {
                let gap = distance(prey.last, p.pos);
                prey.last = p.pos;
                gap > FELT
            }
            _ => false,
        };
        let drift = self.prey.zip(found).map_or(0., |(prey, p)| distance(prey.feet, p.pos));
        if hit {
            match self.act {
                Act::Coil | Act::Hold => return self.loosen(h, e, now, true),
                Act::Lower | Act::Feel | Act::Listen => return self.strike(h, e, now),
                Act::Pull | Act::Loosen => {}
                Act::Leave if self.body.hit => {}
                _ => {
                    self.says(h, e, "hiss", 1., 1.2);
                    self.calm = now + CALM[2];
                    self.body.hit = true;
                    return self.leave(h, l, now, FLEES);
                }
            }
        }
        match self.act {
            Act::Rest => {
                self.look(h, l, now, players);
                if self.act == Act::Rest && now >= self.due {
                    self.stroll(h, l, now, players);
                } else if self.act == Act::Wake {
                    self.says(h, e, "wake", 1., 1.);
                }
            }
            Act::Stroll => {
                self.look(h, l, now, players);
                if self.act == Act::Stroll && done {
                    self.rest(now);
                }
            }
            Act::Wake if age >= UNFOLDS => self.stalk(h, l, now, found),
            Act::Stalk => {
                let lost = found.is_none_or(|p| distance(p.pos, self.middle(now)) > LOSES) || age > PATIENCE;
                if lost {
                    self.calm = now + CALM[3];
                    self.stroll(h, l, now, players);
                } else if drift > 1.2 {
                    if now >= self.due {
                        self.stalk(h, l, now, found);
                    }
                } else if done {
                    self.lower(h, l, e, now, found);
                }
            }
            Act::Lower | Act::Feel if found.is_none() => self.retreat(now, false),
            Act::Lower => {
                let left = self.body.run.to - self.head(now);
                if moved && left < 1.5 {
                    self.strike(h, e, now);
                } else if drift > 1.6 {
                    self.retreat(now, true);
                } else if done {
                    self.begin(Act::Feel, now);
                    self.says(h, e, "hiss", 0.6, 0.8);
                }
            }
            Act::Feel => {
                if moved {
                    self.strike(h, e, now);
                } else if age >= FEELS || drift > 1.3 {
                    self.retreat(now, false);
                }
            }
            Act::Back { again } if done => {
                if again && found.is_some() {
                    self.begin(Act::Stalk, now);
                    self.stalk(h, l, now, found);
                } else {
                    self.calm = now + CALM[0];
                    self.leave(h, l, now, LEAVES);
                }
            }
            Act::Leave if done => self.rest(now),
            // It feels somebody who runs while it is still close.
            Act::Leave if moved && !self.body.hit && self.bites == 0 && self.stops < 2 && (10..90).contains(&age) => {
                self.stops += 1;
                self.stop(now);
                self.begin(Act::Listen, now);
            }
            Act::Listen if age >= LISTENS => {
                let s = self.head(now);
                self.body.run = Run { from: s, to: self.body.trail.end().max(s), pace: LEAVES, since: now };
                self.begin(Act::Leave, now);
            }
            Act::Pull if done => self.coil(h, l, now, found),
            Act::Coil | Act::Hold => return self.hold(h, e, now, found, age, done),
            Act::Loosen if done => {
                self.calm = now + CALM[if self.body.hit { 2 } else { 1 }];
                self.leave(h, l, now, FLEES);
            }
            _ => {}
        }
        Some(())
    }

    fn says(&self, h: &mut dyn ServerHost, e: EntityRef, sound: &str, volume: f32, pitch: f32) {
        e.play_sound(h, &format!("deepwild:entity.crystal_scolopendra.{sound}"), volume, pitch);
    }
    fn rest(&mut self, now: i64) {
        self.stop(now);
        self.prey = None;
        self.bites = 0;
        self.body.hit = false;
        self.due = now + 700 + (dice(now, [self.body.mob as i32, 1, 0]) * 900.) as i64;
        self.begin(Act::Rest, now);
    }

    /// Notices somebody close by.
    fn look(&mut self, h: &dyn ServerHost, l: LevelRef, now: i64, players: &[Player]) {
        if now < self.calm || (now + i64::from(self.body.mob)) % 5 != 0 {
            return;
        }
        let head = self.body.trail.at(self.head(now));
        let from = add(head.at, head.back, 0.5);
        let near = players.iter().filter(|p| p.prey).filter_map(|p| {
            let eye = p.entity.eye_position(h)?;
            let away = distance(eye, from);
            (away <= if p.quiet { WAKES_FOR_QUIET } else { WAKES }).then_some((p, eye, away))
        });
        let Some((p, eye, _)) = near.min_by(|a, b| a.2.total_cmp(&b.2)) else { return };
        if !rock(h, l).clear(from, eye) {
            return;
        }
        self.prey = Some(Prey { id: p.entity.id(), eye, feet: p.pos, last: p.pos, way: flat(sub(from, eye)) });
        self.bites = 0;
        self.body.hit = false;
        if self.act == Act::Rest {
            self.begin(Act::Wake, now);
        } else {
            self.begin(Act::Stalk, now);
            self.stalk(h, l, now, Some(p));
        }
    }

    /// The best way that keeps clear of its own body: a block away from it if there is room, or else right beside it, or
    /// else over it.
    fn way<F: FnMut(Pos) -> Cell>(
        &self,
        rock: &mut Rock<F>,
        from: Seat,
        now: i64,
        mut score: impl FnMut(&mut Rock<F>, Seat, usize) -> Option<f64>,
    ) -> Option<Vec<Seat>> {
        let s = self.head(now);
        let body: Vec<Seat> = (4..(BODY * 2.) as i32).map(|n| Seat::under(self.body.trail.at(s - f64::from(n) / 2.))).collect();
        for wide in [true, false] {
            rock.taken = body.iter().flat_map(|seat| seat.beside(wide)).filter(|seat| *seat != from).collect();
            if let Some(way) = rock.way(from, FAR, &mut score) {
                return Some(way);
            }
        }
        rock.taken.clear();
        rock.way(from, FAR, score)
    }
    /// The line along a way. Where it leads off to the side or back, the head goes on a little first and turns in a bow.
    fn bow(&self, rock: &mut Rock<impl FnMut(Pos) -> Cell>, way: &[Seat], now: i64) -> Vec<Key> {
        let mut keys = line(way);
        let head = self.body.trail.stand(self.head(now));
        let turns = keys.iter().find(|k| long(sub(k.at, head.at)) > 0.7).is_some_and(|k| dot(unit(sub(k.at, head.at)), head.way) < 0.4);
        let on = key(add(head.at, head.way, 0.75), head.back);
        if turns && rock.holds(Seat::under(on)) {
            keys.insert(0, on);
        }
        keys
    }
    /// Where the head is, as a place to go on from.
    fn footing(&self, rock: &mut Rock<impl FnMut(Pos) -> Cell>, now: i64) -> Option<Seat> {
        let head = self.body.trail.at(self.head(now));
        rock.nearest(add(head.at, head.back, 0.2), head.back, 2)
    }

    /// Goes to where it can look the prey in the face: on the roof in front of it, or else on the ground.
    fn stalk(&mut self, h: &dyn ServerHost, l: LevelRef, now: i64, found: Option<&Player>) {
        self.due = now + 12;
        let way = (|| {
            let p = found?;
            let eye = p.entity.eye_position(h)?;
            let look = flat(p.entity.view_vector(h)?);
            let mut rock = rock(h, l);
            let from = self.footing(&mut rock, now)?;
            let way = self.way(&mut rock, from, now, |rock, seat, steps| {
                let gap = sub(seat.at(), eye);
                let away = gap[0].hypot(gap[2]);
                let roof = seat.back == DOWN && (0.3..8.).contains(&gap[1]) && (1.25..2.7).contains(&away);
                let ground = seat.back == 0 && (-3.2..-1.).contains(&gap[1]) && (1.7..3.2).contains(&away);
                if !roof && !ground {
                    return None;
                }
                let face = add(add(eye, flat(gap), 1.5), UP, if roof { 0.1 } else { -0.1 });
                let open = rock.clear(add(seat.at(), seat.normal(), 0.5), face) && rock.clear(face, eye);
                let front = dot(flat(gap), look);
                open.then(|| front * 4. + if roof { 6. } else { 0. } - (away - 1.8).abs() * 2. - gap[1].abs() * 0.3 - steps as f64 * 0.05)
            })?;
            let perch = *way.last()?;
            self.prey = Some(Prey { id: p.entity.id(), eye, feet: p.pos, last: p.pos, way: flat(sub(perch.at(), eye)) });
            Some((self.bow(&mut rock, &way, now), distance(eye, self.middle(now))))
        })();
        match way {
            Some((way, far)) => {
                self.go(&way, if far > 7. { FOLLOWS } else { SNEAKS }, now);
                if self.act != Act::Stalk {
                    self.begin(Act::Stalk, now);
                }
            }
            // Nobody can be reached there. It waits for them to come out.
            None if self.act == Act::Stalk && now - self.since < 200 => {
                if let Some(prey) = &mut self.prey {
                    prey.feet = [f64::MAX; 3];
                }
            }
            None => {
                self.calm = now + CALM[3];
                self.rest(now);
            }
        }
    }

    fn lower(&mut self, h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, now: i64, found: Option<&Player>) {
        let (Some(prey), Some(p)) = (&mut self.prey, found) else { return };
        let Some(eye) = p.entity.eye_position(h) else { return };
        let s = self.body.run.at(now as f64);
        let from = self.body.trail.at(s);
        let travel = self.body.trail.stand(s - 0.2).way;
        (prey.eye, prey.feet, prey.way) = (eye, p.pos, flat(sub(from.at, eye)));
        let room = {
            let mut rock = rock(h, l);
            let from = add(from.at, from.back, 0.5);
            (1..=9).map(|n| f64::from(n) * 0.2).take_while(|far| rock.clear(from, add(from, flat(travel), *far))).last().unwrap_or(0.)
        };
        let keys = prey.approach(from, travel, (room - 0.4).max(0.));
        self.corner = s;
        self.go(&keys, LOWERS, now);
        self.begin(Act::Lower, now);
        self.says(h, e, "hiss", 0.5, 0.6);
    }

    fn retreat(&mut self, now: i64, again: bool) {
        // Away from the face first. If it goes on hunting, all the way to the rock.
        let s = self.head(now);
        let by = if again { (s - self.corner).max(0.) } else { (s - self.corner).clamp(0., 1.25) };
        self.back(by, if again { SNEAKS } else { LOWERS * 0.87 }, now);
        self.begin(Act::Back { again }, now);
    }

    fn strike(&mut self, h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Option<()> {
        self.back(0.7, RECOILS, now);
        self.begin(Act::Pull, now);
        self.says(h, e, "strike", 1.2, 1.);
        Some(())
    }

    fn coil(&mut self, h: &dyn ServerHost, l: LevelRef, now: i64, found: Option<&Player>) {
        let head = self.middle(now);
        let (Some(prey), Some(p)) = (&mut self.prey, found) else { return self.retreat(now, false) };
        let Some(eye) = p.entity.eye_position(h) else { return };
        let mut rock = rock(h, l);
        if distance(eye, head) > 3.2 || !rock.clear(head, eye) {
            return self.retreat(now, true);
        }
        (prey.eye, prey.feet, prey.way) = (eye, p.pos, flat(sub(head, eye)));
        let keys = prey.coil(&mut rock);
        self.bites = 0;
        self.go(&keys, 0., now);
        self.begin(Act::Coil, now);
    }

    /// Around the prey: keeps it in place and bites.
    fn hold(&mut self, h: &mut dyn ServerHost, e: EntityRef, now: i64, found: Option<&Player>, age: i64, done: bool) -> Option<()> {
        let (Some(prey), Some(p)) = (self.prey, found) else { return self.loosen(h, e, now, false) };
        let gap = sub(prey.feet, p.pos);
        if self.act == Act::Coil && age < DODGE {
            return Some(());
        }
        if self.act == Act::Coil && age == DODGE {
            if long(gap) > 1.5 {
                // Too slow. It lets its body loose and goes after them.
                self.stop(now);
                self.retreat(now, true);
                return Some(());
            }
            if shielded(h, e, p.entity) {
                p.entity.play_sound(h, "minecraft:item.shield.block", 1., 0.9);
                return self.loosen(h, e, now, true);
            }
        }
        if long(gap) > 3.5 {
            return self.loosen(h, e, now, false);
        }
        p.entity.set_fall_distance(h, 0.);
        p.who.set_velocity(h, gap.map(|v| (v * 0.4).clamp(-0.35, 0.35)));
        if self.act == Act::Coil {
            if done {
                self.begin(Act::Hold, now);
            }
            return Some(());
        }
        if bitten(age) > self.bites {
            self.bites += 1;
            if p.entity.hurt(h, "minecraft:mob_attack", BITE, Some(e), Some(e)) == Some(true) {
                effect(h, p.entity, "minecraft:poison", 50);
            }
            self.says(h, e, "bite", 1., 1.);
        }
        if age >= LOOKS + BITES * (TIMES - 1) + 12 {
            return self.loosen(h, e, now, false);
        }
        Some(())
    }

    fn loosen(&mut self, h: &mut dyn ServerHost, e: EntityRef, now: i64, hit: bool) -> Option<()> {
        self.body.hit = hit;
        self.back(1.3, RECOILS, now);
        self.begin(Act::Loosen, now);
        if hit {
            self.says(h, e, "hiss", 1.2, 1.3);
        }
        Some(())
    }

    /// Past the prey, over the ground and the walls to a roof far from it.
    fn leave(&mut self, h: &dyn ServerHost, l: LevelRef, now: i64, pace: f64) -> Option<()> {
        let way = (|| {
            let mut rock = rock(h, l);
            let head = self.middle(now);
            let from = self.footing(&mut rock, now).or_else(|| rock.nearest(add(head, UP, -1.2), UP, 3))?;
            let eye = self.prey.map_or(head, |prey| prey.eye);
            self.way(&mut rock, from, now, |_, seat, steps| {
                let far = distance(seat.at(), eye);
                let roof = if seat.back == DOWN { 4. } else { 0. };
                Some(roof - (far - 17.).abs() * 0.5 - steps as f64 * 0.02 + dice(now, seat.cell) * 2.)
            })
            .filter(|way| way.len() > 1)
            .map(|way| self.bow(&mut rock, &way, now))
        })();
        // Nothing to hold on to below: up where it came from.
        let Some(way) = way else {
            let s = self.head(now);
            if s > self.corner + 0.1 && self.corner > self.body.trail.start() {
                self.back(s - self.corner, pace, now);
                self.begin(Act::Back { again: false }, now);
            } else {
                self.rest(now);
            }
            return Some(());
        };
        self.go(&way, pace, now);
        self.stops = 0;
        self.begin(Act::Leave, now);
        Some(())
    }

    /// To another place under the roof, never far from the black crystals and never close to anybody.
    fn stroll(&mut self, h: &dyn ServerHost, l: LevelRef, now: i64, players: &[Player]) {
        let head = self.middle(now);
        self.prey = None;
        if !players.iter().any(|p| distance(p.pos, head) < 56.) {
            return self.rest(now);
        }
        let mut rock = rock(h, l);
        let way = self.footing(&mut rock, now).and_then(|from| {
            let home = self.home;
            self.way(&mut rock, from, now, |_, seat, _| {
                let at = seat.at();
                let free = players.iter().all(|p| distance(p.pos, at) > 9.);
                (seat.back == DOWN && free && distance(at, head) > 5.)
                    .then(|| dice(now, seat.cell) * 6. - (distance(at, home) - 14.).max(0.))
            })
        });
        let way = way.map(|way| self.bow(&mut rock, &way, now));
        match way {
            Some(way) => {
                self.go(&way, LEAVES, now);
                self.begin(Act::Stroll, now);
            }
            None => self.rest(now),
        }
    }

    /// The end: the legs curl up and it falls.
    pub fn die(&mut self, now: i64) {
        self.stop(now);
        (self.body.mood, self.body.since, self.body.prey) = (Mood::Die, now, None);
    }
    pub fn show(&self, h: &mut dyn ServerHost, carrier: EntityRef) {
        body::show(h, carrier, &self.body);
    }
}
