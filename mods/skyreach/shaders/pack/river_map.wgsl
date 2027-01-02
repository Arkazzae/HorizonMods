// What shows a current on clear water: long wrinkles and threads of foam that it draws out and carries along. The map
// holds the slope of the wrinkles around a half, the threads and the level of the water they lie on, which is 0 on the
// high sea. Close to the camera they follow the simulated flow around whatever stands in the stream.

override water_quality: u32 = 2u;
override water_foam: bool = true;

fn flow_between(p: vec2<f32>, level: f32, origin: vec3<f32>) -> vec4<f32> {
    let at = (p - origin.xz) * 2.0 - 0.5;
    let q = vec3<i32>(i32(floor(at.x)), i32(floor(level - origin.y)), i32(floor(at.y)));
    let f = fract(at);
    let bank = frame.frame_index & 1u;
    return mix(mix(current_at(q, bank), current_at(q + vec3<i32>(1, 0, 0), bank), f.x),
               mix(current_at(q + vec3<i32>(0, 0, 1), bank), current_at(q + vec3<i32>(1, 0, 1), bank), f.x), f.y);
}

// Noise smeared along the flow. It follows every bend without a seam and wanders a little from side to side.
fn streaks(at: vec2<f32>, ahead: vec2<f32>, speed: f32) -> vec3<f32> {
    let aside = (textureSampleLevel(noise, noise_sampler, at * 0.021, 0.0).r - 0.5) * 2.0;
    let start = at + vec2<f32>(-ahead.y, ahead.x) * aside;
    let stride = ahead * (0.45 + 0.28 * min(speed, 2.0));
    var sum = vec3<f32>(0.0);
    for (var k = -4; k <= 4; k++) {
        sum += textureSampleLevel(noise, noise_sampler, (start + stride * f32(k)) * 0.045, 0.0).rgb - 0.5;
    }
    return sum / 9.0;
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    var drawn = vec4<f32>(0.5, 0.5, 0.0, 0.0);
    let p = river_corner(frame.camera_position) + (vec2<f32>(input.cell.xy) + 0.5) * RIVER_TEXEL;
    let here = river_word(vec2<i32>(floor(p)));
    if here == 0u || (here >> 24u) == 255u {
        // Without the waves of the sea nothing comes ashore either.
        if sea_known() {
            let away = length(vec3<f32>(p.x, 62.89, p.y) - frame.camera_position);
            var foam = 0.0;
            if water_foam && sea_state() > 0.3 && away < 122.0 {
                let past = crests_past(p);
                foam = froth(p + past.xy, past.z, 0.004 * max(away - 30.0, 0.0));
            }
            if here != 0u {
                let wave = surf(p, away);
                drawn = vec4<f32>(0.5 + clamp(wave.slope, vec2<f32>(-0.5), vec2<f32>(0.5)), 0.0, 1.0 / 255.0);
                foam = max(foam * surf_column(vec2<i32>(floor(p))).z, wave.foam);
            }
            drawn.z = foam;
        }
    } else {
        let level = 62.89 + f32(here >> 24u);
        let stream = river_current(vec3<f32>(p.x, level, p.y));
        var flow = vec4<f32>(stream.xy, 0.0, 0.0);
        let away = length(vec3<f32>(p.x, level, p.y) - frame.camera_position);
        let near = fade_out(18.0, 23.0, away);
        if near > 0.0 && water_quality > 1u && experimental_water {
            flow = mix(flow, flow_between(p, level, current_origin(frame.camera_position)), near);
        }
        let speed = length(flow.xy);
        let ahead = flow.xy / max(speed, 0.05);
        // Two layers take turns, so that neither is ever drawn out too far.
        let phase = fract(frame.time * 0.5);
        let early = streaks(p - flow.xy * (2.0 * phase - 1.0), ahead, speed);
        let late = streaks(p - flow.xy * (2.0 * fract(phase + 0.5) - 1.0) + 8.3, ahead, speed);
        let sum = mix(early, late, smoothstep(0.0, 0.5, abs(phase - 0.5)));
        let busy = smoothstep(0.1, 2.6, speed);
        let wrinkle = vec2<f32>(-ahead.y, ahead.x) * sum.x + ahead * (0.35 * sum.y);
        // Slow water carries a few loose bubbles, fast water thin braids of them, which wander in and out of sight. They
        // keep off the bank and gather where the stream breaks on a stone.
        let least = mix(0.10, 0.0, busy) - 0.12 * flow.w;
        let lace = 1.0 - smoothstep(0.0, mix(0.035, 0.065, busy), abs(sum.z));
        let threads = mix(0.60, 0.95, max(busy, flow.w)) * lace * smoothstep(least, least + 0.15, sum.x)
            * smoothstep(0.1, 1.1, stream.z) * smoothstep(0.05, 0.5, speed) * smoothstep(0.0, 0.2, sum.y);
        drawn = vec4<f32>(0.5 + wrinkle * (0.9 + 0.9 * busy), threads, max(f32(here >> 24u), 1.0) / 255.0);
    }
    river_map[input.cell.y * RIVER_TEXELS + input.cell.x] = pack4x8unorm(drawn);
}
