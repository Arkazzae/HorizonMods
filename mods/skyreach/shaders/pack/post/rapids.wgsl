// A sloping sheet has a rolled outer edge, even over successive
// one-block drops. In a cross section perpendicular to the current
// intersect the viewing ray with the curl. A hit can project beyond
// the water mesh, but must be in front of the visible bed.
override water_foam: bool = true;

// Carry the colour of the neighbouring current around the bend.
// Reject a sample on the far bank or a rock pointing through the sheet.
fn chute_colour(p: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let clip = frame.projection * frame.view * vec4<f32>(p - frame.camera_position, 1.0);
    let at = (clip.xy / max(0.01, clip.w) + frame.jitter) * vec2<f32>(0.5, -0.5) + 0.5;
    if clip.w <= 0.0 || any(at < vec2<f32>(0.0)) || any(at >= vec2<f32>(1.0)) { return fallback; }
    let face = translucent_surface_at(vec2<i32>(at * frame.resolution));
    if !face.present || face.smoothness <= 0.98 || face.data <= 0.48 { return fallback; }
    let depth = abs(distance_at(at) - clip.w);
    let seen = textureSampleLevel(scene_color, linear_sampler, at, 0.0).rgb;
    return mix(seen, fallback, smoothstep(0.52, 1.25, depth));
}

