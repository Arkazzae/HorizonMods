// Motion and particle buffer addressing for the simulation and lens passes.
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

fn impact_index(tile: vec2<u32>) -> u32 {
    return 6u * WEATHER_CELLS + 4u * (tile.x + WEATHER_SIDE * tile.y);
}
