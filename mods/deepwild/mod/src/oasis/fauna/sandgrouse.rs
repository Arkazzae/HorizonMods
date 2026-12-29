//! The Sandgrouse drinks at the pool, soaks its feathers and carries the water away over the dunes. Its trail of drops
//! leads whoever is lost back to the water.
use super::*;

/// Ticks: a drink, a bath, and how long its feathers stay wet.
const DRINKS: i64 = 60;
const SOAKS: i64 = 96;
const WET: i64 = 500;
const SHY: f64 = 6.;
const SPEED: f64 = 0.34;
/// It gives up a flight after so long.
const LONGEST: i64 = 260;
/// How high over both ends of its way it flies.
const HIGH: f64 = 4.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Roam(i64),
    /// To the ground there, until this tick at most. `true` if it is going to drink.
    Fly(Pos, i64, bool),
    Drink(i64),
    Soak(i64),
}
#[derive(Clone, Copy, Default)]
pub struct Sandgrouse {
    act: Act,
    thirsty: i64,
    /// Water drips from it until then.
    wet: i64,
}

impl Sandgrouse {
    fn starts(&mut self, h: &mut dyn ServerHost, b: &Body, to: Pos, drinks: bool) {
        b.mob.stop(h);
        b.e.set_no_gravity(h, true);
        b.shows(h, "fly");
        b.says(h, "sandgrouse.fly", 0.8);
        let up = b.e.velocity(h).unwrap_or_default();
        b.e.set_velocity(h, [up[0], 0.35, up[2]]);
        self.act = Act::Fly(to, b.now + LONGEST, drinks);
    }
    /// Somewhere on sand, away from what frightened it.
    fn flees(&mut self, h: &mut dyn ServerHost, b: &Body, from: Option<Point>) -> bool {
        let to = (0..6).find_map(|i| {
            let try_ = Body { mix: b.mix.rotate_left(i * 5), ..*b };
            sand(h, b.l, try_.away(from.filter(|_| i < 4), 10. + f64::from(i % 3) * 4.), 9)
        });
        to.is_some_and(|to| {
            self.starts(h, b, to, false);
            true
        })
    }
    fn walks(&mut self, h: &mut dyn ServerHost, b: &Body) {
        b.shows(h, "");
        let to = b.stroll(h, None, 2. + f64::from(b.mix >> 20 & 3));
        b.mob.move_to(h, to, 0.9);
        self.act = Act::Roam(b.now + 50 + i64::from(b.mix >> 22 & 63));
    }
}
/// Where to steer now: up first, and down only over the goal.
fn course(pos: Point, to: Point) -> Point {
    let far = (to[0] - pos[0]).hypot(to[2] - pos[2]);
    if far < 2.5 { to } else { [to[0], to[1] + HIGH.min(far * 0.6), to[2]] }
}

