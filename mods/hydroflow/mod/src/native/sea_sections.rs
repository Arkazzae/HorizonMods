fn sea_sections(game: &mut Game<'_>) {
    crate::game::world_update::hydroflow_sea::refresh(game);
    crate::game::world_update::hydroflow_current::update(game);
}
