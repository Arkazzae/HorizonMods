//! Extra blocks always go through the player's normal break path, including
//! protection listeners, durability, loot tables and enchantments.
use crate::*;

type Pos = [i32; 3];
const MAX_LOGS: usize = 192;
const HEIGHT: i32 = 40;
const RADIUS: i32 = 6;

fn ripe(name: &str, age: Option<&str>) -> bool {
    match name {
        "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => age == Some("7"),
        "minecraft:beetroots" | "minecraft:nether_wart" => age == Some("3"),
        _ => false,
    }
}

fn field([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    (-2..=2).flat_map(move |dx| {
        (-2..=2).filter_map(move |dz| (dx != 0 || dz != 0).then_some([x + dx, y, z + dz]))
    })
}

fn wood(name: &str) -> Option<&str> {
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
                "minecraft:azalea_leaves" | "minecraft:flowering_azalea_leaves"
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

// Reconstruct the removed trunk, including a stump below the cut. Follow
// upward diagonals for bent trees. A neighbouring trunk rooted separately
// is never a branch, even where the crowns touch.
fn tree(origin: Pos, mut sample: impl FnMut(Pos) -> Cell) -> Vec<Pos> {
    let [x, y, z] = origin;
    let mut cache = HashMap::from([(origin, Cell::Trunk)]);
    let mut at = |pos| *cache.entry(pos).or_insert_with(|| sample(pos));
    let mut bottom = y;
    while bottom > y - HEIGHT && at([x, bottom - 1, z]) == Cell::Trunk {
        bottom -= 1;
    }
    if at([x, bottom - 1, z]) != Cell::Ground {
        return vec![];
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
    let mut logs = roots;
    let mut visited: HashSet<_> = logs.iter().copied().collect();
    let mut leaves = HashSet::new();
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
                    match at(pos) {
                        Cell::Leaf => {
                            leaves.insert(pos);
                        }
                        Cell::Trunk | Cell::Branch => {
                            let [u, v, w] = pos;
                            if v == bottom {
                                continue;
                            }
                            if (dx != 0 || dz != 0) && at(pos) == Cell::Trunk {
                                let mut base = v;
                                while base > bottom && at([u, base - 1, w]) == Cell::Trunk {
                                    base -= 1;
                                }
                                if !logs.contains(&[u, base, w])
                                    && (base == bottom || at([u, base - 1, w]) == Cell::Ground)
                                {
                                    continue;
                                }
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
                        _ => {}
                    }
                }
            }
        }
    }
    if leaves.len() < 4 || !logs.contains(&origin) || !logs.iter().any(|p| p[1] >= bottom + 2) {
        return vec![];
    }
    logs.retain(|p| *p != origin);
    logs
}

enum Kind {
    Tree(String),
    Crops,
}
impl Kind {
    fn permission(&self) -> &'static str {
        match self {
            Self::Tree(_) => "treecapitator",
            Self::Crops => "cropcapitator",
        }
    }
}

pub struct Harvest {
    level: LevelRef,
    origin: Pos,
    kind: Kind,
    tool: ItemKey,
    slot: usize,
}

fn mature(h: &dyn Host, state: BlockState) -> bool {
    let meta = h.block_states();
    ripe(
        meta.name(state.block()).unwrap_or(""),
        state.property(&meta, "age").ok().flatten(),
    )
}
impl Session {
    pub fn harvest(&mut self, h: &dyn ServerHost, e: &PlayerDestroyedBlockEvent) {
        let meta = h.block_states();
        let Ok(name) = meta.name(e.state.block()) else {
            return;
        };
        let (kind, suffix) = if let Some(species) = wood(name)
            && e.state.property(&meta, "axis") == Ok(Some("y"))
        {
            (Kind::Tree(species.into()), "_axe")
        } else if mature(h, e.state) {
            (Kind::Crops, "_hoe")
        } else {
            return;
        };
        if let Some(p) = h.acting_player()
            && p.is_creative(h) == Some(false)
            && p.entity().is_shift_key_down(h) == Some(false)
            && let Some(level) = p.entity().level(h)
            && let Some(slot) = p.selected_slot(h)
            && let Some(tool) = LivingRef::new(p.entity()).hand_item(h, Hand::Main)
            && tool.item().id(h).ends_with(suffix)
            && self.cfg().allows(p.uuid(), base(h, p), kind.permission())
        {
            self.harvests.entry(p.uuid()).or_insert(Harvest {
                level,
                origin: e.pos,
                kind,
                tool: tool.item(),
                slot,
            });
        }
    }

