// The long waves of the sea, which also move the corners of its blocks. With Hydroflow installed a boat floats on the same
// waves, so they run on the clock of the game and both read one table. `sea/waves.rs` in Hydroflow has the other copy and
// a test that compares them. Everything shorter comes from ripples.wgsl.

override wave_height: f32 = 1.0;

// The sea keeps its direction, that of the steering wind. Turning it would drag waves a thousand blocks from the origin
// across the whole bay.
const WAVE_WIND: vec2<f32> = vec2<f32>(0.8944272, 0.4472136);

// Each wave fits a whole number of times into a square of this many blocks and into a day, so the clock never makes it
// jump.
const SEA_TILE: f32 = 2048.0;
const SWELL_COUNT: u32 = 12u;

// Waves along x and z in a tile, waves in a day, where each begins. Then how high it is on a calm day, in rain, in a storm
// and on a pond. The heights follow the spectrum of a growing sea (JONSWAP; Hasselmann and others, 1973), the speed is that
// of real waves in deep water.
struct LongWave { way: vec4<f32>, high: vec4<f32> }

const LONG_WAVES: array<LongWave, SWELL_COUNT> = array<LongWave, SWELL_COUNT>(
    LongWave(vec4<f32>(17.0, 18.0, 165.0, 0.000), vec4<f32>(0.000, 0.010, 0.472, 0.000)),
    LongWave(vec4<f32>(26.0, 16.0, 183.0, 2.400), vec4<f32>(0.000, 0.037, 0.716, 0.000)),
    LongWave(vec4<f32>(37.0, -1.0, 202.0, 4.800), vec4<f32>(0.000, 0.080, 0.621, 0.000)),
    LongWave(vec4<f32>(21.0, 40.0, 223.0, 0.917), vec4<f32>(0.001, 0.125, 0.480, 0.000)),
    LongWave(vec4<f32>(56.0, -4.0, 248.0, 3.317), vec4<f32>(0.005, 0.194, 0.419, 0.000)),
    LongWave(vec4<f32>(61.0, 33.0, 276.0, 5.717), vec4<f32>(0.016, 0.229, 0.362, 0.000)),
    LongWave(vec4<f32>(49.0, 72.0, 309.0, 1.834), vec4<f32>(0.030, 0.166, 0.302, 0.000)),
    LongWave(vec4<f32>(104.0, -33.0, 346.0, 4.234), vec4<f32>(0.048, 0.140, 0.247, 0.004)),
    LongWave(vec4<f32>(63.0, 123.0, 390.0, 0.351), vec4<f32>(0.070, 0.120, 0.199, 0.012)),
    LongWave(vec4<f32>(169.0, 53.0, 441.0, 2.751), vec4<f32>(0.053, 0.099, 0.158, 0.014)),
    LongWave(vec4<f32>(225.0, 16.0, 498.0, 5.151), vec4<f32>(0.043, 0.080, 0.125, 0.012)),
    LongWave(vec4<f32>(102.0, 266.0, 559.0, 1.268), vec4<f32>(0.037, 0.064, 0.099, 0.010)),
);

struct Sea {
    // Root mean square slope of all the waves together, and how much long swell there is: none on a pond, 1 in a storm.
    steep: f32,
    swell: f32,
    // 0 on a pond or close to a shore, 1 on the high sea.
    open: f32,
}

struct Swell {
    slope: vec2<f32>,
    height: f32,
    // Where the water here comes from: it moves back and forth with the waves, and carries the short ones along.
    drift: vec2<f32>,
    // How sharply the crests bend, as a share of what makes a wave break.
    breaking: f32,
}

fn wave_speed(k: f32) -> f32 {
    return sqrt(9.81 * k * (1.0 + 7.4e-6 * k * k));
}

// Hydroflow sends 1 and the state of the sea, from 0 when calm to 1 in a storm. It also knows where the sea is open.
fn sea_known() -> bool { return frame.dimension == 0 && frame.mods[7].y >= 1.0; }

fn sea_state() -> f32 {
    return select(0.5 * frame.rain + 0.5 * min(frame.rain, frame.thunder), frame.mods[7].y - 1.0, sea_known());
}

// How open the sea is at a corner of its surface or between four of them. Hydroflow hides six bits in the colour of the
// water, two in each channel, where no eye can see them. The colour is the same for a whole block, so what lies between
// its corners is just the mean of these bits.
fn sea_open(tint: vec3<f32>) -> f32 {
    return sea_bits(pow(tint, vec3<f32>(1.0 / 2.2)) * 255.0);
}

// At a corner the number is whole. Two blocks with different colours must read the same there, or the surface would tear.
fn sea_open_corner(tint: vec3<f32>) -> f32 {
    return sea_bits(round(pow(tint, vec3<f32>(1.0 / 2.2)) * 255.0));
}

fn sea_bits(c: vec3<f32>) -> f32 {
    return saturate(dot(c - 4.0 * floor((c + 0.5) * 0.25), vec3<f32>(16.0, 4.0, 1.0)) / 63.0);
}

fn swell(at: vec2<f32>, open: f32) -> Swell {
    var sum = Swell(vec2<f32>(0.0), 0.0, vec2<f32>(0.0), 0.0);
    let state = sea_state() * 2.0;
    for (var i = 0u; i < SWELL_COUNT; i += 1u) {
        let wave = LONG_WAVES[i];
        let weather = mix(mix(wave.high.x, wave.high.y, min(state, 1.0)), wave.high.z, max(state - 1.0, 0.0));
        let high = mix(wave.high.w, weather, open);
        if high <= 0.0 { continue; }
        let way = wave.way.xy * (2.0 * PI / SEA_TILE);
        let phase = 2.0 * PI * fract(dot(wave.way.xy, at) / SEA_TILE - wave.way.z * frame.game_time) + wave.way.w;
        // Real waves have narrow crests and wide troughs, so each one is exp(sin), scaled to the slope of a plain sine.
        let bump = exp(sin(phase) - 1.0) * 2.155;
        let k = length(way);
        sum.slope += way * (high * bump * cos(phase));
        sum.height += high * (bump - 1.0037);
        sum.drift -= way / k * (high * cos(phase));
        sum.breaking += high * k * (bump - 1.0037);
    }
    return sum;
}
