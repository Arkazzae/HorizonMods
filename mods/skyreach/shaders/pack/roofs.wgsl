// Both sets of compute passes are full. Share the existing block scan
// with lamps. Only 32 x 32 threads scan columns, once per frame.
fn catch_precipitation(column: vec2<u32>) {
    let at = vec2<i32>(column) - 16;
    let base = block_cell(vec3<f32>(0.0)) + vec3<i32>(at.x, 0, at.y);
    var top = -20.0;
    for (var y = 47; y >= -16; y--) {
        let block = block_at(base + vec3<i32>(0, y, 0));
        if !block.filled { continue; }
        let id = looks_like(block.material);
        if id == M_PLANT || id == M_GLOW_PLANT || block.material == M_SLIGHT { continue; }
        // A source surface lies slightly below the lip. Treat even
        // transparent glass as a roof, regardless of its skylight.
        top = f32(y) + select(1.0, 0.89, block.fluid == BLOCK_FLUID_WATER);
        break;
    }
    rain_height[column.x + WEATHER_SIDE * column.y] = top - frame.camera_fraction.y;
}
