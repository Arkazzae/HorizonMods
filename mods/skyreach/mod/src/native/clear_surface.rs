fn clear_surface(game: &Game<'_>) {
    crate::game::world_update::skyreach_relief::clear(game);
    if game.integrated.is_some() {
        crate::game::world_update::skyreach_surface::clear(game);
    }
}
