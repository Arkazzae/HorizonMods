// The aurora, for the sky and for what water mirrors.

override aurora_quality: u32 = 2u;
override aurora_brightness: f32 = 1.0;

// Curtains of light, cut into slices that lie one above another. Each slice shows where a folded sine is near zero.
fn aurora(direction: vec3<f32>, dither: f32) -> vec3<f32> {
    let slices = array<u32, 4>(0u, 8u, 14u, 26u)[aurora_quality];
    var sum = vec3<f32>(0.0);
    let t = frame.time;
    for (var i = 0u; i < slices; i += 1u) {
        let a = (f32(i) + dither) / f32(slices);
        let p = direction.xz / (direction.y + 0.12) * (1.0 + a * 0.55);
        let warp = textureSampleLevel(noise, noise_sampler, vec2<f32>(p.x * 0.9 + t * 0.03, p.y * 0.5) / 16.0, 0.0).r * 3.0;
        let curtain = pow(1.0 - abs(sin(p.y * 1.1 + warp + p.x * 0.35)), 7.0);
        let rays = textureSampleLevel(noise, noise_sampler, vec2<f32>((p.x * 7.0 + warp * 3.0) / 32.0, t * 0.004), 0.0).g;
        sum += curtain * rays * (1.0 - a) * smoothstep(-0.02, 0.12, a) * mix(vec3<f32>(0.08, 0.90, 0.45), vec3<f32>(0.55, 0.18, 0.85), a);
    }
    return sum * smoothstep(0.02, 0.2, direction.y) * 0.32 * 14.0 / f32(max(slices, 1u));
}
