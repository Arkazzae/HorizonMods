// The sky: gradient, stars, aurora, a square sun and moon, and a halo when ice crystals float in the air. Underground the
// gradient is the fog of the layer, so holes in the terrain don't glow.

fn stars(direction: vec3<f32>) -> f32 {
    // Stereographic coordinates cover the whole upper hemisphere in one
    // disk. A cell at the zenith has four times the solid angle of one on
    // the horizon, so adjust its probability of holding a star accordingly.
    let scale = 68.0;
    let cell = floor(direction.xz * (scale / (1.0 + direction.y)) + 0.5);
    let q = cell / scale;
    let area = 1.0 + dot(q, q);
    let seed = hash33(vec3<f32>(cell, 73.0));
    if seed.z * area * area > 0.104 { return 0.0; }
    let p = (cell + (seed.xy - 0.5) * 0.50) / scale;
    let star = vec3<f32>(2.0 * p.x, 1.0 - dot(p, p), 2.0 * p.y);

    // Project the centre once. Measure the profile in pixels so points
    // stay round even in the outer corners of a wide field of view.
    let view = (frame.view * vec4<f32>(direction, 0.0)).xyz;
    let centre = (frame.view * vec4<f32>(star, 0.0)).xyz;
    if centre.z >= 0.0 { return 0.0; }
    let focal = 0.5 * abs(frame.projection[1].y) * frame.resolution.y;
    let delta = (view.xy / view.z - centre.xy / centre.z) * focal;
    let magnitude = hash21(cell + 113.0);
    let radius = clamp(focal * (0.00085 + 0.00115 * magnitude), 0.72, 2.15);
    let r2 = dot(delta, delta) / (radius * radius);
    let pulse = 0.92 + 0.08 * sin(frame.time * (1.3 + seed.y) + seed.x * 32.0);
    let light = (0.22 + 0.92 * magnitude * magnitude) * pulse;
    return light * exp(-r2) * smoothstep(0.0, 0.14, star.y / area);
}

struct Plane { at: vec2<f32>, facing: f32 }

// Where a view ray meets the plane that carries a body of the sky, in units of its distance.
fn plane_of(direction: vec3<f32>, body: vec3<f32>) -> Plane {
    let facing = dot(direction, body);
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), body) + vec3<f32>(0.0, 0.0, 1e-5));
    let up = cross(body, right);
    return Plane(vec2<f32>(dot(direction, right), dot(direction, up)) / max(facing, 1e-3), facing);
}

// A square of half this size. Its edge fades inwards over `blur`, so it shrinks to a dim spot. Outwards, the light would
// line every wisp of cloud beside it.
fn square(p: vec2<f32>, half: f32, blur: f32) -> f32 {
    let inside = smoothstep(vec2<f32>(0.0), vec2<f32>(blur), half - abs(p));
    return inside.x * inside.y;
}

fn sun(direction: vec3<f32>, blur: f32) -> vec3<f32> {
    let disc = climate[C_GLOW].w;
    let plane = plane_of(direction, climate[C_SUN].xyz);
    if disc <= 0.0 || plane.facing <= 0.0 { return vec3<f32>(0.0); }
    let p = plane.at;
    let shine = square(p, 5.0 / 90.0, blur) * 7.0 + square(p, 7.0 / 90.0, blur) * 0.5 + 0.22 * exp(-length(p) * 7.0);
    var color = climate[C_SUN_COLOR].rgb * shine;

    let ice = climate[C_SHAFTS].w;
    if ice > 0.0 {
        // Ice plates bend light by 22 degrees, red the least. Plates that fall flat gather it left and right of the sun
        // into sun dogs, and their faces mirror it into a pillar above and below.
        let angle = acos(min(plane.facing, 1.0));
        let ring = vec3<f32>(bell(angle - 0.381, 0.017), bell(angle - 0.388, 0.018), bell(angle - 0.395, 0.020));
        let dog = vec2<f32>((abs(p.x) - 0.404) * 34.0, p.y * 15.0);
        // Only a low sun does that.
        let low = smoothstep(0.45, 0.10, climate[C_SUN].y);
        let pillar = 0.4 * low * exp(-abs(p.x) * 46.0) * exp(-abs(p.y) * 4.5);
        let circle = 0.12 * exp(-abs(p.y) * 70.0) * exp(-abs(p.x) * 1.6);
        color += climate[C_SUN_COLOR].rgb * ice * (ring * mix(0.17, 0.27, low) + vec3<f32>(1.0, 0.8, 0.6) * exp(-dot(dog, dog)) * 1.3 + pillar + circle);
    }
    return color * disc;
}

