// A separate horizontal flow field at each elevation. Four samples per
// exposed block, in two banks so all neighbours see the same instant.
// Each sample holds horizontal velocity, surface displacement and aeration.
const FLOW_SIDE: i32 = 56;
const FLOW_WIDTH: i32 = 2 * FLOW_SIDE;
const FLOW_BANK: u32 = u32(FLOW_WIDTH * FLOW_WIDTH * FLOW_SIDE) * 2u;

fn current_origin(camera: vec3<f32>) -> vec3<f32> {
    return floor(camera / 8.0) * 8.0 - 24.0;
}

fn current_index(q: vec3<i32>, bank: u32) -> u32 {
    return bank * FLOW_BANK + 2u * u32(q.x + FLOW_WIDTH * (q.z + FLOW_WIDTH * q.y));
}

fn current_at(q: vec3<i32>, bank: u32) -> vec4<f32> {
    let bounds = vec3<i32>(FLOW_WIDTH, FLOW_SIDE, FLOW_WIDTH);
    if any(q < vec3<i32>(0)) || any(q >= bounds) { return vec4<f32>(0.0); }
    let i = current_index(q, bank);
    return vec4<f32>(unpack2x16float(currents[i]), unpack2x16float(currents[i + 1u]));
}

fn water_faces(bits: u32) -> vec2<f32> {
    return vec2<f32>(f32(bits & 1u) - f32((bits >> 1u) & 1u),
                     f32((bits >> 2u) & 1u) - f32((bits >> 3u) & 1u));
}

// One clock per block, after both velocity banks. Zero means dry,
// one marks settled water. During a flood the other words carry the
// source offset in two nibbles and elapsed time in 1/4096 seconds.
const WET_BANK = u32(FLOW_SIDE * FLOW_SIDE * FLOW_SIDE);

fn wet_index(cell: vec3<i32>, bank: u32) -> u32 {
    return 2u * FLOW_BANK + bank * WET_BANK + u32(cell.x + FLOW_SIDE * (cell.y + FLOW_SIDE * cell.z));
}

fn wet_clock(cell: vec3<i32>, bank: u32) -> u32 {
    if any(cell < vec3<i32>(0)) || any(cell >= vec3<i32>(FLOW_SIDE)) { return 1u; }
    return currents[wet_index(cell, bank)];
}

fn source_delta(clock: u32) -> vec2<i32> {
    return vec2<i32>(i32((clock >> 16u) & 15u), i32((clock >> 20u) & 15u)) - 8;
}
