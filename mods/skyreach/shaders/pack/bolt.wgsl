// The bolt of a strike, see `C_BOLT`: a channel of broken lines from the cloud to the ground, with limbs that leave it on
// the way down and fork once. Its shape comes from the seed, so everybody sees the same one. Needs `climate` in `reads`.

const LIMBS: u32 = 12u;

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
    var cell = 43.0;
    var wide = 29.0;
    for (var i = 0u; i < 8u; i += 1u) {
        if cell < finest { break; }
        let k = max(height / cell, 0.0);
        let low = dot(dice(u32(k), seed, i).xy - 0.5, right);
        let high = dot(dice(u32(k) + 1u, seed, i).xy - 0.5, right);
        sum += vec2<f32>(mix(low, high, fract(k)), (high - low) / cell) * wide * smoothstep(finest, finest * 2.0, cell);
        cell *= 0.43;
        wide *= 0.465;
    }
    return sum;
}

// Light of a channel seen `beside` it, where it leans by `slope`: a core at least a pixel wide in a narrow glow.
fn channel(beside: f32, slope: f32, thick: f32, pixel: f32) -> vec2<f32> {
    let gap = abs(beside) * inverseSqrt(1.0 + slope * slope);
    let core = gap / max(0.046 * thick, pixel * (0.32 + thick * 0.23));
    let glow = gap / max(0.27 * thick, pixel * 1.65);
    return vec2<f32>(exp(-core * core), exp(-glow));
}

// Anchor each scale at the actual strike point. Shrinking a long bend
// near the ground would leave the last several metres unnaturally straight.
fn trunk(height: f32, seed: u32, right: vec2<f32>, finest: f32) -> vec2<f32> {
    let point = strays(height, seed, right, finest);
    let foot = strays(0.0, seed, right, finest);
    return vec2<f32>(point.x - foot.x, point.y);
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
    let distance = max(length(across), 0.02);
    let toward = across / distance;
    let speed = dot(direction.xz, toward);
    if shown <= 0.0 || speed <= 0.001 { return vec4<f32>(0.0); }
    let t = distance / speed;
    if t > far { return vec4<f32>(0.0); }
    let right = vec2<f32>(-toward.y, toward.x);
    let at = vec2<f32>(dot(direction.xz * t, right), origin.y + direction.y * t);
    let width = pixel * t;
    let finest = pixel * distance * 0.80;
    let veil = fog_amount(distance * 0.16, climate[C_FOG].w);

    var seen = vec2<f32>(0.0);
    if low != 0.0 {
        // Where a summit stands in the clouds the channel begins further up in them.
        let cloud = max(foot, low + 64.0);
        let top = cloud + 26.0;
        let tall = top - low;
        let height = at.y - low;
        if at.y > top || height < -2.0 || abs(at.x) > min(tall, 54.0 + 1.5 * abs(height)) { return vec4<f32>(0.0); }
        let main = trunk(height, seed, right, finest);
        seen = channel(at.x - main.x, main.y, 1.0, width) * step(0.0, height);
        let haze = max(1.8 + veil * 4.0, 5.0 * width);
        seen.y += 0.21 * exp(-abs(at.x - main.x) / haze) * smoothstep(-1.6, 0.0, height);
        seen.y += 0.74 * exp(-length(vec2<f32>(at.x, height)) / 0.72);
        for (var i = 0u; i < LIMBS; i += 1u) {
            let chance = dice(i, seed, 71u);
            let start = low + tall * (0.072 + 0.84 * (f32(i) + chance.x) / f32(LIMBS));
            let long = min(tall * (0.06 + 0.28 * chance.y), start - low - 1.5);
            let down = start - at.y;
            if down < 0.0 || down > long { continue; }
            let turn = dice(i, seed, 83u).x * 2.0 * PI;
            let lean = dot(vec2<f32>(cos(turn), sin(turn)), right) * (0.5 + 0.9 * chance.z);
            let root = trunk(start - low, seed, right, finest).x;
            let branch = seed + 70000u * (i + 1u);
            let bends = trunk(down, branch, right, finest) * 0.70;
            let x = root + lean * down + bends.x;
            let slope = bends.y + lean;
            let left = 1.0 - down / long;
            seen = max(seen, channel(at.x - x, slope, 0.52 * left, width) * left * vec2<f32>(0.42, 0.56));
            // The fork goes the other way.
            let from_fork = down - long * 0.35;
            if from_fork > 0.0 {
                let split = trunk(from_fork, branch + 1700000u, right, finest) * 0.5;
                let split_x = root + lean * long * 0.35 + trunk(long * 0.35, branch, right, finest).x * 0.70
                    - lean * 0.8 * from_fork + split.x;
                let split_slope = split.y - lean * 0.8;
                seen = max(seen, channel(at.x - split_x, split_slope, 0.28, width) * left * vec2<f32>(0.18, 0.28));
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
    return vec4<f32>((vec3<f32>(5.4, 5.6, 6.9) * seen.x + vec3<f32>(0.54, 0.58, 1.04) * seen.y) * shown * (1.0 - veil), t);
}
