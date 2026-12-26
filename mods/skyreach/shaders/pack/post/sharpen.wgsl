// Puts the smoothed picture back into the chain and gives it back the crispness that averaging took. The amount follows
// the contrast that is already there, after the idea of AMD's CAS (2019); own code.

fn post(input: PostInput) -> vec4<f32> {
    let last = vec2<i32>(frame.resolution) - 1;
    let texel = vec2<i32>(input.pixel);
    let c = textureLoad(steady, texel, 0).rgb;
    let n = textureLoad(steady, clamp(texel + vec2<i32>(0, -1), vec2<i32>(0), last), 0).rgb;
    let s = textureLoad(steady, clamp(texel + vec2<i32>(0, 1), vec2<i32>(0), last), 0).rgb;
    let w = textureLoad(steady, clamp(texel + vec2<i32>(-1, 0), vec2<i32>(0), last), 0).rgb;
    let e = textureLoad(steady, clamp(texel + vec2<i32>(1, 0), vec2<i32>(0), last), 0).rgb;
    let low = min(c, min(min(n, s), min(w, e)));
    let high = max(c, max(max(n, s), max(w, e)));
    let amount = 0.30 * (1.0 - saturate(luma(high - low) / (luma(high) + 0.05)));
    let sharp = c + (c * 4.0 - n - s - w - e) * amount * 0.5;
    return vec4<f32>(clamp(sharp, low * 0.92, high * 1.08), 1.0);
}
