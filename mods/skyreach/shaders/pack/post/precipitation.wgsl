// Walk only cells crossed by this ray. Each streak is a short exposure
// of the particle's actual velocity, seen end-on when looking along it.
fn precipitation_layer(ray: vec3<f32>, reach: f32, pixel: f32, layer: u32, snow: bool) -> vec4<f32> {
    let scale = particle_scale(layer);
    let far = min(reach, 14.0 * scale);
    let start = fract(particle_offset(layer));
    let step = select(vec3<i32>(-1), vec3<i32>(1), ray >= vec3<f32>(0.0));
    let stride = scale / max(abs(ray), vec3<f32>(1e-6));
    var edge = select(start, 1.0 - start, step > vec3<i32>(0)) * stride;
    var cell = vec3<i32>(16);
    var weight = 0.0;
    var light = 0.0;
    var bend = vec2<f32>(0.0);
    for (var i = 0; i < 28; i++) {
        let index = particle_index(vec3<u32>(cell), layer);
        let particle = particles[index];
        if particle.w > 0.0 {
            let t = dot(particle.xyz, ray);
            let d = particle.xyz - t * ray;
            let aa = max(0.00055, t * pixel);
            let bound = scale * 0.125 + 0.026 + 2.0 * aa;
            if t > 0.0 && t < far && dot(d, d) < bound * bound {
                let shape = particles[index + 1u];
                let projected = shape.xyz - ray * dot(ray, shape.xyz);
                let trail = length(projected);
                let along = projected / max(trail, 1e-6);
                let position = clamp(dot(d, along), -trail, trail);
                let gap = d - along * position;
                let unfocused = 1.0 - smoothstep(0.6, 3.2, t);
                let close = 1.0 - smoothstep(1.0, 7.0, t);
                let opacity = particle.w * smoothstep(0.0, 0.08, reach - t);
                if snow {
                    let radius = shape.w;
                    let blur = aa + 0.0045 * unfocused;
                    let width = sqrt(radius * radius + blur * blur);
                    let q = gap / width;
                    if dot(q, q) < 3.2 {
                        // Project the face of a tumbling, flattened cluster.
                        // A flake seen edge-on contracts along its normal.
                        let spin = particle_motion(layer).w + radius * 7350.0;
                        let yaw = spin + radius * 381.0;
                        let normal = vec3<f32>(cos(yaw) * sin(spin), cos(spin), sin(yaw) * sin(spin));
                        let facing = abs(dot(normal, ray));
                        let resolved = radius / width;
                        let short = dot(q, normal) * resolved;
                        let r2 = dot(q, q) + short * short / (0.30 + facing * facing);
                        let fringe = sin(dot(q, vec3<f32>(3.0, -4.0, 2.0)) + spin)
                            * cos(dot(q, vec3<f32>(-2.0, 2.0, 4.0)) - spin);
                        let edge = 1.0 + 0.32 * fringe * resolved * close;
                        let cover = 1.0 - smoothstep(0.06, 1.76 * edge, r2);
                        let shutter = 1.0 - smoothstep(0.18, 1.1, abs(position) / (trail + width));
                        let alpha = opacity * cover * resolved * shutter * inverseSqrt(1.0 + 0.40 * trail / width);
                        weight += alpha;
                        light += alpha * (0.38 + 0.45 * facing + 0.36 * abs(normal.y));
                    }
                } else {
                    // Convolve a round drop with the shutter. A long exposure
                    // spreads the highlight. Looking along the fall reveals
                    // the curved edge and the darker transmitted centre.
                    let radius = shape.w;
                    let blur = aa + 0.0024 * unfocused;
                    let width = sqrt(radius * radius + blur * blur);
                    let r2 = dot(gap, gap) / (width * width);
                    if r2 < 3.0 {
                        let resolved = radius / width;
                        let x = position / (trail + width);
                        let shutter = 1.0 - smoothstep(0.38, 1.05, abs(x));
                        let cover = exp(-1.22 * r2) * pow(resolved, 0.72);
                        let alpha = cover * opacity * shutter;
                        let phase = particle_motion(layer).w + radius * 16700.0;
                        let sparkle = 0.5 + 0.5 * sin(phase);
                        let peak = x + 0.39 - 0.31 * sin(phase * 2.0);
                        let glint = exp(-peak * peak * 10.0) * (0.45 + 0.85 * sparkle);
                        let rim = smoothstep(0.08, 0.94, r2) * resolved;
                        let view = frame.view * vec4<f32>(gap / width, 0.0);
                        weight += alpha;
                        light += alpha * (glint + 0.43 * rim);
                        bend += view.xy * (alpha * close * resolved);
                    }
                }
            }
        }
        let next = min(edge.x, min(edge.y, edge.z));
        if next >= far { break; }
        let cross = edge <= vec3<f32>(next);
        cell += select(vec3<i32>(0), step, cross);
        edge += select(vec3<f32>(0.0), stride, cross);
    }
    return vec4<f32>(weight, light, bend);
}

