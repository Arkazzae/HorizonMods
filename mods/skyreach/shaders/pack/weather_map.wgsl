// 64 x 64 world cells, reconstructed at three texels per cell.
const CELLS: i32 = 64;
const MAP: f32 = 192.0;

// Cover, height, snowfall, and 1 once the client sent anything about this cell.
fn cell_at(at: vec2<i32>) -> vec4<f32> {
    let cell = ((at % CELLS) + CELLS) % CELLS;
    let index = u32(cell.x + cell.y * CELLS);
    let sent = climate[C_CELLS + index / 4u][index % 4u];
    if sent < 0.5 { return vec4<f32>(0.0); }
    // Whole numbers up to 2^24, just what a float can hold: no halves here.
    let bits = u32(sent) - 1u;
    return vec4<f32>(vec3<f32>(f32(bits & 255u), f32((bits >> 8u) & 255u), f32((bits >> 16u) & 255u)) / 255.0, 1.0);
}

// Cubic B-spline weights: the only smooth ones that never overshoot.
fn spline(f: f32) -> vec4<f32> {
    let g = 1.0 - f;
    return vec4<f32>(g * g * g, 4.0 - 3.0 * f * f * (2.0 - f), 4.0 - 3.0 * g * g * (2.0 - g), f * f * f) / 6.0;
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let texel = vec2<i32>(input.cell.xy);
    // The weather everywhere, when nobody tells more.
    var wanted = vec4<f32>(climate[C_CLOUDS].z, mix(98.0, 92.0, climate[C_WEATHER].x), 0.0, 0.0);
    let at = (vec2<f32>(texel) + 0.5) / MAP * f32(CELLS) - 0.5;
    let low = vec2<i32>(floor(at));
    let x = spline(fract(at.x));
    let y = spline(fract(at.y));
    var sum = vec4<f32>(0.0);
    if climate[C_CLOUD_FROM].w > 0.5 {
        for (var i = 0; i < 16; i += 1) {
            let o = vec2<i32>(i & 3, i >> 2u);
            sum += cell_at(low + o - 1) * x[o.x] * y[o.y];
        }
    }
    if sum.w > 0.01 {
        let cell = sum.rgb / sum.w;
        let cover = (mix(0.14, 0.98, cell.r) + (local_weather().x + local_weather().y) * 0.38) * cloud_amount;
        wanted = mix(wanted, vec4<f32>(cover, mix(62.0, 165.0, cell.g), cell.b, 0.0), saturate(sum.w));
    }

    // What was here a moment ago stands a little further down the wind now.
    let old_uv = (vec2<f32>(texel) + 0.5) / MAP - climate[C_CLOUD_FROM].w * vec2<f32>(4.0, 2.0) * frame.delta_time / 4096.0;
    let old = textureSampleLevel(weather_map_previous, noise_sampler, old_uv, 0.0);
    let k = select(1.0 - exp2(-frame.delta_time / 1.2), 1.0, old.w < 0.5 || frame.delta_time <= 0.0);
    let next = mix(old.rgb, wanted.rgb, k);
    // Include fading storms. Leave room for half-float storage and filtering
    // below the 0.02 threshold in falling().
    if next.z > 0.019 { atomicStore(&showers[0], 1u); }
    textureStore(weather_map, texel, vec4<f32>(next, 1.0));
}
