// Adapted from Horizon a397cae, game/entities/lightning.rs, LGPL-3.0-or-later.
fn closest_rod(game: &Game<'_>, center: [i32; 3]) -> Option<[i32; 3]> {
    let facts = game.res.facts();
    let registry = game.pack.assets.registry;
    let mut cache = std::collections::HashMap::new();
    let mut rod = |id: u32| {
        *cache.entry(id).or_insert_with(|| {
            registry
                .state(horizon_world::registry::BlockStateId(id))
                .is_some_and(|s| {
                    horizon_world::poi::saved_poi(s)
                        == Some(horizon_world::poi::PoiType::LightningRod)
                })
        })
    };
    let bottom = game.world.bottom_y();
    let range = pulse::columns::rod_sections(bottom, center[1]);
    let mut distance = 128 * 128 + 1;
    let mut result = None;
    // Keep x,z,section,block order to preserve the first hit on a tie.
    for cx in (center[0] - 128) >> 4..=(center[0] + 128) >> 4 {
        for cz in (center[2] - 128) >> 4..=(center[2] + 128) >> 4 {
            let Some(chunk) = game.world.chunks.get(&(cx, cz)) else {
                continue;
            };
            for (i, section) in chunk
                .sections
                .iter()
                .enumerate()
                .take(range.end)
                .skip(range.start)
            {
                if !section.blocks.maybe_has(&mut rod) {
                    continue;
                }
                let base = bottom + 16 * i as i32;
                for j in 0..4096 {
                    if !rod(section.get(j)) {
                        continue;
                    }
                    let x = cx * 16 + (j & 15) as i32;
                    let z = cz * 16 + ((j >> 4) & 15) as i32;
                    let y = base + (j >> 8) as i32;
                    // Every coordinate now lies within 143 blocks of the center.
                    let d =
                        (x - center[0]).pow(2) + (y - center[1]).pow(2) + (z - center[2]).pow(2);
                    if d < distance && y + 1 == game.world.world_surface(x, z, |s| facts.is_air(s))
                    {
                        distance = d;
                        result = Some([x, y + 1, z]);
                    }
                }
            }
        }
    }
    result
}
