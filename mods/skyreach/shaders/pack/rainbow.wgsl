// The rainbow that a sun prism throws at noon: a picture on a sphere around it. A ring stands under the prism with a pale
// second one around it, and small rainbows from its facets lie on the walls. Angles are in degrees from straight down.

const BOW = array<vec3<f32>, 7>(
    vec3<f32>(1.0, 0.03, 0.03),
    vec3<f32>(1.0, 0.20, 0.02),
    vec3<f32>(1.0, 0.75, 0.04),
    vec3<f32>(0.05, 0.82, 0.08),
    vec3<f32>(0.02, 0.57, 0.82),
    vec3<f32>(0.04, 0.12, 1.0),
    vec3<f32>(0.32, 0.05, 1.0),
);
const SPOTS_FROM: f32 = 69.0;
const SPOTS_TO: f32 = 152.0;
const SPOT_ROW: f32 = 6.5;

fn spectrum(t: f32) -> vec3<f32> {
    let at = saturate((t - 0.09) / 0.82) * 6.0;
    let i = min(u32(at), 5u);
    return mix(BOW[i], BOW[i + 1u], at - f32(i));
}

fn soft_ends(t: f32, edge: f32) -> f32 {
    return smoothstep(0.0, edge, t) * smoothstep(0.0, edge, 1.0 - t);
}

// Rays gather and part along a ring, so it is made of light and not of paint.
fn streaks(turn: f32) -> f32 {
    var sum = 0.5;
    for (var k = 0u; k < 2u; k += 1u) {
        let around = select(61.0, 23.0, k == 0u);
        let at = turn * around;
        let i = floor(at);
        let row = 311.0 + f32(k);
        sum += 0.32 * mix(hash21(vec2<f32>(i, row)), hash21(vec2<f32>((i + 1.0) % around, row)), smoothstep(0.0, 1.0, at - i));
    }
    return sum;
}

fn ring(turn: f32, t: f32, reversed: bool) -> vec3<f32> {
    if t <= 0.0 || t >= 1.0 { return vec3<f32>(0.0); }
    return spectrum(select(t, 1.0 - t, reversed)) * soft_ends(t, 0.16) * streaks(turn);
}

fn spots(turn: f32, down: f32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    let here = floor((down - SPOTS_FROM) / SPOT_ROW);
    // A spot is longer than its row, so the neighbours can reach here too.
    for (var row = here - 1.0; row <= here + 1.0; row += 1.0) {
        let middle = SPOTS_FROM + row * SPOT_ROW;
        if middle < SPOTS_FROM || middle > SPOTS_TO { continue; }
        let flat_part = sin(radians(middle));
        let around = round(flat_part * 21.0);
        let cell = floor(turn * around);
        let dice = hash33(vec3<f32>(cell, row, 32.0));
        if dice.x < 0.42 { continue; }
        let shape = hash33(vec3<f32>(row, cell, 57.0));
        let t = (down - middle - (dice.y - 0.5) * 3.0) / mix(5.0, 10.0, shape.x) + 0.5;
        let half_width = mix(0.9, 1.9, shape.y) / 360.0 / flat_part;
        let across = (turn - (cell + mix(0.2, 0.8, dice.z)) / around) / half_width * 0.5 + 0.5;
        if t <= 0.0 || t >= 1.0 || across <= 0.0 || across >= 1.0 { continue; }
        sum += spectrum(t) * soft_ends(t, 0.2) * soft_ends(across, 0.45) * mix(0.55, 1.0, shape.z);
    }
    return sum;
}

fn prism_reach(turn: f32, down: f32) -> f32 {
    let at = vec2<f32>(turn * 512.0, down / 180.0 * 256.0) - 0.5;
    let part = fract(at);
    let low = vec2<i32>(floor(at));
    var sum = 0.0;
    for (var i = 0; i < 4; i += 1) {
        let step = vec2<i32>(i & 1, i >> 1u);
        let cell = vec2<i32>((low.x + step.x) & 511, clamp(low.y + step.y, 0, 255));
        let share = mix(1.0 - part, part, vec2<f32>(step));
        sum += prism_map[cell.y * 512 + cell.x] * share.x * share.y;
    }
    return sum;
}

// How much the noon sun is in the crystals around the prism, 0-1.
fn in_rainbow(position: vec3<f32>) -> f32 {
    let prism = climate[C_PRISM];
    return smoothstep(25.0, 6.0, distance(position, prism.xyz)) * prism.w;
}

fn rainbow_light(position: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    let prism = climate[C_PRISM];
    if prism.w <= 0.0 { return vec3<f32>(0.0); }
    let way = position - prism.xyz;
    let far = length(way);
    let to = way / max(far, 0.001);
    let power = prism.w * smoothstep(6.0, 10.0, far) * smoothstep(72.0, 56.0, far) * smoothstep(-0.05, 0.45, -dot(to, normal)) * 34.0 / (12.0 + far);
    let down = degrees(acos(clamp(-to.y, -1.0, 1.0)));
    if power <= 0.0 || down < 37.0 || down > SPOTS_TO + SPOT_ROW { return vec3<f32>(0.0); }
    let turn = fract(atan2(to.z, to.x) / 6.2831853 + 1.0);
    let open = smoothstep(1.4, 0.5, far - prism_reach(turn, down));
    if open <= 0.0 { return vec3<f32>(0.0); }
    let turned = fract(turn + frame.time * 0.0035);
    var color = ring(turned, (down - 37.0) / 14.0, true) + ring(turned, (down - 57.0) / 7.5, false) * 0.42;
    if down > SPOTS_FROM - SPOT_ROW { color += spots(turned, down) * 3.2; }
    return color * power * open;
}