// The impact grid is static. Follow the horizontal part of the ray,
// stopping at the first opaque surface. A negative weight is an incoming
// streak. A positive value is the time since impact.
fn splashes(ray: vec3<f32>, reach: f32, pixel: f32) -> vec4<f32> {
    let origin = 2.0 * frame.camera_fraction.xz;
    var tile = vec2<i32>(16) + vec2<i32>(floor(origin));
    let step = select(vec2<i32>(-1), vec2<i32>(1), ray.xz >= vec2<f32>(0.0));
    let stride = 0.5 / max(abs(ray.xz), vec2<f32>(1e-6));
    var edge = select(fract(origin), 1.0 - fract(origin), step > vec2<i32>(0)) * stride;
    let far = min(reach, 6.4);
    var amount = vec4<f32>(0.0);
    for (var i = 0; i < 21; i++) {
        let index = impact_index(vec2<u32>(tile));
        let centre = particles[index];
        if centre.w != 0.0 {
            let t = dot(centre.xyz, ray);
            let d = centre.xyz - t * ray;
            if t > 0.0 && dot(d, d) < 0.024 {
                let aa = max(0.0007, pixel * t);
                if centre.w < 0.0 {
                    let shape = particles[index + 1u];
                    let projected = shape.xyz - ray * dot(ray, shape.xyz);
                    let u = clamp(dot(d, projected) / max(dot(projected, projected), 1e-8), -1.0, 1.0);
                    let gap = length(d - u * projected);
                    let width = max(shape.w, aa);
                    let cover = 1.0 - smoothstep(0.0, 1.8 * width, gap);
                    let alpha = -centre.w * cover * (1.0 - u * u) * shape.w / width
                        * smoothstep(0.0, 0.035, reach - t) * 0.44;
                    amount += vec4<f32>(alpha, alpha * (0.51 - 0.34 * u), 0.0, 0.0);
                } else {
                    for (var j = 1u; j <= 3u; j++) {
                        let bead = particles[index + j];
                        if bead.w <= 0.0 { continue; }
                        let depth = dot(bead.xyz, ray);
                        // Recover the velocity along the arc. On the way
                        // up and down the beads stretch, at the apex they
                        // are almost round.
                        let velocity = (bead.xyz - centre.xyz) / centre.w - vec3<f32>(0.0, 4.905 * centre.w, 0.0);
                        let segment = (velocity - ray * dot(ray, velocity)) * min(centre.w, 0.0045);
                        let offset = bead.xyz - depth * ray;
                        let u = clamp(dot(offset, segment) / max(dot(segment, segment), 1e-8), -1.0, 1.0);
                        let gap = offset - u * segment;
                        let width = max(aa, bead.w);
                        let r = length(gap) / width;
                        if r >= 1.55 { continue; }
                        // Resolve a sky glint on the upper shoulder, a
                        // translucent centre and a thin reflective rim.
                        // Integrate all three into one glint in the distance.
                        let view = (frame.view * vec4<f32>(gap / width, 0.0)).xy;
                        let spot = view - vec2<f32>(0.24, -0.40);
                        let rim = smoothstep(0.43, 0.99, r);
                        let highlight = 1.34 * exp(-6.0 * dot(spot, spot)) + 0.43 * rim;
                        let resolved = smoothstep(0.65, 1.8, bead.w / aa);
                        let cover = 1.0 - smoothstep(0.44 * resolved, 1.55, r);
                        let alpha = cover * bead.w / width * smoothstep(0.0, 0.009, reach - depth) * 0.77;
                        amount += vec4<f32>(alpha, alpha * mix(0.54, highlight, resolved), view * (alpha * resolved));
                    }
                }
            }
        }
        let next = min(edge.x, edge.y);
        if next >= far { break; }
        let cross = edge <= vec2<f32>(next);
        tile += select(vec2<i32>(0), step, cross);
        edge += select(vec2<f32>(0.0), stride, cross);
    }
    return amount;
}

