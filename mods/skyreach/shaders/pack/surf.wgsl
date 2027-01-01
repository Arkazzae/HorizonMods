// Waves that come ashore. Hydroflow marks the columns near a coast with the time a wave still needs to the land, the depth
// and how much of the high sea gets there, so crests follow every bay and headland and slow down over a shallow bed. Each
// wave has a number, and its size hangs on that alone: everybody on a server sees the same one break. `sea/surf.rs` in
// Hydroflow has the other copy, for spray and sound, and a test that compares them.

// Waves in a day of the game, which is a whole number, so the clock never makes one jump: one in eight seconds.
const SURF_DAY = 150.0;
const SURF_GAP = 8.0;
// Waves from one large one to the next.
const SURF_SET = 6.0;

struct Surf { slope: vec2<f32>, foam: f32 }

// Seconds to the shore, blocks of water, how exposed the place is, and 1 where the sea feels a coast.
fn surf_column(cell: vec2<i32>) -> vec4<f32> {
    let word = river_word(cell);
    if (word >> 24u) != 255u { return vec4<f32>(0.0); }
    return vec4<f32>(f32(word & 4095u) / 200.0, f32((word >> 12u) & 31u), f32((word >> 17u) & 127u) / 127.0, 1.0);
}

fn surf(p: vec2<f32>, away: f32) -> Surf {
    let at = p - 0.5;
    let cell = vec2<i32>(floor(at));
    let f = fract(at);
    let a = surf_column(cell);
    let b = surf_column(cell + vec2<i32>(1, 0));
    let c = surf_column(cell + vec2<i32>(0, 1));
    let d = surf_column(cell + vec2<i32>(1, 1));
    let sum = mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
    if sum.w < 0.01 { return Surf(vec2<f32>(0.0), 0.0); }
    // Land has no time of its own. It counts as the shore.
    let time = sum.x;
    let depth = sum.y / sum.w;
    let open = sum.z / sum.w;
    let speed = sqrt(9.81 * max(depth, 0.5));
    let steeper = vec2<f32>(mix(b.x - a.x, d.x - c.x, f.y), mix(c.x - a.x, d.x - b.x, f.x));
    // Where two shores face each other their waves meet and nothing runs up any more.
    let toward = steeper / max(length(steeper), 1e-3);
    let clear = smoothstep(0.25, 0.75, length(steeper) * speed);

    // No coast is hit everywhere at once. The swell comes in at a slant, and some stretches run ahead.
    let ahead = 0.16 * sin(dot(p, vec2<f32>(0.047, 0.031))) + 0.13 * sin(dot(p, vec2<f32>(-0.036, 0.059)) + 1.7);
    let turns = SURF_DAY * frame.game_time + time / SURF_GAP - 0.004 * dot(p, WAVE_WIND) + ahead;
    let passed = fract(turns);
    let number = (turns - passed) - SURF_DAY * floor((turns - passed) / SURF_DAY);

    let state = sea_state();
    let lot = fract(number * 0.618034);
    let group = 0.62 + 0.38 * cos(2.0 * PI * number / SURF_SET);
    // On a calm day each wave breaks along other stretches of the beach, in a storm along all of it.
    let along = 0.5 + 0.17 * (sin(dot(p, vec2<f32>(0.19, 0.11)) + 2.4 * number) + sin(dot(p, vec2<f32>(-0.07, 0.23)) + 3.9 * number));
    let stretch = smoothstep(0.44, 0.62, along + 0.55 * state);
    let high = mix(0.32, 1.35, state) * mix(group, 1.0, 0.45 * state) * mix(0.75, 1.2, lot) * sqrt(open);
    // A wave breaks once the water is about as shallow as it is high. Blocks are coarse, so it does so a little earlier.
    // Where the bed falls away it comes closer to the land and topples there, or the steep beaches of this world had no surf.
    let breaks = 1.0 - smoothstep(0.55, 1.1, min(depth / (0.7 + 2.7 * high), time * speed / (1.6 + 4.0 * high)));
    let broken = breaks * stretch * clear * smoothstep(0.05, 0.3, open);

    // Seconds since the crest went by, or until it comes.
    let after = passed * SURF_GAP;
    let before = (1.0 - passed) * SURF_GAP;
    // Over deep water it is a round swell. Where it breaks the face is steep, the back long and the crest an edge, which
    // has to be hidden under foam.
    let crest = select(after, -before, before < after);
    let swell = 4.0 * crest * exp(-1.2 * crest * crest);
    let sharp = 2.4 * exp(-after * 2.4) - 5.0 * exp(-before * 9.0);
    let lean = high * clear * smoothstep(0.02, 0.2, open) * mix(swell, sharp, broken);
    // Time shrinks toward the land, so the surface falls that way in front of the crest.
    let slope = -steeper * lean * 0.55;

    // Fresh foam covers all, then it tears into nets and patches, which last longest in the wash at the edge.
    let lasts = mix(mix(1.0, 3.0, state), 3.4 + 2.0 * state, 1.0 - smoothstep(0.2, 0.9, time));
    let left = exp(-after / lasts) * smoothstep(0.0, 0.16, before);
    let drift = toward * (0.35 * (after - 2.0));
    let small = textureSampleLevel(noise, noise_sampler, (p + drift) / 27.0, 0.0).rgb;
    let fine = textureSampleLevel(noise, noise_sampler, (p + drift) / 11.0 + 0.31, 0.0).rgb;
    let net = 1.0 - min(5.0 * abs(small.b - 0.5 + 0.35 * (fine.g - 0.5)), 1.0);
    let cover = saturate(0.55 * net + 0.45 * smoothstep(0.3, 0.7, small.r) + 0.4 * (fine.r - 0.5));
    let need = 1.0 - 1.25 * left * broken;
    // Far away a pixel holds many flecks.
    let soft = 0.003 * max(away - 30.0, 0.0);
    let foam = smoothstep(need - soft, need + 0.22 + soft, cover) * smoothstep(0.02, 0.15, broken * left);
    return Surf(slope, foam);
}
