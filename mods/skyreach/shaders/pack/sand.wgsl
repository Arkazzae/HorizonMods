// Wind ripples and grains on sand. Off for now, so dry sand keeps its
// vanilla texture. Sand still darkens at the waterline and in rain.
// SAND_BANKS in snow.rs switches the slopes.
const LOOSE_SAND: bool = false;

// Distance to the footprint of the nearest wet neighbour. Including the
// corners keeps the damp margin continuous around the end of a stream.
fn sand_moisture(p: vec3<f32>, bank: bool, width: f32) -> f32 {
    let bed = vec3<f32>(floor(p.x), select(round(p.y), floor(p.y), bank) - 1.0, floor(p.z));
    var mask = surface_data(bed) >> 20u;
    if mask == 0u { return 0.0; }
    if (mask & 512u) != 0u { return 1.0; }
    var nearest = 1.0;
    let point = fract(p.xz) - 0.5;
    while mask != 0u {
        let i = firstTrailingBit(mask);
        let centre = vec2<f32>(f32(i % 3u), f32(i / 3u)) - 1.0;
        let delta = max(abs(point - centre) - 0.5, vec2<f32>(0.0));
        nearest = min(nearest, dot(delta, delta));
        mask &= mask - 1u;
    }
    let rise = select(0.0, fract(p.y), bank);
    return 1.0 - smoothstep(0.08, width, sqrt(nearest) + rise);
}

// XYZ perturb the normal, W modulates the original sand or red sand.
// Fade the smallest grains before they are narrower than a pixel.
fn sand_surface(input: MaterialInput, normal: vec3<f32>, view: vec3<f32>, distance: f32, bank: bool) -> vec4<f32> {
    let p = world(input.position);
    let pixel = 2.0 * distance / (frame.resolution.y * abs(frame.projection[1].y) * max(dot(view, normal), 0.08));
    let near = 1.0 - smoothstep(23.0, 31.0, distance);
    let wind = snow_noise(p.xz / 35.0);
    let rain = climate[C_DAMP].z * smoothstep(14.0 / 15.0, 1.0, input.light.y);
    let shore = sand_moisture(p, bank, 0.55 + 0.37 * wind.r) * near;
    let wet = max(shore, rain * 0.70 * (1.0 - smoothstep(28.0, 40.0, distance)));
    if !LOOSE_SAND { return vec4<f32>(0.0, 0.0, 0.0, 1.0 - 0.45 * wet); }
    let dry = 1.0 - 0.83 * wet;
    let fine = 1.0 - smoothstep(0.003, 0.014, pixel);
    let ripple = (1.0 - smoothstep(0.035, 0.11, pixel)) * (1.0 - smoothstep(18.0, 40.0, distance));
    let grain = (snow_noise(p.xz * 0.43).rgb - 0.5) * fine;
    let across = vec2<f32>(0.36, 0.933);
    let phase = dot(p.xz, across) * 25.0 + wind.g * 6.0 + sin(p.x * 2.7 + p.z);
    let wave = ripple * (0.25 + 0.75 * wind.b);
    let tilt = (across * (cos(phase) * wave * 0.11) + grain.xy * 0.15) * dry;
    let shade = 1.0 + (sin(phase) * wave * 0.065 + grain.z * 0.24) * dry;
    return vec4<f32>(tilt.x, 0.0, tilt.y, shade * (1.0 - 0.45 * wet));
}
