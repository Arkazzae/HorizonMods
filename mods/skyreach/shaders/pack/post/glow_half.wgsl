// Only what is bright enough to glow: lamps, crystals, the sun.
fn post(input: PostInput) -> vec4<f32> {
    let color = halved(scene_color, input.uv);
    let brightest = max(color.r, max(color.g, color.b));
    // Under the open sky sunlit snow is bright too, and a glow on all of it would lie on the picture like milk.
    let day = climate[C_SURFACE].x * climate[C_SUN_COLOR].w;
    let share = smoothstep(mix(0.56, 1.6, day), mix(1.45, 5.0, day), brightest);
    return vec4<f32>(min(color * share, vec3<f32>(8.0)), 1.0);
}
