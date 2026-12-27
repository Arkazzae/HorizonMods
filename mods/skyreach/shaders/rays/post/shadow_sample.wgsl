override lamp_shadows: u32 = 1u;

fn traced_shadows() -> bool {
    return lamp_shadows != 0u && frame.has_ray_tracing != 0u;
}

// A single ray through a narrow gap can leave an isolated bright pixel
// until enough frames accumulate. Only smooth a continuous surface in
// a cell where some lamp light made it through and some was blocked.
fn shadow_sample(now: vec3<f32>, mean: vec3<f32>, position: vec3<f32>, flatness: f32, age: f32) -> vec3<f32> {
    if !traced_shadows() || age >= OLDEST || flatness <= 0.0 { return now; }
    let at = position - normalize(position) * 0.05 + (frame.camera_position - local_corner());
    if any(at < vec3<f32>(0.0)) || any(at >= vec3<f32>(40.0)) { return now; }
    let cell = local_texel(vec3<i32>(at));
    let visible = textureLoad(local_light, cell, 0).a;
    let blocked = textureLoad(local_light, cell + vec2<i32>(0, 200), 0).a;
    let partial = smoothstep(0.0, 0.01, min(visible, blocked));
    return mix(now, mean, partial * flatness * (1.0 - smoothstep(0.0, OLDEST, age)));
}
