//! Structures that bring their own biome. A structure can't change biomes while it generates,
//! so every chunk is checked once after it loads and the boxes of the pieces in it are filled.
use mod_api::*;
use std::sync::Mutex;

const DIMENSION: &str = "minecraft:overworld";
type Mend = fn(&mut dyn ServerHost, LevelRef, &Compound, [[i32; 3]; 2]);
/// The structures, which share their names with their biomes, and what cleans up after the chunks around them.
const CLAIMS: [(&str, Option<Mend>); 6] = [
    (crate::garden::ID, Some(crate::garden::mend)),
    (crate::halls::ID, Some(crate::halls::mend)),
    (crate::crystal::ID, Some(crate::crystal::mend)),
    (crate::gravity::ID, Some(crate::gravity::mend)),
    (crate::springs::ID, None),
    (crate::warrens::ID, None),
];
/// A structure in a biome of the game. It is only cleaned up, when a chunk has just been made.
const GUEST: (&str, Mend) = (crate::freeze::crevasse::ID, crate::freeze::crevasse::mend);
/// Chunks, and whether each is new.
static LOADED: Mutex<Vec<([i32; 2], bool)>> = Mutex::new(Vec::new());

pub fn loaded(e: &ChunkLoadEvent<'_>) {
    if e.dimension == DIMENSION {
        LOADED.lock().unwrap().push((e.chunk, e.new));
    }
}

pub fn clear() {
    LOADED.lock().unwrap().clear();
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    if l.dimension()
        .id(h)
        .is_none_or(|id| id.to_string() != DIMENSION)
    {
        return;
    }
    let chunks = std::mem::take(&mut *LOADED.lock().unwrap());
    for (chunk, new) in chunks {
        if !crate::ocean::is_ready(h, l, chunk) {
            LOADED.lock().unwrap().push((chunk, new));
            continue;
        }
        crate::storm::found(h, l, chunk);
        crate::ocean::found(h, l, chunk, new);
        for start in l.structure_starts(h, chunk).unwrap_or_default() {
            if new && start.structure == GUEST.0 {
                for piece in &start.pieces {
                    if let Some(part) = share(piece, chunk) {
                        GUEST.1(h, l, piece, part);
                    }
                }
            }
            let Some((biome, mend)) = CLAIMS.iter().find(|(id, _)| *id == start.structure) else {
                continue;
            };
            if *biome == crate::halls::ID {
                crate::halls::found(&start.pieces);
            }
            if *biome == crate::gravity::ID {
                crate::gravity::field::found(&start.pieces);
            }
            for piece in &start.pieces {
                if let Some([min, max]) = share(piece, chunk) {
                    // Refused only for a chunk that has left again. It is checked when it comes back.
                    let changed = l.fill_biome(h, min, max, biome).unwrap_or(0);
                    if changed > 0
                        && let Some(mend) = mend
                    {
                        mend(h, l, piece, [min, max]);
                    }
                }
            }
        }
    }
}

/// The part of a saved piece that lies in a chunk, as a half-open box. Pieces near the surface keep the biome there.
fn share(piece: &Compound, chunk: [i32; 2]) -> Option<[[i32; 3]; 2]> {
    if piece.get(&crate::springs::OUTSIDE.into()).is_some() {
        return None;
    }
    let Some(Tag::IntArray(sides)) = piece.get(&"BB".into()) else {
        return None;
    };
    let &[x, y, z, to_x, to_y, to_z] = sides.as_slice() else {
        return None;
    };
    let [low_x, low_z] = chunk.map(|n| n * 16);
    let min = [x.max(low_x), y, z.max(low_z)];
    let max = [
        (to_x + 1).min(low_x + 16),
        to_y + 1,
        (to_z + 1).min(low_z + 16),
    ];
    (0..3).all(|i| min[i] < max[i]).then_some([min, max])
}

#[test]
fn a_chunk_gets_its_share_of_a_piece() {
    let piece = |sides: [i32; 6]| Compound::from([("BB".into(), Tag::IntArray(sides.to_vec()))]);
    let wide = piece([-20, -30, 4, 20, 1, 11]);
    assert_eq!(share(&wide, [-2, 0]), Some([[-20, -30, 4], [-16, 2, 12]]));
    assert_eq!(share(&wide, [0, 0]), Some([[0, -30, 4], [16, 2, 12]]));
    assert_eq!(share(&wide, [0, 1]), None);
    assert_eq!(share(&Compound::new(), [0, 0]), None);
}
