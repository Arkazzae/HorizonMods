// The surface of water at one pixel: the swell of waves.wgsl and the bands of short waves the pack works out before every
// frame (post/wave_rows.wgsl). Waves too small for the pixel are left out band by band: what they would have done goes into
// `lost`, and makes the reflection rougher instead.

struct Waves {
    // How steep the water is along x and z, and how high it stands, in blocks.
    slope: vec2<f32>,
    // The same without the ripples shorter than half a block, for bending the picture of the floor.
    broad: vec2<f32>,
    height: f32,
    // Mean square of the slopes that were too small to draw.
    lost: f32,
}

fn band_at(q: vec2<f32>, band: u32, turn: mat2x2<f32>, size: f32) -> vec4<f32> {
    // A vector times a matrix turns the other way: from the world into the tile.
    let texel = fract(q * turn / size) * f32(TILE) + 2.5 + vec2<f32>(vec2<u32>(band % 4u, band / 4u) * TILE_CELL);
    return textureSampleLevel(wave_map_previous, noise_sampler, texel / vec2<f32>(528.0, 264.0), 0.0);
}

// How steep band `i` is in a sea of steepness 1. A breeze ripples water evenly at all sizes, only a storm raises long waves.
fn band_slope(i: u32, sea: Sea, gust: f32) -> f32 {
    let place = f32(i);
    let long = mix(smoothstep(6.5, 4.5, place), 1.0, saturate(sea.swell * 1.4));
    let own = mix(0.13, 0.34, smoothstep(2.0, 7.0, place));
    return sea.steep * own * long * mix(gust, 1.0, saturate(place / 7.0));
}

// `along` and `across` are the two sides of a pixel on the water, in blocks.
fn waves(at: vec2<f32>, sea: Sea, along: vec2<f32>, across: vec2<f32>, best: bool) -> Waves {
    var sum = Waves(vec2<f32>(0.0), vec2<f32>(0.0), 0.0, 0.0);
    if sea.steep <= 0.0 { return sum; }
    // Even right before the eye there are ripples finer than the finest band.
    sum.lost = 0.035 * sea.steep * sea.steep;
    var q = at;
    if sea.swell > 0.0 {
        let long = swell(at, sea);
        sum.slope = long.slope;
        sum.height = long.height;
        q += long.drift;
    }
    // Gusts roughen the small waves in patches that wander with the wind.
    let gusts = textureSampleLevel(noise, noise_sampler, (at - WAVE_WIND * frame.time * 1.4) / 210.0, 0.0).r;
    let puffs = textureSampleLevel(noise, noise_sampler, (at - WAVE_WIND * frame.time * 0.9) / 61.0, 0.0).b;
    let gust = mix(0.45, 1.25, smoothstep(0.15, 0.85, gusts)) * mix(0.75, 1.25, puffs);
    let long_side = length(along);
    let short_side = length(across);
    for (var i = BANDS; i > 0u; ) {
        i -= 1u;
        let slope = band_slope(i, sea, gust);
        if slope <= 0.0 { continue; }
        let size = band_size(i);
        // Sides of the pixel in waves of this band.
        let a = long_side * 16.0 / size;
        let b = short_side * 16.0 / size;
        let kept = smoothstep(select(0.7, 1.5, best), select(0.3, 0.7, best), a) * smoothstep(0.7, 0.35, b);
        if kept <= 0.0 {
            sum.lost += slope * slope;
            continue;
        }
        let turn = band_turn(i);
        var seen: vec4<f32>;
        if best && a > 0.3 {
            // The pixel is long and narrow. Four reads along it leave the waves that run across it alone.
            seen = 0.25 * (band_at(q - along * 0.375, i, turn, size) + band_at(q - along * 0.125, i, turn, size)
                + band_at(q + along * 0.125, i, turn, size) + band_at(q + along * 0.375, i, turn, size));
        } else {
            seen = band_at(q, i, turn, size);
        }
        sum.slope += seen.xy * (slope * kept);
        sum.height += seen.z * slope * kept;
        q += WAVE_WIND * (seen.w * slope);
        if i == 4u { sum.broad = sum.slope; }
        sum.lost += slope * slope * (1.0 - kept * kept / sqrt(1.0 + 10.0 * a * a));
    }
    return sum;
}

// Light that waves gather on what lies `depth` blocks below them, 1 on average. A curved surface is a lens: where it
// squeezes a patch of light together, the light gets as much brighter as the patch gets smaller. That is one over the
// determinant of the map from the surface to the floor, which needs only how the slopes change.
fn caustics(floor_at: vec3<f32>, depth: f32, light_from: vec3<f32>, sea: Sea) -> f32 {
    if depth <= 0.02 || sea.steep <= 0.0 { return 1.0; }
    // Even a calm pool gathers light well, because its long gentle ripples are the better lenses.
    let steep = 0.055 + 0.7 * sea.steep;
    let down = refract(-light_from, vec3<f32>(0.0, 1.0, 0.0), 0.75);
    let q = floor_at.xz + down.xz * depth / min(down.y, -0.3);
    var bend = vec3<f32>(0.0);
    // Deep down the sun isn't a point any more and small waves blur away.
    let blur = 0.0035 * depth * depth + 0.0004;
    for (var i = 1u; i < 6u; i += 1u) {
        let size = band_size(i);
        let k = 2.0 * PI * 15.0 / size;
        let share = steep * 0.40 * exp(-blur * k * k * 0.35);
        if share < 0.002 { continue; }
        let turn = band_turn(i);
        let reach = size / f32(TILE) * 1.5;
        let here = band_at(q, i, turn, size).xy;
        let x = (band_at(q + vec2<f32>(reach, 0.0), i, turn, size).xy - here) / reach;
        let z = (band_at(q + vec2<f32>(0.0, reach), i, turn, size).xy - here) / reach;
        bend += share * vec3<f32>(x.x, z.y, 0.5 * (x.y + z.x));
    }
    let lens = min(depth, 5.0) * 0.25;
    let squeeze = (1.0 + lens * bend.x) * (1.0 + lens * bend.y) - lens * lens * bend.z * bend.z;
    let bright = 1.0 / max(abs(squeeze), 0.16);
    return mix(1.0, bright * 0.82, smoothstep(0.0, 0.5, depth) * exp(-depth * 0.045));
}
