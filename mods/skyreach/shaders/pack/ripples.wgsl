// The surface of water at one pixel: the swell of waves.wgsl and the bands of short waves the pack works out before every
// frame (post/wave_rows.wgsl). Waves too small for the pixel are left out band by band: what they would have done goes into
// `lost`, and makes the reflection rougher instead.

struct Waves {
    // How steep the water is along x and z, and how high it stands, in blocks.
    slope: vec2<f32>,
    // The same without the ripples shorter than half a block, for bending the picture of the floor.
    broad: vec2<f32>,
    height: f32,
    // How close the long waves are to breaking, see waves.wgsl.
    breaking: f32,
    // Mean square of the slopes that were too small to draw.
    lost: f32,
    // Ripples a few pixels long. Mirrored whole they turn into streaks and lattices, but the sun breaks on them into
    // sparks. They only lean the facets of its glare, and `sparks` is how much less rough that makes it.
    fine: vec2<f32>,
    sparks: f32,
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
    var sum = Waves(vec2<f32>(0.0), vec2<f32>(0.0), 0.0, 0.0, 0.0, vec2<f32>(0.0), 0.0);
    if sea.steep <= 0.0 && !sea_known() { return sum; }
    // Even right before the eye there are ripples finer than the finest band.
    sum.lost = 0.035 * sea.steep * sea.steep;
    var q = at;
    let long_side = length(along);
    let short_side = length(across);
    if sea.swell > 0.0 || sea.open > 0.0 {
        let long = swell(at, sea.open);
        // From high up or far away its crests would line up in rows to the horizon, and two sets of them cross like a
        // lattice. There it only roughens the surface. What counts is how much sea the picture shows, not its resolution.
        let near = smoothstep(320.0, 60.0, short_side * frame.resolution.y);
        sum.slope = long.slope * near;
        sum.broad = sum.slope;
        sum.height = long.height * near;
        sum.breaking = long.breaking * near;
        sum.lost += 0.26 * pow(sea.steep * sea.swell, 2.0) * (1.0 - near * near);
        q += long.drift;
    }
    // Gusts roughen the small waves in patches that wander with the wind.
    let gusts = noise_at((at - WAVE_WIND * frame.time * 1.4) / 210.0).r;
    let puffs = noise_at((at - WAVE_WIND * frame.time * 0.9) / 61.0).b;
    let gust = mix(0.45, 1.25, smoothstep(0.15, 0.85, gusts)) * mix(0.75, 1.25, puffs);
    for (var i = BANDS; i > 0u; ) {
        i -= 1u;
        let slope = band_slope(i, sea, gust);
        if slope <= 0.0 { continue; }
        let size = band_size(i);
        // Sides of the pixel in waves of this band.
        let a = long_side * 16.0 / size;
        let b = short_side * 16.0 / size;
        // A low view presses waves together. Drawn a few pixels high they are streaks across the picture, like the strokes of
        // a brush, so they fade out before that.
        let kept = smoothstep(select(0.22, 0.30, best), 0.06, a) * smoothstep(0.30, 0.10, b);
        // The two longest bands run with the wind, in rows that would show from high up.
        let drawn = max(kept, select(0.0, smoothstep(0.55, 0.30, a) * smoothstep(0.55, 0.30, b), i < 6u));
        if drawn <= 0.0 {
            sum.lost += slope * slope;
            continue;
        }
        let turn = band_turn(i);
        let seen = band_at(q, i, turn, size);
        sum.slope += seen.xy * (slope * kept);
        sum.fine += seen.xy * (slope * (drawn - kept));
        sum.sparks += slope * slope * (drawn * drawn - kept * kept);
        sum.height += seen.z * slope * kept;
        q += WAVE_WIND * (seen.w * slope);
        if i >= 4u { sum.broad = sum.slope; }
        sum.lost += slope * slope * (1.0 - kept * kept);
    }
    return sum;
}

// Light that waves gather on what lies `depth` blocks below them, 1 on average. A curved surface is a lens: where it
// squeezes a patch of light together, the light gets as much brighter as the patch gets smaller. That is one over the
// determinant of the map from the surface to the floor, which needs only how the slopes change.
fn caustics(floor_at: vec3<f32>, depth: f32, light_from: vec3<f32>, sea: Sea) -> f32 {
    if depth <= 0.02 || sea.steep <= 0.0 { return 1.0; }
    let eta = 1.0 / WATER_INDEX;
    let down = refract(-light_from, UP, eta);
    let toward = down.xz / min(down.y, -0.3);
    let slant = dot(toward, toward);
    var q = floor_at.xz + toward * depth;
    var bend = vec3<f32>(0.0);
    var variance = 0.0;
    // The light spreads over a wider patch with depth, surface
    // roughness and oblique incidence. Filter out the shorter ripples.
    let width = depth * (0.009 + 0.08 * sea.steep) * (1.0 + 0.65 * slant);
    // At a low viewing angle one pixel covers a long strip of the bed.
    // Use its area to blur the light before the fine bands start to alias.
    let eye = frame.camera_position - floor_at;
    let distance = length(eye);
    let radius = distance / (frame.resolution.y * frame.projection[1].y);
    let footprint = radius * radius * distance / max(abs(eye.y), 0.15 * distance + 1e-4);
    let filter_area = width * width + footprint;
    for (var i = 5u; i > 0u; i--) {
        let size = band_size(i);
        let k = 2.0 * PI * 15.0 / size;
        let share = band_slope(i, sea, 1.0) * exp(-0.5 * filter_area * k * k);
        if share < 0.0005 { continue; }
        let turn = band_turn(i);
        // Three slopes around the ray give both axes of curvature.
        let r = size / f32(TILE);
        let a = band_at(q + vec2<f32>(r, 0.0), i, turn, size);
        let b = band_at(q + vec2<f32>(-0.5, 0.8660254) * r, i, turn, size);
        let c = band_at(q + vec2<f32>(-0.5, -0.8660254) * r, i, turn, size);
        let x = (2.0 * a.xy - b.xy - c.xy) / (3.0 * r);
        let z = (b.xy - c.xy) / (1.7320508 * r);
        bend += share * vec3<f32>(x.x, z.y, 0.5 * (x.y + z.x));
        variance += share * share * k * k;
        q += WAVE_WIND * (share * (a.w + b.w + c.w) / 3.0);
    }
    // Differentiate the refracted direction divided by its downward
    // component. At a low sun the lens is stronger along the light.
    let focus = min(depth, 6.0) * (1.0 - eta * max(light_from.y, 0.0) / -down.y);
    // At a fold several rays reach one texel. Soften the single-ray
    // estimate as the variance of the focused beam grows.
    let spread = focus * (1.0 + 0.5 * slant);
    let power = variance * spread * spread;
    let blur = 1.0 / (1.0 + 5.0 * power);
    let lens = focus * sqrt(blur);
    let trace = bend.x + bend.y + dot(bend.xy, toward * toward) + 2.0 * bend.z * toward.x * toward.y;
    let det = (1.0 + slant) * (bend.x * bend.y - bend.z * bend.z);
    let squeeze = 1.0 + lens * (trace + lens * det);
    // Sampling from the floor overrepresents bright foci. Correct
    // their mean to second order in the slope changes.
    let mean = 1.0 + power * blur;
    let bright = 1.0 / (mean * max(abs(squeeze), 0.21));
    return mix(1.0, bright, smoothstep(0.0, 0.5, depth) * exp(-depth * 0.045));
}