fn cascade_edge(p: vec3<f32>, eye: vec3<f32>, cell: vec3<f32>, bed: u32, step: Rapid, water: bool, starts: bool) -> vec4<f32> {
    let feed = (bed >> 12u) & 15u;
    let edges = (bed >> 8u) & select(3u, 12u, feed < 4u);
    if edges == 0u { return vec4<f32>(0.0); }
    let down = step.direction;
    let across = abs(down.yx);
    let at = p.xz - cell.xz - 0.5;
    let positive = (edges & 5u) != 0u;
    let flipped = (edges & 10u) != 0u && (!positive || dot(at, across) < 0.0);
    let side = select(across, -across, flipped);
    let x = dot(at, side) - 0.5;
    let y = (p.y - cell.y + dot(at, down) - 0.59) * 0.707107;
    if x < -0.82 || x > 1.65 || abs(y + 0.62) > 1.23 { return vec4<f32>(0.0); }
    let section = vec2<f32>(x + 0.29, y + 0.35);
    let ray = vec2<f32>(dot(eye.xz, side), (eye.y + dot(eye.xz, down)) * 0.707107);
    let rate = dot(ray, ray);
    if rate < 0.018 { return vec4<f32>(0.0); }
    let mid = -dot(ray, section) / rate;
    let closest = section + ray * mid;
    let travel = (dot(p.xz, down) - p.y) * 0.707107 - 2.45 * frame.time;
    let drift = (dot(eye.xz, down) - eye.y) * 0.707107;
    let a = travel + drift * mid;
    let bank = dot(cell.xz, across);
    let roll = sin(a * 1.48 + 0.66 * sin(a * 2.1 + bank) + 1.9 * bank);
    // Grow the cross section from inside the lip. Fading a full-width
    // roll alone can leave a detached bright tip above the inlet.
    let start = dot(at, down) - (p.y - cell.y) + 0.62;
    let advance = dot(eye.xz, down) - eye.y;
    let radius = 0.343 + 0.011 * roll + 0.005 * sin(a * 4.12 + bank);
    let width = select(radius, mix(0.285, radius, smoothstep(-0.25, 0.74, start + mid * advance)), starts);
    // Continue the upper arc tangentially down to the actual stone.
    // Clamping the height at the ray origin folds every texture back
    // on itself where the ray switches from tread to riser.
    var h = width * width - dot(closest, closest);
    var t = mid + sqrt(max(0.0, h) / rate);
    if ray.x > 0.01 {
        let side_t = (width - section.x) / ray.x;
        if section.y + ray.y * side_t < 0.0 {
            t = side_t;
            h = width * width;
        }
    }
    if h < -0.015 || t < -0.48 || t > 3.0 { return vec4<f32>(0.0); }
    let hit = section + ray * t;
    let flow = travel + drift * t;
    // At a shallow viewing angle the same ray can reach the curl
    // from the penultimate riser, the last tread or the pool. Anchor
    // the end to the same downstream lip from all three cells.
    var outlet = cell;
    var ends = !step.through;
    if step.through {
        outlet += vec3<f32>(down.x, -1.0, down.y);
        let next = surface_data(outlet);
        if (next & 0xc00ff000u) == (bed & 0xc00ff000u) {
            ends = !rapid_at(outlet, next).through;
        }
    }
    let local = p + eye * t - outlet;
    let toe = dot(local.xz - 0.5, down) + select(0.5, -0.5, step.upper);
    let lift = local.y - select(1.0, 0.0, step.upper);
    let reach = 0.60 * toe - 0.40 * lift;
    let finish = select(1.0, 1.0 - smoothstep(-0.62, 0.38, reach), ends);
    let facing = smoothstep(-0.085, 0.25, hit.x);
    let shape = smoothstep(-0.009, 0.037, h) * smoothstep(-1.25, -0.80, hit.y);
    // Both halves of a tread can be well behind the same curved
    // surface. Only the foreground rock should stop the water.
    let contact = smoothstep(select(-0.46, -0.015, !water), 0.09, t) * (1.0 - smoothstep(2.40, 3.0, t));
    // Ease the roll out of the flat source, but never restart it at
    // an intermediate tread. Measure along the ray hit, not the bed.
    let onset = select(1.0, smoothstep(-0.14, 0.72, start + t * advance), starts);
    let weight = facing * shape * contact * finish * onset;
    if weight <= 0.0 { return vec4<f32>(0.0); }

    let uv = vec2<f32>(bank + hit.x - hit.y, flow);
    let large = textureSampleLevel(noise, noise_sampler, uv * vec2<f32>(0.42, 0.17), 0.0).rg - 0.5;
    let folds = textureSampleLevel(sheet, noise_sampler, uv * vec2<f32>(0.28, 0.067) + 0.035 * large, 0.0) - 0.5;
    let sky = sky_on_stream() + sun_on_stream() * 0.46;
    let film = vec3<f32>(0.079, 0.114, 0.134) * sky;
    // The refraction footprint moves inwards as the surface turns.
    let inset = 0.098 + 0.35 * hit.x + 0.071 * large.x;
    let inward = vec3<f32>(side.x, 0.0, side.y) * inset;
    let offset = vec3<f32>(down.x, -1.0, down.y) * (0.25 * folds.y + 0.09 * large.y);
    let source = p + eye * t - inward + offset;
    let light = chute_colour(source, film);
    let normal = normalize(vec2<f32>(hit.x, max(hit.y, 0.0)) + 0.23 * folds.xy + 0.065 * large + 1e-5);
    let sheen = pow(1.0 - saturate(dot(normal, ray)), 4.0);
    let breaking = select(0.0, smoothstep(-0.70, 0.04, reach), ends);
    let air = select(0.0, breaking * (0.18 + 0.34 * large.y), water_foam);
    let reflected = film * (0.92 + 0.81 * folds.z) + sky * vec3<f32>(0.092, 0.138, 0.155) * sheen * (0.55 + 0.86 * large.x);
    let color = mix(mix(light, reflected, 0.27 + 0.36 * sheen), sky * vec3<f32>(0.57, 0.74, 0.81), air);
    return vec4<f32>(color, weight * 0.94);
}

