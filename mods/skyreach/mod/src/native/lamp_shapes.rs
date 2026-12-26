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
        for (word, state) in std::sync::Arc::make_mut(words)
            .iter_mut()
            .zip(facts.states.iter())
        {
            if state.name.ends_with("_slab") || state.name.ends_with("_stairs") {
                *word = skyreach::shape_word(*word, &state.outline);
            }
        }
    }
    value
}
