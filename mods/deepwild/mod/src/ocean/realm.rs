//! The room that belongs to the sea and its caves: the biomes there, and how far the other caves of this mod stay away.
use super::{
    chart::{BOTTOM, CAVES, Chart, Sea, TOP},
    net,
};
use crate::Pos;
use mod_api::*;

pub const SEA: &str = "deepwild:underground_ocean";
pub const FLOODED: &str = "deepwild:flooded_caves";
/// Rock of the biome around the water, and how far it stays below the grass.
const RIM: i32 = 6;
const COVER: i32 = 6;

/// How high the biome may reach below land or water with this top, and a bed if it is water. A lake or a river is none of
/// it, but the caves right below its bed are.
fn limit(top: i32, bed: i32) -> i32 {
    (top - COVER).min(bed - 1)
}

/// Whether nothing of a sea is within `reach` blocks of a place.
pub fn is_far(seed: i64, x: i32, z: i32, reach: i32) -> bool {
    Chart::of(seed).near(x, z).is_none_or(|sea| sea.inside(x, z) < -((CAVES + reach) as f32))
}
/// The boxes of a chunk with a biome of their own. `most` tells how high they may reach in a column, see [`limit`].
pub fn boxes(sea: &Sea, chunk: [i32; 2], most: impl Fn(i32, i32) -> i32) -> Vec<(&'static str, [Pos; 2])> {
    let mut boxes = Vec::new();
    for (a, b) in (0..4).flat_map(|a| (0..4).map(move |b| (a, b))) {
        let [x, z] = [chunk[0] * 16 + a * 4, chunk[1] * 16 + b * 4];
        let inside = sea.inside(x + 2, z + 2);
        if inside < -(CAVES as f32) {
            continue;
        }
        let low = [[0, 0], [3, 0], [0, 3], [3, 3]].map(|[i, k]| most(x + i, z + k)).into_iter().min().unwrap_or_default();
        let mut add = |biome, from: i32, to: i32| {
            let to = to.min(low.div_euclid(4) * 4);
            if from < to {
                boxes.push((biome, [[x, from, z], [x + 4, to, z + 4]]));
            }
        };
        if inside > 0. {
            let column = sea.column(x + 2, z + 2, 200);
            add(SEA, (column.floor as i32 - RIM).max(BOTTOM - 4), (column.roof as i32 + RIM).min(TOP));
            continue;
        }
        let mut from = None;
        for y in (net::LOW - 4..=net::HIGH + 4).step_by(4) {
            let open = y < net::HIGH + 4 && sea.net().touches([x, y, z]);
            match (open, from) {
                (true, None) => from = Some(y),
                (false, Some(start)) => {
                    add(FLOODED, start, y);
                    from = None;
                }
                _ => {}
            }
        }
    }
    boxes
}

/// Gives a chunk that has just been made its biomes.
pub fn found(h: &mut dyn ServerHost, l: LevelRef, chunk: [i32; 2]) -> Option<()> {
    let sea = Chart::of(l.seed(h)?).near(chunk[0] * 16 + 8, chunk[1] * 16 + 8)?;
    if sea.inside(chunk[0] * 16 + 8, chunk[1] * 16 + 8) < -((CAVES + 16) as f32) {
        return None;
    }
    let land = l.chunk_ref(h, chunk)?;
    let (tops, beds) = (land.heightmap(h, Heightmap::MotionBlockingNoLeaves)?, land.heightmap(h, Heightmap::OceanFloor)?);
    let boxes = boxes(&sea, chunk, |x, z| {
        let n = ((z & 15) * 16 + (x & 15)) as usize;
        limit(tops[n].into(), beds[n].into())
    });
    if boxes.is_empty() {
        return None;
    }
    // In one go, so that the chunk is sent again only once.
    let done = h.transaction(|h, _| {
        for (biome, [min, max]) in &boxes {
            l.fill_biome(h, *min, *max, biome)?;
        }
        Ok::<_, BiomeFillRefusal>(())
    });
    if let Err(error) = done {
        eprintln!("{}: the sea has no biome in chunk {chunk:?}: {error:?}", crate::MOD_ID);
    }
    Some(())
}

#[test]
fn a_chunk_of_the_sea_has_one_biome_from_the_ground_to_the_roof() {
    let chart = Chart::of(5);
    let sea = (-3..3).flat_map(|x| (-3..3).map(move |z| [x * 800, z * 800])).find_map(|[x, z]| chart.near(x, z)).unwrap();
    let [x, z] = sea.middle;
    let all = boxes(&sea, [x >> 4, z >> 4], |_, _| 90);
    assert_eq!(all.len(), 16);
    assert!(all.iter().all(|(biome, [min, max])| *biome == SEA && min[1] < 0 && (60..=80).contains(&max[1])), "{all:?}");
    let shore = (0..40).map(|n| [(x >> 4) + n, z >> 4]).find(|[a, b]| (-60.0..-20.).contains(&sea.inside(a * 16, b * 16))).unwrap();
    assert!(boxes(&sea, shore, |_, _| 90).iter().any(|(biome, _)| *biome == FLOODED));
    assert!(!is_far(5, x, z, 0) && is_far(5, x + 700, z, 0));
}

#[test]
fn a_lake_is_no_part_of_the_sea_below_it() {
    // Grass, a lake, and a shallow river.
    assert_eq!([limit(90, 90), limit(63, 45), limit(63, 60)], [84, 44, 57]);
    let chart = Chart::of(5);
    let sea = chart.near(680, -520).unwrap();
    for bed in 38..60 {
        let all = boxes(&sea, [46, -27], |_, _| limit(63, bed));
        // The lake is free of it, and the highest caves, four blocks below its bed, are not.
        assert!(!all.is_empty() && all.iter().all(|(_, [_, max])| (bed - 4..bed).contains(&max[1])), "{bed}: {all:?}");
    }
}