// The impact layer on rock is thinner than a plunge pool. Intersect
// the eye ray with a spreading lens, compressed in the vertical axis.
// The same lens covers the wet wall and the exposed shelf beyond it.
fn shelf_splash(p: vec3<f32>, eye: vec3<f32>, cell: vec3<f32>, outlets: u32) -> vec4<f32> {
    let at = p.xz - cell.xz - 0.5;
    var outward = vec2<f32>(0.0);
    var best = -2.0;
    for (var k = 0u; k < 4u; k++) {
        if (outlets & (1u << k)) == 0u { continue; }
        let axis = select(vec2<f32>(1.0,0.0), vec2<f32>(0.0,1.0), k >= 2u);
        let dir = select(axis, -axis, (k & 1u) != 0u);
        if dot(at, dir) > best { outward = dir; best = dot(at, dir); }
    }
    let lip = cell.xz + 0.5 + 0.51 * outward;
    // A low fan on top of the rock curls down its exposed face.
    let scale = vec3<f32>(1.0, 1.27, 1.0);
    let offset = (p - vec3<f32>(lip.x, cell.y + 0.04, lip.y)) * scale;
    let ray = eye * scale;
    let along = clamp(-dot(offset, ray) / dot(ray, ray), 0.0, 0.71);
    let local = offset + ray * along;
    let across = dot(local.xz, outward.yx);
    let reach = dot(local.xz, outward);
    let d = length(vec3<f32>(max(abs(across) - 0.23, 0.0), reach, local.y));
    if d >= 1.1 { return vec4<f32>(0.0); }
    let uv = vec2<f32>(across + 0.62 * (reach + local.y), reach - local.y);
    let curl = textureSampleLevel(noise, noise_sampler, uv * 0.43 + lip - vec2<f32>(0.0, frame.time * 0.52), 0.0).rg - 0.5;
    let beads = textureSampleLevel(noise, noise_sampler, uv * 1.46 + curl * 0.24 - vec2<f32>(0.08, 0.84) * frame.time, 0.0).rg - 0.5;
    let foam = dot(curl, vec2<f32>(0.74, 0.41)) + dot(beads, vec2<f32>(0.48, 0.31));
    let coverage = 1.0 - smoothstep(0.28, 0.86, d - 0.32 * foam);
    let sunlight = sky_on_stream() + sun_on_stream() * 0.34;
    let film = vec3<f32>(0.079, 0.119, 0.138);
    let air = select(0.0, smoothstep(-0.26, 0.41, foam), water_foam);
    return vec4<f32>(mix(film, vec3<f32>(0.74, 0.86, 0.91), air) * sunlight, coverage * 0.89);
}

// A hydraulic jump wraps around the free corners of the final riser.
// Measure from a line segment across the run so successive lanes merge.
// Return the displacement to its nearest point, in world coordinates.
fn jump_offset(p: vec3<f32>, cell: vec3<f32>, step: Rapid) -> vec3<f32> {
    let down = step.direction;
    let lane = vec3<f32>(down.x, -1.0, down.y);
    let upper = select(cell - lane, cell, step.upper);
    let point = upper + vec3<f32>(0.5, 0.0, 0.5) + vec3<f32>(down.x, 0.0, down.y) * 0.58;
    let sideways = abs(vec3<f32>(down.y, 0.0, down.x));
    let q = p - point;
    return q - sideways * clamp(dot(q, sideways), -0.5, 0.5);
}

