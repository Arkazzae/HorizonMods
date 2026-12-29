//! How a Vine Snatcher hunts. Shut, it passes for a bud with glow berries. It opens next to its prey, lashes out with
//! its vines, reels the prey in, bites its head three times and spits it out.
use super::rig::{BITES, CHEW};
use crate::{
    mob_models,
    mobs::{Player, Point, animate, distance, effect, face},
};
use mod_api::*;

/// Blocks from which it notices somebody who walks and somebody who is quiet.
const WAKES: f64 = 4.0;
const WAKES_FOR_QUIET: f64 = 1.8;
/// It shuts again when nobody is this close.
const DOZES: f64 = 9.0;
/// How far the vines reach to the side, and when they tear.
pub(super) const REACH: f64 = 5.5;
const TEARS: f64 = 8.0;
/// Ticks: from opening to the first strike, from the strike to the contact, and after a miss.
const OPENS: i64 = 24;
const LASH: i64 = 14;
/// How soon it strikes at whoever touches it.
const SNAPS: i64 = 8;
const MISSED: i64 = 30;
const REEL: std::ops::Range<i64> = 10..60;
const SPIT: i64 = 26;
/// How long it digests before it hunts again.
const RESTS: i64 = 80;
/// How long it stays shut after shears.
const HEALS: i64 = 200;
/// Ticks a wall may stand between them.
const UNSEEN: i64 = 10;
const BITE: f32 = 3.0;
/// Damage that makes it let go.
const HURTS: f32 = 10.0;
/// How far from its middle it holds the prey.
const HOLD: f64 = 1.03;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Doze,
    Watch,
    Lash,
    Reel,
    Chew,
    Spit,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Snare {
    act: Act,
    since: i64,
    prey: u32,
    /// No strike before this tick.
    calm: i64,
    /// Shut for good before this tick.
    numb: i64,
    /// Somebody took it for a flower and reached for the berries.
    poked: bool,
    /// Its health when it was last looked at or when it struck.
    health: f32,
    /// Ticks for which it has not seen what it holds, and where that was.
    unseen: i64,
    eye: Point,
}

/// Where a plant stands, or below what it hangs.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    pub at: Point,
    pub rooted: bool,
}

/// The plant, as one step sees it.
#[derive(Clone, Copy)]
pub(super) struct Plant {
    pub mob: EntityRef,
    pub spot: Spot,
}

impl Spot {
    /// Where the vines come from. The hanging form holds on three blocks above its feet.
    fn root(self) -> Point {
        let up = if self.rooted { 0.5 } else { 2.5 };
        [self.at[0], self.at[1] + up, self.at[2]]
    }
    fn reaches(self, eye: Point, side: f64) -> bool {
        let root = self.root();
        let up = eye[1] - root[1];
        let height = if self.rooted { -2.0..=4.5 } else { -6.5..=0.6 };
        (eye[0] - root[0]).hypot(eye[2] - root[2]) <= side && height.contains(&up)
    }
    /// Where it wants the eyes of its prey.
    fn mouth(self, eye: Point) -> Point {
        let [dx, dz] = [eye[0] - self.at[0], eye[2] - self.at[2]];
        let gap = dx.hypot(dz);
        let [dx, dz] = if gap < 0.05 {
            [0., 1.]
        } else {
            [dx / gap, dz / gap]
        };
        let up = if self.rooted { 2.12 } else { 1.7 };
        [
            self.at[0] + dx * HOLD,
            self.at[1] + up,
            self.at[2] + dz * HOLD,
        ]
    }
}

impl Plant {
    fn sees(self, h: &dyn ServerHost, p: &Player) -> bool {
        LivingRef::new(self.mob).has_line_of_sight(h, p.entity) == Some(true)
    }
    fn says(self, h: &mut dyn ServerHost, sound: &str, volume: f32, pitch: f32) {
        self.mob.play_sound(h, sound, volume, pitch);
    }
}

