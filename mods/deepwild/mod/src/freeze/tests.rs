use super::*;
use std::collections::{HashMap, HashSet};

// Local coordinates in a negative chunk, with an ice floor at y = -1,
// an exposed wall at z = 3 and a wall of stone beyond the chamber.
struct Room {
    overrides: HashMap<Pos, Tile>,
    height: i32,
    edge: i32,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            overrides: HashMap::new(),
            height: 10,
            edge: 16,
        }
    }
}

const CORNER: Pos = [-32, 0, -16];
const NORTH: Pos = [0, 0, -1];
fn abs([x, y, z]: Pos) -> Pos {
    [x + CORNER[0], y, z + CORNER[2]]
}

impl Site for Room {
    fn tile(&mut self, pos: Pos) -> Tile {
        if let Some(tile) = self.overrides.get(&pos) {
            return *tile;
        }
        let [_, y, z] = pos;
        if y >= self.height {
            Tile::Other
        } else if y < 0 || z - CORNER[2] <= 3 {
            Tile::Ice
        } else {
            Tile::Air
        }
    }

    fn allowed(&mut self, [x, _, z]: Pos) -> bool {
        (0..self.edge).contains(&(x - CORNER[0])) && (0..16).contains(&(z - CORNER[2]))
    }
}

#[test]
fn bounded_connected_and_reproducible() {
    let mut viable = 0;
    for n in 0..256_u32 {
        let seed = n.wrapping_mul(15796103);
        let mut room = Room::default();
        let edits = survey(&mut room, CORNER, seed);
        assert_eq!(edits, survey(&mut room, CORNER, seed));
        if edits.is_empty() {
            continue;
        }
        viable += 1;
        let mut written = HashSet::new();
        let mut veins: Vec<Vec<Pos>> = vec![];
        let echo: HashSet<Pos> = edits
            .iter()
            .filter(|(_, kind)| *kind == Addition::Echo)
            .map(|(pos, _)| *pos)
            .collect();
        for (pos, kind) in edits {
            assert!(written.insert(pos));
            assert!(room.allowed(pos));
            if kind == Addition::Echo {
                assert_eq!(room.tile(pos), Tile::Ice);
                assert_eq!(room.tile(shift(pos, NORTH, -1)), Tile::Air);
                let adjacent = |p: &Pos| {
                    (p[0] - pos[0]).abs() + (p[1] - pos[1]).abs() + (p[2] - pos[2]).abs() == 1
                };
                if let Some(vein) = veins.iter_mut().find(|vein| vein.iter().any(adjacent)) {
                    vein.push(pos);
                } else {
                    assert_eq!(pos[1], 1);
                    veins.push(vec![pos]);
                }
            } else if kind == Addition::Rim {
                assert_eq!(room.tile(pos), Tile::Ice);
                assert_eq!(room.tile(shift(pos, NORTH, -1)), Tile::Air);
                let next = [[1, 0, 0], [-1, 0, 0], UP, [0, -1, 0]];
                assert!(next.iter().any(|&side| echo.contains(&shift(pos, side, 1))));
            } else {
                assert_eq!(room.tile(pos), Tile::Air);
                assert!(floor(&mut room, pos));
            }
        }
        assert!((1..=3).contains(&veins.len()));
        assert!(
            veins
                .iter()
                .all(|v| (MIN_SIZE..=MAX_SIZE).contains(&v.len()))
        );
    }
    assert!(viable > 200);
}

#[test]
fn no_edits_outside_biome_or_in_low_or_flooded_caves() {
    let mut low = Room {
        height: 7,
        ..Room::default()
    };
    let mut excluded = Room {
        edge: 0,
        ..Room::default()
    };
    let mut wet = Room::default();
    for x in 0..16 {
        for z in 4..16 {
            wet.overrides.insert(abs([x, 0, z]), Tile::Other);
        }
    }
    for seed in 0..24 {
        for cave in [&mut low, &mut excluded, &mut wet] {
            assert!(survey(cave, CORNER, seed).is_empty());
        }
    }
}

#[test]
fn protect_existing_decorations_and_require_a_backed_anchor() {
    let mut site = Room::default();
    let feet = abs([7, 0, 4]);
    assert_eq!(vein(&mut site, feet, NORTH, MAX_SIZE, 1).len(), MAX_SIZE);
    for (pos, kind) in [
        ([7, 1, 3], Tile::Calcite),
        ([7, 1, 2], Tile::Air),
        ([7, 1, 4], Tile::Other),
        ([7, 2, 3], Tile::Other),
    ] {
        site.overrides.insert(abs(pos), kind);
        assert!(vein(&mut site, feet, NORTH, MAX_SIZE, 1).is_empty());
        site.overrides.clear();
    }
    site.edge = 7;
    assert!(vein(&mut site, feet, NORTH, MAX_SIZE, 1).is_empty());
}

#[test]
fn frost_patches_do_not_overwrite_crystals_or_repeat_a_write() {
    let mut site = Room::default();
    let feet = abs([7, 0, 4]);
    let crystal = abs([6, 0, 4]);
    site.overrides.insert(crystal, Tile::Other);
    let mut plan = Vec::new();
    decorate(&mut site, feet, NORTH, 1, &mut plan);
    assert!(!plan.is_empty());
    assert!(plan.iter().any(|(_, kind)| *kind == Addition::Flower));
    assert!(plan.iter().all(|(p, _)| *p != crystal && *p != feet));
    let before = plan.clone();
    decorate(&mut site, feet, NORTH, 1, &mut plan);
    assert_eq!(before, plan);
}
