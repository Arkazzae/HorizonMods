// Puts the picture together: mist, bloom, cloud lightning, exposure.

override bloom_strength: f32 = 1.0;
override bloom: bool = true;
override nooks: bool = true;

// The mist is half the size of the picture. Take the neighbours that lie at the same distance, or it bleeds over edges.
// Four by four of them, so that the noise of its few steps averages out. The shade of the nooks and the clouds in front of
// the land come the same way.
struct Air { mist: vec4<f32>, nook: f32, veil: vec4<f32> }

fn air_at(uv: vec2<f32>, depth: f32, veiled: bool) -> Air {
    let size = ceil(frame.resolution * 0.5);
    let base = uv * size - 0.5;
    let corner = floor(base);
    let f = base - corner;
    // The sky lies far behind the furthest hill. It has no clouds in here, and with a share of it ridges shine through them.
    let here = 1.0 / max(depth, 1e-7);
    var sum = vec4<f32>(0.0);
    var nook = 0.0;
    var over = vec4<f32>(0.0);
    var weights = 0.0;
    for (var i = 0; i < 16; i += 1) {
        let o = vec2<f32>(f32(i & 3), f32(i >> 2u)) - 1.0;
        let at = (corner + o + 0.5) / size;
        // The middle of such a texel is the corner of four pixels. A quarter of one aside, veil.wgsl reads the same one.
        let there = 1.0 / max(depth_at(at - 0.25 / frame.resolution), 1e-7);
        let share = max(2.2 - abs(o.x - f.x), 0.0) * max(2.2 - abs(o.y - f.y), 0.0);
        let weight = share / (0.02 + abs(there - here) / here) + 1e-5;
        if mist_quality > 0u { sum += textureSampleLevel(mist, linear_sampler, at, 0.0) * weight; }
        if nooks { nook += textureSampleLevel(nook_shade, linear_sampler, at, 0.0).r * weight; }
        if veiled { over += textureSampleLevel(veil, linear_sampler, at, 0.0) * weight; }
        weights += weight;
    }
    return Air(sum / weights, nook / weights, over / weights);
}

// The plain wall doesn't ask for roofs, see `bare_sandstorm`.
fn sheltered(p: vec3<f32>) -> f32 { return 0.0; }

// Without the mist pass a wall of sand is drawn here, in fewer steps.
fn bare_sandstorm(input: PostInput) -> vec4<f32> {
    var far = 1e5;
    if input.depth > 0.0 {
        let point = view_position(input.uv, input.depth);
        far = length(point);
        // The wall behind the last land comes out of the same fade.
        let reach = max(length(point.xz), abs(point.y));
        if smoothstep(frame.fog_render.x * 0.9, frame.fog_render.y, reach) * step(1.0, frame.fog_render.y) > 0.5 { far = 1e5; }
    }
    let sand = sandstorm(horizon_view_direction(input.uv), far, moving_noise(input.pixel), 17u, false);
    // None of it gets into a room.
    let room = (1.0 - climate[C_EASED].w) * smoothstep(16.0, 7.0, far);
    return mix(sand, vec4<f32>(0.0, 0.0, 0.0, 1.0), room);
}

// How much fog lies below a height, where it is even up to its surface and thins out over it.
fn fog_below(y: f32) -> f32 {
    return select(4.0 * (1.0 - exp(-max(y, 0.0) / 4.0)), y, y < 0.0);
}

// And without that pass the morning fog and the steam of a jungle lie here, over ground that counts as level.
fn bare_jungle_fog(input: PostInput) -> vec4<f32> {
    let fog = climate[C_HEAT].z * climate[C_TOP].w;
    let steam = climate[C_HEAT].y * climate[C_TOP].w;
    let direction = horizon_view_direction(input.uv);
    var far = 440.0;
    if input.depth > 0.0 { far = min(far, length(view_position(input.uv, input.depth))); }
    let top = mix(7.0, 15.0, fog / (fog + steam));
    // On a slope most of the forest lies lower than the ground under the camera.
    let ground = climate[C_LOW_SHAPE].x - 5.0 - frame.camera_position.y;
    var through = 1.0;
    var start = 0.0;
    for (var i = 1; i <= 6; i += 1) {
        let k = f32(i) / 6.0;
        let end = far * k * k;
        let place = (direction * (0.5 * (start + end))).xz + frame.camera_position.xz - climate[C_WIND].zw;
        let wide = textureSampleLevel(noise, noise_sampler, place / 118.0, 0.0).r;
        let surface = ground + top * (0.55 + 0.75 * wide);
        let a = direction.y * start - surface;
        let b = direction.y * end - surface;
        var mean = select(exp(-max(a, 0.0) / 4.0), 1.0, a < 0.0);
        if abs(b - a) > 0.01 { mean = (fog_below(b) - fog_below(a)) / (b - a); }
        through *= exp(-mean * (end - start) * (fog * 0.011 + steam * 0.0075 * (0.3 + 1.3 * wide)));
        start = end;
    }
    through = mix(1.0, through, mix(smoothstep(7.0, 16.0, far), 1.0, climate[C_EASED].w));
    let toward_light = saturate(dot(direction, climate[C_LIGHT_FROM].xyz));
    let light = climate[C_SKY_LIGHT].rgb * 0.85 + climate[C_HORIZON].rgb * 0.25
        + climate[C_LIGHT].rgb * climate[C_LIGHT].w * (0.13 + 0.45 * pow(toward_light, 7.0));
    return vec4<f32>(light * (1.0 - through), through);
}

