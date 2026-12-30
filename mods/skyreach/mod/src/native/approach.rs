// Only the terrain planner sees this cone. Preserve the actual camera,
// the near cutout and any detail already requested by a zoom lens.
fn approach(
    aim: Option<horizon_client::lod::ZoomAim>,
    game: &Game<'_>,
    camera: [f64; 3],
) -> Option<horizon_client::lod::ZoomAim> {
    let (chunks, reduced) = if game.lod.is_some() {
        game.far_terrain_choice()
    } else {
        (0, false)
    };
    // Same radius as present_chunks, including the server's sent area.
    let radius = game.streaming.radius;
    let near = game
        .remote
        .as_ref()
        .map_or(radius, |r| radius.min(r.sent_radius()));
    let heading = skyreach::approach(
        camera,
        chunks,
        crate::game::world_update::skyreach_surface::reach(game, near).max(0) as u32,
        reduced || !game.settings.extras.lod_zoom_detail,
    );
    aim.or_else(|| horizon_client::lod::ZoomAim::new(heading?, 0.0, 20.0, 2.0))
}