fn broken_crest(p: vec3<f32>, eye: vec3<f32>, offset: vec3<f32>, down: vec2<f32>, color: vec3<f32>) -> vec3<f32> {
    let distance = length(offset);
    if distance > 1.85 { return color; }
    // Measure both the foam AND its envelope on the ramp. Measuring one
    // on the mesh cuts the pattern in half at the last vertical face.
    let cosine = dot(eye.xz, down) + eye.y;
    let t = (0.04 - dot(offset.xz, down) - offset.y) / max(cosine, 0.20);
    let advance = eye * (clamp(t, -1.50, 1.50) * smoothstep(0.06, 0.32, cosine));
    // Let the projection turn into a flat wake over the receiving pool.
    let projected = offset + advance;
    let along = (dot(projected.xz, down) - projected.y) * 0.707107;
    let flat = smoothstep(0.18, 1.05, along);
    let across = vec2<f32>(down.y, -down.x);
    let lane = dot(p.xz + advance.xz * (1.0 - flat), across);
    let s = mix(along, dot(offset.xz, down), flat);
    // The current slows after landing. Both sizes of bubble follow
    // this travel time, so neither crawls back up the flow.
    let tail = smoothstep(-0.45, 0.88, s);
    let travel = s * (1.0 + 0.82 * max(0.0, s));
    let q = vec2<f32>(lane, travel - 1.58 * frame.time);
    // Follow the roller from a folded surface into a flat wake.
    // The compressed side traps air, then small eddies stretch it out.
    let swell = textureSampleLevel(sheet, noise_sampler, q * vec2<f32>(0.14, 0.11), 0.0) - 0.5;
    let at = q + vec2<f32>(swell.y, -swell.x) * (0.24 + 0.33 * tail);
    let curl = textureSampleLevel(noise, noise_sampler, at * vec2<f32>(0.63, 0.47), 0.0).rg - 0.5;
    let detail = textureSampleLevel(noise, noise_sampler, at * vec2<f32>(2.12, 1.46) + curl * 0.24, 0.0).rgb - 0.5;
    let froth = dot(curl, vec2<f32>(0.56, 0.33)) + 0.65 * swell.a + 0.32 * detail.x;
    let transverse = dot(offset.xz, across);
    let d = length(vec2<f32>((s - 0.17) * mix(1.03, 0.80, tail), transverse * 1.12));
    let weight = (1.0 - smoothstep(0.39, 1.04, d - 0.28 * froth)) * (1.0 - smoothstep(1.03, 1.70, distance));
    let sky = sky_on_stream() + sun_on_stream() * 0.47;
    let pockets = smoothstep(0.06, 0.52, froth + 0.27 * detail.g);
    let lace = smoothstep(0.14, 0.48, detail.b + 0.53 * froth);
    let air = select(0.0, 0.045 + 0.46 * pockets + 0.32 * lace, water_foam);
    let film = vec3<f32>(0.065, 0.105, 0.119) * (1.05 + 0.85 * swell.y + 0.52 * curl.x);
    let bubbles = vec3<f32>(0.65, 0.80, 0.84) * (0.92 + 0.34 * detail.g + 0.62 * swell.z);
    // Tilt the surface from the slope to the pool. The roller covers
    // the geometry joint even between foam pockets.
    let tangent = 1.0 - smoothstep(-0.49, 0.58, s + 0.49 * swell.z);
    let slope = down * (tangent + 2.26 * swell.y) + across * (1.71 * swell.x + 0.38 * detail.r);
    let normal = normalize(vec3<f32>(slope.x, 1.0, slope.y));
    let reflected = pow(1.0 - saturate(dot(eye, normal)), 4.0);
    let glint = smoothstep(0.10, 0.52, swell.a + detail.g * 0.31);
    let light = 0.074 * glint + 0.31 * reflected;
    let surface = mix(film + vec3<f32>(0.74, 0.92, 1.0) * light, bubbles, air);
    return mix(color, surface * sky, weight * (0.79 + 0.21 * air));
}

// Carry one glossy rolling surface around the top of a tall fall.
// The tangent runs across the entire lip, including the corner lanes.
fn rolling_lip(p: vec3<f32>, eye: vec3<f32>, cell: vec3<f32>, bed: u32, color: vec3<f32>) -> vec3<f32> {
    let open = (bed >> 12u) & 15u;
    if open == 0u || countOneBits(open) > 2u || (bed & 15u) > 8u { return color; }
    let at = p.xz - cell.xz - 0.5;
    let x = f32(open & 1u) - f32((open >> 1u) & 1u);
    let z = f32((open >> 2u) & 1u) - f32((open >> 3u) & 1u);
    // A corner belongs to the same front as its upstream ledge.
    // Choosing the nearest face would split the colour diagonally.
    var out = vec2<f32>(x, z);
    if x != 0.0 && z != 0.0 {
        let below_x = surface_data(cell - vec3<f32>(x, 1.0, 0.0));
        let below_z = surface_data(cell - vec3<f32>(0.0, 1.0, z));
        if covered_water(below_x) == covered_water(below_z) { return color; }
        out = select(vec2<f32>(x, 0.0), vec2<f32>(0.0, z), covered_water(below_x));
    }
    let before = dot(at, out) - 0.5;
    let height = p.y - cell.y - f32(bed & 15u) / 9.0;
    return lip_surface(p, eye, out, before, height, color);
}

