//! Identify a rooted tree before committing to any more breaks.
use super::*;
use std::collections::HashSet;

const MAX_LOGS: usize = 192;
const HEIGHT: i32 = 40;
const RADIUS: i32 = 6;

pub(super) fn wood(name: &str) -> Option<&str> {
    let species = name.strip_prefix("minecraft:")?.strip_suffix("_log")?;
    (!species.starts_with("stripped_")).then_some(species)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Trunk,
    Branch,
    Leaf,
    Ground,
    Other,
}
fn tree_cell(
    name: &str,
    species: &str,
    leaves: &str,
    property: impl Fn(&str, &str) -> bool,
) -> Cell {
    if wood(name) == Some(species) {
        return if property("axis", "y") {
            Cell::Trunk
        } else {
            Cell::Branch
        };
    }
    if (name == leaves
        || (species == "oak"
            && matches!(
                name,
                "minecraft:azalea_leaves"
                    | "minecraft:flowering_azalea_leaves"
                    // The lemon tree has a trunk of oak.
                    | "foodandfestivities:lemon_leaves"
            )))
        && property("persistent", "false")
    {
        return Cell::Leaf;
    }
    match name {
        "minecraft:grass_block"
        | "minecraft:dirt"
        | "minecraft:podzol"
        | "minecraft:coarse_dirt"
        | "minecraft:rooted_dirt"
        | "minecraft:mycelium"
        | "minecraft:moss_block"
        | "minecraft:pale_moss_block"
        | "minecraft:mud"
        | "minecraft:mangrove_roots"
        | "minecraft:muddy_mangrove_roots" => Cell::Ground,
        _ => Cell::Other,
    }
}

// Only the stem under the cut can add rooted columns to the search.
fn footprint([x, y, z]: Pos, mut at: impl FnMut(Pos) -> Cell) -> Option<Vec<Pos>> {
    let mut bottom = y;
    while bottom > y - HEIGHT && at([x, bottom - 1, z]) == Cell::Trunk {
        bottom -= 1;
    }
    if at([x, bottom - 1, z]) != Cell::Ground {
        return None;
    }
    let mut roots = vec![[x, bottom, z]];
    // A giant trunk has an entire 2x2 footprint, never a row of logs.
    for (dx, dz) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
        let others = [
            [x + dx, bottom, z],
            [x, bottom, z + dz],
            [x + dx, bottom, z + dz],
        ];
        if others
            .iter()
            .all(|&[a, b, c]| at([a, b, c]) == Cell::Trunk && at([a, b + 1, c]) == Cell::Trunk)
        {
            roots.extend(others);
            break;
        }
    }
    Some(roots)
}

// A diagonal step may reach the middle of a second tree, even when the
// ground rises between the two trunks. Trace it back to its own root.
fn separate_stem(
    [x, mut y, z]: Pos,
    bottom: i32,
    roots: &[Pos],
    mut at: impl FnMut(Pos) -> Cell,
) -> bool {
    while y > bottom && at([x, y - 1, z]) == Cell::Trunk {
        y -= 1;
    }
    if y == bottom {
        return !roots.contains(&[x, y, z]);
    }
    at([x, y - 1, z]) == Cell::Ground
}

// Reconstruct the removed log so the scan works for a cut above ground.
fn tree(origin: Pos, mut sample: impl FnMut(Pos) -> Cell) -> Vec<Pos> {
    let [x, _, z] = origin;
    let mut cache = HashMap::from([(origin, Cell::Trunk)]);
    let mut at = |pos| *cache.entry(pos).or_insert_with(|| sample(pos));
    let Some(roots) = footprint(origin, &mut at) else {
        return vec![];
    };
    let bottom = roots[0][1];
    // The roots identify the tree. Start the upward search at the cut so a
    // low fork cannot lead us into a second crown through the standing stump.
    let mut logs = if origin[1] == bottom {
        roots.clone()
    } else {
        vec![origin]
    };
    let mut visited: HashSet<_> = logs.iter().copied().collect();
    let mut leaves = 0;
    let mut i = 0;
    while let Some(&[a, b, c]) = logs.get(i) {
        i += 1;
        for dy in 0..=1 {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let pos = [a + dx, b + dy, c + dz];
                    if !visited.insert(pos) {
                        continue;
                    }
                    let [u, v, w] = pos;
                    match at(pos) {
                        Cell::Leaf => {
                            leaves += 1;
                            continue;
                        }
                        Cell::Trunk | Cell::Branch if v == bottom => continue,
                        Cell::Trunk
                            if (dx != 0 || dz != 0)
                                && separate_stem(pos, bottom, &roots, &mut at) =>
                        {
                            continue;
                        }
                        Cell::Trunk | Cell::Branch => {}
                        _ => continue,
                    }
                    if (u - x).abs() > RADIUS
                        || (w - z).abs() > RADIUS
                        || v - bottom >= HEIGHT
                        || logs.len() >= MAX_LOGS
                    {
                        return vec![];
                    }
                    logs.push(pos);
                }
            }
        }
    }
    if leaves < 4 || !logs.iter().any(|p| p[1] >= bottom + 2) {
        return vec![];
    }
    logs.retain(|p| *p != origin);
    logs
}

