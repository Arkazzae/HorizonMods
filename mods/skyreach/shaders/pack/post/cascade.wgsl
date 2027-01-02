// Reconstruct one free surface over the bed, including the vertical
// faces. Quadratic splines have a continuous first derivative at a block
// boundary. The outward gradient supplies the normal on both sides.
struct Stream {
    field: vec4<f32>,  // outward gradient, signed occupancy
    motion: vec4<f32>, // downstream XZ, speed, impact
    weight: f32,       // fraction of the kernel belonging to a cascade
}

fn stream_weights(u: f32) -> vec3<f32> {
    return vec3<f32>(0.5 * (1.0 - u) * (1.0 - u), 0.5 + u * (1.0 - u), 0.5 * u * u);
}

fn stream_derivative(u: f32) -> vec3<f32> {
    return vec3<f32>(u - 1.0, 1.0 - 2.0 * u, u);
}

fn stream_at(q: vec3<f32>) -> Stream {
    let origin = vec3<i32>(floor(q)) - 1;
    let f = fract(q);
    let wx = stream_weights(f.x);
    let wy = stream_weights(f.y);
    let wz = stream_weights(f.z);
    let dx = stream_derivative(f.x);
    let dy = stream_derivative(f.y);
    let dz = stream_derivative(f.z);
    var result = Stream();
    for (var z = 0; z < 3; z++) {
        for (var y = 0; y < 3; y++) {
            let yz = wy[y] * wz[z];
            let base = cascade_index(origin + vec3<i32>(0,y,z));
            for (var x = 0; x < 3; x++) {
                let s = unpack4x8snorm(surface_cells[base + u32(x)]);
                // Mirror the surface into the rock at the contact line.
                let mass = select(s.x, 0.42, s.x < 0.0);
                let w = wx[x] * yz;
                let gradient = vec3<f32>(dx[x] * yz, dy[y] * wx[x] * wz[z], dz[z] * wx[x] * wy[y]);
                result.field += vec4<f32>(-gradient, w) * mass;
                result.motion += vec4<f32>(s.yz, abs(s.w), max(0.0, -s.w)) * w;
                result.weight += select(0.0, w, s.w != 0.0);
            }
        }
    }
    result.field.w -= 0.42;
    return result;
}

fn stream_tangent(n: vec3<f32>, heading: vec2<f32>) -> vec3<f32> {
    // Project gravity onto the sheet. Carry the horizontal momentum
    // over the crest and into the pool, fading it on vertical walls.
    let gravity = vec3<f32>(n.x * n.y, -dot(n.xz, n.xz), n.z * n.y);
    let drift = vec3<f32>(heading.x, 0.0, heading.y) - n * dot(n.xz, heading);
    // On the inner side of a bend an opposing projection must not
    // lift the foam back up the slope.
    let limit = select(1.0, -gravity.y / max(0.0001, drift.y), drift.y > 0.0);
    let carry = min(smoothstep(0.06, 0.93, n.y), limit);
    let tangent = gravity + drift * carry;
    return tangent / max(0.18, length(tangent));
}

// Block light and skylight at the running water, sent along by water.wgsl. A face of water has one level all over, so take
// the mean around the pixel, or the steps of the mesh would show on the smooth stream. Asked for once, where it is needed.
var<private> stream_spot: vec3<f32>; // pixel, radius in pixels
var<private> stream_levels: vec2<f32> = vec2<f32>(-1.0);
var<private> stream_kind: f32; // -1 in Fern Gardens, 1 in a swamp

