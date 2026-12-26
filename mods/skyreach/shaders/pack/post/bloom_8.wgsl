fn post(input: PostInput) -> vec4<f32> {
    return vec4<f32>(textureSampleLevel(glow_8, linear_sampler, input.uv, 0.0).rgb + doubled(bloom_16, input.uv), 1.0);
}
