//! A breadth-first wave. Only a successful break can expose another layer.
use super::*;
use std::collections::{HashSet, VecDeque};

const LIMIT: usize = 64;
const RADIUS: i32 = 8;
const PER_TICK: usize = 5;

pub(super) fn ore(name: &str) -> Option<&'static str> {
    let path = name.strip_prefix("minecraft:")?;
    match path.strip_prefix("deepslate_").unwrap_or(path) {
        "coal_ore" => Some("coal"),
        "copper_ore" => Some("copper"),
        "iron_ore" => Some("iron"),
        "gold_ore" => Some("gold"),
        "lapis_ore" => Some("lapis"),
        "redstone_ore" => Some("redstone"),
        "diamond_ore" => Some("diamond"),
        "emerald_ore" => Some("emerald"),
        _ => match path {
            "nether_quartz_ore" => Some("quartz"),
            "nether_gold_ore" => Some("nether_gold"),
            "ancient_debris" => Some("debris"),
            _ => None,
        },
    }
}

pub(super) struct Wave {
    ore: &'static str,
    origin: Pos,
    seen: HashSet<Pos>,
    pending: VecDeque<(Pos, u8)>,
    mined: usize,
    age: u8,
}

impl Wave {
    pub fn new(origin: Pos, ore: &'static str) -> Self {
        Self {
            ore,
            origin,
            seen: HashSet::from([origin]),
            pending: VecDeque::new(),
            mined: 1,
            age: 0,
        }
    }

    fn discover(&mut self, from: Pos, depth: u8, mut matches: impl FnMut(Pos) -> bool) {
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if self.mined + self.pending.len() >= LIMIT {
                        return;
                    }
                    let pos = [from[0] + dx, from[1] + dy, from[2] + dz];
                    if pos
                        .iter()
                        .zip(self.origin)
                        .all(|(&a, b)| (a - b).abs() <= RADIUS)
                        && self.seen.insert(pos)
                        && matches(pos)
                    {
                        self.pending.push_back((pos, depth));
                    }
                }
            }
        }
    }

    // Each layer gets two ticks to crack. Thick seams also share a per-tick budget.
    fn advance<W: ?Sized>(
        &mut self,
        world: &mut W,
        mut matches: impl FnMut(&W, Pos) -> bool,
        mut hit: impl FnMut(&mut W, Pos, u8) -> bool,
    ) -> bool {
        if self.age == 0 {
            self.discover(self.origin, 1, |q| matches(world, q));
            if self.pending.is_empty() || !hit(world, self.origin, 0) {
                return false;
            }
        }
        for _ in 0..PER_TICK {
            let Some(&(pos, depth)) = self.pending.front() else {
                break;
            };
            if depth * 2 > self.age {
                break;
            }
            self.pending.pop_front();
            if !matches(world, pos) || !hit(world, pos, depth) {
                return false;
            }
            self.mined += 1;
            self.discover(pos, depth + 1, |q| matches(world, q));
        }
        self.age += 1;
        !self.pending.is_empty()
    }

    pub fn tick(
        &mut self,
        h: &mut dyn ServerHost,
        p: PlayerRef,
        cut: &Cut,
        fx: &mut effects::Effects,
    ) -> bool {
        let kind = self.ore;
        let active = self.advance(
            h,
            |h, pos| {
                cut.level
                    .block_state(h, pos)
                    .and_then(|state| h.block_states().name(state.block()).ok().and_then(ore))
                    == Some(kind)
            },
            |h, pos, depth| {
                if depth == 0 {
                    fx.rubble.release(h, cut, cut.original, cut.origin);
                    return true;
                }
                let Some(state) = cut.level.block_state(h, pos) else {
                    return false;
                };
                if p.has_correct_tool_for_drops(h, state) != Some(true) || !cut.mine(h, p, pos) {
                    return false;
                }
                fx.rubble.release(h, cut, state, pos);
                true
            },
        );
        if active {
            for &(pos, depth) in self.pending.iter().take(PER_TICK * 2) {
                if p.may_interact(h, pos) == Some(true) {
                    let stage = if self.age >= depth * 2 { 9 } else { 4 };
                    fx.crack(h, cut.level, pos, stage);
                }
            }
        }
        active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_ore_pairs_cross_the_stone_boundary() {
        for mineral in [
            "diamond", "coal", "copper", "iron", "gold", "redstone", "lapis", "emerald",
        ] {
            let ore_id = format!("minecraft:{mineral}_ore");
            assert_eq!(ore(&ore_id), Some(mineral));
            assert_eq!(
                ore(&format!("minecraft:deepslate_{mineral}_ore")),
                ore(&ore_id)
            );
        }
        assert_ne!(ore("minecraft:nether_gold_ore"), ore("minecraft:gold_ore"));
        assert!(ore("minecraft:ancient_debris").is_some());
        assert!(ore("minecraft:nether_quartz_ore").is_some());
        for id in [
            "other:iron_ore",
            "minecraft:iron_block",
            "minecraft:stone",
            "minecraft:raw_copper_block",
        ] {
            assert!(ore(id).is_none());
        }
    }

    #[test]
    fn advances_through_corners_once_and_stops_at_vetoes_or_changed_blocks() {
        let mut world = HashSet::from([[1, 1, 1], [2, 2, 2], [3, 3, 3], [5, 5, 5]]);
        let mut wave = Wave::new([0; 3], "iron");
        let mut hits = vec![];
        let mut step = |w: &mut HashSet<Pos>| {
            wave.advance(
                w,
                |w, p| w.contains(&p),
                |w, p, depth| {
                    hits.push(p);
                    depth == 0 || depth != 2 && w.remove(&p)
                },
            )
        };
        assert!(step(&mut world));
        assert!(step(&mut world));
        assert!(world.contains(&[1, 1, 1]));
        assert!(step(&mut world));
        assert!(step(&mut world));
        assert!(!step(&mut world));
        assert_eq!(hits, [[0; 3], [1; 3], [2; 3]]);
        assert!(world.contains(&[3; 3]));

        let mut wave = Wave::new([1; 3], "iron");
        assert!(wave.advance(&mut world, |w, p| w.contains(&p), |_, _, _| true));
        world.clear();
        assert!(wave.advance(&mut world, |w, p| w.contains(&p), |_, _, _| panic!()));
        assert!(!wave.advance(&mut world, |w, p| w.contains(&p), |_, _, _| panic!()));
    }

    #[test]
    fn limits_include_the_first_block_and_bound_each_tick() {
        for (line, total) in [(true, RADIUS as usize + 1), (false, LIMIT)] {
            let mut wave = Wave::new([0; 3], "gold");
            let mut hits = HashSet::new();
            for _ in 0..100 {
                let before = hits.len();
                let more = wave.advance(
                    &mut hits,
                    |_, [x, y, z]| !line || x > 0 && y == 0 && z == 0,
                    |hits, p, _| {
                        assert!(hits.insert(p));
                        true
                    },
                );
                assert!(hits.len() - before <= PER_TICK);
                if !more {
                    break;
                }
            }
            assert_eq!(hits.len(), total);
        }
    }
}
