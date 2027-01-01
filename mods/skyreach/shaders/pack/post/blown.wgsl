// Dust devils, sand that the wind drags over the ground, and the fog and steam of a jungle. See `C_WHIRLS`, `C_BLOW` and
// `C_HEAT`.

fn sheltered(p: vec3<f32>) -> f32 { return indoors_at(p); }

fn over(front: vec4<f32>, behind: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(front.rgb + front.a * behind.rgb, front.a * behind.a);
}

// The ground under a place, or below everything where no one knows it.
fn ground_at(offset: vec3<f32>) -> f32 {
    if far_relief[2] != 512u { return climate[C_LOW_SHAPE].x; }
    let height = terrain_height(vec2<i32>(floor(terrain_grid(offset, 0u, 0.5).xy)), 0.0);
    return select(climate[C_LOW_SHAPE].x, height, height > -1024.0);
}

fn sunny_sand() -> vec3<f32> {
    let light = climate[C_LIGHT].rgb * max(climate[C_LIGHT_FROM].y, 0.15) * 0.42 + climate[C_SKY_LIGHT].rgb * 0.95;
    // Inside the wall little of it gets down to the ground.
    return climate[C_SAND].rgb * light * mix(1.0, 0.40, climate[C_BLOW].z);
}

// A whirl of dust: a narrow foot, a ragged top, and bands that wind up around it.
fn whirls(direction: vec3<f32>, far: f32, dice: f32) -> vec4<f32> {
    var seen = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    let sunward = normalize(climate[C_LIGHT_FROM].xz + vec2<f32>(1e-4, 0.0));
    // Thin dust is paler than sand on a heap.
    let pale = mix(sunny_sand(), vec3<f32>(luma(sunny_sand())), 0.38);
    for (var i = 0u; i < 4u; i += 1u) {
        let whirl = climate[C_WHIRLS + i];
        let height = whirl.w;
        if height <= 0.5 { continue; }
        let foot = whirl.xyz - frame.camera_position;
        let across = max(dot(direction.xz, direction.xz), 1e-4);
        let closest = dot(foot.xz, direction.xz) / across;
        let aside = foot.xz - direction.xz * closest;
        let bound = 1.4 + height * 0.24;
        let inside = bound * bound - dot(aside, aside);
        if inside <= 0.0 { continue; }
        let half = sqrt(inside / across);
        let begin = max(closest - half, 0.0);
        let end = min(closest + half, far);
        if end <= begin { continue; }
        let stride = (end - begin) / 12.0;
        var amount = 0.0;
        var light = 0.0;
        for (var k = 0; k < 12; k += 1) {
            let t = begin + (f32(k) + dice) * stride;
            let p = direction * t - foot;
            let up = p.y / height;
            if up < -0.03 || up > 1.15 { continue; }
            // Its axis bends a little and sways.
            let sway = vec2<f32>(sin(frame.time * 0.9 + up * 2.6), cos(frame.time * 0.7 + up * 2.1)) * up * up * 0.55;
            let q = p.xz - sway;
            let radius = length(q);
            let wide = 0.46 + height * 0.135 * pow(saturate(up), 1.35);
            let turn = atan2(q.y, q.x) / (2.0 * PI);
            let band = textureSampleLevel(noise, noise_sampler, vec2<f32>(turn - frame.time * 0.8 + up * 2.4, up * 0.7 - turn - frame.time * 0.13), 0.0).rg;
            let ragged = radius / wide + (band.x - 0.5) * (0.35 + 0.75 * up);
            // Most of the dust is in the wall of the whirl. Its middle is thin.
            let body = smoothstep(1.15, 0.72, ragged) * (0.35 + 0.65 * smoothstep(0.15, 0.7, ragged)) * (0.45 + 1.1 * band.y);
            let skirt = smoothstep(1.9, 0.2, radius) * smoothstep(0.12, 0.0, up) * 0.9;
            let dust = (body * smoothstep(1.12, 0.55, up) + skirt) * stride;
            amount += dust;
            light += dust * (0.72 + 0.34 * dot(q / max(radius, 0.1), sunward));
        }
        let hidden = 0.93 * (1.0 - exp(-amount * 1.05));
        seen = over(seen, vec4<f32>(pale * (light / max(amount, 1e-4)) * hidden, 1.0 - hidden));
    }
    return seen;
}

