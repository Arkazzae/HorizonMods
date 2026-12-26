// Short waves 1/2: a sea made of thousands of waves (Tessendorf, Simulating Ocean Water, 2001). Every wave of a tile gets
// its height, its direction and its own beginning, runs on to this moment, and the rows of the transform add them up.
// The picture of the next frame reads the result, so the waves are worked out for that moment.

fn dice(seed: vec3<u32>) -> vec2<f32> {
    var h = seed.x * 0x9E3779B1u ^ seed.y * 0x85EBCA77u ^ (seed.z + 1u) * 0xC2B2AE3Du;
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    h = h ^ (h >> 15u);
    let other = (h ^ 0x5BD1E995u) * 0x1B873593u;
    return vec2<f32>(f32(h >> 8u), f32((other ^ (other >> 13u)) >> 8u)) / 16777216.0;
}

struct Wave { height: vec2<f32>, way: vec2<f32>, k: f32 }

// One wave, as a complex number that turns with time. Heights are such that the slopes of a band have a mean square of 1.
fn wave(n: vec2<i32>, band: u32) -> Wave {
    let place = vec2<f32>(n);
    let times = length(place);
    if times < TILE_FEWEST || times >= TILE_MOST { return Wave(vec2<f32>(0.0), vec2<f32>(0.0), 0.0); }
    let k = 2.0 * PI * times / band_size(band);
    let way = band_turn(band) * place / times;
    // Long waves run with the wind, ripples nearly every way: a power of the cosine of half the angle (Longuet-Higgins).
    // `whole` is what that comes to around the circle.
    let narrow = array<f32, 4>(1.0, 2.0, 4.0, 8.0)[band / 2u];
    let whole = array<f32, 4>(3.1416, 2.3562, 1.7181, 1.2341)[band / 2u];
    let spread = pow(0.5 + 0.5 * dot(way, WAVE_WIND), narrow) / whole;
    let chance = dice(vec3<u32>(vec2<u32>(n + 64), band));
    let slope = sqrt(spread * 2.8854 * -log(max(chance.y, 1e-6))) / times;
    let phase = 2.0 * PI * chance.x - wave_speed(k) * (frame.time + frame.delta_time);
    return Wave(slope / k * vec2<f32>(cos(phase), sin(phase)), way, k);
}

fn compute(input: ComputeInput) {
    let band = input.cell.y / TILE;
    let i = input.cell.x % TILE;
    let n = vec2<i32>(vec2<u32>(i, input.cell.y % TILE) + 64u) % 128 - 64;
    var sum = vec4<f32>(0.0);
    let one = wave(n, band);
    if one.k > 0.0 {
        let back = wave(-n, band).height;
        let h = 0.5 * (one.height + vec2<f32>(back.x, -back.y));
        let slope = one.way * one.k;
        // Four real maps in two complex ones: the slopes along x and z, the height, and how far the water is moved along
        // the wind.
        sum = vec4<f32>(slope.x * vec2<f32>(-h.y, h.x) - slope.y * h, h * (1.0 + dot(one.way, WAVE_WIND)));
    }
    line[line_place(i)] = sum;
    let done = line_sum(i);
    if input.in_bounds { wave_rows[input.cell.y * TILE + i] = done; }
}
