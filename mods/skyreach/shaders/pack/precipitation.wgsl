// Grids travel with different parts of the shower. The first is shared
// by all quality levels above Vanilla. Spray doubles as windblown ice.
const WEATHER_SIDE = 32u;
const WEATHER_CELLS = WEATHER_SIDE * WEATHER_SIDE * WEATHER_SIDE;
const DROPS = 0u;
const HEAVY = 1u;
const SPRAY = 2u;

fn particle_index(cell: vec3<u32>, layer: u32) -> u32 {
    return 2u * (cell.x + WEATHER_SIDE * (cell.y + WEATHER_SIDE * cell.z) + WEATHER_CELLS * layer);
}

fn particle_motion(layer: u32) -> vec4<f32> {
    return climate[C_FINE + layer];
}

fn particle_scale(layer: u32) -> f32 {
    return select(0.5, 1.0, layer == HEAVY);
}

fn particle_offset(layer: u32) -> vec3<f32> {
    return (frame.camera_fraction - particle_motion(layer).xyz) / particle_scale(layer);
}

fn has_spray(snow: bool) -> bool {
    return !snow || climate[C_WEATHER].y > 0.01;
}

fn tumble_rate(layer: u32) -> f32 {
    return array<f32, 3>(3.1, 1.85, 7.6)[layer];
}

fn precipitation_velocity(layer: u32, snow: bool) -> vec3<f32> {
    // Large drops have more inertia. Small droplets trail across the
    // wind and spend longer in a gust before reaching the surface.
    let air = climate[C_SQUALL].xy;
    let drag = climate[C_DROP_WIND];
    let wind = select(select(drag.xy, drag.zw, layer == HEAVY), air, layer == SPRAY);
    if snow {
        let fall = array<f32, 3>(0.68, 1.24, 0.16)[layer];
        return vec3<f32>(wind.x, -fall, wind.y);
    }
    let speed = array<f32, 3>(6.6, 8.95, 4.35)[layer];
    return vec3<f32>(wind.x, -speed, wind.y);
}

fn weather_column(at: vec3<f32>) -> u32 {
    let cell = vec2<u32>(clamp(floor(at.xz + frame.camera_fraction.xz) + 16.0, vec2<f32>(0.0), vec2<f32>(31.0)));
    return cell.x + WEATHER_SIDE * cell.y;
}

// The end of the particle buffer holds one impact and its three beads
// per half-block square. This grid stays fixed to the surface.
const IMPACT_RATE = 2.3;

fn impact_index(tile: vec2<u32>) -> u32 {
    return 6u * WEATHER_CELLS + 4u * (tile.x + WEATHER_SIDE * tile.y);
}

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