fn light_stream() {
    if stream_levels.x >= 0.0 { return; }
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 16; i++) {
        let share = (f32(i) + 0.5) / 16.0;
        let angle = 2.4 * f32(i);
        let face = translucent_surface_at(vec2<i32>(stream_spot.xy + vec2<f32>(cos(angle), sin(angle)) * sqrt(share) * stream_spot.z));
        if !face.present || face.smoothness <= 0.98 || face.data <= 0.48 { continue; }
        let sky = face.data + select(0.5, 0.0, face.data > 0.75);
        let mark = (face.smoothness - 0.984) * 1000.0;
        sum += vec4<f32>((fract(mark) - 0.005) / 0.98, (sky - 0.984) / 0.016, (floor(mark) - 7.0) / 7.5, 1.0) * (1.0 - 0.8 * share);
    }
    sum /= max(sum.w, 0.01);
    stream_kind = clamp(sum.z, -1.0, 1.0);
    // Without any water in view the light at the camera has to do.
    stream_levels = select(frame.eye_light_smooth.xy, saturate(sum.xy), sum.w > 0.0);
}

// The climate knows the sky and the sun above the ground, not how much of them gets into a cave.
fn sky_on_stream() -> vec3<f32> {
    light_stream();
    let sky = mix(climate[C_AMBIENT].rgb, climate[C_SKY_LIGHT].rgb, smoothstep(0.0, 0.6, stream_levels.y));
    return max(sky, WARM * lamp_falloff(stream_levels.x, 0.0));
}

fn sun_on_stream() -> vec3<f32> {
    light_stream();
    return climate[C_LIGHT].rgb * smoothstep(0.0, 0.6, stream_levels.y);
}

// What the water itself sends back, as in water.wgsl. A stream keeps the colour of the pool it leaves and of the one it joins.
fn stream_body(light: vec3<f32>) -> vec3<f32> {
    light_stream();
    let garden = saturate(-stream_kind);
    let own = mix(mix(climate[C_WATER].rgb, GARDEN_LAKE + 0.15 * GARDEN_GLOW, garden), PEAT, saturate(stream_kind));
    return (1.5 * own + vec3<f32>(0.010, 0.022, 0.016)) * light;
}

// Read the actual bed through the folds. Sampling already shaded water
// here would put the staircase and its old foam back on the new slope.
fn stream_bed(p: vec3<f32>, eye: vec3<f32>, offset: vec3<f32>, film: vec3<f32>, transmission: f32) -> vec3<f32> {
    let here = p - frame.camera_position;
    let clip = frame.projection * frame.view * vec4<f32>(here + offset, 1.0);
    let uv = (clip.xy / max(0.01, clip.w) + frame.jitter) * vec2<f32>(0.5, -0.5) + 0.5;
    if clip.w <= 0.0 || any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0)) { return film; }
    let pixel = vec2<i32>(uv * frame.resolution);
    let depth = textureLoad(opaque_depth, pixel, 0);
    let bed = view_position(uv - frame.jitter * vec2<f32>(0.5, -0.5), max(depth, 1e-6));
    let path = dot(here - bed, eye);
    if path <= 0.0 { return film; }
    let loss = mix(climate[C_WATER_LOSS].rgb, PEAT_LOSS, saturate(stream_kind));
    let through = textureLoad(opaque_color, pixel, 0).rgb * exp(-(1.8 * loss + 0.016) * path)
        + film * (1.0 - exp(-(0.45 * loss + 0.085) * path));
    // A curtain in front of a distant cliff is no window to it.
    let clear = smoothstep(0.0, 0.09, path) * (1.0 - smoothstep(3.0, 9.0, path));
    return mix(film, through, transmission * clear);
}

