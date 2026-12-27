// The long waves of the sea, which also move the corners of its blocks. Each runs at the speed real water gives it (GPU
// Gems 1, chapter 1; the dispersion of gravity and capillary waves is textbook physics). Everything shorter comes from
// ripples.wgsl.

override wave_height: f32 = 1.0;

const SWELL_COUNT: u32 = 7u;
const SWELL_LONGEST: f32 = 41.0;
const SWELL_STEP: f32 = 1.27;
// The sea keeps its direction, that of the steering wind. Turning it would drag waves a thousand blocks from the origin
// across the whole bay.
const WAVE_WIND: vec2<f32> = vec2<f32>(0.8944272, 0.4472136);

struct Sea {
    // Root mean square slope of all the waves together, and how much long swell there is: none on a pond, 1 in a storm.
    steep: f32,
    swell: f32,
}

struct Swell {
    slope: vec2<f32>,
    height: f32,
    // Where the water here comes from: it moves back and forth with the waves, and carries the short ones along.
    drift: vec2<f32>,
}

fn wave_speed(k: f32) -> f32 {
    return sqrt(9.81 * k * (1.0 + 7.4e-6 * k * k));
}

fn swell(at: vec2<f32>, sea: Sea) -> Swell {
    var sum = Swell(vec2<f32>(0.0), 0.0, vec2<f32>(0.0));
    var k = 2.0 * PI / SWELL_LONGEST;
    for (var i = 0u; i < SWELL_COUNT; i += 1u) {
        // Swell comes from one side, a little to the left and right of the wind.
        let place = f32(i);
        let aside = 0.55 * sin(place * 2.4 + 0.6);
        let way = WAVE_WIND * cos(aside) + vec2<f32>(-WAVE_WIND.y, WAVE_WIND.x) * sin(aside);
        let slope = sea.steep * sea.swell * mix(0.20, 0.34, place / 6.0);
        let phase = k * dot(way, at) - wave_speed(k) * frame.time + place * 2.4;
        // Real waves have narrow crests and wide troughs, so each one is exp(sin), scaled to the slope of a plain sine.
        let bump = exp(sin(phase) - 1.0) * 2.155;
        sum.slope += way * (slope * bump * cos(phase));
        sum.height += slope / k * (bump - 1.0037);
        sum.drift -= way * (slope / k * cos(phase));
        k *= SWELL_STEP;
    }
    // Two crossing trains carry the reflections over the same crests
    // that move the mesh. Keep their wavelength above the block spacing.
    let a = vec2<f32>(0.62, 0.41);
    let b = vec2<f32>(-0.44, 1.06);
    let phase = vec2<f32>(dot(a, at), dot(b, at))
        - frame.time * vec2<f32>(wave_speed(length(a)), wave_speed(length(b)));
    let amplitude = sea.steep * sea.swell * vec2<f32>(1.32, 0.74);
    let slope = amplitude * cos(phase);
    sum.height += dot(amplitude, sin(phase));
    sum.slope += a * slope.x + b * slope.y;
    sum.drift -= normalize(a) * slope.x + normalize(b) * slope.y;
    return sum;
}