/// The way of the prey to the mouth in this tick. `stuck` prey is lifted over what is in its way.
fn haul(eye: Point, mouth: Point, age: i64, stuck: bool) -> Point {
    let [dx, dy, dz] = [mouth[0] - eye[0], mouth[1] - eye[1], mouth[2] - eye[2]];
    let gap = dx.hypot(dz);
    let speed = (0.12 + age as f64 * 0.025).min(0.42).min(gap * 0.5);
    let up = if stuck && gap > 0.6 {
        0.42
    } else {
        (dy * 0.3).clamp(-0.3, 0.35)
    };
    let along = speed / gap.max(0.001);
    [dx * along, up, dz * along]
}

fn arrived(eye: Point, mouth: Point) -> bool {
    (mouth[0] - eye[0]).hypot(mouth[2] - eye[2]) <= 0.45 && (mouth[1] - eye[1]).abs() <= 0.5
}

/// Whether the target holds a shield towards the plant.
fn shielded(h: &dyn ServerHost, plant: EntityRef, target: EntityRef) -> bool {
    if LivingRef::new(target).is_blocking(h) != Some(true) {
        return false;
    }
    let (Some(a), Some(b), Some(look)) =
        (plant.position(h), target.position(h), target.view_vector(h))
    else {
        return false;
    };
    (a[0] - b[0]) * look[0] + (a[2] - b[2]) * look[2] > 0.
}

impl Snare {
    /// Whether every tick counts.
    pub fn busy(self) -> bool {
        !matches!(self.act, Act::Doze | Act::Watch)
    }

    fn begin(&mut self, h: &mut dyn ServerHost, plant: Plant, act: Act, now: i64) {
        (self.act, self.since) = (act, now);
        let clip = match act {
            Act::Doze => "hide",
            Act::Watch => "reveal",
            Act::Lash => "grab",
            Act::Reel => "reel",
            Act::Chew => "chew",
            Act::Spit => "spit",
        };
        animate(h, plant.mob, clip, now);
        let prey = (act != Act::Doze).then_some(self.prey);
        let _ = mob_models::look(h, plant.mob, |look| look.prey = prey);
    }

    /// A hand on the shut bud wakes it at once.
    pub fn poke(&mut self) -> bool {
        self.poked = self.act == Act::Doze;
        self.poked
    }

    /// Shears cut it only while it holds somebody. It shuts and stays shut for a while.
    pub fn cut(&mut self, h: &mut dyn ServerHost, plant: Plant, now: i64) -> bool {
        let holds = matches!(self.act, Act::Reel | Act::Chew);
        if holds {
            self.sleep(now + HEALS);
            self.begin(h, plant, Act::Doze, now);
        }
        holds
    }

    /// Nothing wakes it before this tick.
    pub fn sleep(&mut self, until: i64) {
        self.numb = until;
    }