// Smooth the air above block steps without opening a path through roofs.
// The caller still rejects samples below the actual surface.
fn drift_height(p: vec3<f32>, height: f32) -> f32 {
    let tile = p.xz + frame.camera_fraction.xz - 0.5;
    let base = vec2<u32>(floor(tile) + 16.0);
    let index = base.x + WEATHER_SIDE * base.y;
    let w = fract(tile);
    let left = mix(rain_height[index], rain_height[index + 1u], w.x);
    let right = mix(rain_height[index + WEATHER_SIDE], rain_height[index + WEATHER_SIDE + 1u], w.x);
    return max(0.0, clamp(p.y - mix(left, right, w.y), height - 0.6, height + 0.6));
}

// Wind scours snow from exposed surfaces. The gust front is broad across
// the wind, the trailing plumes are stretched along it. Integer axes keep
// both noise fields seamless when the spray grid wraps after 256 blocks.
fn blowing_snow(ray: vec3<f32>, reach: f32) -> f32 {
    let gust = climate[C_WEATHER].z;
    let origin = vec3<f32>(frame.camera_block & vec3<i32>(255)) + frame.camera_fraction;
    let span = min(reach, 14.0);
    var depth = 0.0;
    for (var i = 0; i < 10; i++) {
        let p = ray * (span * (f32(i) + 0.5) / 10.0);
        let height = p.y - rain_height[weather_column(p)];
        if height <= 0.0 { continue; }
        let q = origin.xz + p.xz - climate[C_SPRAY].xz;
        let y = origin.y + p.y;
        let wind = vec2<f32>(2.0 * q.x + q.y, 2.0 * q.y - q.x);
        let front = textureSampleLevel(noise, noise_sampler, wind / vec2<f32>(128.0, 256.0) + y / 128.0, 0.0).r;
        let band = textureSampleLevel(noise, noise_sampler, (wind + vec2<f32>(-y, y) + 2.0 * front) / vec2<f32>(256.0, 64.0), 0.0).g;
        let curl = textureSampleLevel(noise, noise_sampler, wind / vec2<f32>(64.0, 32.0) + vec2<f32>(y / 32.0, y / 8.0 + band * 0.11), 0.0).b;
        let squall = smoothstep(0.44, 0.85, front * 0.68 + band * 0.32 + 0.11 * gust);
        let lift = (0.30 + gust * 1.42) * (0.20 + band + squall);
        let ground = 1.0 - smoothstep(0.05, lift, drift_height(p, height));
        let streak = smoothstep(0.40, 0.76, 0.54 * band + 0.46 * curl);
        depth += smoothstep(0.0, 0.16, height) * (squall * (0.007 + streak * 0.058) + ground * streak * 0.55);
    }
    return 1.0 - exp(-span * depth * (0.16 + 0.84 * gust) / 10.0);
}

