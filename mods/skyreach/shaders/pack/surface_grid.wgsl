fn surface_data(cell: vec3<f32>) -> u32 {
    let grid = vec3<i32>(cell - local_corner()) + 16;
    if any(grid < vec3<i32>(0)) || any(grid >= vec3<i32>(72)) { return 0u; }
    return surface_cells[surface_index(grid)];
}

// A step and the pool it feeds must agree on where the current slows.
// Share the classification between the water material and its curved
// edge in Compose. A side channel below a corner is already in the pool.
struct Rapid {
    direction: vec2<f32>,
    upper: bool,
    through: bool,
    sideways: bool,
}

fn rapid_at(cell: vec3<f32>, bed: u32) -> Rapid {
    let feed = (bed >> 12u) & 15u;
    let down = vec2<f32>(f32((feed >> 1u) & 1u) - f32(feed & 1u),
                         f32((feed >> 3u) & 1u) - f32((feed >> 2u) & 1u));
    let forward = ((feed & 5u) << 1u) | ((feed & 10u) >> 1u);
    let outlet = ((bed >> 8u) & feed) != 0u;
    let bank = ((bed >> 4u) & forward) != 0u;
    let lane = vec3<f32>(down.x, -1.0, down.y);
    let other = surface_data(cell + select(-lane, lane, outlet));
    let side = !outlet && (other & 0xc00f0000u) == 0x40010000u && ((other >> 12u) & feed) == 0u;
    let further = outlet && (((other >> 4u) & forward) != 0u || ((other >> 8u) & feed) != 0u);
    return Rapid(down / max(1.0, length(down)), outlet || bank, further, side);
}