    pub fn step(
        &mut self,
        h: &mut dyn ServerHost,
        plant: Plant,
        now: i64,
        players: &[Player],
    ) -> Option<()> {
        let health = LivingRef::new(plant.mob).health(h)?;
        if now < self.numb {
            (self.health, self.poked) = (health, false);
            return Some(());
        }
        if !self.busy() {
            let hit = health < self.health || self.poked;
            self.health = health;
            return self.watch(h, plant, now, players, hit);
        }
        let age = now - self.since;
        let prey = players
            .iter()
            .find(|p| p.prey && p.entity.id() == self.prey);
        let found = prey.and_then(|p| Some((p, p.entity.eye_position(h)?)));
        match self.act {
            Act::Lash => {
                if let Some((_, eye)) = found {
                    face(h, plant.mob, plant.spot.at, eye);
                }
                if age < LASH {
                    return Some(());
                }
                // It struck where it aimed. Whoever got away or behind something is safe.
                let hit = found
                    .filter(|(p, eye)| plant.spot.reaches(*eye, REACH + 0.7) && plant.sees(h, p));
                let Some((p, eye)) = hit else {
                    self.calm = now + MISSED;
                    self.begin(h, plant, Act::Watch, now);
                    return Some(());
                };
                if shielded(h, plant.mob, p.entity) {
                    p.entity
                        .play_sound(h, "minecraft:item.shield.block", 1., 0.9);
                    self.calm = now + MISSED;
                    self.begin(h, plant, Act::Watch, now);
                    return Some(());
                }
                (self.unseen, self.eye, self.health) = (0, eye, health);
                self.begin(h, plant, Act::Reel, now);
                plant.says(h, "deepwild:entity.vine_snatcher.snatch", 1.2, 0.9);
            }
            Act::Reel | Act::Chew => {
                let Some((p, eye)) = found else {
                    self.let_go(h, plant, now);
                    return Some(());
                };
                self.unseen = if plant.sees(h, p) { 0 } else { self.unseen + 1 };
                if self.unseen > UNSEEN
                    || self.health - health >= HURTS
                    || distance(plant.spot.root(), eye) > TEARS
                    || self.act == Act::Reel && age >= REEL.end
                {
                    self.let_go(h, plant, now);
                    return Some(());
                }
                face(h, plant.mob, plant.spot.at, eye);
                let mouth = plant.spot.mouth(eye);
                let stuck = age > 3 && (eye[0] - self.eye[0]).hypot(eye[2] - self.eye[2]) < 0.03;
                self.eye = eye;
                p.entity.set_fall_distance(h, 0.);
                if self.act == Act::Reel {
                    if age >= REEL.start && arrived(eye, mouth) {
                        self.begin(h, plant, Act::Chew, now);
                        self.bite(h, plant, p);
                    }
                } else if age >= CHEW as i64 * BITES {
                    self.begin(h, plant, Act::Spit, now);
                    self.calm = now + SPIT + RESTS;
                    plant.says(h, "minecraft:entity.player.burp", 0.9, 0.55);
                    let [dx, dz] = [
                        (mouth[0] - plant.spot.at[0]) / HOLD,
                        (mouth[2] - plant.spot.at[2]) / HOLD,
                    ];
                    let up = if plant.spot.rooted { 0.36 } else { 0.12 };
                    p.who.set_velocity(h, [dx * 0.85, up, dz * 0.85]);
                    return Some(());
                } else if age % CHEW as i64 == 0 {
                    self.bite(h, plant, p);
                }
                p.who.set_velocity(
                    h,
                    haul(eye, mouth, age.max(0), stuck && self.act == Act::Reel),
                );
            }
            Act::Spit if age >= SPIT => self.begin(h, plant, Act::Watch, now),
            _ => {}
        }
        Some(())
    }

    fn bite(&self, h: &mut dyn ServerHost, plant: Plant, p: &Player) {
        if p.entity.hurt(
            h,
            "minecraft:mob_attack",
            BITE,
            Some(plant.mob),
            Some(plant.mob),
        ) == Some(true)
        {
            effect(h, p.entity, "minecraft:slowness", 55);
            plant.says(h, "minecraft:entity.evoker_fangs.attack", 0.8, 0.7);
            plant.says(h, "minecraft:entity.generic.eat", 1., 0.6);
            plant.says(h, "deepwild:entity.vine_snatcher.digest", 1., 1.);
        }
    }

    fn let_go(&mut self, h: &mut dyn ServerHost, plant: Plant, now: i64) {
        self.calm = now + SPIT + MISSED;
        self.begin(h, plant, Act::Spit, now);
    }

