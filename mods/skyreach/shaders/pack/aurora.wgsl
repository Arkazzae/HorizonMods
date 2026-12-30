// The aurora, for the sky and for what water mirrors.

override aurora_quality: u32 = 2u;
override aurora_brightness: f32 = 1.0;

// Integrate a tilted sheet along the view ray. Each column has a
// continuous centre line. Noise along the sheet modulates its folds and
// strands without punching gaps through the entire height of the light.
fn aurora(direction: vec3<f32>, dither: f32) -> vec3<f32> {
    let slices = array<u32, 4>(0u, 8u, 14u, 26u)[aurora_quality];
    var sum = vec3<f32>(0.0);
    let t = frame.time;
    let ray = direction.xz / (direction.y + 0.12);
    let along = dot(ray, vec2<f32>(0.92, 0.392));
    let across = dot(ray, vec2<f32>(-0.392, 0.92));
    let drift = 0.055 * sin(t * 0.071) + 0.025 * sin(t * 0.19);
    for (var i = 0u; i < slices; i += 1u) {
        let a = (f32(i) + dither) / f32(slices);
        let height = 1.0 + a * 0.58;
        let x = along * height + a * 0.075;
        let y = across * height - a * 0.36;
        let fold = textureSampleLevel(noise, noise_sampler, vec2<f32>(x * 0.026 + t * 0.0009, t * 0.0012), 0.0).rg - 0.5;
        let arc = 0.16 * sin(x * 2.65 + t * 0.063) + 0.061 * sin(x * 7.6 - t * 0.084) + fold.x * 0.14;
        let offset = y + 0.10 - drift - arc;
        let strand = textureSampleLevel(noise, noise_sampler, vec2<f32>(x * 0.78 + fold.y * 0.042, t * 0.0025), 0.0).gb;
        let body = bell(offset, 0.062 + 0.058 * a) + 0.21 * bell(offset, 0.25);
        let echo = bell(offset - 0.45 - 0.17 * fold.y + 0.45 * arc, 0.05 + 0.05 * a);
        let rays = (body + 0.27 * echo) * (0.35 + strand.x * strand.x + 0.52 * strand.y + 0.30 * fold.y);
        let light = mix(vec3<f32>(0.045, 0.91, 0.50), vec3<f32>(0.48, 0.20, 0.88), smoothstep(0.17, 0.90, a));
        sum += light * rays * smoothstep(0.0, 0.13, a) * (1.0 - smoothstep(0.24, 1.0, a));
    }
    return sum * smoothstep(0.02, 0.23, direction.y) * 1.55 / f32(max(slices, 1u));
}
