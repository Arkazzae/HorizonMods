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

// A refracted ray can leave the sheet over an adjacent rock. Never
// project a foreground object onto water in front of its silhouette.
fn sheet_background(p: vec3<f32>, view: vec3<f32>, depth: f32, fallback: vec3<f32>) -> vec3<f32> {
    let bed = behind_at(screen_of(p));
    return select(fallback, bed.color, bed.sky || dot(bed.position, -view) > depth);
}

// Air gets into the folds as the sheet accelerates. Bend the fine
// filaments around the larger cords in travel-time coordinates.
fn veil_warp(q: vec2<f32>) -> vec2<f32> {
    return textureSampleLevel(noise, noise_sampler, q * vec2<f32>(0.094, 0.036), 0.0).rg - 0.5;
}

fn veil(side: f32, phase: f32, breakup: f32, detail: f32) -> f32 {
    let q = vec2<f32>(side, phase);
    return veil_air(q, veil_warp(q), breakup, detail);
}

fn veil_air(q: vec2<f32>, sweep: vec2<f32>, breakup: f32, detail: f32) -> f32 {
    let at = q + sweep * vec2<f32>(0.34 + 0.52 * breakup, 1.35);
    let fold = textureSampleLevel(noise, noise_sampler, at * vec2<f32>(0.22, 0.046), 0.0).rb;
    let cord = textureSampleLevel(noise, noise_sampler, at * vec2<f32>(0.68, 0.11), 0.0).rgb;
    let beads = textureSampleLevel(noise, noise_sampler, at * vec2<f32>(1.32, 0.48), 0.0).gb - 0.5;
    let airy = dot(vec4<f32>(fold, cord.gb), vec4<f32>(0.44, 0.17, 0.25, 0.14));
    return saturate(airy + 0.16 * sweep.y + (0.08 + 0.21 * breakup) * (beads.x + 0.58 * beads.y) * detail);
}

