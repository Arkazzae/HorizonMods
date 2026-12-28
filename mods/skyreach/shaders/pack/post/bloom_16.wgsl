fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let pixel = input.cell.xy;
    let uv = (vec2<f32>(pixel) + 0.5) / vec2<f32>(textureDimensions(bloom_16));
    let sum = textureSampleLevel(glow_16, linear_sampler, uv, 0.0).rgb + doubled(glow_32, uv);
    textureStore(bloom_16, vec2<i32>(pixel), vec4<f32>(sum, 1.0));
}
