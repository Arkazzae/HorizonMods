// Mist with a shape: a few steps along the view ray through moving noise, at half the size of the picture.
// Result: light the mist adds (rgb) and how much of the picture it leaves (a).

const REACH: f32 = 90.0;
// Blocks around a lamp in which the air shows its light.
const HALO: f32 = 7.0;
// Dust in the air of a room: enough to show a beam, too little to hide the window it comes from.
const ROOM_DUST: f32 = 0.030;

override lamp_halos: f32 = 1.0;
override water_foam: bool = true;

fn drifting(p: vec3<f32>, wind: vec2<f32>) -> f32 {
    let wide = textureSampleLevel(noise, noise_sampler, (p.xz - wind) / 72.0, 0.0).r;
    let fine = textureSampleLevel(noise, noise_sampler, (p.xz + p.yy * 0.7 - wind * 1.7) / 27.0, 0.0).g;
    return 0.35 + 0.85 * wide + 0.45 * fine;
}

// Under water waves gather the sun into beams that wander with them. `p` is a point in the sea, `down` the way the light
// goes there. The result is the light left after its way through the water, which loses its red first.
// The beams are narrower than a step of the march. Single samples show slices of them, like smoke that changes with every
// move of the camera, so this takes the mean of three along `stride`, the whole step. `away` blurs the finest ones.
fn sea_beams(p: vec3<f32>, down: vec3<f32>, stride: vec3<f32>, away: f32) -> vec3<f32> {
    let depth = SEA_LEVEL - p.y;
    if depth <= 0.0 { return vec3<f32>(0.0); }
    let fall = down.xz / max(-down.y, 0.3);
    let slant = depth / max(-down.y, 0.3);
    let top = p.xz - fall * depth;
    let across = (stride.xz + fall * stride.y) / 3.0;
    let sharp = 0.55 / (1.0 + 0.01 * away * away);
    let t = frame.time;
    var beam = 0.0;
    for (var i = -1.0; i < 2.0; i += 1.0) {
        let at = top + across * i;
        let wide = textureSampleLevel(noise, noise_sampler, at / 31.0 + vec2<f32>(0.011, 0.005) * t, 0.0).r;
        let fine = textureSampleLevel(noise, noise_sampler, at / 11.0 - vec2<f32>(0.012, -0.017) * t, 0.0).g;
        let ray = smoothstep(0.45, 0.95, wide * 0.55 + 0.275 + (fine - 0.5) * sharp);
        beam += ray * ray;
    }
    // Deep down the beams run into each other.
    return exp(-climate[C_WATER_LOSS].rgb * slant * 0.8) * mix(beam * 0.53 + 0.30, 0.5, smoothstep(8.0, 45.0, depth));
}

// The light that lamps throw at the air between the eye and what it sees. A ray passes a lamp at the distance `d`, and the
// light along it falls with the square of the distance to the lamp, so its sum is an arc tangent: no steps and no noise.
// What the light would still be `HALO` blocks away is taken off, so that it ends there without an edge.
fn lamp_air(direction: vec3<f32>, far: f32, wind: vec2<f32>, dice: f32) -> vec3<f32> {
    let strength = 0.034 * climate[C_MATTER].z * lamp_halos;
    var sum = vec3<f32>(0.0);
    if strength <= 0.0 { return sum; }
    for (var i = 0u; i < LAMPS; i += 1u) {
        let lamp = climate[C_LAMPS + i * 2u];
        if lamp.w <= 0.0 { break; }
        let way = lamp.xyz - frame.camera_position;
        let closest = dot(way, direction);
        let aside = max(dot(way, way) - closest * closest, 0.0);
        if aside >= HALO * HALO { continue; }
        let half = sqrt(HALO * HALO - aside);
        let begin = max(-closest, -half);
        let end = min(far - closest, half);
        if end <= begin { continue; }
        let d = sqrt(aside + 0.55);
        let light = (atan(end / d) - atan(begin / d)) / d - (end - begin) / (HALO * HALO);
        let place = frame.camera_position + direction * clamp(closest, 0.0, far);
        let color = climate[C_LAMPS + i * 2u + 1u];
        let glow = color.w * lamp.w * lamp.w * max(light, 0.0) * exp(-max(closest, 0.0) * climate[C_FOG].w * 1.4);
        if glow <= 0.02 { continue; }
        // Several sources on a lava sheet can cross the cutoff together.
        // Ease in the halo and keep its sampling phase when lamps reorder.
        let weight = glow * smoothstep(0.02, 0.055, glow);
        let phase = fract(dice + hash31(floor(lamp.xyz / 4.0)));
        sum += pow(color.rgb, vec3<f32>(1.3)) * weight * mix(0.45, 1.0, drifting(place * 2.6, wind)) * lamp_beam(direction, closest, d, begin, end, way, phase);
    }
    // Where a hall is full of lamps the air between them must stay clear.
    return sum * strength * climate[C_SURFACE].w / (1.0 + 0.45 * max(sum.r, max(sum.g, sum.b)));
}

