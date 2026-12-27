// Adapted from Horizon 0342a42, far_terrain_edits.rs, LGPL-3.0-or-later.
fn lod_edits(game: &mut Game<'_>) {
    let Some(lod) = &game.lod else { return };
    let every = lod.summarizes_arrivals();
    let (center, radius) = (game.streaming.center, game.streaming.radius);
    let columns = pulse::integration::columns(
        game.world
            .light_edits
            .iter()
            .map(|&((x, _, z), _, _)| (x, z)),
    );
    game.lod_observe.extend(columns.filter(|&(x, z)| {
        every || !horizon_client::streaming::in_view_distance(center, radius, x, z)
    }));
}
