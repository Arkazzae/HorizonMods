// The same radial falloff softens the bright wick and the pool of light.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let d = dot(input.uv, input.uv);
    let falloff = max(0.0, 1.0 - d);
    return vec4<f32>(input.color.rgb, input.color.a * falloff * falloff / (1.0 + 5.0 * d));
}