// Each patch of churn throws drops in short arcs. Test their distance
// to the viewing ray so the spray keeps its place as the camera moves.
fn splash(p: vec3<f32>, fall: Fall, direction: vec3<f32>, far: f32, power: f32) -> f32 {
    let edge = p.xz - fall.outward;
    let outward = normalize(fall.outward);
    let tangent = vec2<f32>(-outward.y, outward.x);
    let cell = floor(edge - 0.02 * outward);
    let start = cell + 0.5 + 0.5 * outward;
    var coverage = 0.0;
    for (var i = 0; i < 4; i++) {
        let seed = hash33(vec3<f32>(cell, f32(i)));
        let duration = (0.54 + 0.64 * seed.x) * power;
        let cycle = frame.time / duration + seed.y;
        let v = hash33(vec3<f32>(cell + seed.z, floor(cycle)));
        let age = fract(cycle) * duration;
        let y = 4.905 * age * (duration - age);
        let xz = start + tangent * (seed.z - 0.5) + outward * (0.15 + age * (0.8 + v.y));
        let drop = vec3<f32>(xz.x, fall.foot + y, xz.y) - frame.camera_position;
        let t = dot(drop, direction);
        if t < 0.5 || t > far { continue; }
        // Integrate a short exposure along the projected velocity.
        let speed = outward * (0.8 + v.y);
        let velocity = vec3<f32>(speed.x, 4.905 * (duration - 2.0 * age), speed.y);
        let streak = (velocity - direction * dot(direction, velocity)) * 0.012;
        let offset = drop - t * direction;
        let u = clamp(dot(offset, streak) / max(dot(streak, streak), 1e-6), -1.0, 1.0);
        let d = length(offset - streak * u);
        let radius = 0.010 + 0.022 * v.x;
        let glint = (1.0 - smoothstep(0.18 * radius, radius, d)) * (1.0 - 0.38 * abs(u));
        coverage = max(coverage, glint * smoothstep(0.03, 0.22, y));
    }
    return coverage;
}

// The foot boils up above the mesh. Intersect the view ray with
// overlapping bursts of aerated water. Their centres move out and down
// in short arcs, so even the side view has a broken, moving waterline.
fn billows(p: vec3<f32>, fall: Fall, direction: vec3<f32>, far: f32, power: f32) -> f32 {
    let edge = p.xz - fall.outward;
    let outward = normalize(fall.outward);
    let tangent = vec2<f32>(-outward.y, outward.x);
    let cell = floor(edge - 0.02 * outward);
    let start = cell + 0.5 + 0.5 * outward;
    var coverage = 0.0;
    for (var i = 0; i < 3; i++) {
        let seed = hash33(vec3<f32>(cell, f32(i) + 32.0));
        let duration = (0.46 + 0.32 * seed.x) * (0.65 + 0.35 * power);
        let cycle = frame.time / duration + seed.y;
        let phase = fract(cycle);
        let roll = hash33(vec3<f32>(cell + seed.z, floor(cycle)));
        let age = phase * duration;
        let y = 4.905 * age * (duration - age) * 0.62;
        let xz = start + tangent * ((f32(i) + roll.x) / 3.0 - 0.5)
            + outward * (0.05 + age * (0.58 + roll.z));
        let center = vec3<f32>(xz.x, fall.foot + y, xz.y) - frame.camera_position;
        let near = clamp(dot(center, direction), 0.0, far);
        let d = center - direction * near;
        let radius = (0.23 + 0.24 * roll.y) * power * (0.67 + 0.54 * phase);
        let local = d / max(0.01, radius);
        let swell = textureSampleLevel(noise, noise_sampler, (local.xz + vec2<f32>(0.6, -0.7) * local.y) * 0.42 + seed.xy, 0.0).rg;
        let r = length(local) + dot(swell - 0.5, vec2<f32>(0.42, 0.22));
        let crest = (1.0 - smoothstep(0.40, 1.08, r)) * (0.54 + 0.46 * swell.y);
        coverage = max(coverage, crest * smoothstep(0.0, 0.23, phase) * (1.0 - smoothstep(0.55, 1.0, phase)));
    }
    return coverage;
}

