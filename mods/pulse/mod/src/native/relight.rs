// Adapted from Horizon 0342a42, game/network/remote_chunks.rs and
// streaming.rs, LGPL-3.0-or-later. Use the same light decoder and notifications.
fn relight(game: &mut Game<'_>, p: &play::LightUpdate) {
    let Some(format) = game.remote.as_ref().map(|r| r.chunk_format.clone()) else {
        return;
    };
    let key = (p.x, p.z);
    if !game.world.chunks.contains_key(&key) {
        return;
    }
    let column = format.column.sections();
    let layers = if column <= 32 {
        format.light_slices(&p.light)
    } else {
        let data = &p.light;
        let first = (format.min_y - format.column.min_y()).div_euclid(16) - 1;
        pulse::columns::layers(
            column,
            first,
            format.sections + 2,
            [
                (&data.sky_mask, &data.empty_sky_mask, &data.sky),
                (&data.block_mask, &data.empty_block_mask, &data.block),
            ],
        )
    };
    game.streaming.light_backlog_first(&mut game.world, [key]);
    // Compare the same packed channels that the decoder will apply. A
    // custom geometry or tint callback can read beyond the two-block halo.
    let mut footprint = [0u32; 256];
    let precise = pulse::rendering::INCREMENTAL.load(std::sync::atomic::Ordering::Relaxed)
        && column <= footprint.len()
        && layers.len() <= column
        && layers
            .iter()
            .filter(|(s, b)| s.is_some() || b.is_some())
            .take(9)
            .count()
            <= 8
        && !horizon_client::mesher::has_section_geometry()
        && !horizon_client::mesher::has_custom_block_tint_sources();
    if precise && let Some(chunk) = game.world.chunks.get(&key) {
        let mut old = [0u8; 2048];
        for (i, (sky, block)) in layers.iter().enumerate().take(chunk.sections.len()) {
            for (is_sky, packet) in [(true, sky), (false, block)] {
                if let Some(new) = packet
                    && (!is_sky || format.has_skylight)
                {
                    chunk.sections[i].light.write_layer(is_sky, &mut old);
                    footprint[i] |= pulse::rendering::affected(&old, new);
                }
            }
        }
    }
    let Some(changed) = game.world.chunks.mutate_chunk(key, |chunk| {
        horizon_client::light::update_light_layers(
            Arc::make_mut(chunk),
            &layers,
            format.has_skylight,
        )
    }) else {
        return;
    };
    if precise {
        let max_y = game.world.layout().sections();
        let mut masks = [horizon_client::section_mask::SectionMask::EMPTY; 9];
        for &sy in &changed {
            let mut bits = footprint[sy];
            if bits == 0 {
                bits = pulse::rendering::ALL;
            }
            while bits != 0 {
                let k = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let y = sy as i32 + (k / 9) as i32 - 1;
                if (0..max_y as i32).contains(&y) {
                    masks[k % 9].insert(y as usize);
                }
            }
        }
        for (k, mask) in masks.into_iter().enumerate() {
            if !mask.is_empty() {
                let (dx, dz) = (k as i32 % 3 - 1, k as i32 / 3 - 1);
                game.world
                    .dirty_sections
                    .insert_column_mask((p.x + dx, p.z + dz), mask);
            }
        }
        game.ask_updated_light_emission(key, &changed);
        return;
    }
    let height = game.world.layout().sections();
    // Union the same 3x3x3 neighborhoods first. Every horizontal neighbor
    // receives the same set of vertical indices, including at the world caps.
    let mut mask = horizon_client::section_mask::SectionMask::EMPTY;
    for &sy in &changed {
        for y in sy.saturating_sub(1)..(sy + 2).min(height) {
            mask.insert(y);
        }
    }
    if !mask.is_empty() {
        for dz in -1..=1 {
            for dx in -1..=1 {
                game.world
                    .dirty_sections
                    .insert_column_mask((p.x + dx, p.z + dz), mask);
            }
        }
    }
    game.ask_updated_light_emission(key, &changed);
}
