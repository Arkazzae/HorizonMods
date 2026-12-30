fn surface_tiles(value: (), game: &mut Game<'_>) {
    crate::game::world_update::skyreach_surface::update(game);
    crate::game::world_update::skyreach_relief::update(game);
    value
}