// A round jet pushes a collar of entrained air up over the pool. Aim
// the lobes along diverging ballistic paths, with a low central swell
// under them. Test the whole ray segment, including between march steps.
fn impact_crown(fall: Fall, direction: vec3<f32>, far: f32, power: f32) -> vec2<f32> {
    let center = vec3<f32>(fall.axis.x, fall.foot, fall.axis.y) - frame.camera_position;
    let t = dot(center, direction);
    if t < -1.5 || t > far + 1.8 || length(center - direction * t) > 1.95 { return vec2<f32>(0.0); }
    let scale = vec3<f32>(1.0, 1.86, 1.0);
    let ray = direction * scale;
    let core = (center + vec3<f32>(0.0, 0.12, 0.0)) * scale;
    let closest = ray * clamp(dot(ray, core) / dot(ray, ray), 0.0, far) - core;
    let around = closest.xz + closest.y * vec2<f32>(-0.58, 0.52);
    let swell = textureSampleLevel(noise, noise_sampler, around * 0.43 + frame.time * vec2<f32>(0.31, -0.47), 0.0).rg - 0.5;
    let d = length(closest) + 0.35 * swell.x + 0.22 * swell.y;
    var coverage = 0.35 * (1.0 - smoothstep(0.28 + 0.30 * power, 0.55 + 0.52 * power, d));
    var drops = 0.0;
    for (var k = 0; k < 12; k++) {
        let seed = hash33(vec3<f32>(fall.axis, f32(k)));
        let duration = (0.53 + 0.36 * seed.y) * (0.64 + 0.36 * power);
        let cycle = frame.time / duration + seed.z;
        let phase = fract(cycle);
        let jitter = hash33(vec3<f32>(seed.xy, floor(cycle)));
        let angle = (f32(k) + jitter.x) * 0.523599;
        let axis = vec3<f32>(cos(angle), 0.0, sin(angle));
        let age = phase * duration;
        let height = 4.905 * age * (duration - age);
        let reach = 0.22 + age * (0.78 + 1.12 * jitter.y);
        let lobe = center + axis * reach + vec3<f32>(0.0, 0.72 * height, 0.0);
        let off = lobe - direction * clamp(dot(lobe, direction), 0.0, far);
        let width = (0.14 + 0.18 * jitter.z) * power;
        let weight = smoothstep(0.0, 0.29, phase) * (1.0 - smoothstep(0.43, 0.91, phase));
        if length(off) < width * 1.34 {
            let curl = textureSampleLevel(noise, noise_sampler, (off.xz + off.y) * 1.15 + seed.xy, 0.0).rb;
            let f = length(off) / width + dot(curl - 0.5, vec2<f32>(0.44, 0.30));
            coverage = max(coverage, (1.0 - smoothstep(0.35, 1.05, f)) * weight);
        }
        let bead = lobe + axis * (0.19 + 0.29 * age) + vec3<f32>(0.0, height * 0.47, 0.0);
        let gap = bead - direction * clamp(dot(bead, direction), 0.0, far);
        drops = max(drops, (1.0 - smoothstep(0.005, 0.027, length(gap))) * weight);
    }
    return vec2<f32>(coverage * (0.88 + 0.19 * swell.y), drops);
}