fn drift(ray: vec3<f32>, reach: f32, snow: bool) -> f32 {
    if snow { return blowing_snow(ray, reach); }
    let travel = climate[C_SPRAY].xz;
    let span = min(reach, 14.0);
    var sum = 0.0;
    for (var i = 0; i < 6; i++) {
        let p = ray * (span * (f32(i) + 0.5) / 6.0);
        let height = p.y - rain_height[weather_column(p)];
        if height <= 0.0 { continue; }
        let q = vec2<f32>(frame.camera_block.xz & vec2<i32>(255)) + frame.camera_fraction.xz + p.xz - travel;
        let wide = textureSampleLevel(noise, noise_sampler, q / 32.0 + p.yy * 0.014, 0.0).r;
        let grains = textureSampleLevel(noise, noise_sampler, q / 8.0 + p.yy * vec2<f32>(0.05, 0.28), 0.0).g;
        let low = 1.0 - smoothstep(0.2, 1.25, height);
        let spray = 0.009 + low * 0.056;
        sum += smoothstep(0.38, 0.79, 0.63 * wide + 0.37 * grains) * spray;
    }
    return 1.0 - exp(-span * sum * (0.35 + 0.65 * climate[C_WEATHER].z) / 6.0);
}

fn precipitation(input: PostInput, scene: vec3<f32>) -> vec3<f32> {
    let open = near_weather();
    if open <= 0.0 || climate[C_SQUALL].z <= 0.0 { return scene; }
    var reach = 15.0;
    if input.depth > 0.0 { reach = min(reach, length(view_position(input.uv, input.depth))); }
    if reach <= 0.48 { return scene; }
    let snow = climate[C_WEATHER].x > 0.0;
    let ray = horizon_view_direction(input.uv);
    let pixel = 1.0 / (frame.resolution.y * frame.projection[1].y);
    var amount = precipitation_layer(ray, reach, pixel, DROPS, snow);
    if precipitation_quality > 1u {
        amount += precipitation_layer(ray, reach, pixel, HEAVY, snow);
        if has_spray(snow) { amount += precipitation_layer(ray, reach, pixel, SPRAY, snow); }
        if !snow { amount += splashes(ray, reach, pixel); }
    }
    let gust = select(climate[C_SQUALL].w, climate[C_WEATHER].y, snow);
    let strength = open * smoothstep(0.0, 0.24, climate[C_SQUALL].z);
    var color = scene;
    let flash = FLASH * climate[C_FLASH].w * flash_in_air(ray);
    if gust > 0.0 {
        let veil = drift(ray, reach, snow) * gust * strength;
        color = mix(color, exposed(climate[C_HORIZON].rgb * 1.32 + flash), veil);
    }
    if amount.x > 0.0 {
        let sky = climate[C_SKY_LIGHT].rgb * select(2.5, 2.9, snow) + climate[C_AMBIENT].rgb;
        let lamp = WARM * lamp_falloff(frame.eye_light.x, 0.0);
        let glint = amount.y / amount.x;
        var lit: vec3<f32>;
        if snow {
            lit = exposed(sky * (0.48 + 0.72 * glint) + lamp * glint + flash * 1.5);
        } else {
            // Rays through opposite sides of a curved drop sample opposite
            // parts of the scene. The rim catches the sky and local lights.
            let shift = amount.zw / amount.x * vec2<f32>(0.018, -0.018);
            let through = picture(input.uv + shift * vec2<f32>(frame.resolution.y / frame.resolution.x, 1.0));
            let reflected = exposed(sky + lamp + flash * 1.5);
            lit = through * 0.47 + reflected * (0.195 + glint * 0.76);
        }
        color = mix(color, lit, saturate(amount.x) * strength);
    }
    return color;
}
