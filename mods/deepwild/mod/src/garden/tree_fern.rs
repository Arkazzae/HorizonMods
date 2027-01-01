//! Tree ferns outside the gardens: young fronds that grow into one, leaves that fall with the trunk and bark that comes off.
use super::{
    layout::{At, Tile, tree_fern},
    plants::{CROWN, FIDDLEHEADS, TREE_FRONDS, TURNS},
};
use crate::crystal::saplings::{free, roll};
use mod_api::*;
use std::collections::HashMap;

pub const LOG: &str = "deepwild:tree_fern_log";
const STRIPPED: &str = "deepwild:stripped_tree_fern_log";
/// The lowest and the highest trunk.
const HIGH: [i32; 2] = [3, 7];
/// Leaves this far from a log fall, as with the trees of the game.
const LOOSE: u8 = 7;

pub fn register(r: &mut dyn Registrar) {
    let log = r.block_key(LOG);
    r.block_part(log, Log);
    let leaves = r.block_key(CROWN);
    r.block_part(leaves, Leaves);
}

/// How many steps every leaf is away from the trunk.
fn steps(tree: &[(At, Tile)]) -> HashMap<At, u8> {
    let mut steps: HashMap<At, u8> = tree.iter().filter(|(_, tile)| *tile == Tile::FernLog).map(|(at, _)| (*at, 0)).collect();
    for step in 1..LOOSE {
        for (at, tile) in tree {
            let near = |(other, far): (&At, &u8)| *far == step - 1 && (0..3).map(|i| (at[i] - other[i]).abs()).sum::<i32>() == 1;
            if *tile == Tile::FernLeaves && !steps.contains_key(at) && steps.iter().any(near) {
                steps.insert(*at, step);
            }
        }
    }
    steps
}

/// Grows as high as there is room, or not at all.
pub fn grow(level: &mut dyn LevelWriteHost, BlockPos { x, y, z }: BlockPos) -> Option<()> {
    let room = (1..=HIGH[1] + 1).take_while(|up| free(level, [x, y + up, z])).count() as i32;
    let most = room - 1;
    if most < HIGH[0] {
        return None;
    }
    let high = HIGH[0] + roll(level, most - HIGH[0] + 1);
    if ![[1, 0], [0, 1], [-1, 0], [0, -1]].iter().all(|[a, b]| free(level, [x + a, y + high, z + b])) {
        return None;
    }
    let world = |[a, b, c]: At| [x + a, y + b, z + c];
    let mut tree = Vec::new();
    for (at, tile) in tree_fern(high) {
        let fits = match tile {
            Tile::FernLog => true,
            Tile::FernTip => tree.last() == Some(&([at[0], at[1] + 1, at[2]], Tile::FernLeaves)) && free(level, world([at[0], at[1] - 1, at[2]])),
            _ => true,
        };
        if fits && (at == [0; 3] || free(level, world(at))) {
            tree.push((at, tile));
        }
    }
    let steps = steps(&tree);
    let turn = TURNS[roll(level, 4) as usize];
    let crest = ([0, if high > 4 { high + 2 } else { high + 1 }, 0], format!("{FIDDLEHEADS}[turn={turn}]"));
    let blocks = tree.iter().map(|(at, tile)| {
        let state = match tile {
            Tile::FernLog => format!("{LOG}[axis=y]"),
            Tile::FernTip => TREE_FRONDS.to_string(),
            _ => format!("{CROWN}[persistent=false,distance={}]", steps.get(at).unwrap_or(&LOOSE)),
        };
        (*at, state)
    });
    for (at, state) in blocks.chain([crest]) {
        if let Some(state) = level.block_state_id(&state) {
            level.set_block(world(at), state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
    }
    Some(())
}

struct Log;

#[mod_api::horizon_part]
impl BlockPart for Log {
    fn tool_modified_state(&self, h: &dyn Host, e: &mut ToolModifiedStateEvent<'_>) -> Flow {
        if e.tool.ability == ToolAbility::AxeStrip
            && let Some(log) = h.block_state_string(e.state)
        {
            *e.final_state = h.block_state_id(&log.replace(LOG, STRIPPED));
        }
        Flow::Continue
    }
}

struct Leaves;

#[mod_api::horizon_part]
impl BlockPart for Leaves {
    /// The lowest leaves touch the crown only at a corner, where the game doesn't look for a log. They stay as long as
    /// the leaf they hang from does.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let BlockPos { x, y, z } = e.pos;
        let holds = |at: At| {
            let state = level.block_state(at)?;
            Some(match level.state_block(state)? {
                LOG => true,
                CROWN => level.state_property(state, "distance")? != "7",
                _ => false,
            })
        };
        let held = (0..27).any(|i| holds([x + i % 3 - 1, y + i / 3 % 3 - 1, z + i / 9 - 1]) == Some(true));
        if held { Flow::Cancel } else { Flow::Continue }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_leaf_has_a_hold() {
        for high in HIGH[0]..=HIGH[1] {
            let tree = tree_fern(high);
            let steps = steps(&tree);
            let leaves: Vec<_> = tree.iter().filter(|(_, tile)| *tile == Tile::FernLeaves).map(|(at, _)| *at).collect();
            assert_eq!(tree.iter().filter(|(_, tile)| *tile == Tile::FernLog).count() as i32, high);
            for at in &leaves {
                let corner = |(other, _): (&At, &u8)| (0..3).all(|i| (at[i] - other[i]).abs() <= 1);
                assert!(steps.contains_key(at) || steps.iter().any(corner), "{high}: {at:?} would fall");
            }
            // Ends of fronds come right after their leaf.
            for pair in tree.windows(2).filter(|pair| pair[1].1 == Tile::FernTip) {
                let [x, y, z] = pair[1].0;
                assert_eq!(pair[0], ([x, y + 1, z], Tile::FernLeaves));
            }
        }
    }
}
