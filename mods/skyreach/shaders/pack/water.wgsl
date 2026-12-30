// Water, worked out the way light really meets it:
//   - the surface is a sum of waves (waves.wgsl, ripples.wgsl), and what is too small for a pixel makes it rougher,
//   - Fresnel's equations split light into what is mirrored and what goes in,
//   - what goes in bends, loses its red first (Beer and Lambert's law) and picks up the colour of the water on the way,
//   - the floor is covered with the light the waves gather,
//   - the sun is mirrored by many small facets at once, which makes the glittering road below it.

override water_mirror: bool = false;
override water_foam: bool = true;

const WATER_INDEX: f32 = 1.333;

// Share of light that water mirrors, averaged over both polarisations. `ratio` is the index ahead over the one here.
fn water_fresnel(cosine: f32, ratio: f32) -> f32 {
    let c = saturate(cosine);
    let g2 = ratio * ratio - 1.0 + c * c;
    // From below, past 48.6 degrees, nothing gets out.
    if g2 <= 0.0 { return 1.0; }
    let g = sqrt(g2);
    let a = (g - c) / (g + c);
    let b = (c * (g + c) - 1.0) / (c * (g - c) + 1.0);
    return 0.5 * a * a * (1.0 + b * b);
}

// The sun or moon in a surface whose slopes scatter by `rough` (mean square): the GGX lobe (Walter and others, 2007).
fn glitter(normal: vec3<f32>, view: vec3<f32>, from_light: vec3<f32>, rough: f32) -> f32 {
    let facing_light = dot(normal, from_light);
    if facing_light <= 0.0 { return 0.0; }
    let halfway = normalize(view + from_light);
    // The disc itself is about three degrees wide.
    let a2 = clamp(rough + 0.0016, 0.0016, 0.25);
    let nh = saturate(dot(normal, halfway));
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let nv = max(dot(normal, view), 0.04);
    let shadowing = 0.5 / mix(2.0 * facing_light * nv, facing_light + nv, sqrt(a2));
    return a2 / (d * d) * shadowing * facing_light * water_fresnel(dot(view, halfway), WATER_INDEX);
}

// Facets too small for the pixel flash one by one as they turn through the light. How bright they are together compared to
// their average: dots that light up and die on their own, about as large as a pixel at every distance.
fn sparks(at: vec2<f32>, along: vec2<f32>, across: vec2<f32>) -> f32 {
    let size = log2(max(sqrt(length(along) * length(across)) * 2.6, 0.012));
    var sum = 0.0;
    for (var i = 0u; i < 2u; i += 1u) {
        let level = floor(size) + f32(i);
        // Every size of dots lies turned its own way, and its rows are shifted, so no net shows.
        let angle = level * 2.4 + 0.7;
        var q = vec2<f32>(dot(at, vec2<f32>(cos(angle), sin(angle))), dot(at, vec2<f32>(-sin(angle), cos(angle)))) / exp2(level);
        q.x += hash21(vec2<f32>(floor(q.y), level)) * 17.0;
        let chance = hash33(vec3<f32>(floor(q), level + 40.0));
        let flash = pow(0.5 + 0.5 * sin(frame.time * (2.0 + 3.0 * chance.z) + chance.x * 6.2831853), 10.0) * 5.7;
        let off = fract(q) - 0.5 - (chance.yz - 0.5) * 0.7;
        sum += flash * exp(-dot(off, off) * 9.0) * 2.95 * select(1.0 - fract(size), fract(size), i == 1u);
    }
    return mix(1.0, sum, 0.80);
}

struct Behind { color: vec3<f32>, position: vec3<f32>, sky: bool }

// The picture behind the water at a place of the screen, and where in the world that is.
fn behind_at(uv: vec2<f32>) -> Behind {
    let inside = clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9995));
    let texel = vec2<i32>(inside * frame.resolution);
    let depth = textureLoad(opaque_depth, texel, 0);
    let place = vec2<f32>(inside.x * 2.0 - 1.0, 1.0 - inside.y * 2.0) - frame.jitter;
    let eye = frame.projection_inverse * vec4<f32>(place, max(depth, 1e-6), 1.0);
    let position = (frame.view_inverse * vec4<f32>(eye.xyz / eye.w, 0.0)).xyz;
    return Behind(textureLoad(opaque_color, texel, 0).rgb, position, depth <= 0.0);
}

fn screen_of(position: vec3<f32>) -> vec2<f32> {
    let clip = frame.projection * frame.view * vec4<f32>(position, 1.0);
    return (clip.xy / max(clip.w, 0.01) + frame.jitter) * vec2<f32>(0.5, -0.5) + 0.5;
}

