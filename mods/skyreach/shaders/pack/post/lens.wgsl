// Underwater distortion and vignette.
override underwater_waves: f32 = 1.0;
override vignette: f32 = 1.0;

fn picture(uv: vec2<f32>) -> vec3<f32> {
    // Mirrored at the edges, so a shifted picture never smears its last row.
    let inside = 1.0 - abs(1.0 - abs(uv));
    return textureSampleLevel(previous, linear_sampler, inside, 0.0).rgb;
}

fn post(input: PostInput) -> vec4<f32> {
    let aspect = frame.resolution.x / frame.resolution.y;
    let from_center = input.uv * 2.0 - 1.0;
    let r2 = dot(from_center, from_center);
    let t = frame.time;
    var uv = input.uv;

    let wet = climate[C_CEILING].w * underwater_waves;
    if wet > 0.0 {
        // Keep nearby edges still. Surface waves already refract the sky.
        let far = select(1.0, smoothstep(1.0, 14.0, length(view_position(uv, max(input.depth, 1e-6)))), input.depth > 0.0);
        let drift = vec2<f32>(sin(uv.y * 8.0 + t * 0.74), cos(uv.x * 6.0 + t * 0.58));
        uv += drift * vec2<f32>(1.0 / aspect, 1.0) * (0.00058 * wet * far);
    }

    // Fast drops would leave ghosts in the temporal history.
    var color = precipitation(input, picture(uv));
    // Weak on purpose: the game draws a vignette of its own in dark places.
    color *= 1.0 - r2 * 0.045 * vignette;
    return vec4<f32>(max(color, vec3<f32>(0.0)), 1.0);
}