    /// Shut or awake, without anybody in its vines.
    fn watch(
        &mut self,
        h: &mut dyn ServerHost,
        plant: Plant,
        now: i64,
        players: &[Player],
        hit: bool,
    ) -> Option<()> {
        let root = plant.spot.root();
        let asleep = self.act == Act::Doze;
        let near = players
            .iter()
            .filter(|p| p.prey)
            .filter_map(|p| {
                let eye = p.entity.eye_position(h)?;
                // Measured to the body, or a tall ceiling would hide everybody.
                let away = (eye[0] - root[0]).hypot(eye[2] - root[2]);
                let range = if !asleep || hit {
                    DOZES
                } else if p.quiet {
                    WAKES_FOR_QUIET
                } else {
                    WAKES
                };
                (away <= range && plant.spot.reaches(eye, DOZES) && plant.sees(h, p))
                    .then_some((p, eye, away))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((p, eye, _)) = near else {
            if !asleep {
                self.begin(h, plant, Act::Doze, now);
            } else if (now + i64::from(plant.mob.id())) / 5 % 60 == 0 {
                // The only sound it makes before it opens.
                plant.says(h, "deepwild:entity.vine_snatcher.hum", 0.5, 1.);
            }
            return Some(());
        };
        let new = self.prey != p.entity.id();
        self.prey = p.entity.id();
        if asleep {
            self.begin(h, plant, Act::Watch, now);
            self.calm = self.calm.max(now + if self.poked { SNAPS } else { OPENS });
            self.poked = false;
            plant.says(h, "deepwild:entity.vine_snatcher.open", 1., 1.);
        } else if new {
            let prey = self.prey;
            let _ = mob_models::look(h, plant.mob, |look| look.prey = Some(prey));
        }
        face(h, plant.mob, plant.spot.at, eye);
        if now >= self.calm && plant.spot.reaches(eye, REACH) {
            self.begin(h, plant, Act::Lash, now);
            plant.says(h, "minecraft:entity.fishing_bobber.throw", 1.2, 0.5);
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plant(rooted: bool) -> Spot {
        Spot {
            at: [10., 64., -4.],
            rooted,
        }
    }

    #[test]
    fn vines_land_when_the_clip_says_so() {
        for model in crate::models::all().filter(|m| m.id.starts_with("vine_snatcher")) {
            let clip = |name| model.clips[model.clip(name).unwrap()].seconds * 20.;
            assert_eq!(clip("grab") / 2., LASH as f32);
            assert_eq!(clip("chew"), CHEW);
        }
    }

    #[test]
    fn prey_reaches_the_mouth_from_everywhere_in_reach() {
        for rooted in [true, false] {
            let plant = plant(rooted);
            for angle in 0..12 {
                let (sin, cos) = f64::from(angle * 30).to_radians().sin_cos();
                let mut eye = [10. + sin * REACH, 65.62, -4. + cos * REACH];
                assert!(plant.reaches(eye, REACH + 0.01));
                let ticks = (0..REEL.end)
                    .find(|&age| {
                        let way = haul(eye, plant.mouth(eye), age, false);
                        eye = [0, 1, 2].map(|i| eye[i] + way[i]);
                        age >= REEL.start && arrived(eye, plant.mouth(eye))
                    })
                    .expect("the prey never arrives");
                assert!((12..40).contains(&ticks), "{ticks}");
            }
        }
    }

    #[test]
    fn prey_that_hangs_on_a_ledge_is_lifted() {
        let [_, up, _] = haul([0., 1.62, 4.], [0., 2.1, 1.], 20, true);
        assert!(up > 0.4);
        let [_, up, _] = haul([0., 1.62, 1.2], [0., 2.1, 1.], 20, true);
        assert!(up < 0.2, "it is at the mouth already");
    }

    #[test]
    fn the_hanging_form_reaches_down_and_the_rooted_one_up() {
        assert!(plant(false).reaches([12., 60.5, -4.], REACH));
        assert!(!plant(false).reaches([12., 67.5, -4.], REACH));
        assert!(plant(true).reaches([12., 68.5, -4.], REACH));
        assert!(!plant(true).reaches([12., 61.5, -4.], REACH));
    }
}
