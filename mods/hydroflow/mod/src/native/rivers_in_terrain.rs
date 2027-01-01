fn rivers_in_terrain(
    found: (horizon_world::worldgen::overrides::WorldgenOverrides, Vec<String>),
    world: &std::path::Path,
    resources: &std::path::Path,
) -> (horizon_world::worldgen::overrides::WorldgenOverrides, Vec<String>) {
    (crate::game::world_loading::hydroflow_rivers::add(found.0, world, resources), found.1)
}
