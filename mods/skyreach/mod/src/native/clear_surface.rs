fn clear_surface(game: &Game<'_>) {
    crate::game::world_update::skyreach_relief::clear(game);
    crate::game::world_update::skyreach_surface::clear(game);
}
