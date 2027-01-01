fn boat_lands(level: f32, game: &Game<'_>, boat: &Boat) -> f32 {
    crate::game::world_update::hydroflow_sea::surface(game, [boat.position.x, boat.position.z], 5.)
        .map_or(level, |level| level as f32)
}
