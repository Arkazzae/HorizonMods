// Diamond dust at night: flat ice crystals mirror every lamp into a column of light above it. For each pixel this looks
// at what glows below it on the screen, and how tall a column of 17 blocks would be at that distance.

const SAMPLES: u32 = 14u;

fn post(input: PostInput) -> vec4<f32> {
    let strength = climate[C_WEATHER].w;
    if strength <= 0.03 { return vec4<f32>(0.0); }
    let blocks_to_uv = 17.0 * 0.5 * frame.projection[1][1];
    let dither = screen_noise(input.pixel);
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < SAMPLES; i += 1u) {
        let k = (f32(i) + dither) / f32(SAMPLES);
        let below = k * k * 0.7;
        let uv = vec2<f32>(input.uv.x, input.uv.y + below);
        if uv.y >= 1.0 { break; }
        let depth = depth_at(uv);
        if depth <= 0.0 { continue; }
        let tall = blocks_to_uv / max(length(view_position(uv, depth)), 1.0);
        let lamp = textureSampleLevel(glow_quarter, linear_sampler, uv, 0.0).rgb;
        sum += lamp * smoothstep(tall, 0.0, below) * (0.3 + k);
    }
    return vec4<f32>(sum / f32(SAMPLES) * strength * 0.55, 1.0);
}
