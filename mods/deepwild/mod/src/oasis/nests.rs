//! Brood Warrens lie under every land, so one can start right below an oasis. Where it starts follows from the seed of
//! the world, and an oasis takes no place that would cut into it.
use crate::warrens;
use mod_api::*;
use std::collections::HashMap;

/// The numbers of the structure set of the Brood Warrens.
const SPACING: i32 = 30;
const SEPARATION: i32 = 14;
const SALT: i64 = 66_120_953;
/// A nest that starts so many chunks away can still reach the oasis.
const REACH: i32 = 16;
/// Rock that has to stay between both.
const WALL: i32 = 2;

/// A column with its lowest and its highest block.
pub type Column = ([i32; 2], [i32; 2]);

/// The random numbers that the game places structures with.
struct Dice(u64);
impl Dice {
    const MASK: u64 = (1 << 48) - 1;
    const STEP: u64 = 0x5_DEEC_E66D;
    fn new(seed: i64) -> Self {
        Self((seed as u64 ^ Self::STEP) & Self::MASK)
    }
    /// For the first step of a structure in its chunk.
    fn of_chunk(seed: i64, [x, z]: [i32; 2]) -> Self {
        let mut dice = Self::new(seed);
        let [a, b] = [x, z].map(|n| i64::from(n).wrapping_mul(dice.long()));
        Self::new(a ^ b ^ seed)
    }
    fn next(&mut self, bits: u32) -> i32 {
        self.0 = self.0.wrapping_mul(Self::STEP).wrapping_add(11) & Self::MASK;
        (self.0 >> (48 - bits)) as u32 as i32
    }
    fn long(&mut self) -> i64 {
        (i64::from(self.next(32)) << 32).wrapping_add(i64::from(self.next(32)))
    }
    fn below(&mut self, bound: i32) -> i32 {
        if bound & (bound - 1) == 0 {
            return ((i64::from(bound) * i64::from(self.next(31))) >> 31) as i32;
        }
        loop {
            let roll = self.next(31);
            if let Some(from) = (roll - roll % bound).checked_add(bound - 1).map(|_| roll % bound) {
                return from;
            }
        }
    }
}

/// The chunk of a cell in which a structure set tries to start.
fn start(seed: i64, [x, z]: [i32; 2], spacing: i32, separation: i32, salt: i64) -> [i32; 2] {
    let [a, b] = [(x, 341_873_128_712), (z, 132_897_987_541)].map(|(n, by)| i64::from(n).wrapping_mul(by));
    let mut dice = Dice::new(a.wrapping_add(b).wrapping_add(seed).wrapping_add(salt));
    [x, z].map(|n| n * spacing + dice.below(spacing - separation))
}

/// The columns of all nests around a chunk.
pub fn around(context: &mut dyn GenerationContext) -> Vec<HashMap<[i32; 2], [i32; 2]>> {
    let (seed, chunk) = (context.seed(), context.chunk());
    let [xs, zs] = [chunk.x, chunk.z].map(|n| (n - REACH).div_euclid(SPACING)..=(n + REACH).div_euclid(SPACING));
    let starts = xs.flat_map(|x| zs.clone().map(move |z| start(seed, [x, z], SPACING, SEPARATION, SALT)));
    let near = starts.filter(|[x, z]| (x - chunk.x).abs().max((z - chunk.z).abs()) <= REACH);
    near.filter_map(|start| {
        let mut dice = Dice::of_chunk(seed, start);
        let (own, turn) = (dice.long(), dice.below(8));
        Some(warrens::columns(context, start, own, turn)?.into_iter().collect())
    })
    .collect()
}
/// Whether something of a cave would lie in a nest or right next to it.
pub fn meets(nest: &HashMap<[i32; 2], [i32; 2]>, mut cave: impl Iterator<Item = Column>) -> bool {
    cave.any(|(at, [low, high])| nest.get(&at).is_some_and(|[from, to]| low <= to + WALL && high >= from - WALL))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_are_where_the_game_has_them() {
        // Read in the game with /locate, seed 5.
        assert_eq!(start(5, [4, -5], SPACING, SEPARATION, SALT), [127, -136]);
        assert_eq!(start(5, [5, -8], 18, 12, 91_542_873), [92, -141]);
        assert_eq!(start(5, [5, -5], 16, 10, 40_917_263), [80, -79]);
    }

    #[test]
    fn numbers_match_the_structure_set() {
        let set = include_str!("../../data/deepwild/worldgen/structure_set/brood_warrens.json");
        for (key, value) in [("salt", SALT), ("spacing", SPACING.into()), ("separation", SEPARATION.into())] {
            assert!(set.contains(&format!("\"{key}\": {value},")), "{key}");
        }
    }

    #[test]
    fn a_cave_meets_a_nest_only_where_both_are() {
        let nest = HashMap::from([([3, 4], [-50, -30])]);
        let meets = |at, low, high| meets(&nest, [(at, [low, high])].into_iter());
        assert!(meets([3, 4], -40, 0) && meets([3, 4], -28, 0));
        assert!(!meets([3, 4], -27, 0) && !meets([3, 5], -40, 0));
    }
}