// Threads of foam: two sheets of ridged noise that slide over each other.
fn lace(at: vec2<f32>) -> f32 {
    let t = frame.time * 0.05;
    let one = textureSampleLevel(noise, noise_sampler, at / 7.0 + vec2<f32>(t, t * 0.6), 0.0).b;
    let two = textureSampleLevel(noise, noise_sampler, at / 4.3 - vec2<f32>(t * 0.7, -t), 0.0).b;
    let fine = textureSampleLevel(noise, noise_sampler, at / 1.9 + vec2<f32>(-t, t), 0.0).g;
    return saturate(one * two * 1.5) * (0.55 + 0.75 * fine);
}

// A coherent sheet at the top breaks into shorter, airy ribbons.
// All octaves move down the same path, including the small bubbles.
fn veil(side: f32, phase: f32, breakup: f32, detail: f32) -> f32 {
    let eddy = textureSampleLevel(noise, noise_sampler, vec2<f32>(side * 0.076, phase * 0.042), 0.0).rg - 0.5;
    let s = side + eddy.x * (0.35 + 0.65 * breakup);
    let v = phase + 1.8 * eddy.y;
    let sheet = textureSampleLevel(noise, noise_sampler, vec2<f32>(s * 0.12, v * 0.025), 0.0).r;
    let ribbon = textureSampleLevel(noise, noise_sampler, vec2<f32>(s * 0.40, v * 0.081), 0.0).g;
    let bubbles = textureSampleLevel(noise, noise_sampler, vec2<f32>(s * 1.12, v * 0.34), 0.0).rg;
    let fine = textureSampleLevel(noise, noise_sampler, vec2<f32>(s * 1.8, v * 0.49), 0.0).b;
    let torn = (bubbles.x + bubbles.y - 1.0) * 0.44 + (fine - 0.5) * 0.32 * detail;
    return saturate(0.22 + 0.26 * sheet + 0.34 * ribbon + torn * (0.29 + 0.63 * breakup) + eddy.y * 0.16);
}

// Light on the floor under water: 1 on average, more where waves gather the sun or the light of lamps close to the water.
fn floor_light(position: vec3<f32>, depth: f32, light: Lit, near: vec3<f32>, sea: Sea) -> f32 {
    let all = max(luma(light.total), 1e-3);
    let gathered = saturate(luma(light.direct) / all * 1.15 + luma(near) / all * 0.6);
    if gathered < 0.02 || depth > 26.0 { return 1.0; }
    let from_light = select(climate[C_LIGHT_FROM].xyz, vec3<f32>(0.520, 0.720, 0.460), climate[C_CEILING].r > 0.0);
    return mix(1.0, caustics(world(position), depth, from_light, sea), gathered);
}

fn impact_phase(r: f32, position: vec2<f32>) -> f32 {
    let drift = dot(position, vec2<f32>(0.87, -0.63));
    let crosswave = 0.68 * sin(drift + frame.time * 1.4)
        + 0.46 * sin(dot(position, vec2<f32>(1.31, 1.57)) - 1.9 * frame.time);
    return 3.4 * r - wave_speed(3.4) * frame.time + crosswave;
}

// Short waves lose energy faster than the long swell. The same crests bend
// reflections and refraction and carry flecks of foam out of the plunge pool.
fn impact_waves(w: Waves, outward: vec2<f32>, strength: f32, position: vec2<f32>) -> Waves {
    var result = w;
    let r = length(outward);
    let amplitude = strength * wave_height * (1.0 - smoothstep(2.7, 6.0, r)) / (1.0 + r * 0.39);
    let drift = dot(position, vec2<f32>(0.87, -0.63));
    let a = impact_phase(r, position);
    let b = 8.5 * r - wave_speed(8.5) * frame.time + 0.7 * sin(drift * 2.4 - frame.time);
    let radial = outward / max(r, 0.08);
    let slope = radial * amplitude * (0.44 * cos(a) + 0.26 * cos(b));
    result.slope += slope;
    result.broad += slope;
    result.height += amplitude * (0.13 * sin(a) + 0.031 * sin(b));
    result.lost += amplitude * amplitude * 0.025;
    return result;
}

// How much lime the water carries. Only the biome of the hot springs tints water this pale: its green is 0.85,
// and the next one is the warm ocean with 0.67.
fn lime_in(input: MaterialInput) -> f32 {
    return smoothstep(0.71, 0.82, input.shaded_tint.g / vanilla_shade(input.normal));
}