fn crest_offset(before: f32, height: f32, along: f32, vertical: f32) -> f32 {
    let rise = vertical + along;
    // A parabola tangent to the inlet at -0.25 and to the
    // descending plane at 0.91. Intersect the camera ray with the
    // upper branch, retaining the tangent at grazing incidence.
    let x = before + 0.25;
    let y = height + 0.03;
    let b = along * x + 1.16 * vertical;
    let c = x * x + 2.32 * y;
    let root = sqrt(max(0.0, b * b - along * along * c));
    var t = select((root - b) / max(0.001, along * along), -c / max(0.001, b + root), b > 0.0);
    let hit = x + t * along;
    if hit > 1.16 { t = (0.30 - before - height) / max(0.12, rise); }
    if hit < 0.0 { t = -y / max(0.12, vertical); }
    return clamp(t, -1.35, 1.35) * smoothstep(0.035, 0.22, rise);
}

fn ramp_lip(p: vec3<f32>, eye: vec3<f32>, cell: vec3<f32>, out: vec2<f32>, edges: u32, color: vec3<f32>) -> vec3<f32> {
    let before = dot(p.xz - cell.xz - 0.5, out) + 0.5;
    let height = p.y - cell.y - 0.82;
    // Use the same stream coordinates on the flat source, the
    // diagonal corner triangle and the first vertical riser.
    let along = dot(eye.xz, out);
    let offset = crest_offset(before, height, along, eye.y);
    let surface = p + eye * offset;
    let s = before + offset * along;
    let u = dot(surface.xz, out.yx);
    let at = dot(surface.xz - cell.xz - 0.5, out.yx);
    let positive = (edges & 5u) != 0u && ((edges & 10u) == 0u || at >= 0.0);
    let sign_out = select(-1.0, 1.0, positive);
    let margin = at * sign_out;
    let bank = select(0.0, smoothstep(0.11, 0.55, margin), edges != 0u);
    // Continue the highlights across the short exposed side as the
    // surface turns. Measure height at the inlet even on the first
    // riser so the side and the projected outline shade the same ray.
    let intercept = height - before * eye.y / max(0.18, along);
    let crossing = smoothstep(0.15, 0.45, along) * smoothstep(0.02, 0.23, -eye.y);
    let depth = -mix(height, intercept, crossing);
    let roll = bank * smoothstep(0.085, 0.70, depth) * (1.0 - smoothstep(0.13, 0.84, before));
    let uv = vec2<f32>(mix(u, dot(p.xz, out.yx) - height * 0.45, roll),
                       mix(s * 2.0, before - height, roll) - frame.time * 3.46);
    let wave = textureSampleLevel(sheet, noise_sampler, uv * vec2<f32>(0.21, 0.061), 0.0) - 0.5;
    let grain = textureSampleLevel(noise, noise_sampler, uv * vec2<f32>(0.56, 0.20) + wave.xy * 0.17, 0.0).rg - 0.5;
    let tangent = saturate((s + 0.25) / 1.16 + 0.10 * grain.y);
    let slope = out * (tangent + 1.65 * wave.y + 0.20 * grain.y) + out.yx * (1.88 * wave.x + 0.25 * grain.x);
    let side = vec3<f32>(out.y, 0.0, out.x) * sign_out;
    let n = normalize(vec3<f32>(slope.x, 1.0, slope.y) + side * (0.32 * bank + 1.55 * roll));
    let sheen = pow(1.0 - saturate(dot(eye, n)), 3.0);
    let sky = sky_on_stream() + sun_on_stream() * 0.47;
    let body = sky * vec3<f32>(0.088, 0.132, 0.165) * (1.0 + 1.21 * wave.z + 0.35 * grain.y);
    let travel = 0.48 + s + 0.15 * grain.y + roll * 0.37;
    let drop = 0.30 - travel - (height + offset * eye.y);
    let source = surface - side * (0.33 * bank) + vec3<f32>(out.x * (travel - s), drop, out.y * (travel - s));
    let refracted = chute_colour(source, body);
    let sun = pow(saturate(dot(reflect(-eye, n), climate[C_LIGHT_FROM].xyz)), 241.0);
    let light = mix(refracted, body, 0.36 + 0.28 * roll) + sky * vec3<f32>(0.19, 0.26, 0.32) * sheen * (1.0 - 0.55 * bank)
        + sun_on_stream() * sun * (0.068 + 0.12 * sheen) * (1.0 - 0.88 * roll);
    let distance = mix(before - height, s * 1.5, 0.32);
    let bend = smoothstep(-0.88, -0.17, distance) * (1.0 - smoothstep(0.66, 1.19, distance));
    let bridge = crossing * smoothstep(-0.70, -0.45, intercept) * (1.0 - smoothstep(0.02, 0.28, intercept));
    let weight = max(bend, bridge * (1.0 - smoothstep(0.0, 0.95, abs(before))));
    return mix(color, light, max(weight, roll));
}

