fn clear_surface(game: &Game<'_>) {
    if game.integrated.is_some() {
        crate::game::world_update::skyreach_surface::clear();
    }
}