fn post(input: PostInput) -> vec4<f32> {
    var color = rapid_surface(input, input.color.rgb);
    let seen = mirror(input.uv, input.depth, input.pixel);
    color = mix(color, seen.rgb, seen.a);
    let veiled = input.depth > 0.0 && climate[C_TOP].w > 0.0 && cloud_quality > 0u
        && (frame.camera_position.y > climate[C_CLOUDS].x - HANGS
            || among_clouds(view_position(input.uv - frame.jitter * vec2<f32>(0.5, -0.5), input.depth)));
    var air: Air;
    if mist_quality > 0u || nooks || veiled { air = air_at(input.uv, input.depth, veiled); }
    if veiled { color = color * air.veil.a + air.veil.rgb; }
    if mist_quality > 0u || nooks {
        if nooks && input.depth > 0.0 {
            // What the sun or a lamp shines on straight needs little of it, and what fog hides needs none.
            let bright = luma(color) * climate[C_AMBIENT].w;
            let away = length(view_position(input.uv, input.depth));
            var seen_there = 1.0 - fog_amount(away, climate[C_FOG].w);
            // Water shines by itself before the bed fades in it, see fogged.wgsl. With more shade than the bed has left, the
            // edges of its blocks would stand in the open water like rows of bars.
            if frame.eye_in == 1u { seen_there = exp(-away * (climate[C_WATER_LOSS].g * 0.72 + 0.036)); }
            let share = (1.0 - 0.65 * smoothstep(0.35, 1.1, bright)) * seen_there;
            // Daylight already carries vertex shade and the local roof coverage.
            let contact = share * (1.0 - 0.30 * climate[C_EASED].w);
            // Shade in snow and wood is blue or brown, never grey: the darker, the richer.
            color *= pow(vec3<f32>(mix(1.0, air.nook, contact)), vec3<f32>(1.0, 0.96, 0.86));
        }
        if mist_quality > 0u { color = color * air.mist.a + air.mist.rgb; }
    }
    if mist_quality == 0u && climate[C_HEAT].y + climate[C_HEAT].z > 0.01 && frame.eye_in == 0u && frame.dimension == 0 && climate[C_TOP].w > 0.0 {
        let fog = bare_jungle_fog(input);
        color = color * fog.a + fog.rgb;
    }
    if mist_quality == 0u && climate[C_FRONT].x == 1.0 && frame.eye_in == 0u && frame.dimension == 0 && climate[C_TOP].w > 0.0 {
        let sand = bare_sandstorm(input);
        color = color * sand.a + sand.rgb;
    }

    if climate[C_BOLT].z > 0.0 && (climate[C_BOLT].x == 0.0 || replaced_strike()) {
        let direction = horizon_view_direction(input.uv);
        var far = 1e5;
        if input.depth > 0.0 { far = length(view_position(input.uv, input.depth)); }
        var streak = bolt(frame.camera_position, direction, far, 2.0 / (frame.projection[1].y * frame.resolution.y));
        if any(streak.rgb > vec3<f32>(0.0)) && max(frame.camera_position.y, climate[C_BOLT].x) > climate[C_CLOUDS].x - HANGS && cloud_quality > 0u {
            // It hangs in front of the clouds, unless it strikes a summit among them or one looks down on them.
            streak *= clouds(frame.camera_position, direction, streak.w, 14u, moving_noise(input.pixel)).through;
        }
        color += streak.rgb * climate[C_FLASH].w;
    }

    if bloom {
        let wide = doubled(bloom_quarter, input.uv) / 4.0;
        let tight = textureSampleLevel(glow_half, linear_sampler, input.uv, 0.0).rgb;
        color += (wide * 1.65 + tight * 0.20) * climate[C_LOW_SHAPE].w * 2.0 * bloom_strength;
    }
    color = saturated(graded(exposed(color)), climate[C_SKY_LIGHT].w * saturation_scale);
    return vec4<f32>(min(color, vec3<f32>(64.0)), 1.0);
}
