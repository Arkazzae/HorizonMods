// Adapted from Horizon a397cae, far_terrain_edits.rs, LGPL-3.0-or-later.
fn lod_edits(game: &mut Game<'_>) {
    let Some(lod) = &game.lod else { return };
    let every = lod.summarizes_arrivals();
    let (center, radius) = (game.streaming.center, game.streaming.radius);
    pulse::integration::observe_columns(
        game.world
            .light_edits
            .iter()
            .map(|&((x, _, z), _, _)| (x, z)),
        |(x, z)| {
            if every || !horizon_client::streaming::in_view_distance(center, radius, x, z) {
                game.lod_observe.insert((x, z));
            }
        },
    );
}
