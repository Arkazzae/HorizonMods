// Distance to the footprint of a water column. Along a straight curtain the
// direction is perpendicular to it, and at its ends the waves fan out.
struct Fall {
    foot: f32,
    drop: f32,
    outward: vec2<f32>,
    light: f32,
}

fn fall_at(p: vec3<f32>) -> Fall {
    let cell = vec2<i32>(floor(p.xz));
    let entry = lamp_seen[FALL_GRID + 2u * FALL_AREA + fall_cell(cell)];
    if entry == 0u { return Fall(); }
    let delta = vec2<i32>(i32(entry & 15u), i32((entry >> 4u) & 15u)) - FALL_RADIUS;
    let index = FALL_GRID + fall_cell(cell + delta);
    let sample = lamp_seen[index + FALL_AREA];
    let bottom = 4096.0 - f32(sample >> 16u);
    let top = f32(lamp_seen[index]) - 4095.0;
    let d = fract(p.xz) - 0.5 - vec2<f32>(delta);
    let light = f32(sample & 65535u) / 32767.0;
    return Fall(bottom, top - bottom, d - clamp(d, vec2<f32>(-0.5), vec2<f32>(0.5)), light);
}
