override snow_sparkle: bool = true;
override snow_relief: f32 = 1.0;

const NO_DRIFT: vec4<f32> = vec4<f32>(0.0, 1.0, 0.0, 0.5);

// Glints of single crystals: every sixteenth of a block has its own tilt and flashes when it mirrors the light at you.
fn glints(position: vec3<f32>, normal: vec3<f32>, light_from: vec3<f32>) -> f32 {
    let distance = length(position);
    if !snow_sparkle || distance > 26.0 { return 0.0; }
    let cell = floor((world(position) - normal * 0.01) * 16.0);
    let tilt = hash33(cell) * 2.0 - 1.0;
    let mirror = normalize(normal + tilt * 0.85);
    let halfway = normalize(light_from - position / max(distance, 1e-3));
    // Up close a sixteenth of a block is a big square, and a crystal should stay a point.
    let inside = abs(fract((world(position) - normal * 0.01) * 16.0) - 0.5) * (1.0 - abs(normal));
    let radius = clamp(distance * 0.035, 0.10, 0.48);
    let point = (1.0 - smoothstep(0.25 * radius, radius, length(inside))) * select(1.0, 0.25, reduced_flashing);
    return point * smoothstep(0.993, 0.9995, dot(mirror, halfway)) * (1.0 - smoothstep(14.0, 26.0, distance));
}

// Along and across the usual wind.
const WIND_ALONG: vec2<f32> = vec2<f32>(0.943, 0.333);
const WIND_ACROSS: vec2<f32> = vec2<f32>(-0.333, 0.943);
const DRIFT_MIX: vec2<f32> = vec2<f32>(0.6, 0.4);
const DRIFT_RISE: vec2<f32> = vec2<f32>(2.2, 4.0);

// Wind lays snow in long low ridges. Tilts the top of the snow by them; `w` is how high
// the place lies between 0 and 1.
fn drifted(position: vec3<f32>) -> vec4<f32> {
    let near = 1.0 - smoothstep(16.0, 56.0, length(position));
    if near <= 0.0 { return NO_DRIFT; }
    let p = world(position).xz;
    let at = vec2<f32>(dot(p, WIND_ALONG) / 46.0, dot(p, WIND_ACROSS) / 17.0);
    let e = 0.012;
    let here = textureSampleLevel(noise, noise_sampler, at, 0.0).rg;
    let along = textureSampleLevel(noise, noise_sampler, at + vec2<f32>(e, 0.0), 0.0).rg;
    let across = textureSampleLevel(noise, noise_sampler, at + vec2<f32>(0.0, e), 0.0).rg;
    let mixed = DRIFT_MIX;
    let slope = vec2<f32>(dot(along - here, mixed), dot(across - here, mixed)) * near * DRIFT_RISE;
    let tilt = vec2<f32>(slope.x * 0.943 - slope.y * 0.333, slope.x * 0.333 + slope.y * 0.943);
    return vec4<f32>(normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y)), mix(0.5, dot(here, mixed), near));
}

// Section quads use a pale blue tint (e0..ef f2..fa ff) and carry the
// horizontal components of the bank normal in their sprite UVs.
fn bank_normal(input: MaterialInput) -> vec3<f32> {
    let n = 2.0 * input.uv - 1.0;
    return normalize(vec3<f32>(n.x, sqrt(max(1.0 - dot(n,n), 0.001)), n.y));
}

struct SnowSurface {
    tilt: vec3<f32>,
    tint: vec3<f32>,
}

fn snow_noise(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(noise, noise_sampler, uv, 0.0);
}

const CLUMPS: vec2<f32> = vec2<f32>(0.62, 0.38);
const LOFT_SIZE: vec2<f32> = vec2<f32>(12.5, 9.5);
const LOFT_DX: vec2<f32> = vec2<f32>(0.006, 0.0);
const LOFT_DY: vec2<f32> = vec2<f32>(0.0, 0.008);
const POCKET_BLUE: vec3<f32> = vec3<f32>(0.31, 0.23, 0.13);

// Round off the crests, leaving deeper, cooler pockets between clumps.
fn snow_loft(uv: vec2<f32>) -> f32 {
    let n = snow_noise(uv).rg;
    let hollow = 1.0 - dot(n, CLUMPS);
    return 1.0 - hollow * hollow;
}

fn snow_plane(plane: vec2<f32>, strength: f32, pixel: f32, facing: f32) -> SnowSurface {
    let uv = plane / LOFT_SIZE + snow_noise(plane / 14.0).rg * 0.065;
    let slope = vec2<f32>(snow_loft(uv + LOFT_DX) - snow_loft(uv - LOFT_DX), snow_loft(uv + LOFT_DY) - snow_loft(uv - LOFT_DY));
    let tilt = vec3<f32>(slope, 0.0);

    let grain = snow_noise(plane * 0.42).a - 0.5;
    let pocket = 1.0 - smoothstep(0.08, 0.95, snow_loft(uv));
    let frost = grain * 0.13 * (1.0 - smoothstep(0.002, 0.012, pixel)) + 0.08 * (1.0 - facing);
    let tint = WHITE + strength * (vec3<f32>(frost) - pocket * POCKET_BLUE);
    return SnowSurface(-tilt * strength * 0.65, tint);
}

fn snow_surface(input: MaterialInput, normal: vec3<f32>, view: vec3<f32>, distance: f32, cover: f32) -> SnowSurface {
    let facing = saturate(dot(normal, view));
    let pixel = 2.0 * distance / (frame.resolution.y * abs(frame.projection[1].y) * max(facing, 0.08));
    let near = (1.0 - smoothstep(18.0, 46.0, distance)) * (1.0 - smoothstep(0.025, 0.13, pixel));
    if near <= 0.0 { return SnowSurface(vec3<f32>(0.0), vec3<f32>(1.0)); }

    // Project in world space so the nap continues across neighbouring blocks and thin layers.
    let p = world(input.position);
    let loose = (input.tags & 8u) != 0u;
    let strength = near * cover * snow_relief * select(1.0, 1.32, loose);

    // High banks stretch a top projection into long vertical streaks.
    // Blend in the two side projections only where the snow turns down.
    let top = smoothstep(0.18, 0.78, abs(normal.y));
    let side = smoothstep(0.25, 0.75, abs(normal.x) - abs(normal.z) + 0.5);
    var powder = SnowSurface(vec3<f32>(0.0), vec3<f32>(0.0));
    if top > 0.0 {
        let layer = snow_plane(p.xz, strength, pixel, facing);
        powder = SnowSurface(layer.tilt.xzy * top, layer.tint * top);
    }
    if top < 1.0 {
        let relief = strength * mix(0.44, 1.0, top);
        if side > 0.0 {
            let layer = snow_plane(p.zy, relief, pixel, facing);
            let weight = side * (1.0 - top);
            powder.tilt += layer.tilt.zyx * weight;
            powder.tint += layer.tint * weight;
        }
        if side < 1.0 {
            let layer = snow_plane(p.xy, relief, pixel, facing);
            let weight = (1.0 - side) * (1.0 - top);
            powder.tilt += layer.tilt * weight;
            powder.tint += layer.tint * weight;
        }
    }
    return powder;
}
