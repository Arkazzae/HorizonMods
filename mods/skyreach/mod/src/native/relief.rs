// Build a height field from the same resident tiles the player sees.
// Amortise extraction, then publish the whole field in a single write.
use super::Game;
use horizon_client::{
    gfx::{native_pack::NativePack, native_post::kept::Held},
    lod::{Lod, TileKey},
};
use horizon_world::worldgen::terrain::TerrainBlockStates;
use horizon_world::{heightmap::HeightmapType, registry::BlockStateId};
use skyreach::relief::{HALF, MAX_LEVEL, Relief, WORDS};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

struct Sweep {
    started: Instant,
    keys: Vec<TileKey>,
    map: Relief,
}

impl Sweep {
    fn new(lod: &Lod, center: (i32, i32)) -> Self {
        // Near columns cut a hole in the active far tiles. Keep those
        // trees in the shadow field, including during the handoff.
        let near = lod.covered.iter().map(|&(x, z)| TileKey { x, z, level: 0 });
        let keys = lod.active.iter().copied().chain(near).filter(|key| {
            let [x, _, z] = key.origin();
            key.level <= MAX_LEVEL
                && x < center.0 * 16 + HALF
                && z < center.1 * 16 + HALF
                && x + key.size() > center.0 * 16 - HALF
                && z + key.size() > center.1 * 16 - HALF
        });
        let mut keys: Vec<_> = keys.collect();
        keys.sort_unstable_by_key(|key| (key.level, key.z, key.x));
        keys.dedup();
        Self {
            started: Instant::now(),
            keys,
            map: Relief::new(center),
        }
    }
}

thread_local! {
    static SWEEP: RefCell<Option<Sweep>> = const { RefCell::new(None) };
}

pub fn clear(game: &Game<'_>) {
    // The pack can outlive a LOD toggle or a world change. Clear the
    // header immediately so its previous heights can no longer cast.
    if SWEEP.with_borrow_mut(|s| s.take().is_some()) {
        upload(game, &[0; 4]);
    }
}

pub fn update(game: &Game<'_>) {
    let (Some(renderer), Some(lod)) = (&game.renderer, &game.lod) else {
        return;
    };
    if game.dim.id() != "minecraft:overworld" || renderer.native_pack_name() != Some("Skyreach") {
        return;
    }
    let center = game.streaming.center;
    SWEEP.with_borrow_mut(|slot| {
        if let Some(s) = slot {
            let x = s.map.words[0] + HALF;
            let z = s.map.words[1] + HALF;
            if (x - center.0 * 16).abs().max((z - center.1 * 16).abs()) > 64 {
                *slot = None;
            } else if s.keys.is_empty() {
                if s.started.elapsed() < Duration::from_millis(450) {
                    return;
                }
                *slot = None;
            }
        }
        let s = slot.get_or_insert_with(|| Sweep::new(lod, center));
        // At most 32768 cells from already sampled tiles per frame.
        for _ in 0..128 {
            let Some(key) = s.keys.pop() else { break };
            let [x, _, z] = key.origin();
            if key.level == 0
                && let Some(chunk) = game.world.chunks.get(&(key.x, key.z))
            {
                // Use the same cached heightmap as rain. The fine LOD
                // stand-in underneath a resident chunk can be empty.
                let properties = &game.pack.assets.properties;
                s.map.add(
                    x,
                    z,
                    0,
                    (0..256).map(|i| {
                        let top = chunk.motion_blocking(i & 15, i >> 4, |state| {
                            HeightmapType::MotionBlocking
                                .is_opaque(properties.heightmap_state(BlockStateId(state)))
                        });
                        (top > chunk.min_y()).then_some(top as i16)
                    }),
                );
            } else if let Some(spans) = lod.tile_top_spans(key) {
                s.map
                    .add(x, z, key.level, spans.map(|span| span.map(|s| s.max)));
            }
        }
        if !s.keys.is_empty() {
            return;
        }
        upload(game, &s.map.words);
    });
}

fn upload(game: &Game<'_>, words: &[i32]) {
    let Some(renderer) = &game.renderer else {
        return;
    };
    let Some(pipeline) = renderer.external.as_deref() else {
        return;
    };
    let Some(pack) = (pipeline as &dyn std::any::Any).downcast_ref::<NativePack>() else {
        return;
    };
    let Some(store) = &pack.post.kept else { return };
    let Some(index) = store
        .kept
        .resources
        .iter()
        .position(|resource| resource.name == "far_relief")
    else {
        return;
    };
    if let Some(Held::Buffer(buffer, _)) = store.held.get(index)
        && buffer.size() == (WORDS * 4) as u64
    {
        renderer
            .queue
            .write_buffer(buffer, 0, bytemuck::cast_slice(words));
    }
}