fn lip_surface(p: vec3<f32>, eye: vec3<f32>, out: vec2<f32>, before: f32, height: f32, color: vec3<f32>) -> vec3<f32> {
    let d = length(vec2<f32>(before, height));
    if d >= 0.90 { return color; }
    let over = before - height;
    let uv = vec2<f32>(dot(p.xz, out.yx), over - 2.85 * frame.time);
    let ripple = textureSampleLevel(noise, noise_sampler, uv * vec2<f32>(0.38, 0.18), 0.0).rg - 0.5;
    let grain = textureSampleLevel(noise, noise_sampler, uv * vec2<f32>(1.23, 0.45) + ripple * 0.18, 0.0).rb - 0.5;
    let crest = textureSampleLevel(sheet, noise_sampler, uv * vec2<f32>(0.18, 0.054) + 0.036 * ripple, 0.0) - 0.5;
    let ridge = 0.32 * ripple + 0.18 * grain + crest.xy * 1.29;
    let angle = 1.57 * smoothstep(-0.80, 0.82, over + ridge.y * 0.72);
    let axis = out * sin(angle) + out.yx * ridge.x;
    let n = normalize(vec3<f32>(axis.x, cos(angle), axis.y));
    let sheen = pow(1.0 - saturate(dot(eye, n)), 3.0);
    let sky = sky_on_stream() + sun_on_stream() * 0.47;
    let body = vec3<f32>(0.062, 0.097, 0.118) * (1.25 + 0.77 * ridge.y + 0.36 * sin(angle));
    let reflection = reflect(-eye, n);
    let sun = pow(saturate(dot(reflection, climate[C_LIGHT_FROM].xyz)), 125.0);
    let surface = sky * (body + vec3<f32>(0.47, 0.59, 0.65) * sheen)
        + sun_on_stream() * sun * (0.52 + 0.81 * sheen);
    let share = 1.0 - smoothstep(0.13, 0.83, d + 0.11 * ridge.y);
    return mix(color, surface, 0.61 * share);
}

// A sloping mesh corner exposes the sky behind the inlet when
// viewed from below. Test the actual grid planes crossed by the ray
// so the outline stays attached when the background changes.
fn inlet_outline(eye: vec3<f32>, distance: f32, color: vec3<f32>) -> vec4<f32> {
    if eye.y >= -0.002 || eye.y < -0.61 { return vec4<f32>(0.0); }
    let camera = frame.camera_position;
    let rate = abs(eye.xz);
    let stride = 1.0 / max(rate, vec2<f32>(0.001));
    var next = fract(camera.xz * sign(eye.xz)) * stride;
    // At most ceil(12 * sqrt(2)) + 1 grid planes within 12 blocks.
    let limit = min(distance, 12.0);
    for (var i = 0u; i < 18u; i++) {
        let t = min(next.x, next.y);
        if t >= limit { break; }
        let axis = select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), next.y < next.x);
        next += axis * stride;
        let p = camera - eye * t;
        let level = fract(p.y);
        if level <= 0.17 || level > 0.77 || dot(rate, axis) + eye.y < 0.09 { continue; }
        let d = axis * sign(eye.xz);
        let cell = floor(p + vec3<f32>(d.x, 0.0, d.y) * 0.015);
        let bed = surface_data(cell);
        if (bed & 0xc00f0000u) != 0x40010000u || countOneBits(bed & 0xf000u) != 1u { continue; }
        let sides = (bed >> 8u) & select(3u, 12u, d.x != 0.0);
        if sides == 0u { continue; }
        let step = rapid_at(cell, bed);
        if !step.upper || any(step.direction != d) { continue; }
        let prior = surface_data(cell - vec3<f32>(d.x, -1.0, d.y));
        if (prior & 0xc00ff000u) == (bed & 0xc00ff000u) { continue; }
        let lane = dot(p.xz - cell.xz - 0.5, d.yx);
        let x = select(-lane, lane, (sides & 5u) != 0u && ((sides & 10u) == 0u || lane >= 0.0));
        let slope = -eye.y / dot(rate, axis);
        let height = 0.71 - 0.075 * smoothstep(-0.20, 0.60, x) - 0.095 * smoothstep(0.27, 0.64, slope);
        let coverage = smoothstep(0.17, 0.41, level) * (1.0 - smoothstep(-0.033, 0.021, level - height))
            * smoothstep(-0.50, -0.15, x) * (1.0 - smoothstep(0.42, 0.5, x))
            * smoothstep(0.0, 0.29, distance - t) * (1.0 - smoothstep(9.0, 12.0, t));
        if coverage > 0.0 {
            return vec4<f32>(ramp_lip(p, eye, cell, d, sides, color), coverage);
        }
    }
    return vec4<f32>(0.0);
}

