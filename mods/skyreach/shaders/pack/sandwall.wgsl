// A wall of sand on its way over a desert, see `C_FRONT`. Lobes swell out of its face, climb and roll back over the top.
// Lengths are blocks. Needs `climate` in the stage's `reads`.

// No lobe rises higher than this (world y) or hangs further out in front of the edge.
const SAND_TOP: f32 = 250.0;
const SAND_LEAD: f32 = 74.0;
// The share of light that a block of it takes at the ground.
const SAND_THICK: f32 = 0.060;

// How deep a place lies in the wall, negative outside.
fn sand_depth(p: vec3<f32>, fine: bool) -> f32 {
    let front = climate[C_FRONT];
    let edge = climate[C_FRONT_EDGE];
    let q = p.xz - edge.xy;
    let s = dot(q, front.yz);
    let side = dot(q, vec2<f32>(-front.z, front.y));
    let y = p.y - SEA_LEVEL;
    let t = frame.time;
    // Slanted axes: along the wall the tile of the noise comes back only after a few kilometres.
    let lobe = vec3<f32>(side + 0.37 * y, y - 0.31 * s, s + 0.43 * side);
    let large = textureSampleLevel(cloud, cloud_sampler, (lobe - vec3<f32>(0.0, 5.0, 2.0) * t) / 230.0, 0.0).r;
    let small = textureSampleLevel(cloud, cloud_sampler, (lobe.zxy - vec3<f32>(1.5, 0.0, 7.5) * t) / 78.0, 0.0).g;
    var bulge = (large - 0.56) * 118.0 + (small - 0.56) * 40.0;
    if fine {
        bulge += (textureSampleLevel(cloud, cloud_sampler, (lobe.yzx - vec3<f32>(9.0, 2.0, 0.0) * t) / 25.0, 0.0).g - 0.56) * 13.0;
    }
    // At the foot the edge is where the mod says, give or take a few blocks.
    let free = mix(0.22, 1.0, smoothstep(0.0, 64.0, y));
    let rise = saturate(y / 120.0);
    let lean = 26.0 * sin(rise * PI) - 30.0 * rise * rise;
    let face = lean - 6.0 - s + bulge * free;
    // It starts as a low bank at the horizon and towers up on its way.
    let height = (104.0 + 46.0 * sin(side * 0.0049 + 1.3) * sin(side * 0.0021)) * mix(0.3, 1.0, edge.z) + min(-s, 260.0) * 0.12;
    let roof = height - y + bulge * 0.85;
    // A soft corner between the face and the roof.
    return min(face, roof) - 9.0 * exp(-abs(face - roof) / 22.0);
}

// What is left of it towards its rear edge.
fn sand_tail(p: vec3<f32>) -> f32 {
    let front = climate[C_FRONT];
    return smoothstep(-front.w, -front.w * 0.65, dot(p.xz - climate[C_FRONT_EDGE].xy, front.yz));
}

// The part of a ray in which there can be sand. Nothing when x is not below y.
fn sand_span(origin: vec3<f32>, direction: vec3<f32>, far: f32) -> vec2<f32> {
    let front = climate[C_FRONT];
    if front.x != 1.0 || climate[C_FRONT_EDGE].z <= 0.0 { return vec2<f32>(0.0); }
    let ray = select(direction, vec3<f32>(1e-5), abs(direction) < vec3<f32>(1e-5));
    let over = (SAND_TOP - origin.y) / ray.y;
    let s = dot(origin.xz - climate[C_FRONT_EDGE].xy, front.yz);
    var along = dot(ray.xz, front.yz);
    if abs(along) < 1e-5 { along = 1e-5; }
    let a = (SAND_LEAD - s) / along;
    let b = (-front.w - s) / along;
    var near = max(0.0, min(a, b));
    var stop = min(far, max(a, b));
    if ray.y > 0.0 { stop = min(stop, over); } else { near = max(near, over); }
    return vec2<f32>(near, stop);
}

// Light of the sun that reaches a place through the sand, and light of the sky.
fn sand_lit(p: vec3<f32>, depth: f32, two: bool) -> vec2<f32> {
    let from_light = climate[C_CLOUD_FROM].xyz;
    var way = smoothstep(-7.0, 12.0, sand_depth(p + from_light * 15.0, false)) * 20.0;
    if two { way += smoothstep(-12.0, 26.0, sand_depth(p + from_light * 52.0, false)) * 62.0; }
    let sun = 0.86 * exp(-way * 0.062) + 0.14 * exp(-way * 0.012);
    let sky = mix(0.42, 1.0, saturate((p.y - SEA_LEVEL) / 130.0)) * (0.26 + 0.74 * exp(-max(depth, 0.0) * 0.045));
    return vec2<f32>(sun, sky);
}

