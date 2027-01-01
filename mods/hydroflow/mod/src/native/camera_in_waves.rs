// The view is under water when a wave covers the camera, and dry in the trough between two of them.
fn camera_in_waves(seen: FogType, game: &Game<'_>, camera: [f64; 3]) -> FogType {
    if !(56.0..70.0).contains(&camera[1]) || !matches!(seen, FogType::Water | FogType::Atmospheric) {
        return seen;
    }
    let place = [camera[0], camera[2]];
    match crate::game::world_update::hydroflow_sea::surface(game, place, hydroflow::partial_tick()) {
        Some(level) if camera[1] < level => FogType::Water,
        Some(_) => FogType::Atmospheric,
        None => seen,
    }
}
