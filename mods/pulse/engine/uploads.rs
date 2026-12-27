use crate::{
    self as horizon_client, black_box,
    fast_hash::{FxHashMap, FxHashSet},
    measure,
};
use chunk_map::{ChunkMap, ChunkMembershipDelta};
use mesher::SectionMesh;
use std::{collections::BinaryHeap, sync::atomic::Ordering};

pub mod mesher {
    pub type TerrainVertex = [u8; 24];
    #[derive(Debug, Default, PartialEq, Clone)]
    pub struct SectionMesh {
        pub id: usize,
        pub deferred: bool,
        pub packed: Vec<[u32; 6]>,
        pub solid: Vec<TerrainVertex>,
        pub translucent: Vec<TerrainVertex>,
    }
}
pub mod chunk_map {
    pub enum ChunkMembershipDelta {
        Removed((i32, i32)),
    }
    pub struct ChunkMap(pub u64, pub [bool; 256]);
    impl ChunkMap {
        pub fn membership_revision(&self) -> u64 {
            self.0
        }
        pub fn contains_key(&self, &(x, z): &(i32, i32)) -> bool {
            self.1[((x & 15) * 16 + (z & 15)) as usize]
        }
        // Force a full rescan on revision changes.
        pub fn deltas_since(
            &self,
            _: u64,
        ) -> Option<std::iter::Empty<(u64, ChunkMembershipDelta)>> {
            None
        }
    }
}
type Uploads = Vec<((i32, i32, i32), SectionMesh)>;
include!("queue.rs");

fn batch(n: usize) -> Uploads {
    (0..n)
        .map(|id| {
            let c = (id / 215) as i32;
            let key = (c % 16 - 8, (id % 215) as i32, c / 16 - 8);
            let mesh = SectionMesh {
                id,
                deferred: id % 11 == 0,
                ..Default::default()
            };
            (key, mesh)
        })
        .collect()
}

// Replay a flight through the full MCC height. Both paths use the
// existing Pulse look-ahead so only the queue implementation differs.
fn round_trip() {
    let (mut original, mut pulse_queue) = (PendingUploads::new(), PendingUploads::new());
    let mut chunks = ChunkMap(1, [true; 256]);
    let mut disposed = [Vec::new(), Vec::new()];
    let path = (0..215)
        .map(|h| (h, 2.))
        .chain((0..215).rev().map(|h| (h, -2.)));
    for (frame, (height, speed)) in path.enumerate() {
        let y = -2032 + height * 16 + 8;
        let priority = pulse::rendering::priority_y(215, f64::from(y + 2032), speed, height);
        let origin = ((0, -8), priority);
        let incoming = match frame {
            0 => batch(3440),
            120 | 320 => batch(12),
            215 => {
                chunks.0 += 1;
                chunks.1[136] = false;
                Vec::new()
            }
            _ => Vec::new(),
        };
        let [before, after] = &mut disposed;
        before.clear();
        after.clear();
        original.push_batch_for_chunks(incoming.clone(), &chunks, origin, before);
        reprioritize(&mut pulse_queue, origin, chunks.0, incoming.len());
        pulse_queue.push_batch_for_chunks(incoming, &chunks, origin, after);
        assert_eq!(before, after);
        assert_eq!(
            stock(&mut original, 4, 0),
            pulse(&mut pulse_queue, 4, 0),
            "Y={y}"
        );
    }
    assert_eq!(stock(&mut original, 0, 0), pulse(&mut pulse_queue, 0, 0));
    println!("Verified a 430-step vertical round trip with arrivals and a column unload");
}

pub(super) fn check() {
    round_trip();
    let mut cases = 0;
    for n in [0, 1, 63, 64, 215, 3440] {
        let mut meshes = batch(n);
        for (_, m) in &mut meshes {
            if !m.deferred {
                if m.id % 2 == 0 {
                    m.packed.resize(4, [0; 6]);
                } else {
                    m.solid.resize(8, [0; 24]);
                }
                m.translucent.resize(m.id % 3, [0; 24]);
            }
        }
        for scenario in 0..6 {
            for (limit, budget) in [(0, 0), (3, 0), (0, 1), (8, 1024), (0, 1024)] {
                let mut chunks = ChunkMap(1, [true; 256]);
                let mut a = PendingUploads::new();
                let mut b = PendingUploads::new();
                let mut incoming = vec![];
                let mut spent = vec![];
                for q in [&mut a, &mut b] {
                    q.push_batch_for_chunks(meshes.clone(), &chunks, ((0, 0), 0), &mut spent);
                    if scenario == 1 {
                        q.remove_keys([(-8, 0, -8)], &mut spent);
                    }
                }
                let mut origin = ((-4, -2), 80);
                match scenario {
                    2 => {
                        chunks.0 += 1;
                        chunks.1[136] = false;
                    }
                    3 => origin = ((i32::MAX, i32::MIN), -21),
                    4 => incoming = batch(n / 2),
                    5 => {
                        incoming = vec![(
                            (-8, 0, -8),
                            SectionMesh {
                                id: n + 1,
                                ..Default::default()
                            },
                        )]
                    }
                    _ => {}
                }
                let mut removed = Vec::new();
                spent.clear();
                a.push_batch_for_chunks(incoming.clone(), &chunks, origin, &mut removed);
                reprioritize(&mut b, origin, chunks.0, incoming.len());
                b.push_batch_for_chunks(incoming, &chunks, origin, &mut spent);
                assert_eq!(removed, spent);
                assert_eq!(stock(&mut a, limit, budget), pulse(&mut b, limit, budget));
                assert_eq!(stock(&mut a, 0, 0), pulse(&mut b, 0, 0));
                cases += 1;
            }
        }
    }
    println!("Verified {cases} upload queues, including stale, replaced and deferred meshes");
    for n in [215, 3440, 13760] {
        let chunks = ChunkMap(2, [true; 256]);
        let mut q = PendingUploads::new();
        let mut spent = Vec::new();
        q.push_batch_for_chunks(batch(n), &chunks, ((0, 0), 0), &mut spent);
        let mut frame = 0;
        measure(&format!("vertical queue {n}"), 64, |fast| {
            frame = (frame + 1) % 64;
            let target = ((0, 0), 72 + frame);
            if fast {
                reprioritize(&mut q, target, chunks.0, 0);
            }
            q.push_batch_for_chunks(Vec::new(), black_box(&chunks), target, &mut spent);
            black_box(&q);
        });
    }
}
