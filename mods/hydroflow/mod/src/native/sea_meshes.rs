fn sea_meshes(uploads: Uploads, game: &Game<'_>) -> Uploads {
    crate::game::world_update::hydroflow_sea::mark(uploads, game)
}
