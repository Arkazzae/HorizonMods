// 64 x 64 world cells, reconstructed at three texels per cell.
const CELLS: i32 = 64;
const MAP: f32 = 192.0;

// Cover, height, precipitation and 1 + vertical development. Zero in
// the last channel means that the client hasn't sent this cell yet.
fn cell_at(at: vec2<i32>) -> vec4<f32> {
    let cell = ((at % CELLS) + CELLS) % CELLS;
    let index = u32(cell.x + cell.y * CELLS);
    let sent = climate[C_CELLS + index / 4u][index % 4u];
    if sent < 0.5 { return vec4<f32>(0.0); }
    // Whole numbers up to 2^24, just what a float can hold: no halves here.
    let bits = u32(sent) - 1u;
    let profile = (bits >> 8u) & 255u;
    // An integral cursor is a Weatherfront v1 map with a full height byte.
    let split = fract(frame.mods[0].x) > 0.25;
    let height = select(f32(profile) / 255.0, f32(profile >> 3u) / 31.0, split);
    let growth = select(0.45, f32(profile & 7u) / 7.0, split);
    return vec4<f32>(f32(bits & 255u) / 255.0, height, f32(bits >> 16u) / 255.0, 1.0 + growth);
}

// Cubic B-spline weights: the only smooth ones that never overshoot.
fn spline(f: f32) -> vec4<f32> {
    let g = 1.0 - f;
    return vec4<f32>(g * g * g, 4.0 - 3.0 * f * f * (2.0 - f), 4.0 - 3.0 * g * g * (2.0 - g), f * f * f) / 6.0;
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let texel = vec2<i32>(input.cell.xy);
    // The weather everywhere, when nobody tells more. A map takes three seconds to arrive, and all of it is lost when the
    // camera jumps. On a dry day it will say what is written here, so no cloud changes when it comes.
    let mapped = climate[C_CLOUD_FROM].w > 0.5;
    // The clouds of a downpour stand in the map before its rain is here.
    let lately = max(smoothstep(0.0, 0.5, climate[C_FAIR].y), climate[C_BLOWN].z);
    let dry = select(98.0, DRY_TOPS, mapped);
    var wanted = vec4<f32>(climate[C_CLOUDS].z, mix(mix(dry, 98.0, lately), 92.0, climate[C_WEATHER].x), 0.0, select(1.45, 1.43, mapped));
    let at = (vec2<f32>(texel) + 0.5) / MAP * f32(CELLS) - 0.5;
    let low = vec2<i32>(floor(at));
    let x = spline(fract(at.x));
    let y = spline(fract(at.y));
    var sum = vec4<f32>(0.0);
    var weight = 0.0;
    if mapped {
        for (var i = 0; i < 16; i += 1) {
            let o = vec2<i32>(i & 3, i >> 2u);
            let tap = cell_at(low + o - 1) * x[o.x] * y[o.y];
            sum += tap;
            if tap.w > 0.0 { weight += x[o.x] * y[o.y]; }
        }
    }
    if weight > 0.01 {
        // The client fills new air with patches of cloud. Without rain they dry up within twenty seconds, and whoever has just
        // arrived would watch all of them dissolve.
        let cell = mix(vec4<f32>(0.0, 0.01, 0.0, 1.43), sum / weight, vec4<f32>(lately, lately, 1.0, lately));
        let cover = (mix(DRY_COVER, 0.98, cell.r) + (local_weather().x + local_weather().y) * 0.38) * cloud_amount;
        wanted = mix(wanted, vec4<f32>(cover, mix(62.0, 165.0, cell.g), cell.b, cell.w), saturate(weight));
    }

    // No cloud lasts in the air of a heat wave.
    wanted.x *= 1.0 - 0.9 * climate[C_HEAT].x;

    // Broad bands of rising and sinking air persist when the solver has
    // dried out. The same field drives the standalone pack. Whole periods
    // along both axes keep the air continuous across map and clock wraps.
    let uv = (vec2<f32>(texel) + 0.5) / MAP;
    let wind = frame.game_time * vec2<f32>(2.0, 1.0);
    let bank = textureSampleLevel(cloud_map, cloud_map_sampler, uv - wind + 0.17, 0.0).r;
    let wave = textureSampleLevel(cloud_map, cloud_map_sampler, uv * 2.0 - wind * 2.0 + 0.56, 0.0).r;
    wanted.w = 1.0 + saturate(wanted.w - 1.0 + (bank - 0.5) * 0.88 + (wave - 0.5) * 0.37);

    // What was here a moment ago stands a little further down the wind now.
    let old_uv = (vec2<f32>(texel) + 0.5) / MAP - climate[C_CLOUD_FROM].w * vec2<f32>(4.0, 2.0) * frame.delta_time / 4096.0;
    let old = textureSampleLevel(weather_map_previous, noise_sampler, old_uv, 0.0);
    let k = select(1.0 - exp2(-frame.delta_time / 1.2), 1.0, old.w < 0.5 || frame.delta_time <= 0.0 || climate[C_FAIR].w > 0.5);
    let next = mix(old, wanted, k);
    // Include fading storms. Leave room for half-float storage and filtering
    // below the 0.02 threshold in falling().
    if next.z > 0.019 { atomicStore(&showers[0], 1u); }
    textureStore(weather_map, texel, next);
}
