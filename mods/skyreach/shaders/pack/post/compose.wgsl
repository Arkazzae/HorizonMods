// Puts the picture together: mist, bloom, light pillars, a blizzard's whiteout, exposure.

override bloom_strength: f32 = 1.0;
override bloom: bool = true;
override nooks: bool = true;

// The mist is half the size of the picture. Take the neighbours that lie at the same distance, or it bleeds over edges.
// Four by four of them, so that the noise of its few steps averages out. The shade of the nooks comes the same way.
struct Air { mist: vec4<f32>, nook: f32 }

fn air_at(uv: vec2<f32>, depth: f32) -> Air {
    let size = ceil(frame.resolution * 0.5);
    let base = uv * size - 0.5;
    let corner = floor(base);
    let f = base - corner;
    let here = 1.0 / max(depth, 1e-5);
    var sum = vec4<f32>(0.0);
    var nook = 0.0;
    var weights = 0.0;
    for (var i = 0; i < 16; i += 1) {
        let o = vec2<f32>(f32(i & 3), f32(i >> 2u)) - 1.0;
        let at = (corner + o + 0.5) / size;
        let there = 1.0 / max(depth_at(at), 1e-5);
        let share = max(2.2 - abs(o.x - f.x), 0.0) * max(2.2 - abs(o.y - f.y), 0.0);
        let weight = share / (0.02 + abs(there - here) / here) + 1e-5;
        if mist_quality > 0u { sum += textureSampleLevel(mist, linear_sampler, at, 0.0) * weight; }
        if nooks { nook += textureSampleLevel(nook_shade, linear_sampler, at, 0.0).r * weight; }
        weights += weight;
    }
    return Air(sum / weights, nook / weights);
}

fn post(input: PostInput) -> vec4<f32> {
    var color = input.color.rgb;
    let seen = mirror(input.uv, input.depth, input.pixel);
    color = mix(color, seen.rgb, seen.a);
    if mist_quality > 0u || nooks {
        let air = air_at(input.uv, input.depth);
        if nooks && input.depth > 0.0 {
            // What the sun or a lamp shines on straight needs little of it, and what fog hides needs none.
            let bright = luma(color) * climate[C_AMBIENT].w;
            let share = (1.0 - 0.65 * smoothstep(0.35, 1.1, bright)) * (1.0 - fog_amount(length(view_position(input.uv, input.depth)), climate[C_FOG].w));
            // Daylight already carries vertex shade and the local roof coverage.
            let contact = share * (1.0 - 0.30 * climate[C_EASED].w);
            // Shade in snow and wood is blue or brown, never grey: the darker, the richer.
            color *= pow(vec3<f32>(mix(1.0, air.nook, contact)), vec3<f32>(1.0, 0.96, 0.86));
        }
        if mist_quality > 0u { color = color * air.mist.a + air.mist.rgb; }
    }

    if input.depth > 0.0 && frame.camera_position.y > climate[C_CLOUDS].x - HANGS && climate[C_TOP].w > 0.0
        && !among_clouds(horizon_view_direction(input.uv) * length(view_position(input.uv, input.depth))) {
        // From up in the clouds they lie in front of the land below. Behind it the sky stage draws them. What stands among
        // them has its share already, see summits.wgsl.
        let over = textureSampleLevel(cloud_view, linear_sampler, input.uv, 0.0);
        color = color * over.a + over.rgb;
    }

    if climate[C_FLASH].w > 0.0 {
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

    let storm = climate[C_WEATHER].y * climate[C_WALL].w;
    if storm > 0.0 {
        // Sheets of snow that the gusts carry past, in the direction of the wind on the screen.
        let direction = horizon_view_direction(input.uv);
        let wind = climate[C_WIND];
        let around = atan2(direction.x, -direction.z) / PI;
        let across = dot(normalize(direction.xz + vec2<f32>(1e-5, 0.0)), vec2<f32>(-wind.y, wind.x));
        // To one side of the wind they run left, to the other right. Where you look along the wind the two melt together.
        let rightward = smoothstep(-0.45, 0.45, across);
        var blown = 0.0;
        for (var i = 0; i < 2; i += 1) {
            let run = frame.time * 0.5 * select(-1.0, 1.0, i == 1);
            let sheet = textureSampleLevel(noise, noise_sampler, vec2<f32>(around * 2.0 - fract(run * 0.9), direction.y * 1.1 + fract(run * 0.16)), 0.0).r;
            let streaks = textureSampleLevel(noise, noise_sampler, vec2<f32>(around * 3.0 - fract(run * 2.3), direction.y * 9.0 + fract(run * 0.5)), 0.0).g;
            blown += (0.30 * smoothstep(0.35, 0.95, sheet) + 0.14 * smoothstep(0.6, 1.0, streaks)) * select(1.0 - rightward, rightward, i == 1);
        }
        let share = storm * (0.10 + blown) * (0.6 + 0.4 * climate[C_WEATHER].z);
        color = mix(color, climate[C_FOG].rgb * 1.25, share);
    }

    if bloom {
        let wide = doubled(bloom_quarter, input.uv) / 4.0;
        let tight = textureSampleLevel(glow_half, linear_sampler, input.uv, 0.0).rgb;
        color += (wide * 1.65 + tight * 0.20) * climate[C_LOW_SHAPE].w * 2.0 * bloom_strength;
        color += textureSampleLevel(pillar_light, linear_sampler, input.uv, 0.0).rgb;
    }
    color = saturated(graded(exposed(color)), climate[C_SKY_LIGHT].w * saturation_scale);
    return vec4<f32>(min(color, vec3<f32>(64.0)), 1.0);
}
