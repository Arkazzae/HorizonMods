//! Saplings hang from a roof and grow into trees that come down from it.
use super::{
    HUES, Layout,
    room::{At, Hue, Kindling, Luck, Room, SIX, Tile, Tree},
};
use crate::{cave::Cave, place::Place};
use mod_api::*;

/// One random tick in so many lets a sapling grow, as with the trees of the game.
const GROWS: i32 = 7;
/// Half the width and the height of the room that a tree is drawn in.
const HALF: i32 = 14;
const HIGH: i32 = 26;
/// The shortest and the longest tree.
const LONG: [i32; 2] = [8, 17];

pub fn register(r: &mut dyn Registrar) {
    for (name, hue) in HUES.into_iter().zip(super::room::HUES) {
        let key = r.block_key(&format!("deepwild:{name}_crystal_sapling"));
        r.block_part(key, Sapling(hue));
    }
}

struct Sapling(Hue);

/// A small tree with its sapling at the origin, as blocks and where they go.
fn tree(hue: Hue, long: i32, seed: i32) -> Vec<(At, Tile)> {
    let roof = HIGH - 1;
    let mut room = Room::new([HALF * 2 + 1, HIGH, HALF * 2 + 1], Tile::Air, Luck(seed));
    // The roof takes in the roots, which only run along it in a cave.
    for (x, z) in (0..=HALF * 2).flat_map(|x| (0..=HALF * 2).map(move |z| (x, z))) {
        room.set([x, roof, z], Tile::Stone);
    }
    let long = f64::from(long);
    let size = long * if hue == Hue::Rose { 0.44 } else { 0.35 };
    room.tree(&Tree { hue, x: HALF, z: HALF, long, size }, roof);
    room.fringe();
    let [w, h, l] = room.size;
    let cells = (0..w).flat_map(|x| (0..h).flat_map(move |y| (0..l).map(move |z| [x, y, z])));
    let mut kindling = Kindling::default();
    cells
        .map(|at| (at, room.get(at)))
        .filter(|(_, tile)| !matches!(tile, Tile::Air | Tile::Stone))
        .map(|(at, tile)| (at, kindling.light(at, tile).unwrap_or(tile)))
        .map(|([x, y, z], tile)| ([x - HALF, y - roof + 1, z - HALF], tile))
        .collect()
}

/// A roll of the level's own dice, below `n`.
pub fn roll(level: &mut dyn LevelRandomHost, n: i32) -> i32 {
    let Some(mut random) = level.random() else { return 0 };
    let rolled = random.next_int_bound(n).unwrap_or_default();
    level.set_random(random);
    rolled
}
/// Whether a tree may grow into a cell.
pub fn free(level: &dyn LevelHost, pos: At) -> bool {
    let name = level.block_state(pos).and_then(|state| level.state_block(state));
    matches!(name, Some("minecraft:air" | "minecraft:cave_air"))
}

impl Sapling {
    /// Grows as long as there is room below, or not at all.
    fn grow(&self, level: &mut dyn LevelWriteHost, BlockPos { x, y, z }: BlockPos) -> Option<()> {
        let depth = (1..=LONG[1] + 3).take_while(|d| free(level, [x, y - d, z])).count() as i32;
        let long = (depth - 3).min(LONG[1]);
        if long < LONG[0] {
            return None;
        }
        let less = roll(level, (long - LONG[0]).min(4) + 1);
        let seed = roll(level, i32::MAX);
        let tree = tree(self.0, long - less, seed);
        let place = Place { seed: 0, origin: [0; 3], turn: 0 };
        level.set_block([x, y, z], level.block_state_id("minecraft:air")?, BlockUpdateFlags::CLIENTS);
        let mut placed = std::collections::HashSet::new();
        // Whatever grows on something comes after it.
        let (small, big): (Vec<_>, Vec<_>) = tree.into_iter().partition(|(_, tile)| matches!(tile.dark(), Tile::Small(..)));
        for ([a, b, c], tile) in big.into_iter().chain(small) {
            let at = [x + a, y + b, z + c];
            if let Tile::Small(_, _, way) = tile.dark() {
                let side = SIX[usize::from(way)];
                if !placed.contains(&[at[0] - side[0], at[1] - side[1], at[2] - side[2]]) {
                    continue;
                }
            }
            // Roots need the roof above them.
            let root = b == 0 && [a, c] != [0, 0];
            if !free(level, at) || root && free(level, [at[0], at[1] + 1, at[2]]) {
                continue;
            }
            let (name, properties) = Layout::block(tile, false, place);
            let properties: Vec<_> = properties.iter().map(|(key, value)| format!("{key}={value}")).collect();
            let state = level.block_state_id(&format!("{name}[{}]", properties.join(",")));
            if let Some(state) = state
                && level.set_block(at, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
            {
                placed.insert(at);
            }
        }
        Some(())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        if roll(level, GROWS) == 0 {
            self.grow(level, e.pos);
        }
        Flow::Continue
    }
    fn is_valid_bonemeal_target(&self, _: LevelSide, _: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        Some(true)
    }
    fn is_bonemeal_success(&self, level: &mut dyn LevelRandomHost, e: &mut IsBonemealSuccessEvent) {
        e.success = roll(level, 9) < 4;
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, e: &mut PerformBonemealEvent) {
        self.grow(level, e.pos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crystal::room::{self, Axis};

    #[test]
    fn trees_hang_from_their_sapling() {
        for hue in room::HUES {
            for (long, seed) in (LONG[0]..=LONG[1]).flat_map(|long| [1, 7, 4321].map(|seed| (long, seed))) {
                let tree = tree(hue, long, seed);
                assert!(tree.contains(&([0; 3], Tile::Log(hue, Axis::Y))), "{hue:?} {long}");
                // An acacia leans from the start.
                let next = |at: &At| at[1] == -1 && at[0].abs() <= 1 && at[2].abs() <= 1;
                assert!(tree.iter().any(|(at, tile)| next(at) && matches!(tile, Tile::Log(..))), "{hue:?} {long}");
                assert!(tree.iter().all(|([_, y, _], _)| (-LONG[1] - 5..=0).contains(y)), "{hue:?} {long}");
                let crown = tree.iter().filter(|(_, tile)| tile.dark() == Tile::Crystal(hue)).count();
                assert!(crown > 20, "{hue:?} {long}: {crown}");
            }
        }
    }
}
