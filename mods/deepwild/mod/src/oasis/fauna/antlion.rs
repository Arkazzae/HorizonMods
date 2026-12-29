//! The Antlion waits at the bottom of a funnel of loose sand. Whoever steps into it slides down to its jaws, unless they
//! sneak. It also eats meat that falls to it, and three meals later it has wings.
use super::*;

/// How wide its funnel is, and how close its jaws need somebody.
const FUNNEL: f64 = 7.;
const JAWS: f64 = 1.9;
/// Half the width of a player.
const PLAYER: f64 = 0.3;
/// Ticks: throwing sand, a bite and when it hits, and the rest after it, which is the chance to climb out.
const TOSS: i64 = 40;
const BITE: i64 = 24;
const HITS: i64 = 7;
const RESTS: i64 = 50;
const HARM: f32 = 5.;
/// How much of the way to the middle a thrown load of sand takes somebody along, in blocks a tick.
const PULL: f64 = 0.09;
const MEALS: usize = 3;
const FED: &str = "deepwild.fed.";
/// It wants nothing for so long after a meal, and this is how long its change takes.
const DIGESTS: i64 = 300;
/// One piece after another.
const CHEWS: i64 = 60;
const CHANGES: i64 = 120;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Lurk,
    Toss(i64),
    Bite(i64),
    /// Without a funnel it creeps about.
    Creep(i64),
    Change(i64),
}
#[derive(Clone, Copy, Default)]
pub struct Antlion {
    act: Act,
    /// It lets everybody go until then.
    calm: i64,
}

/// Somebody in the funnel: how the sand carries them to the middle.
fn slide(from: Point, to: Point) -> Option<[f64; 2]> {
    let [x, z] = [to[0] - from[0], to[2] - from[2]];
    let far = x.hypot(z);
    (far < FUNNEL && far > 0.6 && (-1.5..5.5).contains(&(from[1] - to[1]))).then(|| [x / far * PULL, z / far * PULL])
}
/// The blocks that somebody of this width stands on or in. Loose sand is lower than a block, so feet can be in it, and on
/// a step of the funnel only the edge of them may be.
fn underfoot([x, y, z]: Point, half: f64) -> impl Iterator<Item = Pos> {
    let corners = [[-half, -half], [-half, half], [half, -half], [half, half]];
    corners.into_iter().flat_map(move |[a, c]| [y, y - 1.].map(|y| block([x + a, y, z + c])))
}
fn on_loose_sand(h: &dyn ServerHost, l: LevelRef, pos: Point, half: f64) -> bool {
    underfoot(pos, half).any(|at| mobs::name(h, l, at).is_some_and(|name| name == "deepwild:loose_sand"))
}
fn is_meat(h: &dyn ServerHost, stack: &ItemStack) -> bool {
    let tag = Identifier::parse("minecraft:meat").ok().and_then(|id| h.tags().key(&id));
    tag.and_then(|tag| h.tags().is_in_tag(stack.item(), tag)) == Some(true)
}