    pub fn harvest_tick(&mut self, h: &mut dyn ServerHost, level: LevelRef) {
        // Wait until the original break has charged its tool wear.
        for (id, job) in std::mem::take(&mut self.harvests) {
            let Some(p) = h.player(id) else { continue };
            if p.entity().level(h) != Some(job.level) {
                continue;
            }
            if job.level != level {
                self.harvests.insert(id, job);
                continue;
            }
            if p.is_creative(h) != Some(false)
                || p.is_spectator(h) != Some(false)
                || !self.cfg().allows(id, base(h, p), job.kind.permission())
                || compat::available(h, id).is_err()
                || compat::outside_encounter(h.dimension()).is_err()
            {
                continue;
            }
            let targets = match &job.kind {
                Kind::Tree(species) => {
                    let leaves = format!("minecraft:{species}_leaves");
                    let meta = h.block_states();
                    tree(job.origin, |pos| {
                        let Some(state) = level.block_state(h, pos) else {
                            return Cell::Other;
                        };
                        tree_cell(
                            meta.name(state.block()).unwrap_or(""),
                            species,
                            &leaves,
                            |k, v| state.property(&meta, k).ok().flatten() == Some(v),
                        )
                    })
                }
                Kind::Crops => field(job.origin).collect(),
            };
            for pos in targets {
                let Some(state) = level.block_state(h, pos) else {
                    continue;
                };
                let valid = match &job.kind {
                    Kind::Crops => mature(h, state),
                    Kind::Tree(species) => {
                        h.block_states().name(state.block()).ok().and_then(wood) == Some(species)
                    }
                };
                if !valid {
                    continue;
                }
                if p.selected_slot(h) != Some(job.slot)
                    || LivingRef::new(p.entity())
                        .hand_item(h, Hand::Main)
                        .map(|s| s.item())
                        != Some(job.tool)
                    || p.may_interact(h, pos) != Some(true)
                    || !p.destroy_block(h, pos, false)
                {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_ripe_crops_on_the_same_plane_in_the_five_by_five_patch() {
        let patch = field([1, 60, 2]).collect::<HashSet<_>>();
        assert_eq!(patch.len(), 24);
        assert!(patch.contains(&[-1, 60, 4]));
        assert!(!patch.contains(&[1, 60, 2]));
        assert!(!patch.contains(&[1, 61, 3]));
        assert!(!patch.contains(&[4, 60, 2]));
        for crop in ["wheat", "carrots", "potatoes"] {
            let id = format!("minecraft:{crop}");
            assert!(ripe(&id, Some("7")));
            assert!(!ripe(&id, Some("6")));
        }
        for crop in ["beetroots", "nether_wart"] {
            let id = format!("minecraft:{crop}");
            assert!(ripe(&id, Some("3")));
            assert!(!ripe(&id, Some("2")));
        }
        assert!(!ripe("minecraft:melon_stem", Some("7")));
    }

    #[test]
    fn cut_above_the_stump_includes_branches_but_skips_a_second_tree() {
        let logs = tree([0, 2, 0], |[x, y, z]| match (x, y, z) {
            (_, 0, _) => Cell::Ground,
            (0 | 2, 1..=5, 0) => Cell::Trunk,
            (1, 4, 0) => Cell::Branch,
            (_, 6, _) => Cell::Leaf,
            _ => Cell::Other,
        });
        assert!(logs.contains(&[0, 1, 0]));
        assert!(logs.contains(&[1, 4, 0]));
        assert!(logs.contains(&[0, 5, 0]));
        assert!(logs.iter().all(|p| p[0] != 2 && *p != [0, 2, 0]));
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
    fn full_giant_trunk_is_one_tree() {
        let logs = tree([0, 1, 0], |[x, y, z]| match (x, y, z) {
            (_, 0, _) => Cell::Ground,
            (0..=1, 1..=8, 0..=1) => Cell::Trunk,
            (_, 9, _) => Cell::Leaf,
            _ => Cell::Other,
        });
        assert_eq!(logs.len(), 31);
    }
}
