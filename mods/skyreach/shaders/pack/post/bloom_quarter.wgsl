fn post(input: PostInput) -> vec4<f32> {
    let sum = textureSampleLevel(glow_quarter, linear_sampler, input.uv, 0.0).rgb + doubled(bloom_8, input.uv);
    return vec4<f32>(sum, 1.0);
}
