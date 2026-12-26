// The bolt of a strike, see `C_BOLT`: a channel of broken lines from the cloud to the ground, with limbs that leave it on
// the way down and fork once. Its shape comes from the seed, so everybody sees the same one. Needs `climate` in `reads`.

const LIMBS: u32 = 7u;

// Random numbers out of whole ones (Jarzynski and Olano, 2020). Those of common.wgsl may differ a little from one call to
// the next, and a line that jumps there falls apart.
fn dice(a: u32, b: u32, c: u32) -> vec3<f32> {
    var v = vec3<u32>(a, b, c) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v = v ^ (v >> vec3<u32>(16u));
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    return vec3<f32>(v >> vec3<u32>(8u)) / 16777216.0;
}

// How far the channel strays from its middle line, along `right`, and how steeply. Every octave is a line between random
// points, and those too small to see are left out.
fn strays(height: f32, seed: u32, right: vec2<f32>, finest: f32) -> vec2<f32> {
    var sum = vec2<f32>(0.0);
    var cell = 74.0;
    var wide = 44.0;
    for (var i = 0u; i < 5u; i += 1u) {
        if cell < finest { break; }
        let k = max(height / cell, 0.0);
        let low = dot(dice(u32(k), seed, i).xy - 0.5, right);
        let high = dot(dice(u32(k) + 1u, seed, i).xy - 0.5, right);
        sum += vec2<f32>(mix(low, high, fract(k)), (high - low) / cell) * wide * smoothstep(finest, finest * 2.0, cell);
        cell *= 0.41;
        wide *= 0.46;
    }
    return sum;
}

// Light of a channel seen `beside` it, where it leans by `slope`: a core at least a pixel wide in a narrow glow.
fn channel(beside: f32, slope: f32, thick: f32, pixel: f32) -> vec2<f32> {
    let core = beside * inverseSqrt(1.0 + slope * slope) / max(0.45 * thick, pixel * 0.85);
    let glow = beside / max(2.4 * thick, pixel * 2.2);
    return vec2<f32>(exp(-core * core), exp(-abs(glow)));
}

// `far` is where the view ends, `pixel` the width of a pixel one block away. The result is the light of a strike at its
// brightest (rgb), multiply it by the flash, and how far away it is (a).
fn bolt(origin: vec3<f32>, direction: vec3<f32>, far: f32, pixel: f32) -> vec4<f32> {
    let strike = climate[C_FLASH];
    let low = climate[C_BOLT].x;
    let shown = climate[C_BOLT].z;
    let seed = u32(climate[C_BOLT].y);
    let foot = climate[C_CLOUDS].x;
    // The channel lies in the upright plane that faces the camera.
    let across = strike.xz - origin.xz;
    let distance = max(length(across), 4.0);
    let toward = across / distance;
    let speed = dot(direction.xz, toward);
    if shown <= 0.0 || speed <= 0.02 { return vec4<f32>(0.0); }
    let t = distance / speed;
    if t > far { return vec4<f32>(0.0); }
    let right = vec2<f32>(-toward.y, toward.x);
    let at = vec2<f32>(dot(direction.xz * t, right), origin.y + direction.y * t);
    let width = pixel * t;
    let finest = width * 2.0;
    let veil = fog_amount(distance * 0.16, climate[C_FOG].w);

    var seen = vec2<f32>(0.0);
    if low > 0.0 {
        // Where a summit stands in the clouds the channel begins further up in them.
        let cloud = max(foot, low + 64.0);
        let top = cloud + 26.0;
        let tall = top - low;
        if at.y > top || at.y < low - 60.0 || abs(at.x) > tall * 0.75 + 40.0 { return vec4<f32>(0.0); }
        let main = strays(at.y, seed, right, finest) * smoothstep(-20.0, 46.0, at.y - low);
        seen.x = channel(at.x - main.x, main.y, 1.0, width).x * step(low, at.y);
        // The glow goes around bends and ends, so it asks for the nearest of a few places.
        let wide = max(mix(2.6, 12.0, veil), width * 2.5);
        var nearest = 1e6;
        for (var i = 0u; i < 5u; i += 1u) {
            let y = max(at.y + (f32(i) - 2.0) * wide * 0.8, low);
            let x = strays(y, seed, right, max(finest, wide)).x * smoothstep(-20.0, 46.0, y - low);
            nearest = min(nearest, length(at - vec2<f32>(x, y)));
        }
        seen.y = exp(-nearest / wide);
        for (var i = 0u; i < LIMBS; i += 1u) {
            let chance = dice(i, seed, 71u);
            let start = low + tall * (0.30 + 0.66 * (f32(i) + chance.x) / f32(LIMBS));
            let long = min(tall * (0.16 + 0.30 * chance.y), start - low - 6.0);
            let down = start - at.y;
            if down < 0.0 || down > long { continue; }
            let turn = dice(i, seed, 83u).x * 2.0 * PI;
            let lean = dot(vec2<f32>(cos(turn), sin(turn)), right) * (0.5 + 0.9 * chance.z);
            let root = strays(start, seed, right, finest).x * smoothstep(-20.0, 46.0, start - low);
            let bends = strays(at.y, seed + 70000u * (i + 1u), right, finest) * 0.6;
            let still = smoothstep(0.0, 24.0, down);
            let x = root + lean * down + bends.x * still;
            let slope = bends.y - lean;
            let left = 1.0 - down / long;
            seen = max(seen, channel(at.x - x, slope, 0.62, width) * left * vec2<f32>(0.62, 0.36));
            // The fork goes the other way.
            let from_fork = down - long * 0.35;
            if from_fork > 0.0 {
                let split = strays(at.y, seed + 70000u * (i + 11u), right, finest) * 0.5;
                let split_x = root + lean * long * 0.35 + strays(start - long * 0.35, seed + 70000u * (i + 1u), right, finest).x * 0.6 * smoothstep(0.0, 24.0, long * 0.35)
                    - lean * 0.8 * from_fork + split.x * smoothstep(0.0, 20.0, from_fork);
                let split_slope = split.y + lean * 0.8;
                seen = max(seen, channel(at.x - split_x, split_slope, 0.5, width) * left * vec2<f32>(0.40, 0.22));
            }
        }
        // The cloud swallows the upper end.
        seen *= 1.0 - smoothstep(-10.0, 24.0, at.y - cloud);
    } else {
        // Between clouds: the same channel lying on its side, now in the cloud and now below it.
        let half = 70.0 + 70.0 * dice(9u, seed, 5u).x;
        if abs(at.x) > half || abs(at.y - foot) > 60.0 { return vec4<f32>(0.0); }
        let main = strays(at.x + 400.0, seed, vec2<f32>(1.0, 0.0), finest);
        let ends = 1.0 - pow(abs(at.x) / half, 3.0);
        seen = channel(at.y - foot + 15.0 - main.x, main.y, 0.8, width) * ends;
        seen *= 1.0 - smoothstep(-6.0, 10.0, at.y - foot);
    }
    // Behind the last land there is only haze below the horizon, and the foot of the bolt sinks into it.
    let beyond = smoothstep(0.8, 1.3, distance / max(frame.fog_render.y, 32.0));
    seen *= mix(1.0, smoothstep(-0.10, 0.0, direction.y), beyond);
    return vec4<f32>((vec3<f32>(5.6, 5.7, 8.8) * seen.x + vec3<f32>(0.62, 0.58, 1.75) * seen.y) * shown * (1.0 - veil), t);
}