// How much of the turquoise of Fern Gardens the water has. No other biome tints water with as much blue as green and
// next to no red: hot springs have more red, warm oceans more blue.
fn garden_in(input: MaterialInput) -> f32 {
    let tint = input.shaded_tint.rgb / max(input.shaded_tint.g, 1e-3);
    return (1.0 - smoothstep(0.09, 0.15, tint.r)) * smoothstep(0.62, 0.80, tint.b) * (1.0 - smoothstep(1.02, 1.18, tint.b));
}

// Water a finger deep that runs over stone: the stone shows through, a little darker, under bright threads.
fn water_film(input: MaterialInput) -> vec4<f32> {
    let p = world(input.position);
    let distance = length(input.position);
    let view = -input.position / max(distance, 1e-3);
    let lying = abs(input.normal.y) > 0.5;
    let detail = 1.0 / (1.0 + distance * 0.045);
    let t = frame.time;
    // Along the wall and down it, or across the top.
    let at = select(vec2<f32>((p.x + p.z) * 1.7, p.y * 1.5 + t * 1.9), p.xz * 1.7 + vec2<f32>(t * 0.21, -t * 0.16), lying);
    let strand = veil(at.x, at.y, 0.35, detail);
    let bump = vec2<f32>(veil(at.x + 0.1, at.y, 0.35, detail), veil(at.x, at.y + 0.2, 0.35, detail)) - strand;
    let tilt = -bump * select(1.4, 0.7, lying) * detail;
    let bend = select(vec3<f32>(abs(input.normal.z), 0.0, abs(input.normal.x)) * tilt.x + vec3<f32>(0.0, tilt.y, 0.0),
                      vec3<f32>(tilt.x, 0.0, tilt.y), lying);
    let normal = normalize(input.normal + bend);
    let facing = saturate(dot(normal, view));

    let light = lit_surface(input.position, input.normal, input.light, 1.0, 0.0, input.screen);
    let threads = smoothstep(0.52, 0.86, strand);
    var color = behind_at(input.screen).color * vec3<f32>(0.66, 0.90, 0.89);
    color = mix(color, light.total * vec3<f32>(0.42, 0.72, 0.70), 0.10 + 0.42 * threads);

    let share = water_fresnel(facing, WATER_INDEX) * select(0.08, 0.45, lying);
    let grain = moving_noise(input.screen * frame.resolution);
    let away = reflect(-view, normal);
    var reflected = mirrored_rough(away, 0.06, facing, grain, input.light, light.lamps);
    if water_quality > 1u && share > 0.02 {
        let seen = on_screen(input.position, away, grain);
        reflected = mix(reflected, seen.color, seen.share);
    }
    return vec4<f32>(fogged(mix(color, reflected, share), input.position), 1.0);
}