fn rapid_surface(input: PostInput, color: vec3<f32>) -> vec3<f32> {
    if !experimental_water || water_quality < 2u || frame.eye_in != 0u { return color; }
    let point = view_position(input.uv - frame.jitter * vec2<f32>(0.5, -0.5), max(input.depth, 0.000001));
    let distance = length(point);
    let p = frame.camera_position + point;
    let eye = -point / max(0.001, distance);
    let face = translucent_surface_at(vec2<i32>(input.pixel));
    let water = face.present && face.smoothness > 0.98 && face.data > 0.48;
    if face.present && !water { return color; }
    stream_spot = vec3<f32>(input.pixel, 0.65 * frame.projection[1][1] * frame.resolution.y / max(distance, 0.5));
    var stream = vec4<f32>(0.0);
    if water && distance < 20.0 {
        stream = stream_surface(p, eye, distance, vec2<i32>(input.pixel));
        if stream.a >= 1.0 { return stream.rgb; }
    }
    // A riser may be closer than the projected inlet by a full
    // tread. Foreground stone always stops the search at its depth.
    let limit = distance + select(0.0, 1.24, water);
    let inlet = inlet_outline(eye, limit, color);
    if distance > 23.0 { return mix(color, inlet.rgb, inlet.w); }
    let first = floor(p + select(eye * 0.025, -face.normal * 0.012, water));
    let up = vec3<f32>(0.0, 1.0, 0.0);
    var wet = color;
    var edge = vec4<f32>(0.0);
    var damp = 0.0;
    var jump = vec3<f32>(4.0);
    var down = vec2<f32>(0.0);
    // Include diagonal pool cells. Without them the wake ends at the
    // corner of the last lane, especially when viewed near water level.
    let pool = water && face.normal.y > 0.35;
    for (var i = 0u; i < select(5u, 9u, pool); i++) {
        let axis = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), i > 2u);
        var cell = first + select(axis, -axis, (i & 1u) == 0u) * min(1.0, f32(i));
        let diagonal = i >= 5u;
        if diagonal {
            cell = first + vec3<f32>(select(-1.0, 1.0, i < 7u), 0.0, select(-1.0, 1.0, (i & 1u) != 0u));
        }
        var bed = surface_data(cell);
        if diagonal && (bed & 0xc00f0000u) != 0x40010000u { continue; }
        // The visible bed can be more than one cell behind the rim.
        // Follow the ray across an empty cell, never across a bank.
        let next_lane = cell - first;
        let extended = !water && bed == 0u && dot(eye, next_lane) > 0.24;
        if extended {
            cell += next_lane;
            bed = surface_data(cell);
            if covered_water(bed) {
                cell += up;
                bed = surface_data(cell);
            }
            // Only a cascade can extend over this gap. Wall streaks
            // and shelf spray still require an adjacent wet cell.
            if (bed >> 30u) != 1u { continue; }
        }
        // A ray hitting the flat inlet beside the first step can still
        // cross the rolled side downstream. Extend only that same run.
        let inlet = !water && i > 0u && (bed & 0xc00f0000u) == 0x40000000u;
        let forward = axis.zyx * sign(dot(eye, axis.zyx));
        if inlet {
            cell += forward;
            bed = surface_data(cell);
            if (bed & 0xc00f0000u) != 0x40010000u { continue; }
        }
        if covered_water(bed) {
            if (bed & 15u) != 0u {
                let splash = shelf_splash(p, eye, cell, bed & 15u);
                if splash.w > edge.w { edge = splash; }
            }
            cell += up;
            bed = surface_data(cell);
            if !water && i > 0u && covered_water(bed) {
                // Drops run down a stone face alongside the curtain.
                let reach = dot(abs(p.xz - cell.xz - 0.5), axis.xz) - 0.5;
                damp = max(damp, 1.0 - smoothstep(0.0, 0.81, reach));
                for (var j = -1; j <= 1; j += 2) {
                    let across = cell + axis.zyx * f32(j);
                    let shelf = surface_data(across);
                    if covered_water(shelf) && (shelf & 15u) != 0u {
                        let splash = shelf_splash(p, eye, across, shelf & 15u);
                        if splash.w > edge.w { edge = splash; }
                    }
                }
            }
        } else if water && i > 0u && (bed & 0xc0080000u) == 0x80000u && abs(face.normal.y) < 0.3 {
            cell += up;
            bed = surface_data(cell);
        }
        if covered_water(bed) && (bed & 15u) != 0u {
            let splash = shelf_splash(p, eye, cell, bed & 15u);
            if splash.w > edge.w { edge = splash; }
        }
        if i == 0u && water && (bed & 0xc00f0000u) == 0x40000000u {
            wet = rolling_lip(p, eye, cell, bed, color);
        }
        if (bed & 0xc00f0000u) != 0x40010000u { continue; }
        if countOneBits((bed >> 12u) & 15u) != 1u { continue; }
        let step = rapid_at(cell, bed);
        if step.sideways || (diagonal && step.upper) { continue; }
        if inlet && any(step.direction != forward.xz) { continue; }
        if !step.through {
            let at = jump_offset(p, cell, step);
            if dot(at, at) < dot(jump, jump) {
                jump = at;
                down = step.direction;
            }
        }
        if diagonal { continue; }
        let dir = step.direction;
        let prior = surface_data(cell - vec3<f32>(dir.x, -1.0, dir.y));
        let starts = step.upper && (prior & 0xc00ff000u) != (bed & 0xc00ff000u);
        if starts && water && (i == 0u || all((cell - first).xz == dir)) {
            // The crest straddles the last flat block and the first
            // sloping one. Use the same tangent across their joint.
            let sides = (bed >> 8u) & select(3u, 12u, dir.x != 0.0);
            wet = ramp_lip(p, eye, cell, dir, sides, color);
        }
        let next = cascade_edge(p, eye, cell, bed, step, water, starts);
        if next.w > edge.w { edge = next; }
    }
    if damp > 0.0 {
        let q = vec2<f32>(p.x + p.z, p.y + frame.time * 2.45);
        let drops = textureSampleLevel(noise, noise_sampler, q * vec2<f32>(0.93, 0.21), 0.0).rg;
        let streak = smoothstep(0.47, 0.89, dot(drops, vec2<f32>(0.73, 0.27)) + 0.21 * damp);
        let glint = sky_on_stream() * vec3<f32>(0.22, 0.34, 0.41) * streak * streak;
        wet = mix(color, color * vec3<f32>(0.61, 0.69, 0.73) + glint, damp);
    }
    let base = mix(wet, edge.rgb, edge.w);
    let wave = mix(base, broken_crest(p, eye, jump, down, base), select(edge.w, 1.0, water));
    let run = mix(color, wave, 1.0 - smoothstep(17.0, 23.0, distance));
    return mix(mix(run, inlet.rgb, inlet.w), stream.rgb, stream.a);
}
