use super::*;

const CORNER: Pos = [-32, 0, -16];

// Solid, except for a walkable rim at Y=0 on the four chunk edges.
#[derive(Default)]
struct Glacier {
    protected: Option<Pos>,
    excluded: Option<Pos>,
}

impl Site for Glacier {
    fn tile(&mut self, p: Pos) -> Tile {
        if self.protected == Some(p) {
            return Tile::Other;
        }
        let [x, y, z] = p;
        if (0..5).contains(&y) && (matches!(x & 15, 0 | 15) || matches!(z & 15, 0 | 15)) {
            Tile::Air
        } else {
            Tile::Ice
        }
    }
    fn allowed(&mut self, p: Pos) -> bool {
        self.excluded != Some(p) && (p[0] & !15) == CORNER[0] && (p[2] & !15) == CORNER[2]
    }
}

#[test]
fn rotates_into_the_chunk_and_rejects_an_obstruction_before_writing() {
    for kind in [
        Kind::Heart,
        Kind::Rift,
        Kind::Garden,
        Kind::Lake,
        Kind::Glacier,
        Kind::Chasm,
    ] {
        let mut seen = Vec::new();
        for seed in 0..8 {
            let mut site = Glacier::default();
            let (f, plan) = locate(&mut site, CORNER, seed, kind).unwrap();
            assert_eq!(site.tile(f.at([0, 0, -7])), Tile::Air);
            assert!(plan.keys().all(|&p| site.allowed(f.at(p))));
            seen.push(f.inward);
            let p = f.at([0, 1, 1]);
            site.protected = Some(p);
            assert!(!fits(&mut site, f, &plan));
            site.protected = None;
            site.excluded = Some(p);
            assert!(!fits(&mut site, f, &plan));
        }
        assert!(SIDES.iter().all(|side| seen.contains(side)));
    }
}

#[test]
fn variants_have_sound_backing_paths_and_supported_details() {
    for seed in (0..24u32).map(|s| s.wrapping_mul(123456791)) {
        for kind in [Kind::Heart, Kind::Rift, Kind::Garden] {
            let plan = chamber(kind, seed);
            assert!(plan.values().filter(|&&b| b == Lamp).count() >= 3);
            for (&p, &part) in &plan {
                assert!(p[0].abs() <= 6 && p[2].abs() <= 6 && (-7..=10).contains(&p[1]));
                if part.attached() {
                    let support = plan[&shift(p, part.support(), 1)];
                    assert_ne!(support, Air);
                    assert!(!support.attached());
                    if matches!(part, Fern | Flower | Moss) {
                        assert!(matches!(support, Blue | Packed | Chalk | Echo));
                    }
                }
            }
            let plant = match kind {
                Kind::Garden => Mimosa,
                Kind::Heart => HeartBud,
                Kind::Rift => Fan,
                _ => unreachable!(),
            };
            assert!(plan.values().any(|&v| v == plant));
            match kind {
                Kind::Lake | Kind::Glacier | Kind::Chasm => unreachable!(),
                Kind::Heart => {
                    assert_eq!(plan[&[0, 1, -6]], Echo);
                    assert_eq!(plan[&[0, 1, -5]], Packed);
                    for x in 0..=1 {
                        for y in 0..=1 {
                            for z in -4..=-3 {
                                assert_eq!(plan[&[x, y, z]], Air);
                            }
                        }
                    }
                }
                Kind::Rift => {
                    for z in -6..=4 {
                        assert!(matches!(plan[&[0, -1, z]], Blue | Chalk | Packed));
                        assert!(plan[&[0, 0, z]] == Air);
                        assert_eq!(plan[&[0, 1, z]], Air);
                    }
                    assert_eq!(plan[&[0, -3, 0]], Air);
                    for [x, y, z] in [[1, -5, -1], [1, -4, -2], [2, -3, -2], [3, -2, -2]] {
                        assert_eq!(plan[&[x, y, z]], Blue);
                        for dy in 1..=2 {
                            assert_eq!(plan[&[x, y + dy, z]], Air);
                        }
                    }
                }
                Kind::Garden => {
                    for part in [Echo, Fern, Lamp, Flower, Moss, Crystal, Blossom] {
                        assert!(plan.values().any(|&b| b == part));
                    }
                    assert_eq!(plan[&[-3, 2, -1]], Packed);
                    for z in -6..=4 {
                        let y = if z <= 0 {
                            -1
                        } else if z <= 2 {
                            0
                        } else {
                            1
                        };
                        assert!(matches!(plan[&[0, y, z]], Blue | Packed));
                        for dy in 1..=2 {
                            assert_eq!(plan[&[0, y + dy, z]], Air);
                        }
                    }
                }
            }
        }
    }
}

