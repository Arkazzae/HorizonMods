// Grids travel with different parts of the shower. The first is shared
// by all quality levels above Vanilla. Spray doubles as windblown ice.
const WEATHER_SIDE = 32u;
const WEATHER_CELLS = WEATHER_SIDE * WEATHER_SIDE * WEATHER_SIDE;
const DROPS = 0u;
const HEAVY = 1u;
const SPRAY = 2u;

fn weather_column(at: vec3<f32>) -> u32 {
    let cell = vec2<u32>(clamp(floor(at.xz + frame.camera_fraction.xz) + 16.0, vec2<f32>(0.0), vec2<f32>(31.0)));
    return cell.x + WEATHER_SIDE * cell.y;
}

// The end of the particle buffer holds one impact and its three beads
// per half-block square. This grid stays fixed to the surface.
const IMPACT_RATE = 2.3;

struct Impact {
    centre: vec2<f32>,
    age: f32,
    force: f32,
    size: f32,
}

// The material and the droplet pass must choose the very same impact,
// including across block boundaries. Use integer noise in both stages.
fn impact_hash(key: u32) -> f32 {
    var h = (key ^ (key >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    return f32((h ^ (h >> 16u)) >> 8u) / 16777216.0;
}

fn rain_impact(tile: vec2<i32>, layer: u32, incoming: bool) -> Impact {
    let cell = vec2<u32>(tile & vec2<i32>(511));
    let key = cell.x + cell.y * 512u + layer * 262144u;
    let tick = frame.time * IMPACT_RATE + impact_hash(key);
    // The lens also sees the last part of the next drop's descent.
    let step = floor(tick + select(0.0, 0.18, incoming));
    let event = key * 5u + u32(step) * 0x9e3779b9u;
    let jitter = vec2<f32>(impact_hash(event + 1u), impact_hash(event + 2u));
    let strength = smoothstep(0.0, 0.16, climate[C_SQUALL].z - impact_hash(event + 3u) + 0.1);
    return Impact(0.5 + (jitter - 0.5) * 0.39, tick - step, strength, impact_hash(event + 4u));
}