fn moon(direction: vec3<f32>, blur: f32) -> vec3<f32> {
    let disc = climate[C_BELT].w;
    let plane = plane_of(direction, climate[C_MOON].xyz);
    if disc <= 0.0 || plane.facing <= 0.0 { return vec3<f32>(0.0); }
    let p = plane.at;
    // The seas blur into each other before the edge does.
    let face = mix(0.75 + 0.35 * hash21(floor(floor(p * 110.0) / 2.0) + 57.0), 0.925, saturate(blur * 40.0));
    var color = square(p, 4.0 / 110.0, blur) * vec3<f32>(0.95, 1.0, 1.12) * face * 1.3 + vec3<f32>(0.5, 0.62, 0.9) * 0.1 * exp(-length(p) * 9.0);
    color += vec3<f32>(0.5, 0.6, 0.85) * 0.16 * climate[C_SHAFTS].w * bell(acos(min(plane.facing, 1.0)) - 0.388, 0.02);
    return color * disc;
}

fn cloud_sample(uv: vec2<f32>) -> vec4<f32> {
    let edge = 0.5 / vec2<f32>(textureDimensions(cloud_view));
    return textureSampleLevel(cloud_view, noise_sampler, clamp(uv, edge, 1.0 - edge), 0.0);
}

// Filter the half-size cloud buffer only while its history fills. Lightning adds its light to that history by a single ray
// each time, and where a near cloud ends before a far one, the grain of the rays would show in it.
fn sky_clouds(uv: vec2<f32>) -> vec4<f32> {
    let count = min(climate[C_CLOUD_HISTORY].w, 5.0 - 4.0 * saturate(climate[C_FLASH].w * 40.0));
    if count >= 5.0 { return cloud_sample(uv); }
    // Convolve bilinear sampling with a three-tap kernel per axis.
    // Pair adjacent taps so four filtered reads cover all sixteen texels.
    let size = vec2<f32>(textureDimensions(cloud_view));
    let at = uv * size - 0.5;
    let f = fract(at);
    let radius = (5.0 - count) / 12.0;
    let weight = mix(f, vec2<f32>(0.5), 2.0 * radius);
    let centre = floor(at) + 0.5;
    let lo = (centre - radius * (1.0 - f) / (1.0 - weight)) / size;
    let hi = (centre + 1.0 + radius * f / weight) / size;
    let top = mix(cloud_sample(lo), cloud_sample(vec2<f32>(hi.x, lo.y)), weight.x);
    let bottom = mix(cloud_sample(vec2<f32>(lo.x, hi.y)), cloud_sample(hi), weight.x);
    return mix(top, bottom, weight.y);
}

fn sky(input: SkyInput) -> vec4<f32> {
    // Clear-depth pixels in unloaded chunks must meet the same water as the far terrain.
    if frame.eye_in == 1u { return vec4<f32>(climate[C_FOG].rgb, 1.0); }
    let d = input.direction;
    // What the clouds add, and the share of the light behind them that comes through.
    var veil = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if climate[C_TOP].w > 0.01 {
        let high = cirrus(d);
        veil = vec4<f32>(high.rgb, 1.0 - high.a);
        // The clouds of this frame, drawn before the world at half its size.
        let clip = frame.projection * frame.view * vec4<f32>(d, 0.0);
        if cloud_quality > 0u && clip.w > 0.0 {
            let uv = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
            let low = sky_clouds(uv);
            veil = vec4<f32>(veil.rgb * low.a + low.rgb, veil.a * low.a);
        }
    }
    var color = sky_gradient(d);
    if d.y > 0.0 && climate[C_SUN].w > 0.0 {
        color += stars(d) * climate[C_SUN].w;
    }
    if aurora_quality > 0u && d.y > 0.02 && climate[C_MOON].w > 0.0 {
        let dither = fract(hash31(floor(d * 900.0)) + select(0.0, f32(frame.frame_index % 32u), temporal) * 0.6180340);
        color += aurora(d, dither) * climate[C_MOON].w * aurora_brightness;
    }
    if d.y > -0.03 {
        let above = smoothstep(-0.03, 0.02, d.y);
        // Cloud scatters the light of a body forwards. The more of it there is on the way, the softer the body gets.
        let blur = max(-log(max(veil.a, 1e-4)) * 0.05, 1e-5);
        color += (sun(d, blur) + moon(d, blur)) * above;
    }
    color = color * veil.a + veil.rgb;
    let engine = engine_fog_only();
    if engine > 0.0 {
        color = mix(color, frame.fog_color, engine);
    }
    return vec4<f32>(color, 1.0);
}
