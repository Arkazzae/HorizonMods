// Foam that lies on the sea, for the map of river_map.wgsl. A crest that topples leaves a carpet of bubbles in its place and
// runs on without it. The bubbles burst, so the carpet opens into a net, the threads of the net get thin and tear, and
// after some seconds the last of them is gone. Out at sea and on the beach it is the same foam.

// How a carpet looks when `left` of it is still there, 1 when it is fresh. `soft` blurs what is too small to see from afar.
fn froth(at: vec2<f32>, left: f32, soft: f32) -> f32 {
    if left < 0.02 { return 0.0; }
    let bent = textureSampleLevel(noise, noise_sampler, at / 17.0, 0.0).rgb - 0.5;
    let fine = textureSampleLevel(noise, noise_sampler, at / 7.0 + 0.31, 0.0).rgb - 0.5;
    let grain = textureSampleLevel(noise, noise_sampler, at / 5.3 + 0.67, 0.0);
    let q = at * 0.62 + 1.1 * bent.rg + 0.22 * fine.rg;
    let cell = floor(q);
    let f = q - cell;
    var first = 9.0;
    var second = 9.0;
    for (var k = 0; k < 9; k++) {
        let o = vec2<f32>(f32(k % 3), f32(k / 3)) - 1.0;
        let d = f - o - hash33(vec3<f32>(cell + o, 0.73)).xy;
        let r = length(d);
        second = min(second, max(first, r));
        first = min(first, r);
    }
    // From the wall between two bubbles, where the foam holds on longest, to the middle of one.
    let inside = second - first + 0.45 * bent.b * (1.0 - left) + 0.3 * fine.r + 0.14 * (grain.r - 0.5);
    let wide = 0.85 * left * left * left + 0.14 * left;
    // Thick foam is full of lumps and hollows too. Without them a fresh crest is a smooth white slab.
    return smoothstep(wide + 0.16 + soft, wide - 0.12 - soft, inside) * smoothstep(0.0, 0.3, left) * mix(0.3, 1.0, left * left)
        * (1.0 - 0.4 * smoothstep(0.35, 0.9, grain.g));
}

// What the crests of the last few seconds left at a place of the high sea, and where the water there comes from (xy).
// Every place looks back at other moments, or each moment would show as a crest of its own.
fn crests_past(at: vec2<f32>) -> vec3<f32> {
    let weather = sea_weather();
    let patches = textureSampleLevel(noise, noise_sampler, at / 61.0, 0.0);
    let ago = (vec4<f32>(0.0, 1.0, 2.0, 3.0) + fract(patches.r + patches.g)) * 1.2;
    var breaking = vec4<f32>(0.0);
    var now = 0.0;
    var drift = vec2<f32>(0.0);
    let place = sea_bent(at, sea_swing(at));
    for (var i = 0u; i < SWELL_COUNT; i += 1u) {
        let wave = LONG_WAVES[i];
        let group = sea_phase(wave.group, place);
        let high = dot(wave.high.xyz, weather) * EVENED * (1.0 + GROUPED * sin(group));
        let long = length(wave.way.xy);
        let phase = sea_phase(wave.way, place) + CURVED * cos(group);
        // A day has 1200 seconds.
        let bump = exp(sin(phase + ago * (2.0 * PI / 1200.0 * wave.way.z)) - 1.0) * 2.155;
        let bend = high * long * SEA_TURN;
        breaking += bend * (bump - 1.0037);
        now += bend * (exp(sin(phase) - 1.0) * 2.155 - 1.0037);
        drift -= wave.way.xy * (high * cos(phase) / long);
    }
    // No crest topples along a clean line.
    let water = at + drift;
    let torn = 0.16 * (textureSampleLevel(noise, noise_sampler, water / 13.0, 0.0).g - 0.5)
        + 0.07 * (textureSampleLevel(noise, noise_sampler, water / 4.7, 0.0).b - 0.5);
    let left = smoothstep(vec4<f32>(0.24), vec4<f32>(0.40), breaking + 0.5 * torn) * exp(ago * -0.38) * 0.85;
    return vec3<f32>(drift, max(0.93 * smoothstep(0.24, 0.50, now + torn), max(max(left.x, left.y), max(left.z, left.w))));
}
