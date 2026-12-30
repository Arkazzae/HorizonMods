// The shadows of the clouds. sky_dome.wgsl works out how much light gets through them to every place at sea level around
// the camera and keeps it in `cloud_shadow`: a fine map (red) that repeats every SHADOW_SPAN blocks and a coarse one
// (green) for the land far away, which repeats every FAR_SHADOW_SPAN. Blue and alpha say how high over the feet of the
// clouds the middle of what casts the shadow lies. Needs `climate` and `cloud_shadow` in `reads`.

const SHADOW_SPAN: f32 = 1024.0;
const FAR_SHADOW_SPAN: f32 = 4096.0;

fn cloud_column(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(cloud_shadow, noise_sampler, uv, 0.0);
}

// The share of sunlight that clouds let through to a point, which is relative to the camera.
fn cloud_shade(position: vec3<f32>) -> f32 {
    let strength = climate[C_CLOUD_DRIFT].z;
    if strength <= 0.0 { return 1.0; }
    // Light is parallel, so a point high up is shaded like the one at sea level that lies behind it.
    let from_light = climate[C_LIGHT_FROM].xyz;
    let way = from_light.xz / max(from_light.y, 0.09);
    let foot = position.xz + frame.camera_position.xz - way * (position.y + frame.camera_position.y - SEA_LEVEL);
    let aside = abs(position.xz - way * position.y);
    let radius = max(aside.x, aside.y);
    let far = smoothstep(SHADOW_SPAN * 0.36, SHADOW_SPAN * 0.48, radius);
    // At grazing angles even a nearby summit can project past the last
    // valid texel. Fade before the map would repeat on the other side.
    let rim = smoothstep(FAR_SHADOW_SPAN * 0.39, FAR_SHADOW_SPAN * 0.48, radius);
    var seen = vec2<f32>(0.0);
    if far < 1.0 { seen = cloud_column(foot / SHADOW_SPAN).rb * (1.0 - far); }
    if far > 0.0 { seen += cloud_column(foot / FAR_SHADOW_SPAN).ga * far; }
    // A summit stands among the clouds or over them, and what lies below it casts no shadow on it.
    let over = position.y + frame.camera_position.y - climate[C_CLOUDS].x;
    if over > 0.0 { seen.x = pow(max(seen.x, 1e-3), saturate(1.0 - over / max(seen.y * 2.0, 1.0))); }
    return 1.0 - strength * (1.0 - rim) * (1.0 - seen.x);
}