// The colour of lit sand in the air. Light that comes through it from behind glows, light from the front shows its shape.
fn sand_color(lit: vec2<f32>, toward_light: f32) -> vec3<f32> {
    let grain = climate[C_SAND].rgb;
    let ahead = 0.62 + 0.38 * toward_light * toward_light + 0.85 * pow(saturate(toward_light), 9.0);
    let sun = climate[C_CLOUD_SUN].rgb * lit.x * ahead * 0.72;
    // What one grain scatters meets others, and each takes more of the blue.
    let between = grain * grain * (climate[C_CLOUD_SUN].rgb * 0.30 + climate[C_SKY_LIGHT].rgb * 0.5) * lit.y;
    // From the inside the air glows from all sides, and the ground fades into it instead of shining before it.
    let around = mix(1.0, 3.1, climate[C_BLOW].z);
    return grain * (sun + climate[C_SKY_LIGHT].rgb * lit.y * 0.72 * around) + between * around;
}

// Light that the wall sends here (rgb) and the share of what lies behind it that comes through (a).
fn sandstorm(direction: vec3<f32>, far: f32, dice: f32, steps: u32, close: bool) -> vec4<f32> {
    let origin = frame.camera_position;
    let span = sand_span(origin, direction, min(far, 1500.0));
    if span.x >= span.y { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let toward_light = dot(direction, climate[C_CLOUD_FROM].xyz);
    let there = smoothstep(0.0, 0.35, climate[C_FRONT_EDGE].z) * climate[C_FRONT_EDGE].w;
    let travel = climate[C_BLOWN].xy;
    var light = vec3<f32>(0.0);
    var through = 1.0;
    var middle = 0.0;
    var t = span.x;
    for (var i = 0u; i < steps; i += 1u) {
        if t >= span.y || through < 0.02 { break; }
        // Short steps right before the eye, where each of them covers half the picture.
        let stride = select(2.6, 1.1, span.x == 0.0) + (t - span.x) * 0.075 + span.x * 0.010;
        let at = min(t + stride * dice, span.y);
        let p = origin + direction * at;
        let depth = sand_depth(p, close && at < 420.0);
        if depth < -14.0 {
            // The way to the wall is at least about this long.
            t += max(stride, -depth * 0.55);
            continue;
        }
        // A short march ends in one long step, or the clouds behind would shine through what it didn't reach.
        let length_here = min(select(stride, max(stride, 160.0), !close && i + 1u == steps), span.y - t);
        t += stride;
        if depth <= 0.0 { continue; }
        var thick = smoothstep(0.0, 15.0, depth) * mix(1.0, 0.55, saturate((p.y - SEA_LEVEL) / 150.0)) * sand_tail(p) * there;
        if close && at < 150.0 {
            // Squalls inside it: for a moment one sees fifty blocks, then barely ten.
            let wind = climate[C_FRONT].yz;
            let q = p.xz - travel;
            let blown = vec2<f32>(dot(q, wind) * 0.55, dot(q, vec2<f32>(-wind.y, wind.x)));
            let squall = textureSampleLevel(noise, noise_sampler, blown / 88.0 + p.y * 0.004, 0.0).r * 0.65
                + textureSampleLevel(noise, noise_sampler, blown / 27.0 - p.y * 0.011, 0.0).g * 0.35;
            thick *= mix(1.0, 0.28 + 1.5 * squall * squall * 1.6, smoothstep(150.0, 90.0, at));
            if at < 47.0 && climate[C_EASED].w < 1.0 { thick *= 1.0 - sheltered(p); }
        }
        let gone = 1.0 - exp(-thick * SAND_THICK * length_here);
        let share = through * gone;
        light += share * sand_color(sand_lit(p, depth, close), toward_light);
        middle += share * at;
        through -= share;
    }
    // The march ends before the last light is gone, and white clouds would shine through what is left.
    through = max(through - 0.035, 0.0) / 0.965;
    let hidden = 1.0 - through;
    if hidden <= 0.001 { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    // The air before it pales it like the land, but even in thick fog of a short view it stays a dark wall.
    let pale = min(fog_amount(middle / hidden, climate[C_BOUNCE].w), 0.45);
    return vec4<f32>(mix(light, sky_gradient(direction) * hidden, pale), through);
}

// The share of the light that passes the wall on its way to a place on the ground.
fn sand_shadow(place: vec2<f32>) -> f32 {
    let from_light = climate[C_LIGHT_FROM].xyz;
    let ray = normalize(vec3<f32>(from_light.x, max(from_light.y, 0.09), from_light.z));
    let origin = vec3<f32>(place.x, SEA_LEVEL + 3.0, place.y);
    let span = sand_span(origin, ray, 900.0);
    if span.x >= span.y { return 1.0; }
    let stride = (span.y - span.x) / 7.0;
    var sum = 0.0;
    for (var i = 0; i < 7; i += 1) {
        let p = origin + ray * (span.x + (f32(i) + 0.5) * stride);
        sum += smoothstep(0.0, 18.0, sand_depth(p, false)) * sand_tail(p);
    }
    return exp(-sum * stride * SAND_THICK * 0.45 * climate[C_FRONT_EDGE].z * climate[C_FRONT_EDGE].w);
}
