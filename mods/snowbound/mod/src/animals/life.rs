use crate::{models::Model, raw_fish::raw_fish, rng::Rng};

pub const SECOND: i64 = 20;
pub const MINUTE: i64 = 60 * SECOND;
pub const LIMIT: usize = 24;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Husky,
    Reindeer,
}
impl Kind {
    pub fn from(id: &str) -> Option<Self> {
        match id {
            "snowbound:husky" => Some(Self::Husky),
            "snowbound:reindeer" => Some(Self::Reindeer),
            _ => None,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Husky => "snowbound:husky",
            Self::Reindeer => "snowbound:reindeer",
        }
    }
    pub fn food(self) -> &'static str {
        match self {
            Self::Husky => "snowbound:dog_food",
            Self::Reindeer => "minecraft:sweet_berries",
        }
    }
    pub fn accepts(self, item: &str) -> bool {
        self.food() == item
            || match self {
                Self::Husky => {
                    raw_fish(item)
                        || matches!(
                            item,
                            "minecraft:bone"
                                | "minecraft:cod"
                                | "minecraft:salmon"
                                | "foodandfestivities:husky_ration"
                        )
                }
                Self::Reindeer => item == "minecraft:wheat",
            }
    }
}

impl Kind {
    pub fn coats(self) -> &'static [&'static str] {
        Model::find(self.id().split_once(':').unwrap().1)
            .unwrap()
            .skins
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Genes {
    pub pace: f32,
    pub coat: usize,
}
impl Genes {
    pub fn wild(kind: Kind, rng: &mut Rng) -> Self {
        Self {
            pace: rng.range(0.86, 1.06),
            coat: rng.below(kind.coats().len()),
        }
    }
    fn inherit(self, other: Self, rng: &mut Rng) -> Self {
        let pace = (self.pace + other.pace) * 0.5 + rng.range(-0.04, 0.04);
        Self {
            pace: if pace > 1.18 {
                2.36 - pace
            } else if pace < 0.82 {
                1.64 - pace
            } else {
                pace
            },
            coat: if rng.chance(0.5) {
                self.coat
            } else {
                other.coat
            },
        }
    }
}

// Absolute game ticks let unloaded animals grow without rewriting NBT each tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub owner: Option<u128>,
    pub meals: i64,
    pub next_meal: i64,
    pub grown: i64,
    pub love: i64,
    pub rest: i64,
    pub fur: i64,
    pub stay: bool,
    pub genes: Genes,
}
impl Default for State {
    fn default() -> Self {
        Self {
            owner: None,
            meals: 0,
            next_meal: 0,
            grown: 0,
            love: 0,
            rest: 0,
            fur: 0,
            stay: false,
            genes: Genes { pace: 1., coat: 0 },
        }
    }
}
impl State {
    pub fn rideable(self, owner: u128, now: i64) -> bool {
        self.owner == Some(owner) && self.grown <= now
    }
    pub fn feed(
        &mut self,
        kind: Kind,
        owner: u128,
        food: &str,
        now: i64,
        hurt: bool,
        herd: usize,
    ) -> Result<&'static str, &'static str> {
        if self.owner.is_none() && kind.accepts(food) {
            if self.next_meal > now {
                return Err("rest");
            }
            self.meals += 1;
            self.next_meal = now + 20 * SECOND;
            if self.meals >= if kind == Kind::Husky { 4 } else { 3 } {
                self.owner = Some(owner);
                return Ok("tamed");
            }
            return Ok("trust");
        }
        if self.owner != Some(owner)
            || (food != kind.food()
                && !(kind == Kind::Husky && food == "foodandfestivities:husky_ration"))
        {
            return Err("rest");
        }
        if hurt {
            return Ok("heal");
        }
        if self.grown > now {
            self.grown = (self.grown - 2 * MINUTE).max(now);
            return Ok("grow");
        }
        if self.love > now || self.rest > now {
            return Err("rest");
        }
        if herd >= LIMIT {
            return Err("crowded");
        }
        self.love = now + 30 * SECOND;
        Ok("love")
    }
    pub fn mate(&mut self, other: &mut Self, now: i64, rng: &mut Rng) -> Option<Self> {
        if self.owner.is_none()
            || self.owner != other.owner
            || [&*self, &*other]
                .iter()
                .any(|s| s.grown > now || s.rest > now || s.love <= now)
        {
            return None;
        }
        let genes = self.genes.inherit(other.genes, rng);
        for parent in [&mut *self, other] {
            parent.love = 0;
            parent.rest = now + 5 * MINUTE;
        }
        Some(Self {
            genes,
            owner: self.owner,
            grown: now + 20 * MINUTE,
            ..Self::default()
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trust_and_family() {
        for kind in [Kind::Husky, Kind::Reindeer] {
            let mut a = State::default();
            let food = kind.food();
            let mut t = 0;
            for _ in 0..if kind == Kind::Husky { 3 } else { 2 } {
                assert_eq!(a.feed(kind, 1, food, t, false, 1), Ok("trust"));
                assert!(a.feed(kind, 1, food, t + 1, false, 1).is_err());
                t += 20 * SECOND;
            }
            assert_eq!(a.feed(kind, 1, food, t, false, 1), Ok("tamed"));
            assert!(a.rideable(1, t) && !a.rideable(2, t));
            assert_eq!(a.feed(kind, 1, food, t, true, 2), Ok("heal"));
            assert_eq!(a.feed(kind, 1, food, t, false, 24), Err("crowded"));
            assert_eq!(a.feed(kind, 1, food, t, false, 2), Ok("love"));
            let mut b = a;
            b.owner = Some(2);
            let mut rng = Rng::new(1);
            assert!(a.mate(&mut b, t, &mut rng).is_none());
            b.owner = Some(1);
            let mut pup = a.mate(&mut b, t, &mut rng).unwrap();
            assert!(a.mate(&mut b, t, &mut rng).is_none());
            assert!(a.feed(kind, 1, food, t + MINUTE, false, 2).is_err());
            assert!(!pup.rideable(1, t));
            assert_eq!(pup.feed(kind, 1, food, t, false, 3), Ok("grow"));
            assert!(!pup.rideable(1, t + 18 * MINUTE - 1));
            assert!(pup.rideable(1, t + 18 * MINUTE));
        }
    }
    #[test]
    fn calves_inherit_only_natural_coats() {
        let mut rng = Rng::new(8);
        let mut seen = [false; 3];
        for _ in 0..256 {
            let a = Genes::wild(Kind::Reindeer, &mut rng);
            let b = Genes::wild(Kind::Reindeer, &mut rng);
            let calf = a.inherit(b, &mut rng);
            assert!([a.coat, b.coat].contains(&calf.coat));
            seen[calf.coat] = true;
        }
        assert!(seen.into_iter().all(|s| s));
    }

    #[test]
    fn pups_inherit_parent_coat_and_bounded_pace() {
        let mut rng = Rng::new(10);
        let mut seen = [false; 7];
        for _ in 0..1000 {
            let a = Genes::wild(Kind::Husky, &mut rng);
            let b = Genes::wild(Kind::Husky, &mut rng);
            let c = a.inherit(b, &mut rng);
            assert!([a.coat, b.coat].contains(&c.coat));
            assert!((0.82..=1.18).contains(&c.pace));
            seen[c.coat] = true;
        }
        assert!(seen.into_iter().all(|s| s));
    }
}

#[test]
fn any_raw_catch_wins_a_dog_over() {
    for fish in ["minecraft:cod", "angler:vendace", "angler:burbot"] {
        let mut dog = State::default();
        assert_eq!(dog.feed(Kind::Husky, 1, fish, 0, false, 1), Ok("trust"));
        assert!(!Kind::Reindeer.accepts(fish));
    }
    assert!(!Kind::Husky.accepts("angler:precooked_trout"));
    assert!(!Kind::Husky.accepts("angler:bait"));
}

#[test]
fn trail_ration_is_food_for_owned_dogs_only() {
    let mut dog = State {
        owner: Some(1),
        ..Default::default()
    };
    let ration = "foodandfestivities:husky_ration";
    assert!(!Kind::Reindeer.accepts(ration));
    assert_eq!(dog.feed(Kind::Husky, 1, ration, 0, true, 1), Ok("heal"));
    assert_eq!(dog.feed(Kind::Husky, 2, ration, 0, true, 1), Err("rest"));
}