// Intersect the view ray with the bounds of all visible impacts, clipped by
// the nearest surface. The mist can drift over open sky without crossing walls.
fn fall_spray(direction: vec3<f32>, far: f32, grain: f32) -> vec4<f32> {
    let lo = vec3<f32>(vec3<u32>(lamp_seen[FALL_BOUNDS], lamp_seen[FALL_BOUNDS + 1u], lamp_seen[FALL_BOUNDS + 2u]));
    let hi = vec3<f32>(vec3<u32>(lamp_seen[FALL_BOUNDS + 3u], lamp_seen[FALL_BOUNDS + 4u], lamp_seen[FALL_BOUNDS + 5u]));
    let inv = 1.0 / select(direction, vec3<f32>(1e-6), abs(direction) < vec3<f32>(1e-6));
    let begin = (vec3<f32>(64.0) - lo - vec3<f32>(6.0, 1.0, 6.0)) * inv;
    let end = (hi - vec3<f32>(64.0) + vec3<f32>(6.0, 7.0, 6.0)) * inv;
    let low = min(begin, end);
    let high = max(begin, end);
    let near = max(0.0, max(low.x, max(low.y, low.z)));
    let stop = min(min(far, 58.0), min(high.x, min(high.y, high.z)));
    if near >= stop { return vec4<f32>(0.0); }

    let wind = climate[C_WIND].xy * climate[C_TOP].w;
    let stride = max(select(0.92, 0.60, mist_quality > 1u), (stop - near) / 20.0);
    var amount = 0.0;
    var lit = 0.0;
    var drops = 0.0;
    var foam = 0.0;
    var foam_light = 0.0;
    var last_axis = vec2<f32>(1e20);
    for (var i = 0u; i < 20u; i++) {
        let t = near + (f32(i) + grain) * stride;
        if t >= stop || amount > 2.8 { break; }
        let p = frame.camera_position + direction * t;
        let fall = fall_at(p);
        let y = p.y - fall.foot;
        if fall.drop < 3.0 || y < -0.35 || y > 6.0 { continue; }
        let power = smoothstep(2.0, 13.0, fall.drop);
        let h = y / (1.0 + 5.0 * power);
        if fall.isolated && mist_quality > 1u && power > 0.12 && t < 25.0
            && any(last_axis != fall.axis) && length(fall.outward) < 3.0 && y < 3.0 {
            last_axis = fall.axis;
            let spray = impact_crown(fall, direction, far, power) * (1.0 - smoothstep(14.0, 25.0, t));
            if water_foam && spray.x > foam {
                foam = spray.x;
                foam_light = fall.light;
            }
            drops = max(drops, spray.y * fall.light);
        }
        // Only the straight reaches have an unambiguous launch edge.
        // Overlap samples with max so a droplet never lights up twice.
        if mist_quality > 1u && power > 0.4 && t < 25.0 && y < 2.2
            && max(abs(fall.outward.x), abs(fall.outward.y)) < 2.5
            && (fall.outward.x == 0.0) != (fall.outward.y == 0.0) {
            if water_foam && y < 1.45 && length(fall.outward) < 1.65 {
                let crest = billows(p, fall, direction, far, power);
                let visible = crest * (1.0 - smoothstep(14.0, 25.0, t));
                if visible > foam {
                    foam = visible;
                    foam_light = fall.light;
                }
            }
            let shine = splash(p, fall, direction, far, power);
            drops = max(drops, shine * fall.light * (1.0 - smoothstep(14.0, 25.0, t)));
        }
        let radius = length(fall.outward - wind * (0.26 * y));
        if h > 1.0 || radius > 4.8 { continue; }

        // Rapid spray slows as it rises, spreads downwind and breaks into
        // smaller curls. Both noise scales move upwards in world coordinates.
        let lift = y * (0.56 + 0.12 * y) - frame.time * (0.78 + power * 0.76);
        let at = p.xz - wind * (y * 0.29);
        let roll = textureSampleLevel(noise, noise_sampler, at * 0.085 + lift * vec2<f32>(0.045, -0.066), 0.0).rg;
        let curl = textureSampleLevel(noise, noise_sampler, at * 0.21 + lift * vec2<f32>(-0.19, 0.13) + 0.11 * roll, 0.0).b;
        let puff = smoothstep(0.25, 0.78, dot(roll, vec2<f32>(0.50, 0.22)) + curl * 0.28);
        let width = 0.6 + power * (1.95 + 1.85 * h);
        let edge = 1.0 - smoothstep(0.0, width, max(0.0, radius - h * 1.05 - puff * 0.45));
        let plume = (1.0 - smoothstep(0.02, 0.42 + 0.58 * puff, h))
            * edge * (1.0 - smoothstep(3.5, 4.8, radius));
        // Keep the foamy impact visible through spray, especially
        // when looking along a sheet from just above the waterline.
        let density = (0.012 + 0.22 * puff * puff) * smoothstep(0.65, 4.2, t);
        let fog = power * plume * density * stride * (1.0 - smoothstep(48.0, 58.0, t));
        amount += fog;
        lit += fog * fall.light;
    }
    let alpha = 0.76 * (1.0 - exp(-amount / 0.76));
    let color = vec3<f32>(0.87, 0.96, 1.0) * lit / max(amount, 1e-5);
    let body = vec3<f32>(0.66, 0.85, 0.91) * foam_light;
    let visible = 0.82 * foam * (1.0 - alpha);
    return vec4<f32>(color * alpha + body * visible + vec3<f32>(0.75, 0.92, 1.0) * drops * 0.92, alpha + visible);
}

