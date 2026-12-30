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

// Intersect the ray with two sets of world-space planes. Each cell has
// one moving drop, with a round head and a short tapered tail. Horizontal
// position and speed belong to the plane, so moving the camera gives parallax.
fn rain_planes(origin: vec3<f32>, ray: vec3<f32>, reach: f32, seed: f32) -> f32 {
    let facing = abs(ray.z);
    if facing < 0.18 { return 0.0; }
    let side = sign(ray.z);
    let start = floor(origin.z) + select(0.0, 1.0, side > 0.0);
    var amount = 0.0;
    for (var i = 0; i < 5; i++) {
        let plane = start + f32(i) * side;
        let t = (plane - origin.z) / ray.z;
        if t >= reach || t > 5.0 { break; }
        let point = origin.xy + ray.xy * t;
        let lane = floor(point.x * 4.0);
        let speed = 5.2 + 2.5 * hash21(vec2<f32>(plane + seed, lane));
        let cell = vec2<f32>(point.x * 4.0, point.y + frame.time * speed);
        let shift = hash33(vec3<f32>(floor(cell), plane + seed));
        let d = (fract(cell) - 0.5 - (shift.xy - 0.5) * 0.75) * vec2<f32>(0.25, 1.0);
        let size = 0.72 + 0.45 * shift.z;
        let tail = smoothstep(-0.02, 0.07, d.y / size);
        let shape = vec2<f32>(d.x + 0.08 * d.y, d.y - clamp(d.y, 0.0, 0.065 * size));
        let radius = mix(0.0065, 0.0015, tail) * size;
        let pixel = max(0.0007, t / (frame.resolution.y * frame.projection[1].y));
        let edge = 1.0 - smoothstep(radius - pixel, radius + pixel, length(shape));
        let fade = smoothstep(0.7, 1.4, t) * (1.0 - smoothstep(3.3, 5.0, t)) * saturate((reach - t) * 4.0);
        amount += fade * edge * (1.0 - tail * 0.8);
    }
    return amount * smoothstep(0.18, 0.75, facing);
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

    let weather = near_weather();
    let rain = local_weather().x * weather;
    if rain > 0.0 && frame.precipitation == 1u {
        let ray = horizon_view_direction(input.uv);
        var reach = 6.0;
        if input.depth > 0.0 { reach = length(view_position(input.uv, input.depth)); }
        let drops = rain_planes(frame.camera_position, ray, reach, 0.0)
                  + rain_planes(frame.camera_position.zyx, ray.zyx, reach, 19.0);
        let glint = climate[C_SKY_LIGHT].rgb * 2.1 + climate[C_AMBIENT].rgb;
        color = mix(color, glint, 0.48 * rain * saturate(drops));
    }

    let storm = climate[C_WEATHER].y * climate[C_WALL].w * weather;
    if storm > 0.0 {
        // Sheets of snow that the gusts carry past, in the direction of the wind on the screen.
        let direction = horizon_view_direction(input.uv);
        let wind = climate[C_WIND];
        // Longitude is undefined straight up. Fade before the pole and
        // before any solid surface close enough to shelter the camera.
        let horizon = smoothstep(0.16, 0.55, length(direction.xz));
        var room = 1.0;
        if input.depth > 0.0 { room = smoothstep(2.5, 10.0, length(view_position(input.uv, input.depth))); }
        let around = atan2(direction.x, -direction.z + 1e-6) / PI;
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
        let share = storm * horizon * room * (0.10 + blown) * (0.6 + 0.4 * climate[C_WEATHER].z);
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
