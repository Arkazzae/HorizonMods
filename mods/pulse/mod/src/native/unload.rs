// Adapted from Horizon a397cae, game/blocks/block_ticks.rs, LGPL-3.0-or-later.
// Keep registration and tick queue removal in engine order. The three
// independent collections can each be filtered once for the whole batch.
fn sync_tick_chunks(game: &mut Game<'_>) {
    if !game.tick_chunks.synchronize(&game.world.chunks) {
        return;
    }
    let added = game.tick_chunks.take_added();
    let returned = game.tick_chunks.take_returned();
    for &pos in &added {
        game.register_chunk_ticks(pos);
    }
    for &pos in &returned {
        game.register_returned_chunk_ticks(pos);
    }
    game.tick_chunks.recycle_added(added);
    game.tick_chunks.recycle_returned(returned);

    let removed = game.tick_chunks.removed();
    if removed.is_empty() {
        return;
    }
    let ticks = &mut game.block_ticks;
    for &pos in removed {
        game.random_tick_sections.remove(&pos);
        game.portals.sections.remove(&pos);
        game.portals.travel_sections.remove(&pos);
        game.tick_scratch.sensing_sections.remove(&pos);
        game.tick_scratch.dripleaf_sections.remove(&pos);
        game.end.gateway_sections.remove(&pos);
        ticks.remove_chunk(horizon_core::position::ChunkPos::new(pos.0, pos.1));
        game.world.inhabited.remove(&pos);
    }
    if let &[key] = removed {
        ticks
            .comparator_outputs
            .retain(|p, _| (p.x >> 4, p.z >> 4) != key);
        game.hoppers.retain(|p, _| (p.0 >> 4, p.2 >> 4) != key);
        ticks
            .moving_pistons
            .retain(|(p, _)| (p.x >> 4, p.z >> 4) != key);
        return;
    }
    let entries = ticks.comparator_outputs.len() + game.hoppers.len() + ticks.moving_pistons.len();
    if entries == 0 {
        return;
    }
    // Do not build an index for a short batch or a nearly empty world.
    let indexed = removed.len() >= 8 && entries >= 32;
    if indexed
        && removed.len() <= 4096
        && let Some(mask) = pulse::columns::RemovalMask::new(removed)
    {
        let keep = |x: i32, z: i32| !mask.contains(x >> 4, z >> 4);
        ticks.comparator_outputs.retain(|p, _| keep(p.x, p.z));
        game.hoppers.retain(|p, _| keep(p.0, p.2));
        ticks.moving_pistons.retain(|(p, _)| keep(p.x, p.z));
        return;
    }
    let index = indexed.then(|| {
        removed
            .iter()
            .copied()
            .collect::<horizon_client::fast_hash::FxHashSet<_>>()
    });
    let keep = |x: i32, z: i32| {
        let key = (x >> 4, z >> 4);
        match &index {
            Some(set) => !set.contains(&key),
            None => !removed.contains(&key),
        }
    };
    ticks.comparator_outputs.retain(|p, _| keep(p.x, p.z));
    game.hoppers.retain(|p, _| keep(p.0, p.2));
    ticks.moving_pistons.retain(|(p, _)| keep(p.x, p.z));
}