// Sheets of sand that run low over the ground with the wind.
fn dragged_sand(direction: vec3<f32>, far: f32, dice: f32) -> vec4<f32> {
    let blow = climate[C_BLOW];
    let speed = length(blow.xy);
    let force = smoothstep(0.08, 0.55, speed) * climate[C_TOP].w * climate[C_FRONT_EDGE].w;
    if force <= 0.0 || climate[C_FRONT].x != 1.0 { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let wind = blow.xy / max(speed, 1e-3);
    let reach = min(far, 52.0);
    var amount = 0.0;
    var start = 0.0;
    for (var i = 0; i < 16; i += 1) {
        let k = f32(i + 1) / 16.0;
        let end = reach * k * k;
        let t = mix(start, end, dice);
        let stride = end - start;
        start = end;
        let p = direction * t;
        let world = p + frame.camera_position;
        let height = world.y - ground_at(p);
        if height > 3.4 || height < -1.5 { continue; }
        let q = world.xz - climate[C_BLOWN].xy;
        // Higher sand runs ahead and aside, or one patch would stand in the air as a stripe.
        let lanes = vec2<f32>(dot(q, wind) - world.y * 5.0, dot(q, vec2<f32>(-wind.y, wind.x)) + world.y * 2.3);
        let wide = textureSampleLevel(noise, noise_sampler, lanes / vec2<f32>(74.0, 23.0), 0.0).r;
        let thin = textureSampleLevel(noise, noise_sampler, lanes / vec2<f32>(44.0, 9.0) + wide * 0.10, 0.0).g;
        let stream = smoothstep(0.42, 0.86, wide * 0.52 + thin * 0.48);
        let lift = 0.25 + 1.9 * wide * force;
        let low = exp(-max(height, 0.0) / lift);
        var shade = 1.0;
        if climate[C_EASED].w < 1.0 { shade = 1.0 - indoors_at(world + vec3<f32>(0.0, 0.4, 0.0)); }
        amount += stream * low * stride * shade * (1.0 - smoothstep(30.0, 52.0, t));
    }
    let hidden = 0.8 * (1.0 - exp(-amount * 0.30 * force));
    return vec4<f32>(sunny_sand() * hidden, 1.0 - hidden);
}

// Morning fog lies between the trunks with a surface that heaves, and the crowns stand out of it. Steam after a downpour
// lies lower and climbs in wisps.
fn jungle_fog(direction: vec3<f32>, far: f32, dice: f32) -> vec4<f32> {
    let heat = climate[C_HEAT];
    let fog = heat.z * climate[C_TOP].w;
    let steam = heat.y * climate[C_TOP].w;
    if fog + steam <= 0.01 { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let wind = climate[C_WIND].zw;
    let reach = min(far, 440.0);
    let top = mix(8.0, 15.0, fog / (fog + steam));
    var through = 1.0;
    var light = vec3<f32>(0.0);
    var start = 0.0;
    let toward_light = saturate(dot(direction, climate[C_LIGHT_FROM].xyz));
    let sun = climate[C_LIGHT].rgb * climate[C_LIGHT].w * (0.16 + 0.5 * pow(toward_light, 7.0));
    let sky = climate[C_SKY_LIGHT].rgb * 0.95 + climate[C_HORIZON].rgb * 0.25;
    for (var i = 0; i < 24; i += 1) {
        let k = f32(i + 1) / 24.0;
        let end = reach * k * k;
        if start >= reach || through < 0.03 { break; }
        let t = mix(start, end, dice);
        let stride = end - start;
        start = end;
        let p = direction * t;
        let world = p + frame.camera_position;
        let ground = ground_at(p);
        let height = world.y - ground;
        if height > top + 9.0 { continue; }
        let wide = textureSampleLevel(noise, noise_sampler, (world.xz - wind) / 118.0, 0.0).r;
        let fine = textureSampleLevel(noise, noise_sampler, (world.xz - wind * 1.6) / 37.0 + world.y * 0.013, 0.0).g;
        let surface = top * (0.62 + 0.52 * wide) + 2.6 * (fine - 0.5);
        var thick = fog * 0.030 * smoothstep(surface + 2.5, surface - 4.0, height) * (0.55 + 0.9 * fine);
        if steam > 0.0 {
            let rising = world.y * 0.11 - frame.time * 0.10;
            let wisp = textureSampleLevel(noise, noise_sampler, world.xz / 15.0 + vec2<f32>(rising, -rising * 0.7), 0.0).g;
            let patch_here = smoothstep(0.38, 0.72, wide * 0.6 + fine * 0.4);
            // A long step sees no single wisp, only how much of them there is. Open water doesn't steam.
            let curl = mix(smoothstep(0.45, 0.85, wisp), 0.30, smoothstep(2.0, 11.0, stride));
            thick += steam * (0.010 + 0.075 * patch_here * curl) * smoothstep(top + 3.0, 0.5, height)
                * smoothstep(SEA_LEVEL + 0.5, SEA_LEVEL + 3.0, ground);
        }
        if t < 47.0 && climate[C_EASED].w < 1.0 { thick *= 1.0 - indoors_at(world); }
        let share = through * (1.0 - exp(-thick * stride));
        // The surface is bright. Down between the trunks it is as dim as the forest.
        let lit = smoothstep(-top, surface * 0.5, height - surface * 0.5);
        light += share * (sky * mix(0.55, 1.0, lit) + sun * mix(0.35, 1.0, lit));
        through -= share;
    }
    return vec4<f32>(light, through);
}

// All of it in front of the mist that is there already, from the back to the front.
fn warm_weather(direction: vec3<f32>, input: PostInput, mist: vec4<f32>, dice: f32) -> vec4<f32> {
    var far = 1e5;
    if input.depth > 0.0 {
        let point = view_position(input.uv, input.depth);
        far = length(point);
        // The land fades into the sky where the game stops drawing it. The wall behind it has to come out of the same fade.
        let reach = max(length(point.xz), abs(point.y));
        let edge = smoothstep(frame.fog_render.x * 0.9, frame.fog_render.y, reach) * step(1.0, frame.fog_render.y);
        if edge > dice { far = 1e5; }
    }
    var seen = mist;
    if climate[C_FRONT].x == 1.0 {
        seen = over(sandstorm(direction, far, dice, select(20u, 34u, mist_quality > 1u), true), seen);
        seen = over(dragged_sand(direction, far, dice), seen);
    }
    if climate[C_HEAT].y + climate[C_HEAT].z > 0.0 { seen = over(jungle_fog(direction, far, dice), seen); }
    if climate[C_WHIRLS].w + climate[C_WHIRLS + 1u].w + climate[C_WHIRLS + 2u].w + climate[C_WHIRLS + 3u].w > 0.0 {
        seen = over(whirls(direction, far, dice), seen);
    }
    return seen;
}