fn stream_colour(p: vec3<f32>, eye: vec3<f32>, s: Stream) -> vec3<f32> {
    let n = normalize(s.field.xyz + vec3<f32>(0.0, 0.001, 0.0));
    let heading = s.motion.xy / max(length(s.motion.xy), 0.12);
    let foot = smoothstep(0.015, 0.27, s.motion.w);
    let slope = saturate(1.0 - n.y);
    let speed = 5.1 * (s.motion.z / max(0.08, s.weight)) * (1.0 - 0.43 * foot);
    let flow = stream_tangent(n, heading);
    // Prefer the texture whose long threads follow this branch.
    let cross_a = abs(flow.x + 0.74 * flow.z);
    let cross_b = abs(flow.z - 0.81 * flow.x);
    let blend = clamp(0.43 + 0.33 * (cross_a - cross_b), 0.15, 0.85);
    // Two parcels a half-cycle apart. They inherit the local tangent
    // through a fork without rotating the texture around a distant origin.
    let tick = frame.time * 1.52;
    // Let the texture fall continuously. Only the difference between
    // that velocity and the local current needs periodic re-projection.
    let descent = vec3<f32>(0.0, -3.64, 0.0);
    let rolling = p - descent * frame.time;
    var folds = vec4<f32>(0.0);
    var strands = 0.0;
    for (var i = 0; i < 2; i++) {
        let age = fract(tick + 0.5 * f32(i)) - 0.5;
        let q = rolling - (flow * speed - descent) * (age / 1.52);
        let a = vec2<f32>(q.x + 0.74 * q.z, q.y - 0.31 * q.z);
        let b = vec2<f32>(q.z - 0.81 * q.x, q.y + 0.36 * q.x);
        let eddy = textureSampleLevel(noise, noise_sampler, q.xz * 0.35 + q.y * vec2<f32>(0.13, -0.11), 0.0).rg - 0.5;
        let ripple = textureSampleLevel(noise, noise_sampler, b * vec2<f32>(0.73, 0.36) + eddy * 0.15, 0.0).rg - 0.5;
        let warp = ripple * 0.054 + eddy * 0.089;
        let first = textureSampleLevel(sheet, noise_sampler, a * vec2<f32>(0.25, 0.056) + warp, 0.0);
        let second = textureSampleLevel(sheet, noise_sampler, b * vec2<f32>(0.31, 0.071) - warp.yx, 0.0);
        let w = 0.5 + 0.5 * cos(2.0 * PI * age);
        let curl = first.xy * 0.054 + ripple * 0.025;
        let fine = textureSampleLevel(sheet, noise_sampler, b * vec2<f32>(0.93, 0.27) + curl, 0.0) - 0.5;
        let cord = textureSampleLevel(noise, noise_sampler, a * vec2<f32>(0.52, 0.097) + curl, 0.0).rg - 0.5;
        strands += (0.43 * cord.x + 0.21 * cord.y + 0.36 * ripple.x) * w;
        folds += (mix(first, second, blend) - 0.5 + fine * 0.64) * w;
    }
    let side = cross(n, flow);
    let normal = normalize(n + side * (1.5 * folds.x) + flow * folds.y);
    let fresnel = 0.025 + 0.50 * pow(1.0 - saturate(dot(normal, eye)), 4.0);
    let sky = sky_on_stream();
    let sun = sun_on_stream();
    let light = sky + 0.45 * sun;
    let highlight = pow(saturate(dot(reflect(-eye, normal), climate[C_LIGHT_FROM].xyz)), 92.0);
    let film = stream_body(light);
    let transmission = 0.45 + 0.43 * smoothstep(0.16, 0.97, n.y);
    let water = stream_bed(p, eye, 0.11 * (n - normal) + flow * (0.05 * strands), film, transmission);
    let body = mix(water, sky * vec3<f32>(0.48, 0.61, 0.71), fresnel) + sun * highlight * 0.37;
    let air = smoothstep(0.06, 0.55, strands + 0.71 * folds.z + 0.28 * folds.a + 0.26 * foot);
    let foam = select(0.0, air * (0.14 + 0.37 * foot + 0.35 * slope), water_foam);
    return mix(body * (1.0 + folds.z * 0.45 + strands * 0.20), light * vec3<f32>(0.68, 0.76, 0.77), foam);
}

struct StreamHit {
    sample: Stream,
    offset: f32,
    peak: f32,
}