impl Antlion {
    fn prey<'a>(&self, h: &dyn ServerHost, b: &Body, players: &'a [Player]) -> Option<&'a Player> {
        let caught = players.iter().filter(|p| {
            let away = distance(p.pos, b.pos);
            p.prey && (away < JAWS || (!p.quiet && slide(p.pos, b.pos).is_some() && on_loose_sand(h, b.l, p.pos, PLAYER)))
        });
        caught.min_by(|x, y| distance(x.pos, b.pos).total_cmp(&distance(y.pos, b.pos)))
    }
    /// Takes one piece of meat that lies in front of it. `true` once it had enough.
    fn eats(&mut self, h: &mut dyn ServerHost, b: &Body) -> Option<bool> {
        let near = b.l.entities_in(h, b.pos.map(|n| n - 1.6), b.pos.map(|n| n + 1.6))?;
        let (e, item, meat) = near.into_iter().find_map(|e| {
            let item = h.item_entity(e)?;
            let stack = item.stack(h).filter(|stack| is_meat(h, stack))?;
            Some((e, item, stack))
        })?;
        match meat.shrink(1) {
            Some(rest) => {
                let _ = item.set_stack(h, rest);
            }
            None => {
                e.discard(h);
            }
        }
        b.shows(h, "bite");
        b.says(h, "antlion.eat", 1.);
        self.calm = b.now + DIGESTS;
        let had = b.e.tags(h).unwrap_or_default().iter().filter(|tag| tag.starts_with(FED)).count();
        b.e.add_tag(h, &format!("{FED}{had}"));
        Some(had + 1 >= MEALS)
    }
}
/// Down the slope of a funnel to its middle, which has loose sand below and higher on every side.
fn bottom(from: Pos, loose: impl Fn(Pos) -> bool) -> Option<Pos> {
    let mut at = from;
    if !loose([at[0], at[1] - 1, at[2]]) {
        return None;
    }
    for _ in 0..8 {
        let [x, y, z] = at;
        let sides = (-1..=1).flat_map(|a| (-1..=1).map(move |c| [x + a, y - 1, z + c]));
        let Some(next) = sides.into_iter().find(|side| !loose(*side) && loose([side[0], y - 2, side[2]])) else { break };
        at = next;
    }
    let [x, y, z] = at;
    let slope = [[3, 0], [-3, 0], [0, 3], [0, -3]].into_iter().all(|[a, c]| loose([x + a, y, z + c]) || loose([x + a, y + 1, z + c]));
    slope.then_some(at)
}
/// Sand flies around it.
fn throw(h: &mut dyn ServerHost, b: &Body, count: i32) {
    let [x, y, z] = b.pos;
    b.dusts(h, Dust::Sand, [x, y + 0.8, z], 0.7, count);
}

