// The renderer still owns tile generation, streaming and the graphics detail setting.
fn choice(value: (u32, bool), game: &Game<'_>) -> (u32, bool) {
    let offered = game.server_far_terrain().map(|offer| offer.distance);
    (skyreach::distance(value.0, offered), value.1)
}