fn stream_trace(at: vec3<f32>, eye: vec3<f32>, start: Stream, depth: f32) -> StreamHit {
    var t = 0.0;
    var v = start;
    var closest = 0.0;
    var peak = start.field.w;
    for (var i = 0; i < 4; i++) {
        let slope = dot(v.field.xyz, eye);
        let step = clamp(v.field.w / max(0.11, slope), -0.22, 0.31);
        let next = clamp(t + step, -min(depth, 0.75), 0.84);
        if next == t { break; }
        t = next;
        v = stream_at(at + eye * t);
        if v.field.w > peak { closest = t; peak = v.field.w; }
        if abs(v.field.w) < 0.003 { break; }
    }
    if peak >= -0.003 { return StreamHit(v, t, peak); }

    // At grazing incidence the mesh may hit a corner that the spline
    // has rounded away. Air between crests is not the bed. Continue
    // to the first actual crossing, stopping at solid depth or the grid
    // boundary. Only misses pay for this search.
    var before = v.field.w;
    for (var i = 0; i < 44 && t > -depth; i++) {
        let next = max(t - max(0.5, -2.0 * before), -depth);
        let probe = stream_at(at + eye * next);
        let value = probe.field.w;
        if value >= 0.0 {
            if probe.weight <= 0.0 { break; }
            let root = mix(t, next, -before / (value - before));
            let skin = stream_at(at + eye * root);
            let slope = dot(skin.field.xyz, eye);
            closest = clamp(root + skin.field.w / max(0.05, slope), next, t);
            peak = value;
            break;
        }
        if probe.weight > 0.0 && value > peak { closest = next; peak = value; }
        before = value;
        t = next;
    }
    if peak <= -0.043 { return StreamHit(start, 0.0, peak); }
    return StreamHit(stream_at(at + eye * closest), closest, peak);
}

fn stream_surface(p: vec3<f32>, eye: vec3<f32>, distance: f32, pixel: vec2<i32>) -> vec4<f32> {
    // The camera is at least 24 cells from any grid edge. Reserve
    // two cells for the support of the spline even on grazing rays.
    let at = p - local_corner() + 8.0;
    let origin = vec3<i32>(floor(at));
    // Reject open water before tracing. Include the closest diagonals
    // so the test won't clip the contact between two turning channels.
    var mask = surface_cells[cascade_index(origin)];
    let corner = select(vec3<i32>(-1), vec3<i32>(1), fract(at) >= vec3<f32>(0.5));
    for (var i = 0; i < 3; i++) {
        var axis = vec3<i32>(0);
        axis[i] = 1;
        mask |= surface_cells[cascade_index(origin + axis)] | surface_cells[cascade_index(origin - axis)];
        mask |= surface_cells[cascade_index(origin + corner - axis * corner[i])];
    }
    mask |= surface_cells[cascade_index(origin + corner)];
    if (mask >> 24u) == 0u { return vec4<f32>(0.0); }
    let start = stream_at(at);
    // Let the pool's wake show through as the last tongue slows down.
    let current = smoothstep(0.28, 0.54, start.motion.z / max(0.001, start.weight));
    let coverage = current * smoothstep(0.046, 0.205, start.weight) * (1.0 - smoothstep(15.0, 20.0, distance));
    if coverage <= 0.0 { return vec4<f32>(0.0); }
    // Use the nearest opaque depth along this exact, jittered camera ray.
    let uv = (vec2<f32>(pixel) + 0.5) / frame.resolution - frame.jitter * vec2<f32>(0.5, -0.5);
    let opaque = textureLoad(opaque_depth, pixel, 0);
    let behind = length(view_position(uv, max(opaque, 1e-6))) - distance;
    let bed = textureLoad(opaque_color, pixel, 0).rgb;
    let hit = stream_trace(at, eye, start, clamp(behind, 0.0, 22.0 - distance));
    let shape = smoothstep(-0.043, 0.002, hit.peak);
    if shape <= 0.0 { return vec4<f32>(bed, coverage); }
    let color = stream_colour(p + eye * hit.offset, eye, hit.sample);
    return vec4<f32>(mix(bed, color, shape), coverage);
}
