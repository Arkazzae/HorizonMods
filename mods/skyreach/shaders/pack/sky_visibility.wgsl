// The client removed just this strike from the vanilla mesh list. A
// standalone pack still lights vanilla bolts without drawing a second one.
fn replaced_strike() -> bool {
    return frame.dimension == 0 && frame.mods[7].z <= -64012.0 && frame.mods[7].z >= -64140.0;
}

// Both mapped weather and a thunderhead can hang below the base.
fn cloud_floor() -> f32 {
    return climate[C_CLOUDS].x - mix(6.0, HANGS, max(climate[C_CLOUD_FROM].w, climate[C_SQUALL].w));
}

// One bit per tile, rows running from top to bottom.
fn sky_tile(uv: vec2<f32>) -> u32 {
    let tile = min(vec2<u32>(uv * vec2<f32>(8.0, 4.0)), vec2<u32>(7u, 3u));
    return 1u << (tile.y * 8u + tile.x);
}