// Independent of the display budget. Stopping the support update in the
// middle of a spruce leaves even the inner leaves supported by stale distances.
const MAX_LEAVES: usize = 768;

fn faces([x, y, z]: Pos) -> [Pos; 6] {
    [
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y + 1, z],
        [x, y - 1, z],
        [x, y, z + 1],
        [x, y, z - 1],
    ]
}

// Vanilla support includes other species. A birch can stop cherry leaves
// from decaying, but only a surviving cherry owns part of a cherry crown.
// The depth is at most six and shared paths are checked once per budget.
fn has_competing_stem(
    pos: Pos,
    distance: u8,
    cache: &mut HashMap<(Pos, u8), bool>,
    at: &mut impl FnMut(Pos) -> Cell,
) -> bool {
    if let Some(&answer) = cache.get(&(pos, distance)) {
        return answer;
    }
    let found = faces(pos).into_iter().any(|q| match at(q) {
        Cell::Branch | Cell::Trunk => true,
        Cell::Leaf if distance > 1 => has_competing_stem(q, distance - 1, cache, at),
        _ => false,
    });
    cache.insert((pos, distance), found);
    found
}

// Distance in the leaf state counts faces. Starting at every log keeps the
// budget fair for tall trees and stops the scan at the edge of a crown.
fn crown(logs: &[Pos], mut natural: impl FnMut(Pos) -> bool) -> Vec<(Pos, u8)> {
    let Some(cut_y) = logs.iter().map(|p| p[1]).min() else {
        return vec![];
    };
    let mut seen: HashSet<_> = logs.iter().copied().collect();
    let mut queue: Vec<_> = logs.iter().map(|&p| (p, 0)).collect();
    let mut start = 0;
    for distance in 1..=6 {
        let end = queue.len();
        for i in start..end {
            for q in faces(queue[i].0) {
                if q[1] >= cut_y && seen.insert(q) && natural(q) {
                    queue.push((q, distance));
                    if queue.len() == logs.len() + MAX_LEAVES {
                        return queue.split_off(logs.len());
                    }
                }
            }
        }
        if queue.len() == end {
            break;
        }
        start = end;
    }
    queue.split_off(logs.len())
}

pub(super) fn fell(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    cut: &Cut,
    species: &str,
    fx: &mut effects::Effects,
) {
    let level = cut.level;
    let leaves = format!("minecraft:{species}_leaves");
    let cell = |h: &dyn Host, state: BlockState| {
        let meta = h.block_states();
        tree_cell(
            meta.name(state.block()).unwrap_or(""),
            species,
            &leaves,
            |k, v| state.property(&meta, k).ok().flatten() == Some(v),
        )
    };
    let mut logs = tree(cut.origin, |pos| {
        level
            .block_state(h, pos)
            .map_or(Cell::Other, |s| cell(h, s))
    });
    if logs.is_empty() {
        return;
    }
    let mut parts = vec![(cut.origin, cut.original)];
    for &pos in &logs {
        let Some(state) = level.block_state(h, pos) else {
            return;
        };
        if !matches!(cell(h, state), Cell::Trunk | Cell::Branch) || !cut.mine(h, p, pos) {
            // A partial cut never makes the standing portion appear to fall.
            return;
        }
        parts.push((pos, state));
    }
    logs.push(cut.origin);
    let wood_count = parts.len();
    detach_crown(h, level, p, &logs, cell, &mut parts);
    fx.fall(h, p.uuid(), cut, &parts, wood_count);
}

