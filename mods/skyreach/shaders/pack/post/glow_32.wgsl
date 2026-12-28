fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let pixel = input.cell.xy;
    let uv = (vec2<f32>(pixel) + 0.5) / vec2<f32>(textureDimensions(glow_32));
    textureStore(glow_32, vec2<i32>(pixel), vec4<f32>(halved(glow_16, uv), 1.0));
}
