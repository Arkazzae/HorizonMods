// Helpers that the material has no use for. They lie outside common.wgsl because its module is nearly full.

// Full sky light at the eyes keeps the near weather out of rooms and tunnels.
// Horizon still handles distant columns through openings with its height map.
fn near_weather() -> f32 {
    if precipitation_quality == 0u || frame.eye_in != 0u || frame.dimension != 0 { return 0.0; }
    return smoothstep(0.94, 1.0, frame.eye_light.y) * (1.0 - engine_fog_only());
}

fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * vec3<f32>(0.1031, 0.1137, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z * 5.17);
}

// The film curve of art/vibe: Narkowicz's published fit of ACES. Per channel, linear light in and out.
fn film(color: vec3<f32>) -> vec3<f32> {
    let c = max(color, vec3<f32>(0.0));
    return saturate(c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14));
}
