// Mist with a shape: a few steps along the view ray through moving noise, at half the size of the picture.
// Result: light the mist adds (rgb) and how much of the picture it leaves (a).

const REACH: f32 = 90.0;
// Blocks around a lamp in which the air shows its light.
const HALO: f32 = 7.0;

override lamp_halos: f32 = 1.0;

fn drifting(p: vec3<f32>, wind: vec2<f32>) -> f32 {
    let wide = textureSampleLevel(noise, noise_sampler, (p.xz - wind) / 72.0, 0.0).r;
    let fine = textureSampleLevel(noise, noise_sampler, (p.xz + p.yy * 0.7 - wind * 1.7) / 27.0, 0.0).g;
    return 0.35 + 0.85 * wide + 0.45 * fine;
}

// Under water waves gather the sun into beams that wander with them. `p` is a point in the sea, `down` the way the light
// goes there. The result is the light left after its way through the water, which loses its red first.
fn sea_beams(p: vec3<f32>, down: vec3<f32>) -> vec3<f32> {
    let depth = SEA_LEVEL - p.y;
    if depth <= 0.0 { return vec3<f32>(0.0); }
    let slant = depth / max(-down.y, 0.3);
    let top = p.xz - down.xz * slant;
    let t = frame.time;
    let wide = textureSampleLevel(noise, noise_sampler, top / 31.0 + vec2<f32>(0.011, 0.005) * t, 0.0).r;
    let fine = textureSampleLevel(noise, noise_sampler, top / 11.0 - vec2<f32>(0.012, -0.017) * t, 0.0).g;
    let beam = smoothstep(0.45, 0.95, wide * 0.55 + fine * 0.55);
    // Deep down the beams run into each other.
    return exp(-climate[C_WATER_LOSS].rgb * slant * 0.8) * mix(beam * beam * 2.6 + 0.12, 0.5, smoothstep(8.0, 45.0, depth));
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
        sum += pow(color.rgb, vec3<f32>(1.3)) * glow * mix(0.45, 1.0, drifting(place * 2.6, wind)) * lamp_beam(direction, closest, d, begin, end, way, fract(dice + f32(i) * 0.618034));
    }
    // Where a hall is full of lamps the air between them must stay clear.
    return sum * strength * climate[C_SURFACE].w / (1.0 + 0.45 * max(sum.r, max(sum.g, sum.b)));
}

// Spray hangs just in front of the visible water. Bound the work to three samples per
// half-resolution pixel even when there are many waterfalls in view.
fn fall_spray(direction: vec3<f32>, far: f32, grain: f32) -> f32 {
    var density = 0.0;
    for (var i = 0u; i < 3u; i++) {
        let t = far - (f32(i) + grain) * 1.15;
        if t < 0.0 { break; }
        let p = frame.camera_position + direction * t;
        let fall = fall_at(p);
        let height = p.y - fall.x;
        let force = smoothstep(2.0, 16.0, fall.z);
        if force <= 0.0 || height < -0.3 || height > 3.5 || fall.y > 4.0 { continue; }
        let uv = (p.xz + (p.y - frame.time * 0.83) * vec2<f32>(0.34, 0.69)) * 0.13;
        let puff = textureSampleLevel(noise, noise_sampler, uv, 0.0).g;
        let r = length(vec2<f32>(fall.y, height * 1.28));
        density += force * (1.0 - smoothstep(0.5, 1.0 + 2.8 * force, r)) * puff;
    }
    return min(density * 0.35, 0.50) * (1.0 - smoothstep(48.0, 58.0, far));
}