// Sunlight spreads behind the edge that cut it, and behind the last pane of a window. The air right before the camera fills
// the whole picture with the light of one point: with sharp edges that picture would change its colour and brightness at
// once as the camera passes from one pane to the next, fifty blocks away from the window.
const SPREAD: vec3<f32> = vec3<f32>(0.07, 6.0, 4.0); // blocks a block, where it begins, the most
// Water scatters it far more. Without this every block of a reef hangs a dark column with straight edges below it.
const SPREAD_IN_SEA: vec3<f32> = vec3<f32>(0.45, 0.0, 3.0);

// How many blocks it is along the light to what stands in it there, glass or not. The map with the glass starts as a copy of
// the other one.
fn blocks_to_edge(p: vec3<f32>, blocks: f32) -> f32 {
    return (p.z - textureLoad(shadow_map_translucent, shadow_texel(p), 0)) * blocks;
}

fn post(input: PostInput) -> vec4<f32> {
    let depth = input.depth;
    let direction = horizon_view_direction(input.uv);
    var far = REACH;
    if depth > 0.0 { far = min(length(view_position(input.uv, depth)), REACH); }

    let layer = climate[C_LOW_SHAPE];
    // The weather alone decides how clear the air outside is. The light at the camera would change it along the whole ray.
    let clear_air = climate[C_SHAFTS].x;
    let low = climate[C_LOW];
    let wind = climate[C_WIND].zw;
    let open = climate[C_TOP].w;
    let sun_light = climate[C_LIGHT].rgb * climate[C_LIGHT].w * open;
    let sunlit = mist_quality > 1u && any(sun_light > vec3<f32>(0.004));
    let toward_light = dot(direction, climate[C_LIGHT_FROM].xyz);
    // Forward scattering, Henyey and Greenstein, g = 0.72: beams towards the sun, clean colours with the sun behind you.
    // Straight at the sun it is held back, the sky glows there already.
    let forward = 0.48 / pow(1.518 - 1.44 * toward_light, 1.5) * 0.08;
    // Moist air scatters a little skylight sideways, even away from
    // the sun. The shadow map cuts each shaft at the actual canopy.
    let humidity = climate[C_JUNGLE].w;
    let phase = forward / (1.0 + forward * 2.6) + 0.003 + 0.047 * humidity;
    // Match clear shafts to the optical density of the air. When the
    // sun is low its longer path lights a veil around the disc.
    let density = climate[C_FOG].w;
    let low_sun = 1.0 - smoothstep(8.0, 34.0, climate[C_LIGHT_FROM].w);
    let aureole = low_sun * smoothstep(0.65, 1.0, toward_light);
    let dry = clamp(density, 0.0009, 0.0021) * (1.0 + 0.55 * aureole);
    let scatter = mix(clamp(density, 0.0052, 0.0072), dry, clear_air);

    let in_sea = frame.eye_in == 1u;
    // The light shafts end at the waterline, even where the depth buffer
    // contains the sky or terrain beyond it. Integrate the last partial
    // interval instead of randomly hitting or missing the surface.
    if in_sea && direction.y > 0.0 && frame.camera_position.y < SEA_LEVEL {
        far = min(far, (SEA_LEVEL - frame.camera_position.y) / direction.y);
    }
    let beams = in_sea && sunlit;
    let steps = select(select(7u, 14u, mist_quality > 1u), 30u, beams);
    let extent = select(far, REACH, beams);
    let sunk = refract(-climate[C_LIGHT_FROM].xyz, vec3<f32>(0.0, 1.0, 0.0), 0.75);
    let loss = climate[C_WATER_LOSS].rgb;

    let blocks = shadow_blocks();
    let stacks = local_sources[ANY_STACK] != 0u;
    // The sun is a disc, and moist air blurs its beams further. With a sharp rim the shade of a tower ends in a straight line
    // across the sky when the eye looks along it. Beams from a window nearby stay narrow.
    let softness = select(0.05, 0.0, in_sea);
    let spreading = select(SPREAD, SPREAD_IN_SEA, in_sea);
    let dither = moving_noise(input.pixel);
    var thickness = 0.0;
    var light = vec3<f32>(0.0);
    var start = 0.0;
    for (var i = 0u; i < steps; i += 1u) {
        if start >= far { break; }
        // Steps grow with the distance: detail matters near the camera.
        // Fixed midpoints underwater keep adjacent rays on the same shells.
        // Sharing one screen-space jitter across all depths striped the horizon.
        let k = f32(i + 1u) / f32(steps);
        let end = min(extent * k * k, far);
        let t = mix(start, end, select(dither, 0.5, beams));
        let length_here = end - start;
        start = end;
        let p = direction * t + frame.camera_position;
        let shape = mist_layer(direction * t, layer, clear_air);
        let height = smoothstep(shape.x + shape.y, shape.x, p.y);
        if height > 0.0 && low.w > 0.0 {
            thickness += 0.07 * height * height * drifting(p, wind) * length_here;
        }
        if sunlit {
            let dice = fract(dither * vec3<f32>(57.0, 131.0, 93.0) + f32(i) * vec3<f32>(0.755, 0.570, 0.430)) - 0.5;
            var at = direction * t + dice * softness * t;
            var s = shadow_position(at);
            var spread = (blocks_to_edge(s, blocks) - spreading.y) * spreading.x;
            if spread < spreading.z {
                // The light beside the edge is softer as well.
                let beside = blocks_to_edge(shadow_position(at + dice.yzx * spreading.z), blocks);
                spread = max(spread, (beside - spreading.y) * spreading.x);
            }
            spread = min(spread, spreading.z);
            if spread > 0.1 {
                at += dice.zxy * spread;
                s = shadow_position(at);
            }
            if all(s.xy > vec2<f32>(0.0)) && all(s.xy < vec2<f32>(1.0)) {
                let lit = textureSampleCompareLevel(shadow_map, shadow_sampler, s.xy, s.z);
                if in_sea {
                    let ahead = 0.30 + 0.70 * pow(saturate(dot(direction, -sunk) * 0.5 + 0.5), 3.0);
                    light += sun_light * lit * sea_beams(p, sunk, direction * length_here, t) * exp(-loss * t) * vec3<f32>(0.50, 0.84, 1.12) * ahead * length_here * 0.026 * cloud_shade(direction * t);
                } else if lit > 0.0 {
                    // Frost hangs low, in drifting swathes, so beams are thickest between the trunks and the houses. Not over
                    // the sea and not up in the mountains: nothing there cuts the light into beams, it would only be a veil.
                    let lowland = max(humidity, smoothstep(SEA_LEVEL + 2.0, SEA_LEVEL + 14.0, p.y) * smoothstep(SEA_LEVEL + 110.0, SEA_LEVEL + 60.0, p.y));
                    // The frost is there on a clear day too, however far the air lets you see.
                    let hoar = exp(-abs(p.y - shape.x) * 0.055) * lowland * drifting(p, wind);
                    var haze = scatter * (0.4 + 10.0 * hoar);
                    if clear_air > 0.0 {
                        let room = clear_air * indoors_at(p);
                        if room > 0.0 { haze = mix(haze, ROOM_DUST * drifting(p, wind), room); }
                    }
                    let pane = through_glass(s, blocks);
                    var color = abs(pane.rgb);
                    if stacks && pane.w > 0.0 {
                        let sunward = frame.light_direction;
                        color *= other_sheets(at, sunward, light_side(sunward), pane.w, dither);
                    }
                    light += sun_light * color * lit * phase * length_here * haze * exp(-t * 0.012) * cloud_shade(direction * t);
                }
            }
        }
    }
    light += lamp_air(direction, select(400.0, length(view_position(input.uv, depth)), depth > 0.0), wind, dither);
    let share = low.w * (1.0 - exp(-thickness));
    // In a blizzard this is snow in the same light as the rest of the white air. Only rays that go down meet it, so in a tone
    // of its own it would end in a line at the horizon.
    var air = low.rgb;
    if climate[C_WEATHER].y > 0.0 { air = mix(air, sky_gradient(direction), climate[C_WEATHER].y); }
    var seen = vec4<f32>(air * share + light, 1.0 - share);

    if frame.eye_in == 0u && frame.dimension == 0 && climate[C_TOP].w > 0.0 {
        seen = warm_weather(direction, input, seen, dither);
    }
    if experimental_water && frame.eye_in == 0u && lamp_seen[FALL_BOUNDS] != 0u {
        let spray = fall_spray(direction, far, screen_noise(input.pixel));
        seen = vec4<f32>(seen.rgb + seen.a * spray.rgb, seen.a * (1.0 - spray.a));
    }
    return seen;
}