fn water(input: MaterialInput) -> vec4<f32> {
    let p = world(input.position);
    let distance = length(input.position);
    let view = -input.position / max(distance, 1e-3);
    let under = frame.eye_in == 1u;
    let lying = abs(input.normal.y) > 0.35;
    // Translucent ice leaves a water top in the mesh. It is not a
    // water/air interface. Keep the actual ice face, including at a hole.
    if under && lying && input.position.y > 0.0 {
        // Tops sit 1/9 below the lid and can dip another 0.55 at sea.
        let above = floor(p + vec3<f32>(0.0, 0.75, 0.0));
        if (surface_data(above) >> 20u) == SURFACE_ICE { discard; }
    }
    // The scan needs both the falling sheet and the pool it hits.
    if !under && water_quality > 1u && distance < 62.0 {
        set_surface(input.normal, 1.0, select(1.0, 0.5, lying));
    }
    var fall = Fall();
    if water_quality > 1u && !under && distance < 58.0 {
        fall = fall_at(p - input.normal * 0.10);
    }
    let force = smoothstep(1.5, 12.0, fall.drop) * (1.0 - smoothstep(48.0, 58.0, distance));
    var turn = Turn();
    if water_quality > 1u && !under { turn = liquid_turn(p, input.normal, distance, false); }
    if turn.cut { discard; }
    let impact = force * (1.0 - smoothstep(0.55, 1.65, abs(p.y - fall.foot)));
    let plunge = turn.plunge;
    let tracked = 1.0 - smoothstep(28.0, 36.0, distance);
    let breakup = mix(0.5, smoothstep(0.0, 5.5, plunge), tracked);
    let air = mix(0.10, 0.64, breakup);
    // ---- The surface ----
    // The sides of a pixel on the water: narrow across the view and long along it.
    let pixel = distance * 2.0 / (frame.projection[1][1] * frame.resolution.y);
    let ahead = normalize(input.position.xz + vec2<f32>(1e-5, 0.0));
    let along = ahead * pixel / max(abs(view.y), 0.025);
    let across = vec2<f32>(-ahead.y, ahead.x) * pixel;
    var sea = Sea(climate[C_WAVES].z * wave_height, climate[C_WAVES].y);
    let open = climate[C_WAVES].x;
    var normal = input.normal;
    var ripple = Waves(vec2<f32>(0.0), vec2<f32>(0.0), 0.0, 0.0);
    var splashes = 0.0;
    var rushing = 0.0;
    var white = 0.0;
    var round_ = 1.0;
    if lying {
        // Flowing water leans downhill and carries its waves along.
        let lean = fluid_slope(p, input.fluid, distance);
        let flow = length(lean);
        // A position-dependent current multiplied by elapsed game time
        // stretches ripples indefinitely. Bound the drift of each crest.
        rushing = smoothstep(0.01, 0.16, flow);
        let carried = p.xz - lean * (1.4 * sin(frame.time * 1.6 + p.y * 3.2));
        sea.steep *= 1.0 + rushing * 1.5;
        ripple = waves(carried, sea, along, across, water_quality > 1u);
        if impact > 0.0 { ripple = impact_waves(ripple, fall.outward, impact, p.xz); }
        if !under && input.normal.y > 0.9 && water_quality > 0u {
            let rings = rain_ripples(input.position, input.light.y, distance) * (1.0 - rushing);
            ripple.slope += rings.xy;
            splashes = rings.z;
        }
        let downhill = lean * rushing;
        let up = normalize(vec3<f32>(downhill.x - ripple.slope.x, max(sqrt(1.0 - min(dot(downhill, downhill), 0.8)), 0.3), downhill.y - ripple.slope.y));
        normal = up * sign(input.normal.y);
    }
    if !lying || turn.share > 0.0 {
        let flow = select(p, turn.position, turn.share > 0.0);
        let side = flow.x + flow.z;
        let phase = falling_phase(flow.y, plunge);
        let detail = 1.0 / (1.0 + distance * 0.045);
        let strand = veil(side, phase, breakup, detail);
        white = strand;
        // Fade to uniform flow outside the column map without stretching
        // the phase across the last few blocks of the tracked sheet.
        if tracked < 1.0 && plunge > 0.0 {
            white = mix(veil(side, falling_phase(flow.y, 0.0), breakup, detail), white, tracked);
        }
        let bump = vec2<f32>(veil(side + 0.065, phase, breakup, detail), veil(side, phase + 0.15, breakup, detail)) - strand;
        let tilt = -bump * vec2<f32>(3.6, 2.4) * detail;
        let radial = vec3<f32>(turn.radial.x, 0.0, turn.radial.y);
        let rounded = mix(normal, radial, turn.roundness);
        let curved = normalize(mix(rounded, turn.normal, turn.share));
        let lateral = vec3<f32>(abs(curved.z), 0.0, abs(curved.x));
        let bend = lateral * tilt.x + vec3<f32>(0.0, tilt.y, 0.0);
        let sheet = select(1.0, turn.share, lying);
        normal = normalize(curved + bend * sheet);
        round_ = 1.0 + clamp(bump.x * 1.6 + bump.y, -0.22, 0.22);
        ripple.lost = mix(ripple.lost, 0.009 + 0.041 * air, sheet);
    }
    // A wave that leans away from the eye would show its back.
    let away = dot(normal, view);
    if away < 0.02 { normal = normalize(normal + view * (0.02 - away)); }
    let facing = saturate(dot(normal, view));

    // Shadows of lamps lie on the bottom, on the water itself they are faint.
    lamps_quick(1.0);
    let light = lit_surface(input.position, vec3<f32>(0.0, 1.0, 0.0), input.light, 1.0, 0.0, input.screen);
    lamps_exact();
    // Reflections and caustics must use the same visible lamps as the water.
    let near = light.lamps;
    let from_light = climate[C_LIGHT_FROM].xyz;
    let sun_light = climate[C_LIGHT].rgb * light.reach;
    // A lake inside a mountain gets its light from the opening or nearby lamps.
    let sky_access = smoothstep(0.0, 0.60, input.light.y);
    let garden = garden_in(input);
    let own = mix(mix(vec3<f32>(0.010, 0.040, 0.056), vec3<f32>(0.010, 0.115, 0.108), garden), climate[C_WATER].rgb, sky_access);
    let murk = mix(0.075, 0.016, sky_access);
    let loss = climate[C_WATER_LOSS].rgb;
    // Turquoise water scatters the light of the lamps, so their shadows have no edges in it.
    var glow = light.total;
    if garden > 0.0 {
        let soft = light.total - light.lamps + lamp_light(input.position, input.light.x);
        glow = mix(glow, soft, 0.85 * garden);
    }
    let body = own * (0.30 * sky_access + 1.5 * glow);

    if under {
        // Exposed sides of the last loaded water column are not windows to the sky.
        if !lying && behind_at(input.screen).sky { return vec4<f32>(climate[C_FOG].rgb, 1.0); }
        return vec4<f32>(water_from_below(input, view, normal, ripple, near, light.clouds.sun), 1.0);
    }

    // ---- What it mirrors ----
    // How much the facets inside the pixel lean along one axis. The lower the view, the more of those that lean towards
    // the eye fill it: the mean of what is seen, for slopes that scatter like a bell curve (a fit of the integral).
    let tilt = sqrt(ripple.lost * 0.5);
    let steps = facing / max(tilt, 1e-4);
    let leaning = tilt / (steps + 0.8 * exp(-steps));
    let toward = normalize(view - normal * (facing - 1e-4));
    let shown = normalize(normal + toward * leaning);
    // A turbulent sheet breaks up the reflected image. Keep the sky,
    // sharp sun glints and planar mirror for still, open pools.
    // Outside the cell map the shallow part of a stream still crosses
    // the same sloped treads. Avoid a row of sun glints at each drop.
    let film = 1.0 - smoothstep(0.54, 0.83, fract(p.y - 0.002));
    let shallow = film * smoothstep(19.0, 29.0, distance) * smoothstep(0.20, 0.75, abs(p.y - (SEA_LEVEL - 0.111)));
    let sheet = select(1.0, max(max(rushing, turn.share), shallow), lying);
    let clear_sky = smoothstep(0.20, 0.88, input.light.y);
    let mirror = (1.0 - sheet) * (1.0 - sheet);
    let share = water_fresnel(dot(shown, view), WATER_INDEX) * mix(0.08, 1.0, mirror);
    var reflected = vec3<f32>(0.0);
    if mirror > 0.0 {
        let straight = reflect(-view, shown);
        let grain = moving_noise(input.screen * frame.resolution);
        if water_quality > 1u {
            reflected = mirrored_rough(straight, tilt, facing, grain, input.light, near);
        } else {
            reflected = mirrored_air(normalize(vec3<f32>(straight.x, abs(straight.y), straight.z)), input.light, near);
        }
        if water_mirror && frame.has_reflection == 1u && clear_sky > 0.0 && abs(p.y - frame.water_plane) < 0.7 {
            let seen = textureSampleLevel(reflection, reflection_sampler, input.screen - ripple.slope * 0.12 / (1.0 + distance * 0.05), 0.0);
            reflected = mix(reflected, seen.rgb, seen.a);
        } else if water_quality > 1u && share > 0.015 {
            // Rays into the picture leave a rough surface in all directions it allows. The noise is smoothed over time.
            let turn = grain * 6.2831853;
            let spread = vec3<f32>(cos(turn), 0.0, sin(turn)) * tilt * 0.8 * fract(grain * 7.13);
            var way = reflect(-view, normalize(shown + spread));
            way.y = max(way.y, 0.01);
            way = normalize(way);
            let seen = on_screen(input.position, way, fract(grain * 3.7));
            // Far away and straight down there is nothing to see of it.
            let near_enough = smoothstep(100.0, 70.0, distance) * smoothstep(0.021, 0.035, share);
            if rays_mirror() && seen.share < 0.98 && near_enough > 0.0 {
                // The waves move the surface up and down, the rays only know it at rest.
                let above = input.position + vec3<f32>(0.0, 0.03 + 0.3 * open * saturate(wave_height), 0.0);
                let beyond = ray_mirror(above, way, input.screen, share * (1.0 - seen.share));
                reflected = mix(reflected, beyond.color, beyond.share * near_enough);
            }
            reflected = mix(reflected, seen.color, seen.share);
        }
    }
    let diffuse = body + near * 0.10;
    reflected = mix(diffuse, reflected, mirror * mix(0.22, 1.0, clear_sky));

    // ---- What shines through ----
    var color: vec3<f32>;
    var alpha = 1.0;
    var deep = 3.0;
    // How far the straight view ray goes on under water.
    var way = 3.0;
    if water_quality == 0u {
        color = body;
        alpha = mix(0.80, 1.0, share);
    } else {
        // Straight on nothing moves, so blocks under water stay where they are. Only the waves bend the picture.
        let straight = behind_at(input.screen);
        way = length(straight.position - input.position);
        var floor_seen = straight;
        if lying {
            let flat_way = refract(-view, vec3<f32>(0.0, 1.0, 0.0), 1.0 / WATER_INDEX);
            let broad = mix(ripple.slope, ripple.broad, 0.90) * 1.35;
            let bent_way = refract(-view, normalize(vec3<f32>(-broad.x, 1.0, -broad.y)), 1.0 / WATER_INDEX);
            let moved = behind_at(screen_of(straight.position + (bent_way - flat_way) * min(way, 9.0)));
            // Not the things in front of the water, nor those that stand above it.
            if dot(moved.position, -view) > distance - 0.05 && (moved.sky || moved.position.y < input.position.y + 0.05) { floor_seen = moved; }
        }
        var path = select(clamp(length(floor_seen.position - input.position), 0.0, 90.0), 90.0, floor_seen.sky);
        deep = select(max(input.position.y - floor_seen.position.y, 0.0), 90.0, floor_seen.sky);
        if !lying {
            // Falling water is a block thick, whatever lies behind it, and full of small bubbles.
            path = min(path, 1.2);
            deep = 0.0;
        }
        // A thin sheet refracts scenery behind it. The translucent pass
        // still supplies the pool and other sheets missing from opaque depth.
        var picture = floor_seen.color;
        if !lying {
            let wet = smoothstep(0.25, 0.82, white);
            let bend = normal - input.normal;
            let refracted = behind_at(screen_of(input.position - view * 1.15 - bend * 0.88));
            let valid = refracted.sky || dot(refracted.position, -view) > distance + 0.03;
            // The lip carries a thick, continuous roll of water. As it
            // stretches, clear streaks open between the aerated strands.
            let roll = tracked * smoothstep(0.8, 2.4, turn.height)
                * (1.0 - smoothstep(1.6, 4.5 + wet, plunge));
            let tint = mix(0.65 + 0.17 * air + 0.15 * wet, 0.98, roll);
            let fresh = body + light.total * vec3<f32>(0.052, 0.103, 0.12) * roll;
            picture = mix(select(straight.color, refracted.color, valid), fresh, tint);
            alpha = mix(0.81 + 0.09 * air + 0.13 * wet, 0.99, roll);
        }
        if lying && !floor_seen.sky { picture *= floor_light(floor_seen.position, deep, light, near, sea); }
        // Light came down through the water before it came back up to the eye.
        // Preserve the colour of the bank in ankle-deep water. As the
        // bottom recedes, red falls away first and the basin goes dark.
        let basin = smoothstep(0.45, 5.2, deep) * sky_access;
        let clear = exp(-loss * (path + deep * (0.32 + 0.84 * basin)) - murk * path);
        let filled = 1.0 - exp(-(loss * 0.45 + 0.085) * path);
        color = picture * clear + body * filled * (1.0 - 0.66 * basin);
        // Lime scatters the light back long before the floor does, so even a shallow pool is turquoise.
        let lime = lime_in(input);
        if lime > 0.0 && lying {
            color = mix(color, light.total * vec3<f32>(0.075, 0.47, 0.45), lime * 0.52 * (1.0 - exp(-0.9 * path)));
        }
        // The river of a garden glows from within and is still clear at its banks.
        if garden > 0.0 && lying {
            color = mix(color, glow * vec3<f32>(0.030, 0.40, 0.37), garden * 0.50 * (1.0 - exp(-0.55 * path)));
        }
    }

    // Light that enters the back of a wave leaves through its crest, greener than the deep because it went a shorter way.
    let against = pow(saturate(dot(-view, normalize(vec3<f32>(from_light.x, 0.12, from_light.z)))), 3.0);
    // High seas approach the full light, they don't hit it: a flat top would show as a patch with an edge.
    let lifted = max(0.30 + ripple.height * 2.6 + dot(ripple.slope, -ahead) * 1.6, 0.0);
    let crest = select(lifted, 1.0 - 0.45 * exp((0.55 - lifted) / 0.45), lifted > 0.55);
    {
        let thin = own * mix(vec3<f32>(1.0), vec3<f32>(1.5, 1.6, 1.30), open);
        let through = sun_light * (0.35 + 2.2 * against) + light.clouds.sky * input.light.y * 0.8;
        color += through * thin * crest * crest * 1.05 * smoothstep(0.2, 2.0, deep);
        // The lamps of the Inner Earth shine from above, so there the light only shifts between crests and troughs.
        color += climate[C_CEILING].rgb * own * (crest * crest - 0.12) * 0.9 * smoothstep(0.2, 2.0, deep);
    }
    color = mix(color, reflected, share);

    // ---- Foam ----
    if water_foam && water_quality > 0u {
        var foam = 0.0;
        var pale = light.total + vec3<f32>(0.01);
        if lying {
            let threads = lace(p.xz + ripple.slope * 0.8);
            // A thin torn seam where the water meets something, moving in and out. Still pools have next to none.
            let lap = 0.20 + 0.08 * sin(frame.time * 0.8 + dot(p.xz, vec2<f32>(0.31, 0.23))) + ripple.height * 0.3;
            let shore = 1.0 - smoothstep(0.0, max(lap * mix(0.7, 2.4, open), 0.04), way);
            foam = shore * smoothstep(0.16, 0.55, threads + shore * 0.25) * mix(0.45, 1.0, open);
            // White horses, in a storm only.
            // They break where the crests are, and trail torn threads behind.
            let breaking = smoothstep(0.75, 1.05, crest * 0.85 + (threads - 0.35) * 0.55);
            foam = max(foam, climate[C_WAVES].w * saturate(wave_height) * breaking * (0.35 + 0.65 * threads));
            let streaks = textureSampleLevel(noise, noise_sampler, p.xz * 0.23, 0.0).g;
            foam = max(foam, rushing * smoothstep(0.62, 0.95, streaks) * 0.6);
            if impact > 0.0 {
                let r = length(fall.outward);
                let current = fall.outward / max(r, 0.12);
                let churn_at = p.xz - current * (0.22 * sin(impact_phase(r, p.xz)));
                let eddies = lace(churn_at + vec2<f32>(0.31, 0.23) * sin(frame.time + r));
                let edge = r + 1.15 * (eddies - 0.45);
                let churn = 1.0 - smoothstep(0.1, 0.6 + force * 3.2, edge);
                let pulse = impact_phase(r, p.xz);
                let breaker = smoothstep(0.15, 0.96, sin(pulse + 1.35 * (threads - 0.4)));
                let burst = sin(pulse * 0.59 + dot(p.xz, vec2<f32>(1.3, -0.78)) + frame.time * 2.4);
                let flecks = smoothstep(0.24, 0.83, threads + streaks * 0.24 + 0.18 * burst);
                let rim = (1.0 - smoothstep(2.0, 6.0, r)) * breaker * (0.095 + 0.905 * flecks);
                foam = max(foam, impact * saturate(churn * (0.55 + eddies) + 0.66 * rim * saturate(wave_height)));
            }
        } else {
            // Thin water between the ropes is clear, the ropes are full of air.
            let spray = smoothstep(0.37, 0.88, white);
            foam = 0.02 + air * (0.08 + 0.86 * spray);
            if force > 0.0 && water_quality > 1u {
                let lift = 0.5 + 0.3 * sin((p.x + p.z) * 2.7 + frame.time * 3.2) + 0.2 * (white - 0.5);
                let froth = 1.0 - smoothstep(0.05, 0.45 + 2.4 * lift, p.y - fall.foot);
                foam = max(foam, force * froth);
            }
            pale = pale * round_ * vec3<f32>(0.86, 0.97, 1.0) * (0.72 + 0.45 * smoothstep(0.40, 0.95, white)) + body * 0.35;
        }
        color = mix(color, pale * 0.80, saturate(foam) * 0.88);
    }

    // ---- The sun's road ----
    {
        // Behind clouds the sun and the moon have no disc to mirror, only a bright place in the sky.
        let disc = select(climate[C_BELT].w, climate[C_GLOW].w, climate[C_SUN_COLOR].w > 0.5);
        var shine = min(glitter(normal, view, from_light, ripple.lost), 24.0);
        if water_quality > 1u && shine > 0.02 { shine *= mix(1.0, sparks(p.xz, along, across), smoothstep(0.02, 0.30, shine)); }
        color += sun_light * shine * climate[C_TOP].w * saturate(0.03 + disc) * mirror * clear_sky;
        // While the light of the day hands over to that of the night both are dark, but the sun still stands on the horizon.
        let sun = climate[C_SUN].xyz;
        let day = select(0.0, luma(climate[C_LIGHT].rgb), climate[C_SUN_COLOR].w > 0.5);
        let dusk = climate[C_GLOW].w * climate[C_TOP].w * smoothstep(-0.05, 0.02, sun.y) * (1.0 - smoothstep(0.0, 0.40, day)) * smoothstep(0.5, 0.95, input.light.y);
        if dusk > 0.01 {
            var last = min(glitter(normal, view, normalize(vec3<f32>(sun.x, max(sun.y, 0.02), sun.z)), ripple.lost), 24.0);
            if water_quality > 1u && last > 0.02 { last *= mix(1.0, sparks(p.xz, along, across), smoothstep(0.02, 0.30, last)); }
            color += climate[C_SUN_COLOR].rgb * last * dusk * mirror * light.clouds.sun;
        }
        if climate[C_CEILING].r > 0.0 {
            color += climate[C_CEILING].rgb * min(glitter(normal, view, vec3<f32>(0.520, 0.720, 0.460), ripple.lost + 0.01), 8.0) * 0.6 * mirror;
        }
    }
    if turn.share > 0.0 {
        // Carry the falling pattern across the lip and out over the pool.
        let rim = pow(1.0 - facing, 3.0);
        let pale = light.total * vec3<f32>(0.80, 0.94, 1.0);
        let bubbles = smoothstep(0.32, 0.86, white);
        let clear = body + light.total * vec3<f32>(0.025, 0.084, 0.11);
        let gloss = mix(clear, reflected, 0.04 + 0.08 * rim);
        var curved = mix(gloss, pale, (0.06 + 0.27 * bubbles) * select(0.15, 1.0, water_foam));
        if turn.landing {
            let outward = turn.normal.xz / max(length(turn.normal.xz), 0.01);
            let foam_at = p.xz - outward * turn.rise;
            let roll = lace(foam_at + outward * (0.31 * sin(frame.time * 2.2 + dot(p.xz, vec2<f32>(1.31, 1.73)))));
            let churn = smoothstep(0.17, 0.74, roll + 0.26 * bubbles);
            let splash = smoothstep(1.0, 3.2, turn.height);
            curved = mix(curved, mix(clear, pale, select(0.12, 0.48 + 0.46 * churn, water_foam)), splash);
        }
        let edge = turn.share * turn.share * (3.0 - 2.0 * turn.share);
        color = mix(color, curved, edge);
        alpha = mix(alpha, select(0.99, 0.97, turn.landing), edge);
    }
    color += splashes * (light.clouds.sky + light.total * 0.35);
    // A cascade crosses several short treads. Carry one moving veil
    // over the entire run instead of painting a shoreline on each tread.
    let drop = cascade(p, input.normal, input.fluid, distance);
    let cascade_mix = drop.x;
    if cascade_mix > 0.0 && !under {
        let phase = p.y * 1.45 + 0.18 * sin(p.x - p.z) + 4.3 * frame.time;
        let film = veil(drop.y, phase, 0.44, 1.0 / (1.0 + distance * 0.045));
        let froth = smoothstep(0.38, 0.93, film);
        let pale = light.total * vec3<f32>(0.53, 0.70, 0.79);
        let sheet = body + light.total * vec3<f32>(0.016, 0.062, 0.088);
        let streak = mix(sheet, pale, 0.055 + select(0.045, 0.31, water_foam) * froth);
        color = mix(color, streak, cascade_mix * 0.99);
        alpha = mix(alpha, 0.89, cascade_mix);
    }
    // A lake holds a rainbow on its surface.
    if lying { color += rainbow_light(input.position, vec3<f32>(0.0, 1.0, 0.0)) * 0.085 * mirror; }
    return vec4<f32>(fogged(color, input.position), alpha);
}