struct Vault;
impl Site for Vault {
    fn tile(&mut self, p: Pos) -> Tile {
        if p[1] >= 0 { Tile::Ice } else { Tile::Air }
    }
    fn allowed(&mut self, p: Pos) -> bool {
        Glacier::default().allowed(p)
    }
}

#[test]
fn standalone_clusters_have_a_ceiling_and_only_grow_into_air() {
    let mut found = 0;
    for seed in 0..64 {
        let Some((frame, plan)) = growth(&mut Vault, CORNER, seed) else {
            continue;
        };
        let lamps = plan.values().filter(|&&v| v == Lamp).count();
        assert!((3..=7).contains(&lamps));
        assert_eq!(plan[&[0, 0, 0]], Lamp);
        assert_eq!(frame.center[1], 0);
        for (&p, &part) in &plan {
            assert!(Vault.allowed(frame.at(p)));
            if p != [0; 3] {
                assert_eq!(Vault.tile(frame.at(p)), Tile::Air);
            }
            if part == Pendant {
                assert_eq!(plan[&shift(p, UP, 1)], Lamp);
            }
        }
        found += 1;
    }
    assert!(found > 48);
}

struct IceBank;

impl Site for IceBank {
    fn tile(&mut self, [x, y, z]: Pos) -> Tile {
        if y >= 0 && (!(2..14).contains(&(x & 15)) || !(2..14).contains(&(z & 15))) {
            Tile::Air
        } else {
            Tile::Ice
        }
    }
    fn allowed(&mut self, p: Pos) -> bool {
        Glacier::default().allowed(p)
    }
}

#[test]
fn clefts_only_open_at_the_mouth_and_keep_an_ice_shell() {
    use std::collections::BTreeSet;

    let mut directions = BTreeSet::new();
    for seed in 0..96 {
        let mut site = IceBank;
        let Some((frame, plan)) = clefts::find(&mut site, CORNER, seed) else {
            continue;
        };
        let (again, repeated) = clefts::find(&mut site, CORNER, seed).unwrap();
        assert_eq!(frame.center, again.center);
        assert_eq!(frame.inward, again.inward);
        assert_eq!(plan, repeated);
        directions.insert(frame.inward);
        assert_eq!(site.tile(frame.center), Tile::Air);
        assert_eq!(site.tile(shift(frame.center, UP, 1)), Tile::Air);
        let mut reached = BTreeSet::new();
        let mut pending = vec![[0, 0, 1]];
        while let Some(p) = pending.pop() {
            if !reached.insert(p) {
                continue;
            }
            assert!(matches!(plan[&p], Air | Cocoon));
            if plan[&p] == Cocoon {
                assert!(!plan.contains_key(&shift(p, UP, 1)));
            }
            let world = frame.at(p);
            assert!(site.allowed(world));
            assert_eq!(site.tile(world), Tile::Ice);
            assert!((-2..=5).contains(&p[1]));
            assert!((1..=14).contains(&p[2]));
            for axis in [[1, 0, 0], UP, [0, 0, 1]] {
                for step in [-1, 1] {
                    let q = shift(p, axis, step);
                    if plan.contains_key(&q) {
                        pending.push(q);
                    } else if q[2] != 0 {
                        let wall = frame.at(q);
                        assert!(site.allowed(wall));
                        assert_eq!(site.tile(wall), Tile::Ice);
                    }
                }
            }
        }
        assert_eq!(reached.len(), plan.len());
        let length = plan.keys().map(|p| p[2]).max().unwrap();
        assert!(length >= 8);
        for z in 1..=length {
            for y in -2..=5 {
                assert!(plan.keys().filter(|p| p[1] == y && p[2] == z).count() <= 4);
            }
        }
    }
    assert_eq!(directions.len(), 4);
}