impl Animal for Antlion {
    const SETTLER: Settler =
        Settler { id: "deepwild:antlion", biome: super::super::ID, size: [0.98, 0.8], apart: 7., most: 1, above: 12 };
    fn herd() -> &'static Herd<Self> {
        static HERD: Herd<Antlion> = Mutex::new(BTreeMap::new());
        &HERD
    }
    fn busy(&self) -> bool {
        matches!(self.act, Act::Start | Act::Toss(_) | Act::Bite(_))
    }
    fn seat(h: &dyn ServerHost, l: LevelRef, floor: Pos, _: i32) -> Option<Point> {
        let loose = |at| mobs::name(h, l, at).is_some_and(|name| name == "deepwild:loose_sand");
        bottom(floor, loose).map(middle)
    }
    fn step(&mut self, h: &mut dyn ServerHost, b: &Body, players: &[Player]) -> Option<()> {
        // A funnel keeps it in its place.
        let home = on_loose_sand(h, b.l, b.pos, 0.);
        match self.act {
            Act::Start => {
                b.wakes(h, "red", 3);
                self.act = Act::Creep(b.now);
            }
            Act::Change(until) => {
                if b.now % 10 < 5 {
                    throw(h, b, 6);
                }
                if b.now >= until {
                    let dimension = b.l.dimension().id(h)?.to_string();
                    let [x, y, z] = b.pos;
                    throw(h, b, 40);
                    b.says(h, "antlion.emerge", 1.);
                    h.summon(&dimension, Lacewing::SETTLER.id, [x, y + 1.2, z], Compound::new());
                    b.e.discard(h);
                }
            }
            Act::Toss(until) => {
                let Some(prey) = self.prey(h, b, players) else {
                    b.shows(h, "lurk");
                    self.act = Act::Lurk;
                    return Some(());
                };
                b.faces(h, prey.pos);
                if distance(prey.pos, b.pos) < JAWS {
                    b.shows(h, "bite");
                    self.act = Act::Bite(b.now + BITE);
                    return Some(());
                }
                // Every load of sand carries along whoever stands in it.
                for p in players.iter().filter(|p| p.prey && !p.quiet) {
                    if !on_loose_sand(h, b.l, p.pos, PLAYER) {
                        continue;
                    }
                    let (Some([x, z]), Some(was)) = (slide(p.pos, b.pos), p.entity.velocity(h)) else { continue };
                    p.who.set_velocity(h, [was[0] * 0.5 + x, was[1].min(0.), was[2] * 0.5 + z]);
                }
                if b.now % 20 == 8 {
                    throw(h, b, 14);
                    b.says(h, "antlion.toss", 0.9);
                }
                if b.now >= until {
                    self.act = Act::Toss(b.now + TOSS);
                }
            }
            Act::Bite(until) => {
                if until - b.now == BITE - HITS
                    && let Some(p) = players.iter().find(|p| p.prey && distance(p.pos, b.pos) < JAWS + 0.5)
                    && p.entity.hurt(h, "minecraft:mob_attack", HARM, Some(b.e), Some(b.e)) == Some(true)
                {
                    b.says(h, "antlion.bite", 1.);
                }
                if b.now >= until {
                    b.shows(h, "lurk");
                    self.calm = b.now + RESTS;
                    self.act = Act::Lurk;
                }
            }
            Act::Lurk | Act::Creep(_) => {
                if b.now >= self.calm - DIGESTS + CHEWS && self.eats(h, b) == Some(true) {
                    self.act = Act::Change(b.now + CHANGES);
                    return Some(());
                }
                if b.now >= self.calm
                    && let Some(prey) = self.prey(h, b, players)
                {
                    b.mob.stop(h);
                    b.faces(h, prey.pos);
                    b.shows(h, "toss");
                    self.act = Act::Toss(b.now + TOSS);
                    return Some(());
                }
                if home {
                    // A clip of a meal ends by itself.
                    if b.now >= self.calm - DIGESTS + BITE {
                        b.shows(h, "lurk");
                    }
                    self.act = Act::Lurk;
                } else if !matches!(self.act, Act::Creep(until) if b.now < until) {
                    b.shows(h, "");
                    let to = b.stroll(h, None, 3.);
                    b.mob.move_to(h, to, 0.8);
                    self.act = Act::Creep(b.now + 60 + i64::from(b.mix >> 22 & 63));
                }
            }
        }
        Some(())
    }
    fn splash(&mut self, h: &mut dyn ServerHost, b: &Body) -> bool {
        if matches!(self.act, Act::Start | Act::Change(_)) {
            return false;
        }
        b.mob.stop(h);
        b.shows(h, "");
        self.act = Act::Creep(b.now + 20);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sand_runs_to_the_middle() {
        let at = [0., 0., 0.];
        let [x, z] = slide([4., 2., 3.], at).unwrap();
        assert!(x < 0. && z < 0. && (x.hypot(z) - PULL).abs() < 1e-9);
        assert_eq!(slide([0.2, 0., 0.], at), None, "somebody at the bottom stays there");
        assert_eq!(slide([FUNNEL + 1., 2., 0.], at), None);
        assert_eq!(slide([2., 9., 0.], at), None, "somebody on a ledge above");
    }

    #[test]
    fn somebody_on_the_edge_of_a_step_stands_on_it() {
        let at = [4.9, 0.5, 1.2];
        assert!(underfoot(at, PLAYER).any(|b| b == [5, 0, 1]), "held up by the block beside");
        assert!(underfoot(at, 0.).all(|b| b[0] == 4 && b[2] == 1));
        assert!(underfoot([4.5, 1., 1.5], PLAYER).any(|b| b == [4, 0, 1]), "on top of a whole block");
    }

    #[test]
    fn a_funnel_leads_to_its_middle() {
        // Solid below, and its walls rise by one block for every block away from the middle.
        let loose = |[x, y, z]: Pos| y < f64::from(x).hypot(f64::from(z)).round().min(5.) as i32;
        let at = |x: i32, z: i32| [x, f64::from(x).hypot(f64::from(z)).round() as i32, z];
        for from in [at(4, 1), at(-2, -3), at(0, 5), at(0, 0)] {
            assert_eq!(bottom(from, loose), Some([0, 0, 0]), "{from:?}");
        }
        assert_eq!(bottom([20, 5, 0], loose), None, "flat sand is no funnel");
    }

    #[test]
    fn a_bite_lasts_as_long_as_its_clip() {
        let model = crate::models::all().find(|m| m.id == "antlion").unwrap();
        assert_eq!((model.clips[model.clip("bite").unwrap()].seconds * 20.).round() as i64, BITE);
        const { assert!(HITS < BITE) }
    }
}
