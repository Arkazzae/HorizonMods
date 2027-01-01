// The streams of Hydroflow. A block of water that fills its bed has no slope, so the mod draws a map of their currents:
// one word per column around the camera with the flow, the distance to the bank in eighths and the level above 62.
// Columns of the sea near a coast have the level 255, see surf.wgsl.
// Without the mod its header stays empty.
const RIVER_REACH: i32 = 256;
// Blocks per second of an ordinary lowland stream.
const RIVER_PACE = 1.3;

fn river_word(cell: vec2<i32>) -> u32 {
    let q = cell - vec2<i32>(bitcast<i32>(river_flow[0]), bitcast<i32>(river_flow[1]));
    if river_flow[2] == 0u || any(q < vec2<i32>(0)) || any(q >= vec2<i32>(RIVER_REACH)) { return 0u; }
    return river_flow[4u + u32(q.y * RIVER_REACH + q.x)];
}

// Velocity, blocks to the bank, and whether there is a stream at this height.
fn river_column(cell: vec2<i32>, y: f32) -> vec4<f32> {
    let word = river_word(cell);
    if word == 0u || abs(y - 62.89 - f32(word >> 24u)) > 1.7 { return vec4<f32>(0.0); }
    return vec4<f32>(unpack4x8snorm(word).xy * 2.5 * RIVER_PACE, f32((word >> 16u) & 255u) * 0.125, 1.0);
}

fn river_current(p: vec3<f32>) -> vec3<f32> {
    let at = p.xz - 0.5;
    let cell = vec2<i32>(floor(at));
    let f = at - floor(at);
    let sum = mix(mix(river_column(cell, p.y), river_column(cell + vec2<i32>(1, 0), p.y), f.x),
                  mix(river_column(cell + vec2<i32>(0, 1), p.y), river_column(cell + vec2<i32>(1, 1), p.y), f.x), f.y);
    return sum.xyz / max(sum.w, 0.001);
}