#[test]
fn clefts_reject_other_materials_and_a_wet_approach() {
    struct UnsafeBank(Tile);

    impl Site for UnsafeBank {
        fn tile(&mut self, p: Pos) -> Tile {
            let from_edge = (p[0] & 15)
                .min(15 - (p[0] & 15))
                .min((p[2] & 15).min(15 - (p[2] & 15)));
            match from_edge {
                0 | 1 if (0..=1).contains(&p[1]) => Tile::Air,
                1 if p[1] == 2 => self.0,
                4 => self.0,
                _ => Tile::Ice,
            }
        }
        fn allowed(&mut self, p: Pos) -> bool {
            Glacier::default().allowed(p)
        }
    }
    for tile in [Tile::Calcite, Tile::Other] {
        assert!(clefts::find(&mut UnsafeBank(tile), CORNER, 7).is_none());
    }
}

#[test]
fn ice_vaults_vary_and_have_walkable_returns_and_sealed_lakes() {
    use std::collections::BTreeSet;
    for kind in [Kind::Lake, Kind::Glacier, Kind::Chasm] {
        let mut footprints = BTreeSet::new();
        for seed in 0..64 {
            let plan = chamber(kind, seed);
            assert_eq!(plan, chamber(kind, seed));
            let solid = |p: Pos| {
                plan.get(&p)
                    .is_some_and(|&t| t != Air && !t.attached() && t != Water)
            };
            let free = |p: Pos| plan.get(&p).is_some_and(|&t| t == Air || t.attached());
            let mut seen = BTreeSet::new();
            let mut todo = vec![[0, 0, -6]];
            while let Some(p) = todo.pop() {
                if !seen.insert(p) {
                    continue;
                }
                assert!(free(p) && free(shift(p, UP, 1)) && solid(shift(p, UP, -1)));
                for d in SIDES {
                    for dy in -1..=1 {
                        let q = shift(shift(p, d, 1), UP, dy);
                        if free(q)
                            && free(shift(q, UP, 1))
                            && solid(shift(q, UP, -1))
                            && (dy <= 0 || free(shift(p, UP, 2)))
                            && (dy >= 0 || free(shift(q, UP, 2)))
                        {
                            todo.push(q);
                        }
                    }
                }
            }
            assert!(seen.iter().any(|p| p[2] >= 3), "{kind:?} {seed}");
            footprints.insert(seen.clone());
            assert!(plan.values().filter(|&&b| b == Lamp).count() >= 3);
            for (&p, &part) in &plan {
                assert!(p[0].abs() <= 6 && p[2].abs() <= 6 && (-7..=10).contains(&p[1]));
                if part.attached() {
                    assert!(solid(shift(p, part.support(), 1)));
                }
                if part == Water {
                    for d in SIDES.into_iter().chain([UP, [0, -1, 0]]) {
                        let next = shift(p, d, 1);
                        assert!(solid(next) || plan.get(&next) == Some(&Water));
                    }
                }
            }
            if kind == Kind::Lake {
                assert!(plan.values().any(|&v| v == Water));
                for x in [-4, 4] {
                    assert!((-2..=2).all(|z| seen.contains(&[x, 0, z])));
                }
            }
            if kind == Kind::Chasm {
                // All steps are reversible, including the climb from below the bridge.
                assert!((-3..=3).all(|x| seen.iter().any(|p| p[0] == x && p[1] <= -3)));
                assert!(seen.iter().any(|p| p[2] == 0 && p[1] == 0));
            }
        }
        assert!(footprints.len() > 8, "{kind:?}");
    }
}
