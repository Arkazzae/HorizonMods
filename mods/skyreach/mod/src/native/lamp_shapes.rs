// Both asynchronous loads and synchronous screenshots install the same grid.
fn lamp_shapes(
    value: horizon_client::gfx::NativePackOutcome<NativePackJobContext, NativePackBuiltMeta>,
    game: &Game<'_>,
) -> horizon_client::gfx::NativePackOutcome<NativePackJobContext, NativePackBuiltMeta> {
    let mut value = value;
    if let horizon_client::gfx::NativePackOutcome::Installed { meta, .. } = &mut value
        && meta.manifest.id == "skyreach"
        && let Some(words) = &mut meta.block_words
    {
        let facts = game.res.facts();
        let origin = horizon_core::position::BlockPos::new(0, 0, 0);
        let render = &game.pack.render;
        let side = render.sprite_size as usize;
        let stride = side * side * 4;
        // The atlas can be compressed. Unpack it at most once per load.
        let pixels = std::cell::OnceCell::new();
        for (index, (word, state)) in std::sync::Arc::make_mut(words)
            .iter_mut()
            .zip(facts.states.iter())
            .enumerate()
        {
            if state.name.ends_with("_slab") || state.name.ends_with("_stairs") {
                *word = skyreach::shape_word(*word, &state.outline);
                continue;
            }
            // Placed packs draw as block entities. Their empty terrain
            // models have no faces to project, but the outline turns with them.
            if let Some(id) = state.name.strip_prefix("trailbound:")
                && (id.ends_with("_backpack")
                    || matches!(id, "sailcloth_sack" | "miner_pack_frame"))
            {
                *word = skyreach::Silhouette::outline(&state.outline).word(*word, None);
                continue;
            }
            // Stone walls are narrower than half a block, but they have no
            // gaps. Keep them closed, or lamps shine through at an angle.
            if state.name.ends_with("_wall") {
                continue;
            }
            let panel = state.name.ends_with("_trapdoor") || state.name.ends_with("_door");
            if !panel
                && !state.name.ends_with("_bars")
                && !state.name.ends_with("_fence")
                && !state.name.ends_with("_fence_gate")
            {
                *word = skyreach::partial_word(*word, &state.outline);
                continue;
            }
            // Gates can have the same picking outline in both states.
            // Use the same baked variant as Horizon's grid material.
            let id = horizon_world::registry::BlockStateId(index as u32);
            if let Ok(models) = render.model_catalog.collect(id, origin) {
                let mut shape = skyreach::Silhouette::default();
                for face in models.iter().flat_map(|(_, model)| &model.faces) {
                    let offset = face.layer as usize * stride;
                    if !face.opaque && stride > 0 && offset + stride <= render.pixels.len() {
                        let atlas = pixels.get_or_init(|| render.pixels.get());
                        shape.cutout(
                            face.quad.positions,
                            face.quad.uv,
                            side,
                            &atlas[offset..offset + stride],
                        );
                    } else {
                        shape.solid(face.shape.bounds);
                    }
                }
                let plate = if panel && state.outline.len() == 1 {
                    state.outline.first()
                } else {
                    None
                };
                *word = shape.word(*word, plate);
            }
        }
    }
    value
}