// A parcel carries thickness, surface slopes and curvature together.
// Keep the wavelength independent of the local speed. Scaling a phase
// that includes elapsed time would shear the pattern at a change of slope.
fn sheet_wave(q: vec2<f32>, breakup: f32, detail: f32) -> vec4<f32> {
    let spill = veil_warp(q);
    // A broad undulation sets the course. Much thinner, faster
    // ripples break its reflection into separate glints.
    let uv = q * vec2<f32>(1.0, 0.189) + spill * vec2<f32>(0.36, 0.22);
    let wide = textureSampleLevel(sheet, noise_sampler, uv * 0.19, 0.0) - 0.5;
    let fine = textureSampleLevel(sheet, noise_sampler, uv * vec2<f32>(1.12, 1.31)
        + wide.xy * 0.081 + vec2<f32>(0.034, 0.081) * frame.time, 0.0) - 0.5;
    let wave = 0.67 * wide + (0.76 + 0.46 * spill.x) * detail * fine;
    let beads = veil_air(q, spill, breakup, detail) - 0.5;
    return vec4<f32>(wave.xy, 0.25 * wave.z + beads, wave.a);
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
    var color = behind_at(input.screen).color * vec3<f32>(0.78, 0.87, 0.90);
    color = mix(color, light.total * vec3<f32>(0.60, 0.68, 0.71), 0.036 + 0.23 * threads);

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
    var run = Runoff();
    run.edge = 1.0;
    if !under && water_quality > 0u {
        run = water_runoff(p, input.normal, distance);
        if run.edge <= 0.001 { discard; }
    }
    var fall = Fall();
    var turn = Turn();
    if !under && water_quality > 1u {
        if distance < 62.0 {
            set_surface(input.normal, 1.0, select(1.0, 0.5, lying));
        }
        if distance < 58.0 {
            fall = fall_at(p - input.normal * select(0.10, 0.0, lying));
        }
        turn = liquid_turn(p, input.normal, distance, false);
        if turn.cut { discard; }
    }
    let tracked = 1.0 - smoothstep(28.0, 36.0, distance);
    let plunge = turn.plunge;
    let rapid = length(run.chute);
    let breakup = mix(mix(0.5, smoothstep(0.0, 6.5, plunge), tracked), 0.30, rapid);
    let force = smoothstep(1.0, 12.0, fall.drop) * (1.0 - smoothstep(48.0, 58.0, distance));
    let radius = length(fall.outward);
    let outward = fall.outward / max(radius, 0.18);
    let impact = force * (1.0 - smoothstep(0.44, 1.38, abs(p.y - fall.foot)));
    let landing = select(0.0, turn.share * smoothstep(0.8, 4.5, turn.height), turn.landing);
    let air = 0.023 + 0.45 * breakup;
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
    // The visible fall field also works beyond the simulated patch.
    // Inside it, turn the outward surge along the actual banks.
    let distant = smoothstep(17.0, 23.0, distance);
    let surge = impact * (1.0 - smoothstep(0.1, 4.8, radius));
    let velocity = run.velocity + outward * (2.1 * surge * distant);
    let rushing = max(rapid, smoothstep(0.08, 1.65, length(velocity)));
    let turbulence = max(rushing, max(surge, max(run.foam, landing)));
    var parcel = vec4<f32>(0.0, 0.0, 0.5, 0.5);
    var white = 0.0;
    var fold = 1.0;
    var compression = 0.0;
    var bend_ray = vec3<f32>(0.0);
    var ramp = p;
    if lying {
        sea.steep *= 1.0 - 0.54 * run.film;
        ripple = waves(p.xz, sea, along, across, water_quality > 1u);
        if impact > 0.0 { ripple = impact_waves(ripple, fall.outward, impact, p.xz); }
        if !under && input.normal.y > 0.9 && water_quality > 0u {
            let rings = rain_ripples(input.position, input.light.y, distance) * (1.0 - rushing);
            ripple.slope += rings.xy;
            splashes = rings.z;
        }
        if turbulence > 0.001 || run.bank > 0.0 || climate[C_WAVES].w > 0.0 {
            let drift = velocity + WAVE_WIND * (0.19 * (1.0 - rushing));
            parcel = drift_water(p.xz - ripple.broad * 0.36, drift, length(along), select(0.0, max(run.foam, surge), water_foam));
            // Small transverse ripples catch the sky on the forward face.
            let along_flow = velocity / max(length(velocity), 0.2);
            let push = along_flow * (run.front * 0.32 + 0.11 * run.bank);
            let chop = (parcel.xy * (turbulence * 0.43 + run.foam * 0.19) - push) * wave_height;
            ripple.slope += chop;
            ripple.broad += chop * 0.52;
            ripple.lost += turbulence * 0.007;
            ripple.height += run.lift;
        }
        let lean = run.slope - ripple.slope;
        normal = normalize(vec3<f32>(lean.x, 1.0, lean.y)) * sign(input.normal.y);
    }
    let curtain = max(rapid, select(1.0, turn.share * (1.0 - landing), lying));
    if curtain > 0.0 {
        var flow = select(p, turn.position, turn.share > 0.0);
        if turn.jet > 0.0 {
            // Both perpendicular quads see the same point on the stream.
            // Carry the cords around that cylinder instead of folding
            // their phase in a chevron along the shared block edge.
            let center = floor(p.xz - input.normal.xz * 0.10) + 0.5;
            let point = center + turn.radial * 0.39;
            flow = mix(flow, vec3<f32>(point.x, p.y, point.y), turn.jet);
        }
        // Measure travel down the whole staircase, including the
        // horizontal part of each step in the falling sheet's phase.
        let downhill = run.chute / max(rapid, 1e-6);
        // Intersect the eye ray with the tangent plane of the run so
        // a single cord does not zigzag on every horizontal tread.
        let cosine = dot(view.xz, downhill) + view.y;
        let shift = (run.plane - p.y - dot(p.xz, downhill)) / max(0.12, cosine);
        ramp = p + view * (clamp(shift, -2.0, 2.0) * smoothstep(0.035, 0.22, cosine));
        let step_phase = ramp.y - dot(ramp.xz, downhill) + frame.time * 3.46;
        let phase = select(falling_phase(flow.y, plunge), step_phase, rapid > 0.0);
        let transverse = dot(ramp.xz, vec2<f32>(downhill.y, -downhill.x));
        let lane = select(flow.x + flow.z, transverse, rapid > 0.0);
        let bend = sin(phase * 1.37 + sin(phase * 0.71 + lane));
        let side = lane + 0.052 * bend * max(breakup, rapid);
        let detail = 1.0 - smoothstep(0.012, 0.11, pixel);
        var wave = sheet_wave(vec2<f32>(side, phase), breakup, detail);
        // Beyond the scanned volume the lip height is unknown. Blend
        // samples, never the phases, so crossing it cannot reverse flow.
        if tracked < 1.0 && plunge > 0.0 && rapid == 0.0 {
            wave = mix(sheet_wave(vec2<f32>(side, falling_phase(flow.y, 0.0)), breakup, detail), wave, tracked);
        }
        compression = wave.a;
        white = saturate(0.5 + wave.z + 0.27 * compression);
        let radial = vec3<f32>(turn.radial.x, 0.0, turn.radial.y);
        let rounded = mix(normal, radial, turn.roundness);
        let arc = mix(rounded, turn.normal, turn.share);
        let curved = normalize(mix(arc, vec3<f32>(downhill.x, 1.12 + 0.98 * run.jump, downhill.y), rapid));
        let lateral = normalize(vec3<f32>(curved.z, 0.0, -curved.x) + vec3<f32>(1e-5, 0.0, 0.0));
        let uphill = cross(curved, lateral);
        let tilt = -wave.xy * vec2<f32>(2.46, 1.45 + 0.87 * rapid);
        normal = normalize(curved + (lateral * tilt.x + uphill * tilt.y) * curtain);
        bend_ray = normal - curved;
        fold = clamp(1.0 + 0.84 * wave.z, 0.68, 1.32);
        ripple.lost = mix(ripple.lost, 0.003 + 0.017 * air + 0.016 * (1.0 - detail), curtain);
    }
    if run.cap.w > 0.0 {
        normal = normalize(mix(normal, run.cap.xyz, 0.85 * run.cap.w));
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
    // A fast stream still reflects a broken image, especially at grazing angles.
    let clear_sky = smoothstep(0.20, 0.88, input.light.y);
    let mirror = mix(1.0 - 0.39 * turbulence, 0.94 - air * 0.41, curtain);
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
    let cap = max(run.cap.w, select(turn.share, 0.0, turn.landing));
    let coverage = max(cap, select(1.0, rapid, lying));
    var color: vec3<f32>;
    let alpha = select(1.0, mix(0.80, 1.0, share), water_quality == 0u);
    var deep = 3.0;
    var ground = vec3<f32>(0.0);
    if water_quality == 0u {
        color = body;
    } else if coverage >= 1.0 {
        // A full sheet resolves its own background below.
        color = body;
        if run.edge < 1.0 { ground = behind_at(input.screen).color; }
    } else {
        // Straight on nothing moves, so blocks under water stay where they are. Only the waves bend the picture.
        let straight = behind_at(input.screen);
        ground = straight.color;
        let way = length(straight.position - input.position);
        var floor_seen = straight;
        // A vertical face always has full coverage above. Only a
        // horizontal surface can expose the bed through the pool.
        let flat_way = refract(-view, vec3<f32>(0.0, 1.0, 0.0), 1.0 / WATER_INDEX);
        let broad = mix(ripple.slope, ripple.broad, 0.90) * 1.35 - run.slope * 0.68;
        let bent_way = refract(-view, normalize(vec3<f32>(-broad.x, 1.0, -broad.y)), 1.0 / WATER_INDEX);
        let moved = behind_at(screen_of(straight.position + (bent_way - flat_way) * min(way, 9.0)));
        // Not the things in front of the water, nor those that stand above it.
        if dot(moved.position, -view) > distance - 0.05 && (moved.sky || moved.position.y < input.position.y + 0.05) { floor_seen = moved; }
        let path = select(min(length(floor_seen.position - input.position), 90.0), 90.0, floor_seen.sky);
        deep = select(max(input.position.y - floor_seen.position.y, 0.0), 90.0, floor_seen.sky);
        var picture = floor_seen.color;
        if !floor_seen.sky { picture *= floor_light(floor_seen.position, deep, light, near, sea); }
        // Light came down through the water before it came back up to the eye.
        // Preserve the colour of the bank in ankle-deep water. As the
        // bottom recedes, red falls away first and the basin goes dark.
        let basin = smoothstep(0.45, 5.2, deep) * sky_access;
        let clear = exp(-loss * (path * mix(0.63, 1.0, basin) + deep * (0.30 + 0.86 * basin)) - murk * path);
        let filled = 1.0 - exp(-(loss * 0.45 + 0.085) * path);
        color = picture * clear + body * filled * (1.0 - 0.66 * basin);
        // Lime scatters the light back long before the floor does, so even a shallow pool is turquoise.
        let lime = lime_in(input);
        if lime > 0.0 {
            color = mix(color, light.total * vec3<f32>(0.075, 0.47, 0.45), lime * 0.52 * (1.0 - exp(-0.9 * path)));
        }
        // The river of a garden glows from within and is still clear at its banks.
        if garden > 0.0 {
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
    // Transmit one distorted image through the entire sheet. Measure
    // the optical path inside the fluid, not all the way to a distant
    // cliff. At the lip the turning sheet still hides its supporting rock.
    if coverage > 0.0 && water_quality > 0u {
        let start = select(input.position, ramp - frame.camera_position, rapid > 0.0);
        let ray = refract(-view, normal, 1.0 / WATER_INDEX);
        let path = fold * (1.24 - 0.54 * breakup) / max(0.56, -dot(normal, ray));
        // Exit through the back of the folded sheet. The two
        // interfaces bend in opposite directions around a crest.
        let exit = start + (ray - bend_ray * 0.60) * path * 1.63;
        // Short optical paths preserve the stone's colour. Light
        // scattered in the roll obscures the ledge just below the lip.
        let clear = exp(-path * (0.45 * loss + 0.096 + 0.39 * air));
        let roll = smoothstep(1.7, 3.2, turn.height) * (1.0 - smoothstep(1.2, 5.7, plunge)) * tracked;
        let volume = light.total * vec3<f32>(0.044, 0.084, 0.104) * (0.65 + 0.81 * white);
        // A bundle of diverging rays spreads along the current.
        // On a slope it samples both sides of a submerged step.
        let spread = vec3<f32>(run.chute.x, -1.0, run.chute.y) * (0.12 + 0.24 * rapid);
        let through = sheet_background(exit - spread, view, distance, volume)
                    + sheet_background(exit + spread, view, distance, volume);
        let tint = mix(through * (0.5 * clear), volume, mix(0.25 + 0.26 * air, 0.87, max(cap, roll)));
        // A compressed crest presents small facets to the sky. Let
        // their reflection break up as each ripple turns away.
        let crests = smoothstep(0.08, 0.46, compression);
        let facet = saturate(dot(bend_ray, from_light) + 0.29);
        let sheen = crests * (0.12 + 0.52 * facet);
        // Even in a cloud shadow the upper hem of a thin sheet
        // receives diffuse skylight. Scale it by the opening above.
        let sky = climate[C_SKY_LIGHT].rgb * clear_sky;
        let scatter = (0.086 * sky + light.total * (0.007 + 0.053 * air)) * smoothstep(0.23, 0.93, white);
        let stream = tint + scatter;
        color = mix(color, mix(stream, reflected + 0.31 * sky, sheen), coverage);
    }
    color = mix(color, reflected, share);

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
    // Thin water on stone darkens and lenses the bed. The contact line
    // tapers into the dry floor instead of leaving a row of vertical faces.
    if lying && run.film > 0.0 {
        color = mix(color, color * vec3<f32>(0.85, 0.90, 0.92) + reflected * (0.017 + 0.09 * run.front), run.film * (1.0 - rapid));
    }
    // White water is produced by breakup, impingement and compression.
    // Resolve the small bubbles only on top of the moving aerated volume.
    if water_foam && water_quality > 0u {
        let pale = (light.total + vec3<f32>(0.006)) * vec3<f32>(0.76, 0.89, 0.94);
        var foam = 0.0;
        var flecks = parcel.w;
        if lying {
            let froth = parcel.z;
            let wet = smoothstep(0.25, 0.79, froth);
            let plume = surge * (1.0 - smoothstep(0.0, 1.8, radius));
            let dam = run.bank * rushing * (0.45 + 0.42 * smoothstep(0.0, 0.13, run.lift));
            let load = saturate(max(run.foam * 1.53 + 0.48 * dam, max(plume, landing * 0.75)));
            let blown = smoothstep(0.56, 0.91, froth + 0.19 * parcel.x);
            let wake = saturate(1.9 * run.foam + 0.35 * surge + 0.32 * rushing * (run.bank + run.film));
            let fringe = smoothstep(0.61, 1.06, load + 0.78 * (froth - 0.28));
            foam = load * (0.07 + 0.28 * flecks) + fringe * (0.12 + 0.28 * wet + 0.36 * flecks) + 0.48 * wake * blown;
            // Sheltered water has no white outline. Waves leave broken
            // flecks against solid banks and on the crests in a storm.
            let breaker = smoothstep(0.54, 1.0, crest + 0.41 * (froth - 0.5));
            let breakers = climate[C_WAVES].w * saturate(wave_height) * breaker;
            let shore = run.bank * smoothstep(0.055, 0.25, ripple.height + 0.08 * open + 0.14 * rushing);
            foam = max(foam, max(shore, breakers) * wet * (0.22 + 0.67 * flecks));
        }
        if curtain > 0.0 {
            let spray = smoothstep(0.29, 0.84, white);
            let strands = air * smoothstep(0.48, 1.06, white + 0.40 * compression) * (0.31 + 0.36 * fold);
            let height = max(0.0, p.y - fall.foot);
            let boil = force * (1.0 - smoothstep(0.05, 0.44 + 2.45 * white * white, height));
            let roll = smoothstep(0.0, 0.62, height);
            foam = mix(foam, max(strands, (1.0 - rapid) * max(landing, boil) * mix(0.92, 0.45 + 0.51 * spray, roll)), curtain);
            flecks = mix(flecks, white, curtain);
        }
        // Both sides of the collision share one volume of churned water.
        // Measure from the footprint, with bubbles rising out of the pool.
        // This keeps the straight mesh joint out of the optical boundary.
        let foot = max(0.0, p.y - fall.foot);
        if force > 0.0 && radius < 1.7 && foot < 2.5 {
            // The pool and the falling faces must sample the same
            // parcel along a sightline, including at a diagonal corner.
            var pos = p;
            var shell = 0.0;
            if fall.isolated {
                let stretch = vec3<f32>(1.0, 1.45, 1.0);
                let center = vec3<f32>(fall.axis.x, fall.foot + 0.14, fall.axis.y);
                let offset = (p - center) * stretch;
                let ray = view * stretch;
                let mid = -dot(ray, offset) / dot(ray, ray);
                let near = offset + ray * mid;
                let h = 0.90 - dot(near, near);
                let t = mid + sqrt(max(h, 0.0) / dot(ray, ray));
                shell = smoothstep(-0.15, 0.39, h) * smoothstep(-0.21, 0.06, t)
                    * (1.0 - smoothstep(0.52, 1.32, radius));
                pos += view * mix(mid, t, 0.24);
            }
            let rise = pos.y - fall.foot;
            let whirl = vec2<f32>(0.62, -0.75) * rise;
            let at = pos.xz + whirl + vec2<f32>(0.16, 0.29) * frame.time;
            let curl = textureSampleLevel(noise, noise_sampler, at * 0.72, 0.0).rg;
            let beads = textureSampleLevel(noise, noise_sampler, (pos.xz - whirl) * 2.85 + curl * 0.64 - frame.time * 0.72, 0.0).rb;
            let foamlet = dot(curl - 0.5, vec2<f32>(0.44, 0.32)) + dot(beads - 0.5, vec2<f32>(0.34, 0.24));
            let span = length(vec2<f32>(radius, foot * 0.73)) - 0.64 * foamlet;
            let core = smoothstep(0.12, 0.64, force) * max(shell, 1.0 - smoothstep(0.31, 0.96, span));
            foam = mix(foam, 0.58 + foamlet * 1.24, core);
            flecks = mix(flecks, 0.31 + 1.25 * foamlet, core);
            color = mix(color, body + pale * 0.25, core);
        }
        let foam_cover = saturate(foam);
        let scatter = mix(body * 1.4, pale * (0.70 + 0.33 * flecks), 0.54 + 0.44 * foam_cover);
        color = mix(color, scatter, foam_cover);
    }
    color += splashes * (light.clouds.sky + light.total * 0.35);
    if run.front > 0.0 {
        // Grazing light on the meniscus outlines the moving front.
        let glint = pow(run.front, 3.0) * (0.075 + 0.34 * pow(1.0 - facing, 3.0));
        color = mix(color, light.total * vec3<f32>(0.73, 0.83, 0.87), glint);
    }
    // A lake holds a rainbow on its surface.
    if lying { color += rainbow_light(input.position, vec3<f32>(0.0, 1.0, 0.0)) * 0.085 * mirror; }
    // The dry bed in the opaque buffer already includes the air path.
    return vec4<f32>(mix(ground, fogged(color, input.position), run.edge), alpha);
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
