use std::hint::black_box;
use std::time::Instant;
extern crate self as pulse;

mod fast_hash;
use crate as horizon_client;
use fast_hash::FxHashMap;
type Key = (i32, i32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Pos {
    x: i32,
    y: i32,
    z: i32,
}
#[derive(Clone, Debug, PartialEq, Default)]
struct Ticks {
    comparator_outputs: FxHashMap<Pos, i32>,
    moving_pistons: Vec<(Pos, i32)>,
}
#[derive(Clone, Debug, PartialEq, Default)]
struct Tables {
    block_ticks: Ticks,
    hoppers: FxHashMap<(i32, i32, i32), i32>,
}
include!("filters.rs");
include!("light.rs");
const ALL_VISIBLE: u64 = (1 << 36) - 1;
mod before {
    use super::ALL_VISIBLE;
    include!("original.rs");
}
mod after {
    use super::ALL_VISIBLE;
    include!("patched.rs");
}

fn measure(label: &str, n: usize, mut run: impl FnMut(bool)) {
    let mut samples = [Vec::new(), Vec::new()];
    for i in 0..17 {
        for j in [i % 2, 1 - i % 2] {
            let time = Instant::now();
            for _ in 0..n {
                run(j == 1);
            }
            if i > 0 {
                samples[j].push(time.elapsed().as_nanos() as f64 / n as f64);
            }
        }
    }
    let [base, new] = samples.map(|mut v| {
        v.sort_by(f64::total_cmp);
        (v[7] + v[8]) / 2.0
    });
    println!("{label:26} {base:10.1} {new:10.1} ns   {:6.2}x", base / new);
}

mod section_mask;
use section_mask::SectionMask;
include!("dirty.rs");

pub struct World {
    height: usize,
    dirty_sections: DirtySections,
}
impl World {
    fn layout(&self) -> &Self {
        self
    }
    fn sections(&self) -> usize {
        self.height
    }
    // Pulse hands columns to the engine while the level has ghost blocks.
    fn light_changed_near_ghosts(&mut self, _: impl IntoIterator<Item = (i32, i32, i32)>) {}
}

fn tall_columns() {
    let mut cases = 0;
    for height in [1, 2, 24, 32, 63, 64, 65, 131, 215, 254] {
        let world = || World {
            height,
            dirty_sections: DirtySections::default(),
        };
        for stride in 1..=height + 1 {
            for start in [0, 1, height / 2, height - 1, height] {
                let changed: Vec<_> = (start..height).step_by(stride).collect();
                let mut a = world();
                let mut b = world();
                for data in [&mut a, &mut b] {
                    data.dirty_sections.insert((-18, 0, 9));
                }
                light_updated(&mut a, -17, 9, &changed);
                combined(&mut b, -17, 9, &changed);
                assert_eq!(a.dirty_sections.columns, b.dirty_sections.columns);
                cases += 1;
            }
        }
        if height == 215 || height == 24 {
            for n in [1, 8, height] {
                let changed: Vec<_> = (0..n).collect();
                let mut instance = world();
                measure(
                    &format!("remesh {n}/{height}"),
                    if n > 24 { 100 } else { 2000 },
                    |fast| {
                        instance.dirty_sections.clear();
                        let f = if fast { combined } else { light_updated };
                        black_box(f)(&mut instance, -17, 9, black_box(&changed));
                        black_box(&instance);
                    },
                );
            }
        }
    }
    println!("Verified {cases} remesh cases with pre-existing marks");
}

#[allow(dead_code)]
mod uploads;
use uploads::{chunk_map, mesher};
mod streaming {
    pub use crate::uploads::{PendingUploads, upload_mesh_bytes};
    include!("distance.rs");
}
#[allow(dead_code)]
mod columns;
#[allow(dead_code)]
mod integration;
#[allow(dead_code)]
mod light_rows;
mod metrics;
#[allow(dead_code)]
mod packets;
#[allow(dead_code)]
mod rendering;
#[allow(dead_code)]
mod visibility;

mod far {
    use crate::{self as horizon_client, black_box, fast_hash::FxHashSet, measure};

    struct Lod(bool);
    impl Lod {
        fn summarizes_arrivals(&self) -> bool {
            self.0
        }
    }
    struct Stream {
        center: (i32, i32),
        radius: i32,
    }
    struct World {
        light_edits: Vec<((i32, i32, i32), u32, u32)>,
    }
    pub(super) struct Game {
        lod: Option<Lod>,
        streaming: Stream,
        world: World,
        lod_observe: FxHashSet<(i32, i32)>,
    }
    include!("edits.rs");

    pub(super) fn check() {
        let mut cases = 0;
        for every in [false, true] {
            for run in [1, 8, 64, 4096, -4, -16, -32] {
                for count in [0, 1, 16, 215, 4096] {
                    let mut game = Game {
                        lod: Some(Lod(every)),
                        streaming: Stream {
                            center: (-2, 4),
                            radius: 12,
                        },
                        world: World {
                            light_edits: (0..count)
                                .map(|i| {
                                    let column = if run > 0 { i / run } else { i % -run };
                                    if run < 0 {
                                        let x = column % 4 - 15;
                                        let z = column / 4 - 2;
                                        return ((x * 16, i / -run - 2032, z * 16), 0, 1);
                                    }
                                    (
                                        (
                                            (column % 73 - 36) * 16 + i % 16,
                                            (i % 3440) - 2032,
                                            (column % 59 - 27) * 16,
                                        ),
                                        0,
                                        1,
                                    )
                                })
                                .collect(),
                        },
                        lod_observe: FxHashSet::default(),
                    };
                    game.lod_observe.insert((-42, 4));
                    game.observe_light_edits();
                    let expected = std::mem::take(&mut game.lod_observe);
                    game.lod_observe.insert((-42, 4));
                    lod_edits(&mut game);
                    assert_eq!(game.lod_observe, expected);
                    cases += 1;
                    if every && count == 4096 {
                        let label = if run > 0 {
                            format!("LOD 4096, run {run}")
                        } else {
                            format!("LOD 4096, cycle {}", -run)
                        };
                        measure(&label, 500, |optimized| {
                            game.lod_observe.clear();
                            if optimized {
                                lod_edits(black_box(&mut game))
                            } else {
                                black_box(&mut game).observe_light_edits()
                            }
                            black_box(&game.lod_observe);
                        });
                    }
                }
            }
        }
        println!("Verified {cases} LOD edit batches with and without near-column filtering");
    }
}

mod coverage;
mod entities;

fn main() {
    coverage::check();
    uploads::check();
    entities::check();
    far::check();
    let mut seed = 0x5D71B33Du32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for b in 0..=255 {
        for len in [0, 1, 7, 8, 63, 64, 65, 128, 2048, 2049] {
            let layer = vec![b; len];
            assert_eq!(uniform_light(&layer), uniform_nibble_layer(&layer));
        }
    }
    for i in 0..2048 {
        for value in [0, 0x55, 0xff] {
            let mut layer = [value; 2048];
            layer[i] ^= if i % 2 == 0 { 1 } else { 16 };
            assert_eq!(uniform_light(&layer), None);
        }
    }
    let mut rows = Vec::new();
    for i in 0..4096 {
        let p = i % 100;
        let mut section = [0u16; 256];
        for (r, mask) in section.iter_mut().enumerate() {
            for x in 0..16 {
                if (rand() >> 8) % 100 < p {
                    *mask |= 1 << x;
                }
            }
            if i % 7 == 0 && r < 16 {
                *mask = 0;
            }
            if i % 5 == 0 && r >= 240 {
                *mask = u16::MAX;
            }
        }
        rows.push(section);
    }
    let mut slope = [0u16; 256];
    for (r, m) in slope.iter_mut().enumerate() {
        if r / 16 > (r % 16) / 3 + 4 {
            *m = u16::MAX;
        }
    }
    let mut shaft = slope;
    for y in 0..16 {
        shaft[y * 16 + 12] |= 1 << 8;
    }
    let mut checker = [0; 256];
    for (r, m) in checker.iter_mut().enumerate() {
        *m = if (r / 16 + r % 16) % 2 == 0 {
            0x5555
        } else {
            0xaaaa
        };
    }
    let fixtures = [
        ("empty", [u16::MAX; 256]),
        ("solid", [0; 256]),
        ("slope", slope),
        ("shaft", shaft),
        ("cave", rows[145]),
        ("checker", checker),
    ];
    for (i, s) in rows
        .iter()
        .chain(fixtures.iter().map(|(_, s)| s))
        .enumerate()
    {
        assert_eq!(
            visibility::visibility_rows(s),
            before::visibility_rows(s),
            "mod section {i}"
        );
        assert_eq!(
            after::visibility_rows(s),
            before::visibility_rows(s),
            "section {i}"
        );
    }
    println!(
        "Verified {} section masks and 8704 light cases",
        rows.len() + fixtures.len()
    );
    println!("                              Horizon      Pulse");
    packets::check();
    tall_columns();
    for (name, row) in fixtures {
        measure(name, if name == "checker" { 100 } else { 1000 }, |fast| {
            let f = if fast {
                after::visibility_rows
            } else {
                before::visibility_rows
            };
            black_box(black_box(f)(black_box(&row)));
        });
    }
    let mut i = 0;
    measure("mixed sections", 2048, |fast| {
        let f = if fast {
            after::visibility_rows
        } else {
            before::visibility_rows
        };
        black_box(black_box(f)(black_box(&rows[i % 2048])));
        i += 1;
    });
    let mut layers = Vec::new();
    for i in 0..128 {
        let mut layer = [0xff; 2048];
        if i % 2 != 0 {
            layer[if i % 4 == 1 {
                1
            } else {
                rand() as usize % 2048
            }] = 0;
        }
        layers.push(layer);
    }
    let mut j = 0;
    measure("mixed light", 65536, |fast| {
        let f = if fast {
            uniform_light
        } else {
            uniform_nibble_layer
        };
        black_box(black_box(f)(black_box(&layers[j % 128])));
        j += 1;
    });
    for offset in [0, 1, 1024, 2047, 2048] {
        let mut layer = [0xff; 2048];
        if offset < 2048 {
            layer[offset] = 0;
        }
        let label = if offset == 2048 {
            "uniform light".to_string()
        } else {
            format!("light diff {offset}")
        };
        measure(&label, 50000, |fast| {
            let f = if fast {
                uniform_light
            } else {
                uniform_nibble_layer
            };
            black_box(black_box(f)(black_box(&layer)));
        });
    }
    let mut cleanup_cases = 0;
    for n in [0, 1, 10, 11, 100, 1024] {
        let mut game = Tables::default();
        for i in 0..n {
            let p = Pos {
                x: i % 64 * 16 - 511,
                y: i,
                z: i / 64 * 16 - 8,
            };
            game.hoppers.insert((p.x, p.y, p.z), i);
            game.block_ticks.comparator_outputs.insert(p, i);
            game.block_ticks.moving_pistons.push((p, i));
        }
        for count in [1, 2, 7, 8, 16, 64, 128] {
            let removed: Vec<_> = (0..count).map(|i| (i % 64 - 32, i / 64 - 1)).collect();
            // Exercise the local mask and the wide fallback with holes,
            // duplicates, negative coordinates and outliers in the middle.
            for keys in [
                removed.clone(),
                (0..count).map(|i| (i % 8 - 3, i / 8 - 1)).collect(),
                (0..count).map(|i| (i % 5 - 8, i % 7 - 1)).collect(),
                (0..count).map(|i| (i * 31 - 32, i * 7 - 1)).collect(),
                (0..count)
                    .map(|i| if i == count / 2 { (64, 0) } else { (-32, -1) })
                    .collect(),
            ] {
                let mut a = game.clone();
                let mut b = game.clone();
                baseline(&mut a, &keys);
                optimized(&mut b, &keys);
                assert_eq!(a, b);
                cleanup_cases += 1;
            }
            if [10, 1024].contains(&n) && [1, 8, 64].contains(&count) {
                measure(
                    &format!("unload {count}, {} rows", n * 3),
                    if n == 10 { 3000 } else { 100 },
                    |fast| {
                        let mut state = black_box(&game).clone();
                        let f = if fast { optimized } else { baseline };
                        black_box(f)(&mut state, black_box(&removed));
                        black_box(state);
                    },
                );
            }
        }
    }
    println!("Verified {cleanup_cases} cleanup batches including order and negative coordinates");
}
