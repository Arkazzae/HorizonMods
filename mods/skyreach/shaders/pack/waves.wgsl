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
// A block in a wave that fits once into the square.
const SEA_TURN: f32 = 2.0 * PI / SEA_TILE;

// Waves along x and z in a tile, waves in a day, where each begins. Then how high it is on a calm day, in rain, in a storm
// and on a pond. The heights follow the spectrum of a growing sea (JONSWAP; Hasselmann and others, 1973), the speed is that
// of real waves in deep water. No crest reaches from shore to shore: waves come in groups a few crests wide and long, which
// run half as fast. `group` holds them like `way`: along x and z in a tile, in a day, and where they begin.
struct LongWave { way: vec4<f32>, high: vec4<f32>, group: vec4<f32> }

// How much higher a wave is in the middle of a group, what keeps the sea as rough as without groups, and how far its crest
// runs ahead there.
const GROUPED: f32 = 0.85;
const EVENED: f32 = 0.857;
const CURVED: f32 = 0.9;

// Twelve waves alone repeat, and from a hill the sea looks like a grate. So all of it is bent a little, as by currents: four
// wide swings along x and z in a tile, where they begin and how many blocks they move a place. Two go along x, two along z.
const BEND_X = vec4<f32>(3.0, -7.0, 5.0, 6.0);
const BEND_Z = vec4<f32>(5.0, 6.0, -4.0, 9.0);
const BEND_START = vec4<f32>(0.3, 1.9, 4.0, 2.7);
const BEND_FAR = vec4<f32>(11.18, 7.07, 10.18, 6.03);

const LONG_WAVES: array<LongWave, SWELL_COUNT> = array<LongWave, SWELL_COUNT>(
    LongWave(vec4<f32>(24.0, 7.0, 166.0, 0.000), vec4<f32>(0.000, 0.010, 0.472, 0.000), vec4<f32>(2.0, 5.0, 11.0, 1.1)),
    LongWave(vec4<f32>(22.0, 21.0, 183.0, 2.400), vec4<f32>(0.000, 0.037, 0.716, 0.000), vec4<f32>(8.0, -1.0, 15.0, 3.9)),
    LongWave(vec4<f32>(37.0, 2.0, 202.0, 4.800), vec4<f32>(0.000, 0.080, 0.621, 0.000), vec4<f32>(5.0, 8.0, 15.0, 0.4)),
    LongWave(vec4<f32>(27.0, 36.0, 222.0, 0.917), vec4<f32>(0.001, 0.125, 0.480, 0.000), vec4<f32>(11.0, -3.0, 10.0, 5.2)),
    LongWave(vec4<f32>(49.0, 28.0, 249.0, 3.317), vec4<f32>(0.005, 0.194, 0.419, 0.000), vec4<f32>(3.0, 17.0, 24.0, 2.6)),
    LongWave(vec4<f32>(47.0, 51.0, 276.0, 5.717), vec4<f32>(0.016, 0.229, 0.362, 0.000), vec4<f32>(15.0, -7.0, 10.0, 4.4)),
    LongWave(vec4<f32>(65.0, 58.0, 309.0, 1.834), vec4<f32>(0.030, 0.166, 0.302, 0.000), vec4<f32>(-4.0, 17.0, 15.0, 1.9)),
    LongWave(vec4<f32>(87.0, 65.0, 345.0, 4.234), vec4<f32>(0.048, 0.140, 0.247, 0.004), vec4<f32>(25.0, -11.0, 21.0, 0.0)),
    LongWave(vec4<f32>(126.0, 57.0, 390.0, 0.351), vec4<f32>(0.070, 0.120, 0.199, 0.012), vec4<f32>(6.0, 30.0, 25.0, 3.3)),
    LongWave(vec4<f32>(176.0, -21.0, 441.0, 2.751), vec4<f32>(0.053, 0.099, 0.158, 0.014), vec4<f32>(19.0, -33.0, 28.0, 5.8)),
    LongWave(vec4<f32>(218.0, 58.0, 498.0, 5.151), vec4<f32>(0.043, 0.080, 0.125, 0.012), vec4<f32>(25.0, 63.0, 45.0, 2.2)),
    LongWave(vec4<f32>(283.0, 36.0, 560.0, 1.268), vec4<f32>(0.037, 0.064, 0.099, 0.010), vec4<f32>(27.0, -62.0, 19.0, 4.9)),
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

fn sea_bits(c: vec3<f32>) -> f32 {
    return saturate(dot(c - 4.0 * floor((c + 0.5) * 0.25), vec3<f32>(16.0, 4.0, 1.0)) / 63.0);
}

fn sea_phase(way: vec4<f32>, at: vec2<f32>) -> f32 {
    return 2.0 * PI * fract(dot(way.xy, at) / SEA_TILE - way.z * frame.game_time) + way.w;
}

fn sea_swing(at: vec2<f32>) -> vec4<f32> {
    return 2.0 * PI * fract((BEND_X * at.x + BEND_Z * at.y) / SEA_TILE) + BEND_START;
}

// Where the waves of a place are in the sea before it is bent.
fn sea_bent(at: vec2<f32>, swing: vec4<f32>) -> vec2<f32> {
    let far = BEND_FAR * sin(swing);
    return at + vec2<f32>(far.x + far.y, far.z + far.w);
}

// How far out a place is, 1 where the last whole chunks end. They fill a circle. With distant land `render_distance` goes
// to the end of that, and Skyreach sends the reach of the chunks on its own.
fn sea_rim(position: vec3<f32>) -> f32 {
    let chunks = abs(frame.mods[7].z) - 64012.0;
    return length(position.xz) / select(frame.render_distance, 16.0 * chunks, chunks > 0.0);
}

// How much of a calm day, of rain and of a storm there is in each wave.
fn sea_weather() -> vec3<f32> {
    let state = sea_state() * 2.0;
    let wet = min(state, 1.0);
    let wild = max(state - 1.0, 0.0);
    return vec3<f32>(1.0 - wet, wet - wild, wild);
}

fn swell(at: vec2<f32>, open: f32) -> Swell {
    var sum = Swell(vec2<f32>(0.0), 0.0, vec2<f32>(0.0), 0.0);
    let weather = sea_weather();
    let swing = sea_swing(at);
    let place = sea_bent(at, swing);
    for (var i = 0u; i < SWELL_COUNT; i += 1u) {
        let wave = LONG_WAVES[i];
        let most = mix(wave.high.w, dot(wave.high.xyz, weather), open) * EVENED;
        if most <= 0.0 { continue; }
        let way = wave.way.xy;
        let group = sea_phase(wave.group, place);
        let crowd = GROUPED * sin(group);
        let high = most + most * crowd;
        let phase = sea_phase(wave.way, place) + CURVED * cos(group);
        // Real waves have narrow crests and wide troughs, so each one is exp(sin), scaled to the slope of a plain sine.
        let bump = exp(sin(phase) - 1.0) * 2.155;
        let rise = bump - 1.0037;
        let lean = high * cos(phase);
        sum.slope += way * (lean * bump) + wave.group.xy * (most * GROUPED * cos(group) * rise - CURVED / GROUPED * crowd * lean * bump);
        sum.height += high * rise;
        sum.drift -= normalize(way) * lean;
        sum.breaking += high * length(way) * rise;
    }
    sum.slope *= SEA_TURN;
    sum.breaking *= SEA_TURN;
    // The bend turns the slopes as well.
    let turn = SEA_TURN * BEND_FAR * cos(swing) * sum.slope.xxyy;
    sum.slope += vec2<f32>(dot(turn, BEND_X), dot(turn, BEND_Z));
    return sum;
}
