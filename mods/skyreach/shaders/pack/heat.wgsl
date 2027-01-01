// Lets the air over lava get hot and rise through the cells of hot_air.wgsl, an eighth of them in every frame. This is
// a part of lamps_clear.wgsl.

// Share of the heat that is left four blocks higher.
const RISES: f32 = 0.74;

const HOT_STEP: u32 = 4096u;

fn heat_air(id: u32) {
    if id >= HOT_STEP || frame.dimension != -1 || climate[C_PLACE].z <= 0.01 { return; }
    let n = i32(id * 8u + frame.frame_index % 8u);
    let cell = (frame.camera_block >> vec3<u32>(2u)) - HOT_SIDE / 2 + vec3<i32>(n & 31, (n >> 5u) & 31, n >> 10u);
    let corner = cell * HOT_CELL - frame.camera_block + block_cell(vec3<f32>(0.0));
    let before = heat_in(cell);
    var now = before;
    // Outside the blocks around the camera, what was there before still holds.
    if all(corner >= vec3<i32>(0)) && all(corner <= vec3<i32>(128 - HOT_CELL)) {
        var lava = 0.0;
        var open = 0.0;
        for (var i = 0; i < 64; i += 1) {
            let at = corner + vec3<i32>(i & 3, (i >> 2u) & 3, i >> 4u);
            let block = block_at(at);
            if !block.filled { open += 1.0; }
            if block.fluid != BLOCK_FLUID_LAVA { continue; }
            if !block_at(at + vec3<i32>(0, 1, 0)).filled {
                lava += 1.0;
            } else if !block_at(at + vec3<i32>(1, 0, 0)).filled || !block_at(at - vec3<i32>(1, 0, 0)).filled
                || !block_at(at + vec3<i32>(0, 0, 1)).filled || !block_at(at - vec3<i32>(0, 0, 1)).filled {
                // The side of a fall.
                lava += 0.5;
            }
        }
        let aside = heat_in(cell + vec3<i32>(1, 0, 0)) + heat_in(cell - vec3<i32>(1, 0, 0))
            + heat_in(cell + vec3<i32>(0, 0, 1)) + heat_in(cell - vec3<i32>(0, 0, 1));
        let risen = heat_in(cell - vec3<i32>(0, 1, 0)) * RISES + aside * 0.05;
        now = mix(before, max(saturate(lava / 6.0), risen * smoothstep(0.0, 20.0, open)), 0.5);
    }
    heat[hot_index(cell)] = (hot_mark(cell) << 16u) | u32(saturate(now) * 65535.0);
}