fn detach_crown(
    h: &mut dyn ServerHost,
    level: LevelRef,
    p: PlayerRef,
    logs: &[Pos],
    cell: impl Fn(&dyn Host, BlockState) -> Cell,
    parts: &mut Vec<(Pos, BlockState)>,
) {
    let mut foliage = crown(logs, |pos| {
        level
            .block_state(h, pos)
            .is_some_and(|s| cell(h, s) == Cell::Leaf)
            && p.may_interact(h, pos) == Some(true)
    });
    // Let the game recompute leaf support. Six passes exhaust the maximum
    // support distance. A neighbouring trunk keeps its own leaves attached.
    for _ in 0..6 {
        let mut changed = false;
        foliage.retain(|&(pos, _)| {
            let Some(state) = level.block_state(h, pos) else {
                return false;
            };
            if cell(h, state) != Cell::Leaf || !level.block_tick(h, pos) {
                return false;
            }
            changed |= Some(state) != level.block_state(h, pos);
            true
        });
        if !changed {
            break;
        }
    }
    // Resolve ownership before removing any foliage. Otherwise a previous
    // removal can sever a path through the canopy and change the next answer.
    let mut support = HashMap::new();
    let mut cells = HashMap::new();
    let mut at = |q| {
        *cells
            .entry(q)
            .or_insert_with(|| level.block_state(h, q).map_or(Cell::Other, |s| cell(h, s)))
    };
    foliage.retain(|&(pos, distance)| {
        level.block_state(h, pos).is_some_and(|s| {
            let remaining = s
                .property(&h.block_states(), "distance")
                .ok()
                .flatten()
                .and_then(|d| d.parse::<u8>().ok());
            remaining.is_some_and(|d| {
                d > distance || !has_competing_stem(pos, distance, &mut support, &mut at)
            })
        })
    });
    for (pos, _) in foliage {
        let Some(state) = level.block_state(h, pos) else {
            continue;
        };
        if cell(h, state) != Cell::Leaf
            || p.break_canceled(h, pos) != Some(false)
            || level.block_state(h, pos) != Some(state)
        {
            continue;
        }
        // Unsupported leaves roll their usual decay loot. Touching crowns
        // also contain leaves that would never decay due to the other tree.
        // Detach only our side of that seam with one empty-hand loot roll.
        let removed = if state.property(&h.block_states(), "distance") == Ok(Some("7")) {
            level.block_random_tick(h, pos)
                && level
                    .block_state(h, pos)
                    .is_some_and(|s| s.block() != state.block())
        } else {
            matches!(
                level.destroy_block_with_entity(h, pos, true, Some(p.entity()), None, false),
                Ok(Some(_))
            )
        };
        if removed {
            parts.push((pos, state));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cut_above_the_stump_includes_branches_but_skips_a_second_tree() {
        let logs = tree([0, 2, 0], |[x, y, z]| match (x, y, z) {
            (_, 0, _) => Cell::Ground,
            (0 | 2, 1..=5, 0) => Cell::Trunk,
            (1, 4, 0) => Cell::Branch,
            (_, 6, _) => Cell::Leaf,
            _ => Cell::Other,
        });
        assert!(logs.iter().all(|p| p[1] >= 2));
        assert!(logs.contains(&[1, 4, 0]));
        assert!(logs.contains(&[0, 5, 0]));
        assert!(logs.iter().all(|p| p[0] != 2 && *p != [0, 2, 0]));
    }

    #[test]
    fn cutting_above_a_fork_leaves_the_other_arm_and_stump() {
        let sample = |[x, y, z]: Pos| match (x, y, z) {
            (0, 0, 0) => Cell::Ground,
            (0, 1..=7, 0) | (3, 3..=7, 0) => Cell::Trunk,
            (1..=3, 2, 0) => Cell::Branch,
            (_, 8, _) => Cell::Leaf,
            _ => Cell::Other,
        };
        assert_eq!(tree([0, 4, 0], sample), [[0, 5, 0], [0, 6, 0], [0, 7, 0]]);
        assert!(tree([0, 1, 0], sample).contains(&[3, 7, 0]));
    }

    #[test]
    fn a_high_cut_does_not_follow_leaves_below_the_cut() {
        let leaves = crown(&[[0, 4, 0], [0, 5, 0]], |[x, _, z]| x == 1 && z == 0);
        assert!(leaves.contains(&([1, 4, 0], 1)));
        assert!(leaves.iter().all(|(p, _)| p[1] >= 4));
    }

    #[test]
    fn no_stripped_wood_decorative_leaves_bare_posts_or_oversized_builds() {
        assert_eq!(wood("minecraft:stripped_oak_log"), None);
        assert!(
            tree_cell(
                "minecraft:oak_leaves",
                "oak",
                "minecraft:oak_leaves",
                |_, _| false
            ) == Cell::Other
        );
        for height in [4, HEIGHT + 1] {
            assert!(
                tree([0, 1, 0], |[x, y, z]| match (x, y, z) {
                    (_, 0, _) => Cell::Ground,
                    (0, _, 0) if y <= height => Cell::Trunk,
                    (_, _, _) if y > HEIGHT => Cell::Leaf,
                    _ => Cell::Other,
                })
                .is_empty()
            );
        }
    }

    #[test]
    fn crown_follows_only_six_faces_and_has_a_budget() {
        let leaves = crown(&[[0; 3]], |[x, y, z]| {
            x > 0 && y == 0 && z == 0 || x == -1 && z == 1
        });
        assert_eq!(
            leaves,
            (1..=6).map(|x| ([x, 0, 0], x as u8)).collect::<Vec<_>>()
        );
        let trunk: Vec<_> = (0..20).map(|y| [0, y, 0]).collect();
        assert_eq!(crown(&trunk, |_| true).len(), MAX_LEAVES);
    }

    #[test]
    fn large_spruce_crown_includes_its_outer_layers() {
        let logs: Vec<_> = (0..24).map(|y| [0, y, 0]).collect();
        let foliage = crown(&logs, |[x, y, z]| {
            (7..24).contains(&y) && x.abs() + z.abs() <= 3
        });
        assert_eq!(foliage.len(), 17 * 24);
        assert!(foliage.contains(&([0, 23, 3], 3)));
    }

    #[test]
    fn a_tree_rooted_higher_on_the_hill_is_separate() {
        let logs = tree([0, 1, 0], |[x, y, z]| match (x, y, z) {
            (0, 0, 0) | (1, 2, 0) => Cell::Ground,
            (0, 1..=5, 0) | (1, 3..=5, 0) => Cell::Trunk,
            (_, 6, _) => Cell::Leaf,
            _ => Cell::Other,
        });
        assert_eq!(logs.len(), 4);
        assert!(logs.iter().all(|p| p[0] == 0));
    }

    #[test]
    fn touching_crowns_split_at_the_closest_trunk_and_leave_ties_standing() {
        let leaves = crown(&[[0; 3]], |[x, y, z]| {
            y == 0 && z == 0 && (1..6).contains(&x)
        });
        let mut support = HashMap::new();
        let owned: Vec<_> = leaves
            .into_iter()
            .filter(|&(p, d)| {
                !has_competing_stem(p, d, &mut support, &mut |[x, y, z]| match (x, y, z) {
                    (6, 0, 0) => Cell::Trunk,
                    (1..=5, 0, 0) => Cell::Leaf,
                    _ => Cell::Other,
                })
            })
            .map(|(p, _)| p[0])
            .collect();
        assert_eq!(owned, [1, 2]);
    }

    #[test]
    fn neighbouring_birch_does_not_keep_a_cherry_crown() {
        let mut cache = HashMap::new();
        let birch = tree_cell(
            "minecraft:birch_log",
            "cherry",
            "minecraft:cherry_leaves",
            |_, _| true,
        );
        let mut at = |[x, _, _]: Pos| if x.abs() == 1 { birch } else { Cell::Leaf };
        assert!(!has_competing_stem([0; 3], 6, &mut cache, &mut at));
    }

    #[test]
    fn giant_trunk_keeps_all_four_columns_below_the_cut() {
        let sample = |[x, y, z]: Pos| match (x, y, z) {
            (_, 0, _) => Cell::Ground,
            (0..=1, 1..=8, 0..=1) => Cell::Trunk,
            (_, 9, _) => Cell::Leaf,
            _ => Cell::Other,
        };
        for cut_y in [1, 2, 4, 7] {
            let logs = tree([1, cut_y, 1], sample);
            assert_eq!(logs.len() as i32, (9 - cut_y) * 4 - 1);
            assert!(logs.iter().all(|p| p[1] >= cut_y && *p != [1, cut_y, 1]));
        }
    }
}