impl Animal for Sandgrouse {
    const SETTLER: Settler =
        Settler { id: "deepwild:sandgrouse", biome: super::super::ID, size: [0.5, 0.75], apart: 48., most: 4, above: 12 };
    fn herd() -> &'static Herd<Self> {
        static HERD: Herd<Sandgrouse> = Mutex::new(BTreeMap::new());
        &HERD
    }
    fn busy(&self) -> bool {
        matches!(self.act, Act::Start | Act::Fly(..))
    }
    fn seat(h: &dyn ServerHost, l: LevelRef, floor @ [x, y, z]: Pos, _: i32) -> Option<Point> {
        is_sand(&mobs::name(h, l, [x, y - 1, z])?).then(|| middle(floor))
    }
    fn step(&mut self, h: &mut dyn ServerHost, b: &Body, players: &[Player]) -> Option<()> {
        if b.now < self.wet && b.now % 4 == 0 && matches!(self.act, Act::Fly(..) | Act::Roam(_)) {
            b.dusts(h, Dust::Drops, b.pos, 0.15, 1);
        }
        if !matches!(self.act, Act::Start | Act::Fly(..))
            && let Some(from) = b.threat(players, SHY).map(|p| p.pos).or(b.hit.then_some(b.pos))
            && self.flees(h, b, Some(from))
        {
            return Some(());
        }
        match self.act {
            Act::Start => {
                b.wakes(h, "hen", 2);
                b.e.set_no_gravity(h, false);
                self.thirsty = b.now + 200 + i64::from(b.mix >> 9 & 511);
                self.act = Act::Roam(b.now + 20);
            }
            Act::Fly(to, until, drinks) => {
                let goal = middle(to);
                let there = b.flies(h, course(b.pos, goal), SPEED);
                let far = (goal[0] - b.pos[0]).hypot(goal[2] - b.pos[2]);
                // On the last blocks it spreads its wings and glides.
                b.shows(h, if far < 5. && b.pos[1] > goal[1] + 0.8 { "glide" } else { "fly" });
                let down = far < 1. && (there || b.e.on_ground(h) == Some(true));
                if down || b.now >= until {
                    b.e.set_no_gravity(h, false);
                    b.e.set_velocity(h, [0., -0.1, 0.]);
                    if down && drinks {
                        b.shows(h, "drink");
                        b.says(h, "sandgrouse.drink", 0.7);
                        if let Some(pool) = water(h, b.l, b.pos, 0).filter(|pool| distance(middle(*pool), b.pos) < 5.) {
                            b.faces(h, middle(pool));
                        }
                        self.act = Act::Drink(b.now + DRINKS);
                    } else {
                        self.walks(h, b);
                    }
                }
            }
            Act::Roam(until) | Act::Drink(until) | Act::Soak(until) if b.now < until => {}
            Act::Drink(_) => {
                b.shows(h, "soak");
                b.says(h, "sandgrouse.soak", 0.8);
                self.act = Act::Soak(b.now + SOAKS);
            }
            Act::Soak(_) => {
                self.wet = b.now + WET;
                self.thirsty = b.now + 1200 + i64::from(b.mix >> 9 & 1023);
                let bank = water(h, b.l, b.pos, b.mix).map(middle);
                if !self.flees(h, b, bank) {
                    self.walks(h, b);
                }
            }
            Act::Roam(_) => {
                if b.now >= self.thirsty
                    && let Some(bank) = bank(h, b)
                {
                    self.starts(h, b, bank, true);
                } else {
                    // Without water around it asks again later.
                    self.thirsty = self.thirsty.max(b.now + 100);
                    self.walks(h, b);
                }
            }
        }
        Some(())
    }
    fn splash(&mut self, h: &mut dyn ServerHost, b: &Body) -> bool {
        !matches!(self.act, Act::Start | Act::Fly(..)) && !self.flees(h, b, None)
    }
}
/// The dry block at the water that is on its side.
fn bank(h: &dyn ServerHost, b: &Body) -> Option<Pos> {
    let pool = water(h, b.l, b.pos, b.mix)?;
    let [x, _, z] = middle(pool);
    let far = (b.pos[0] - x).hypot(b.pos[2] - z).max(1e-3);
    let [a, c] = [(b.pos[0] - x) / far, (b.pos[2] - z) / far];
    (1..24).find_map(|n| sand(h, b.l, [x + a * f64::from(n), f64::from(pool[1]), z + c * f64::from(n)], 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_flies_over_dunes_and_lands_from_above() {
        let to = [20., 5., 0.];
        assert_eq!(course([0., 5., 0.], to), [20., 5. + HIGH, 0.]);
        assert_eq!(course([18., 9., 0.], to), to);
    }

    #[test]
    fn clips_fit_its_visits() {
        let model = crate::models::all().find(|m| m.id == "sandgrouse").unwrap();
        let ticks = |name| (model.clips[model.clip(name).unwrap()].seconds * 20.).round() as i64;
        assert_eq!(DRINKS % ticks("drink"), 0);
        assert_eq!(SOAKS % ticks("soak"), 0);
    }
}
