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
        for (index, (word, state)) in std::sync::Arc::make_mut(words)
            .iter_mut()
            .zip(facts.states.iter())
            .enumerate()
        {
            if state.name.ends_with("_slab") || state.name.ends_with("_stairs") {
                *word = skyreach::shape_word(*word, &state.outline);
            } else if state.name.ends_with("_fence") || state.name.ends_with("_fence_gate") {
                // Gates can have the same picking outline in both states.
                // Use the same baked variant as Horizon's grid material.
                let id = horizon_world::registry::BlockStateId(index as u32);
                if let Ok(models) = game.pack.render.model_catalog.collect(id, origin) {
                    let faces = models
                        .iter()
                        .flat_map(|(_, model)| model.faces.iter().map(|f| f.shape.bounds));
                    *word = skyreach::fence_word(*word, faces);
                }
            }
        }
    }
    value
}
