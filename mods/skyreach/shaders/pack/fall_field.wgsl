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
    let index = FALL_HISTORY + fall_cell(cell + delta);
    let bottom = fall_foot(lamp_seen[index]);
    let state = unpack2x16float(lamp_seen[index + FALL_AREA]);
    let d = fract(p.xz) - 0.5 - vec2<f32>(delta);
    return Fall(bottom, state.x, d - clamp(d, vec2<f32>(-0.5), vec2<f32>(0.5)), state.y);
}
