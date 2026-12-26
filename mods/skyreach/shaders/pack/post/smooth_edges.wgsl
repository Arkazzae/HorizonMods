// Edge smoothing on the finished picture, after the idea of FXAA (Lottes, 2009): find edges by brightness, then blur a
// little along them. Written for this pack and simpler than the original.

fn shown(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(previous, linear_sampler, uv, 0.0).rgb;
}

// Brightness as the eye will see it after the tone curve, so that lamps don't count a hundred times.
fn seen(color: vec3<f32>) -> f32 {
    let l = luma(color);
    return sqrt(l / (1.0 + l));
}

fn post(input: PostInput) -> vec4<f32> {
    // Temporal smoothing did it already, and better.
    if temporal { return input.color; }
    let px = 1.0 / frame.resolution;
    let center = input.color.rgb;
    let c = seen(center);
    let nw = seen(shown(input.uv + vec2<f32>(-0.5, -0.5) * px));
    let ne = seen(shown(input.uv + vec2<f32>(0.5, -0.5) * px));
    let sw = seen(shown(input.uv + vec2<f32>(-0.5, 0.5) * px));
    let se = seen(shown(input.uv + vec2<f32>(0.5, 0.5) * px));
    let low = min(c, min(min(nw, ne), min(sw, se)));
    let high = max(c, max(max(nw, ne), max(sw, se)));
    if high - low < max(0.035, high * 0.11) { return input.color; }

    // The edge runs across the steepest change of brightness.
    var along = vec2<f32>((sw + se) - (nw + ne), (nw + sw) - (ne + se));
    let smallest = min(abs(along.x), abs(along.y)) + (nw + ne + sw + se) * 0.03 + 1e-4;
    along = clamp(along / smallest, vec2<f32>(-7.0), vec2<f32>(7.0)) * px;
    let short_blur = 0.5 * (shown(input.uv - along / 6.0) + shown(input.uv + along / 6.0));
    let long_blur = 0.5 * short_blur + 0.25 * (shown(input.uv - along * 0.5) + shown(input.uv + along * 0.5));
    let l = seen(long_blur);
    return vec4<f32>(select(long_blur, short_blur, l < low || l > high), 1.0);
}
