//! A grown Antlion. It rests by day, and at night it dances over the water and visits the plants, whose fruit ripens then.
use super::*;

const SPEED: f64 = 0.2;
const SHY: f64 = 3.;
/// It flies to one place for so long at most.
const LONGEST: i64 = 120;
/// How far it finds a prickly pear, and how long after one it looks for the next.
const SEES: i32 = 9;
const VISITS: i64 = 300;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    Dance(Point, i64),
    /// To a prickly pear without fruit.
    Visit(Pos, i64),
    /// Down to the ground.
    Land(Pos, i64),
    Rest,
}
#[derive(Clone, Copy, Default)]
pub struct Lacewing {
    act: Act,
    visits: i64,
}

fn is_bare(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    l.block_property(h, at, "ripe").as_deref() == Some("false")
}
/// A prickly pear without fruit close by.
fn flower(h: &dyn ServerHost, b: &Body) -> Option<Pos> {
    let [x, y, z] = block(b.pos);
    let near = (-SEES..=SEES).flat_map(|a| (-SEES..=SEES).map(move |c| [a, c]));
    let mut near: Vec<_> = near.collect();
    near.sort_by_key(|[a, c]| a * a + c * c);
    near.into_iter().flat_map(|[a, c]| (-5..=1).map(move |up| [x + a, y + up, z + c])).find(|at| is_bare(h, b.l, *at))
}

impl Lacewing {
    fn dances(&mut self, h: &mut dyn ServerHost, b: &Body, from: Option<Point>) {
        b.e.set_no_gravity(h, true);
        b.shows(h, "fly");
        // Over the pool if there is one, and in short loops everywhere else.
        let pool = water(h, b.l, b.pos, b.mix).filter(|_| from.is_none()).map(middle);
        let [x, y, z] = pool.unwrap_or_else(|| {
            let to = b.away(from, 4.);
            // Close to the ground, wherever that is.
            ground(h, b.l, block([to[0], to[1] - 6., to[2]]), 9).map_or([to[0], to[1] - 1., to[2]], |(at, _)| middle(at))
        });
        self.act = Act::Dance([x, y + 0.8 + f64::from(b.mix >> 18 & 15) / 8., z], b.now + LONGEST);
    }
    fn lands(&mut self, h: &mut dyn ServerHost, b: &Body) {
        let to = (0..6).find_map(|i| sand(h, b.l, Body { mix: b.mix.rotate_left(i * 5), ..*b }.away(None, 4. + f64::from(i) * 2.), 12));
        match to {
            Some(to) => self.act = Act::Land(to, b.now + LONGEST * 2),
            None => self.dances(h, b, None),
        }
    }
}

impl Animal for Lacewing {
    const SETTLER: Settler =
        Settler { id: "deepwild:lacewing", biome: super::super::ID, size: [0.6, 0.45], apart: 48., most: 2, above: 12 };
    fn herd() -> &'static Herd<Self> {
        static HERD: Herd<Lacewing> = Mutex::new(BTreeMap::new());
        &HERD
    }
    fn busy(&self) -> bool {
        self.act != Act::Rest
    }
    fn seat(h: &dyn ServerHost, l: LevelRef, floor @ [x, y, z]: Pos, _: i32) -> Option<Point> {
        let [a, b, c] = middle(floor);
        (mobs::name(h, l, [x, y - 1, z])? == "minecraft:water").then_some([a, b + 1., c])
    }
    fn step(&mut self, h: &mut dyn ServerHost, b: &Body, players: &[Player]) -> Option<()> {
        let night = super::super::plants::is_night();
        if self.act == Act::Rest
            && let Some(from) = b.threat(players, SHY).map(|p| p.pos).or(b.hit.then_some(b.pos))
        {
            b.says(h, "lacewing.flutter", 0.6);
            self.dances(h, b, Some(from));
            return Some(());
        }
        match self.act {
            Act::Start => {
                b.wakes(h, "red", 3);
                self.visits = b.now + i64::from(b.mix >> 9 & 255);
                self.dances(h, b, None);
            }
            Act::Dance(to, until) => {
                if !b.flies(h, to, SPEED) && b.now < until {
                    return Some(());
                }
                if !night {
                    self.lands(h, b);
                } else if b.now >= self.visits
                    && let Some(at) = flower(h, b)
                {
                    self.act = Act::Visit(at, b.now + LONGEST);
                } else {
                    // Without a plant around it looks again later.
                    self.visits = self.visits.max(b.now + 100);
                    self.dances(h, b, None);
                }
            }
            Act::Visit(at, until) => {
                let [x, y, z] = middle(at);
                let there = b.flies(h, [x, y + 1.1, z], SPEED);
                if there && is_bare(h, b.l, at) {
                    let ripe = h.block_state_id("deepwild:prickly_pear[ripe=true]")?;
                    let _ = b.l.set_block(h, at, ripe, BlockUpdateFlags::CLIENTS);
                    b.dusts(h, Dust::Pollen, [x, y + 0.8, z], 0.3, 5);
                }
                if there || b.now >= until {
                    self.visits = b.now + VISITS;
                    self.dances(h, b, None);
                }
            }
            Act::Land(to, until) => {
                if b.flies(h, middle(to), SPEED) || b.e.on_ground(h) == Some(true) {
                    b.e.set_no_gravity(h, false);
                    b.e.set_velocity(h, [0., -0.05, 0.]);
                    b.shows(h, "idle");
                    self.act = Act::Rest;
                } else if b.now >= until {
                    self.dances(h, b, None);
                }
            }
            Act::Rest if night => {
                b.says(h, "lacewing.flutter", 0.5);
                self.dances(h, b, None);
            }
            Act::Rest => {}
        }
        Some(())
    }
    fn splash(&mut self, h: &mut dyn ServerHost, b: &Body) -> bool {
        if self.act == Act::Rest {
            self.dances(h, b, None);
        }
        false
    }
}