fn post(input: PostInput) -> vec4<f32> {
    let depth = input.depth;
    let direction = horizon_view_direction(input.uv);
    var far = REACH;
    if depth > 0.0 { far = min(length(view_position(input.uv, depth)), REACH); }

    let steps = select(7u, 14u, mist_quality > 1u);
    let shape = climate[C_LOW_SHAPE];
    let low = climate[C_LOW];
    let wind = climate[C_WIND].zw;
    let open = climate[C_TOP].w;
    let sun_light = climate[C_LIGHT].rgb * climate[C_LIGHT].w * open;
    let sunlit = mist_quality > 1u && any(sun_light > vec3<f32>(0.004));
    let toward_light = dot(direction, climate[C_LIGHT_FROM].xyz);
    // Forward scattering, Henyey and Greenstein, g = 0.72: beams towards the sun, clean colours with the sun behind you.
    // Straight at the sun it is held back, the sky glows there already.
    let forward = 0.48 / pow(1.518 - 1.44 * toward_light, 1.5) * 0.08;
    let phase = forward / (1.0 + forward * 2.6) + 0.003;

    let in_sea = frame.eye_in == 1u;
    let sunk = refract(-climate[C_LIGHT_FROM].xyz, vec3<f32>(0.0, 1.0, 0.0), 0.75);
    let loss = climate[C_WATER_LOSS].rgb;

    let dither = moving_noise(input.pixel);
    var thickness = 0.0;
    var light = vec3<f32>(0.0);
    var start = 0.0;
    for (var i = 0u; i < steps; i += 1u) {
        // Steps grow with the distance: detail matters near the camera.
        let k = f32(i + 1u) / f32(steps);
        let end = far * k * k;
        let t = mix(start, end, dither);
        let length_here = end - start;
        start = end;
        let p = direction * t + frame.camera_position;
        let height = smoothstep(shape.x + shape.y, shape.x, p.y);
        if height > 0.0 && low.w > 0.0 {
            thickness += 0.07 * height * height * drifting(p, wind) * length_here;
        }
        if sunlit {
            let s = shadow_position(direction * t);
            if all(s.xy > vec2<f32>(0.0)) && all(s.xy < vec2<f32>(1.0)) {
                let lit = textureSampleCompareLevel(shadow_map, shadow_sampler, s.xy, s.z);
                if in_sea {
                    let ahead = 0.30 + 0.70 * pow(saturate(dot(direction, -sunk) * 0.5 + 0.5), 3.0);
                    light += sun_light * lit * sea_beams(p, sunk) * exp(-loss * t) * vec3<f32>(0.50, 0.84, 1.12) * ahead * length_here * 0.026 * cloud_shade(direction * t);
                } else {
                    // Frost hangs low, in drifting swathes, so beams are thickest between the trunks and the houses. Not over
                    // the sea and not up in the mountains: nothing there cuts the light into beams, it would only be a veil.
                    let lowland = smoothstep(SEA_LEVEL + 2.0, SEA_LEVEL + 14.0, p.y) * smoothstep(SEA_LEVEL + 110.0, SEA_LEVEL + 60.0, p.y);
                    // The frost is there on a clear day too, however far the air lets you see.
                    let hoar = exp(-abs(p.y - shape.x) * 0.055) * lowland * drifting(p, wind);
                    light += sun_light * lit * phase * length_here * clamp(climate[C_FOG].w, 0.0052, 0.0072) * (0.4 + 10.0 * hoar) * exp(-t * 0.012) * cloud_shade(direction * t);
                }
            }
        }
    }
    light += lamp_air(direction, select(400.0, length(view_position(input.uv, depth)), depth > 0.0), wind, dither);
    let share = low.w * (1.0 - exp(-thickness));
    var seen = vec4<f32>(low.rgb * share + light, 1.0 - share);

    if frame.eye_in == 0u && far < 58.0 && lamp_seen[FALL_ACTIVE] != 0u {
        let spray = fall_spray(direction, far, dither);
        if spray > 0.0 {
            let surface = textureSampleLevel(scene_color, linear_sampler, input.uv, 0.0).rgb;
            let tint = mix(surface, vec3<f32>(luma(surface)), 0.72);
            seen = vec4<f32>(seen.rgb + seen.a * tint * 1.8 * spray, seen.a * (1.0 - spray));
        }
    }
    return seen;
}
