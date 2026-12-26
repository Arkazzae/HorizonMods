// A fall's foot, local horizontal distance to the column and visible drop.
fn fall_at(p: vec3<f32>) -> vec3<f32> {
    let range = length(p.xz - frame.camera_position.xz);
    if range > 62.0 { return vec3<f32>(0.0, 99.0, 0.0); }
    let cell = vec2<i32>(floor(p.xz));
    let entry = lamp_seen[FALL_GRID + 2u * FALL_AREA + fall_cell(cell)];
    if entry == 0u { return vec3<f32>(0.0, 99.0, 0.0); }
    let delta = vec2<i32>(i32(entry & 15u), i32((entry >> 4u) & 15u)) - 5;
    let index = FALL_GRID + fall_cell(cell + delta);
    let bottom = 4096.0 - f32(lamp_seen[index + FALL_AREA]);
    let top = f32(lamp_seen[index]) - 4095.0;
    let d = length(fract(p.xz) - 0.5 - vec2<f32>(delta));
    return vec3<f32>(bottom, d, top - bottom);
}