// Looking up from under water: a round window with the whole sky in it, and around it the underside mirrors the deep.
fn water_from_below(input: MaterialInput, view: vec3<f32>, normal: vec3<f32>, ripple: Waves, near: vec3<f32>, transmission: f32) -> vec3<f32> {
    let facing = saturate(dot(normal, view));
    let share = water_fresnel(facing, 1.0 / WATER_INDEX);
    var inside = climate[C_FOG].rgb * 0.9 + near * climate[C_WATER].rgb;
    if water_quality > 1u && share > 0.025 {
        let seen = on_screen(input.position, reflect(-view, normal), moving_noise(input.screen * frame.resolution));
        // Reflections of the bed already include a path through water.
        // Fade noisy intersections into the lake colour at long range.
        let reach = 1.0 - smoothstep(10.0, 28.0, length(input.position));
        inside = mix(inside, seen.color, seen.share * reach * smoothstep(0.025, 0.12, share));
    }
    if share > 0.995 { return fogged(inside, input.position); }
    let out_way = refract(-view, normal, WATER_INDEX);
    let shift = ripple.slope * 0.35 / (1.0 + length(input.position) * 0.12);
    let outside = behind_at(input.screen + shift);
    var above = outside.color;
    if outside.sky && climate[C_SURFACE].x > 0.0 {
        let body = saturate(dot(out_way, climate[C_LIGHT_FROM].xyz));
        above = mirrored_sky(out_way) + climate[C_LIGHT].rgb * transmission * (smoothstep(0.996, 0.999, body) * 6.0 + pow(body, 60.0) * 0.8);
    }
    return fogged(mix(above, inside, share), input.position);
}
