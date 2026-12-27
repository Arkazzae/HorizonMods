// A dry stroke catches on the high spots of the surface. Keep the pattern
// in drawing coordinates so adjacent runs meet and the dust stays put.
fn dust(x: u32, y: u32) -> u32 {
    var v = x * 1597334677u + y * 3812015801u + 17u;
    v = (v ^ (v >> 16u)) * 2246822519u;
    return (v ^ (v >> 13u)) & 255u;
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let footprint = fwidth(input.uv);
    // Negative UVs mark the wood that covers a sign's printed motif.
    if input.uv.x < 0.0 {
        return input.color;
    }

    let p = vec2<u32>(floor(input.uv));
    let speck = dust(p.x, p.y);
    let streak = dust((p.x + p.y % 3u) / 4u + 71u, p.y + 13u);
    var coverage = 1.0;
    if speck < 14u {
        coverage = 98.0 / 255.0;
    } else if speck < 40u || streak < 30u {
        coverage = 185.0 / 255.0;
    } else if speck < 110u || streak < 97u {
        coverage = 235.0 / 255.0;
    }
    // Fade towards the average coverage as grains fall below a screen pixel.
    let distant = smoothstep(0.55, 1.6, max(footprint.x, footprint.y));
    let alpha = input.color.a * mix(coverage, 0.88, distant);
    return vec4<f32>(input.color.rgb, alpha);
}
