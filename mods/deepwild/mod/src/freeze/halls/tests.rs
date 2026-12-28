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
    for kind in [Kind::Heart, Kind::Rift, Kind::Garden] {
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
                    let dy = if part == Pendant { 1 } else { -1 };
                    let support = plan[&shift(p, UP, dy)];
                    assert_ne!(support, Air);
                    assert!(!support.attached());
                    if matches!(part, Fern | Flower | Moss) {
                        assert!(matches!(support, Blue | Packed | Chalk | Echo));
                    }
                }
            }
            match kind {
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
                    for part in [Echo, Fern, Lamp, Flower, Moss, Crystal] {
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
