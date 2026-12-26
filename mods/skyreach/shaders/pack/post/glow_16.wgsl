fn post(input: PostInput) -> vec4<f32> {
    return vec4<f32>(halved(glow_8, input.uv), 1.0);
}
