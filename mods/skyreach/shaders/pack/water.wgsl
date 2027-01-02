// Water, worked out the way light really meets it:
//   - the surface is a sum of waves (waves.wgsl, ripples.wgsl), and what is too small for a pixel makes it rougher,
//   - Fresnel's equations split light into what is mirrored and what goes in,
//   - what goes in bends, loses its red first (Beer and Lambert's law) and picks up the colour of the water on the way,
//   - the floor is covered with the light the waves gather,
//   - the sun is mirrored by many small facets at once, which makes the glittering road below it.

override water_mirror: bool = false;
override water_foam: bool = true;

const WATER_INDEX: f32 = 1.333;
const UP: vec3<f32> = vec3<f32>(0.0, 1.0, 0.0);

// What the water scatters back, what it does to the light that crosses it, and its foam.
const LAKE: vec3<f32> = vec3<f32>(0.010, 0.040, 0.056);
const LIME: vec3<f32> = vec3<f32>(0.075, 0.47, 0.45);
const BACKLIT: vec3<f32> = vec3<f32>(1.5, 1.6, 1.30);
const SHEET: vec3<f32> = vec3<f32>(0.044, 0.084, 0.104);
const STREAM_FOAM: vec3<f32> = vec3<f32>(0.62, 0.81, 0.86);
const FOAM: vec3<f32> = vec3<f32>(0.76, 0.89, 0.94);
const MENISCUS: vec3<f32> = vec3<f32>(0.73, 0.83, 0.87);
const WET: vec3<f32> = vec3<f32>(0.85, 0.90, 0.92);
const FILM: vec3<f32> = vec3<f32>(0.78, 0.87, 0.90);
const THREADS: vec3<f32> = vec3<f32>(0.60, 0.68, 0.71);
const GREY = vec3<f32>(0.25, 0.60, 0.15);
const STORM_FOAM = vec3<f32>(1.27, 1.40, 1.47);
const LEVEL = vec3<f32>(0.5, 0.5, 0.0);
const TURBID: vec3<f32> = vec3<f32>(0.021, 0.045, 0.019);

fn noise_at(q: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(noise, noise_sampler, q, 0.0);
}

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
    let a2 = min(rough, 0.25);
    let nh = saturate(dot(normal, halfway));
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let nv = max(dot(normal, view), 0.04);
    let shadowing = 0.5 / mix(2.0 * facing_light * nv, facing_light + nv, sqrt(a2));
    return a2 / (d * d) * shadowing * facing_light * water_fresnel(dot(view, halfway), WATER_INDEX);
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

// Keep the bed fixed under a level surface. Only the difference between
// the two refracted rays should move it. Compressing the full refraction
// into the viewport curls straight banks towards the bottom of the screen.
fn refracted_bed(input: MaterialInput, view: vec3<f32>, slope: vec2<f32>, straight: Behind) -> Behind {
    let here = input.position;
    let screen = input.screen;
    let depth = clamp(here.y - straight.position.y, 0.0, 6.0);
    if straight.sky || depth <= 0.0 { return straight; }
    let flat = refract(-view, UP, 1.0 / WATER_INDEX);
    let wave = refract(-view, normalize(vec3<f32>(-slope.x, 1.0, -slope.y)), 1.0 / WATER_INDEX);
    // Compare the two hits at the same depth, even at grazing angles.
    let offset = depth * (wave.xz / max(-wave.y, 0.3) - flat.xz / -flat.y);
    let project = frame.projection * frame.view;
    let base = project * vec4<f32>(straight.position, 1.0);
    let delta = project * vec4<f32>(offset.x, 0.0, offset.y, 0.0);
    let shift = screen_uv(base + delta) - screen_uv(base);

    // Dampen only the ripple at the rim. Its reach stays inside the
    // picture without pulling the last row of pixels over the bed.
    let aspect = vec2<f32>(frame.resolution.x / frame.resolution.y, 1.0);
    let room = min(screen, 1.0 - screen) * aspect;
    let limit = 0.02 * smoothstep(0.0, 0.05, min(room.x, room.y));
    let span = shift * aspect;
    let uv = screen + shift * (limit * inverseSqrt(0.0004 + dot(span, span)));
    let bed = behind_at(uv);
    if bed.sky || bed.position.y > here.y || dot(bed.position - here, view) > 0.0 { return straight; }
    return bed;
}

// A refracted ray can leave the sheet over an adjacent rock. Never
// project a foreground object onto water in front of its silhouette.
fn sheet_background(p: vec3<f32>, view: vec3<f32>, depth: f32, fallback: vec3<f32>) -> vec3<f32> {
    let bed = behind_at(screen_uv(frame.projection * frame.view * vec4<f32>(p, 1.0)));
    return select(fallback, bed.color, bed.sky || dot(bed.position, -view) > depth);
}

// How the patterns of a falling sheet are stretched, across and along the fall.
const VEIL_WARP: vec2<f32> = vec2<f32>(0.094, 0.036);
const VEIL_FOLD: vec2<f32> = vec2<f32>(0.22, 0.046);
const VEIL_CORD: vec2<f32> = vec2<f32>(0.68, 0.11);
const VEIL_BEADS: vec2<f32> = vec2<f32>(1.32, 0.48);
const VEIL_SHARES: vec4<f32> = vec4<f32>(0.44, 0.17, 0.25, 0.14);
const SHEET_LONG: vec2<f32> = vec2<f32>(1.0, 0.189);
const SHEET_SPILL: vec2<f32> = vec2<f32>(0.36, 0.22);
const SHEET_FINE: vec2<f32> = vec2<f32>(1.12, 1.31);
const SHEET_DRIFT: vec2<f32> = vec2<f32>(0.034, 0.081);

// Air gets into the folds as the sheet accelerates. Bend the fine
// filaments around the larger cords in travel-time coordinates.
fn veil_warp(q: vec2<f32>) -> vec2<f32> {
    return noise_at(q * VEIL_WARP).rg - 0.5;
}

fn veil(side: f32, phase: f32, breakup: f32, detail: f32) -> f32 {
    let q = vec2<f32>(side, phase);
    return veil_air(q, veil_warp(q), breakup, detail);
}

fn veil_air(q: vec2<f32>, sweep: vec2<f32>, breakup: f32, detail: f32) -> f32 {
    let at = q + sweep * vec2<f32>(0.34 + 0.52 * breakup, 1.35);
    let fold = noise_at(at * VEIL_FOLD).rb;
    let cord = noise_at(at * VEIL_CORD).rgb;
    let beads = noise_at(at * VEIL_BEADS).gb - 0.5;
    let airy = dot(vec4<f32>(fold, cord.gb), VEIL_SHARES);
    return saturate(airy + 0.16 * sweep.y + (0.08 + 0.21 * breakup) * (beads.x + 0.58 * beads.y) * detail);
}

// A parcel carries thickness, surface slopes and curvature together.
// Keep the wavelength independent of the local speed. Scaling a phase
// that includes elapsed time would shear the pattern at a change of slope.
fn sheet_wave(q: vec2<f32>, breakup: f32, detail: f32) -> vec4<f32> {
    let spill = veil_warp(q);
    // A broad undulation sets the course. Much thinner, faster
    // ripples break its reflection into separate glints.
    let uv = q * SHEET_LONG + spill * SHEET_SPILL;
    let wide = textureSampleLevel(sheet, noise_sampler, uv * 0.19, 0.0) - 0.5;
    let fine = textureSampleLevel(sheet, noise_sampler, uv * SHEET_FINE
        + wide.xy * 0.081 + SHEET_DRIFT * frame.time, 0.0) - 0.5;
    let wave = 0.67 * wide + (0.76 + 0.46 * spill.x) * detail * fine;
    let beads = veil_air(q, spill, breakup, detail) - 0.5;
    return vec4<f32>(wave.xy, 0.25 * wave.z + beads, wave.a);
}

// Light on the floor under water: 1 on average, more where waves gather the sun or the light of lamps close to the water.
fn floor_light(position: vec3<f32>, depth: f32, light: Lit, near: vec3<f32>, sea: Sea) -> f32 {
    let all = max(luma(light.total), 1e-3);
    let gathered = saturate(luma(light.direct) / all * 1.15 + luma(near) / all * 0.6);
    if gathered < 0.02 || depth > 26.0 { return 1.0; }
    let from_light = select(climate[C_LIGHT_FROM].xyz, CEILING_FROM, climate[C_CEILING].r > 0.0);
    return mix(1.0, caustics(world(position), depth, from_light, sea), gathered);
}

const CROSS_A: vec2<f32> = vec2<f32>(0.87, -0.63);
const CROSS_B: vec2<f32> = vec2<f32>(1.31, 1.57);
const STILL_PARCEL: vec4<f32> = vec4<f32>(0.0, 0.0, 0.5, 0.5);
const PLUNGE_SHELL: vec3<f32> = vec3<f32>(1.0, 1.45, 1.0);
const PLUNGE_WHIRL: vec2<f32> = vec2<f32>(0.62, -0.75);
const PLUNGE_DRIFT: vec2<f32> = vec2<f32>(0.16, 0.29);
const PLUNGE_CURLS: vec2<f32> = vec2<f32>(0.44, 0.32);
const PLUNGE_BEADS: vec2<f32> = vec2<f32>(0.34, 0.24);

// Short waves lose energy faster than the long swell. The same crests bend
// reflections and refraction and carry flecks of foam out of the plunge pool.
fn impact_waves(w: Waves, outward: vec2<f32>, strength: f32, position: vec2<f32>) -> Waves {
    var result = w;
    let time = frame.time;
    let r = length(outward);
    let amplitude = strength * wave_height * fade_out(2.7, 6.0, r) / (1.0 + r * 0.39);
    let drift = dot(position, CROSS_A);
    let crosswave = 0.68 * sin(drift + time * 1.4)
        + 0.46 * sin(dot(position, CROSS_B) - 1.9 * time);
    let a = 3.4 * r - wave_speed(3.4) * time + crosswave;
    let b = 8.5 * r - wave_speed(8.5) * time + 0.7 * sin(drift * 2.4 - time);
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
    return fade_out(0.09, 0.15, tint.r) * smoothstep(0.62, 0.80, tint.b) * fade_out(1.02, 1.18, tint.b);
}

// How much peat the water carries. Only swamps tint water with so little blue: there it is brown-green and you see no
// further than a few blocks into it.
fn peat_in(tint: vec3<f32>) -> f32 {
    return smoothstep(0.18, 0.24, tint.r / tint.g) * fade_out(0.85, 1.15, tint.b / tint.g);
}

// Where a pixel of the sea lies without its waves, which is all the blocks around it know, and how open the sea is there.
// Distant water has nothing hidden in its colour. There only its level tells the sea.
fn sea_at(input: MaterialInput) -> vec4<f32> {
    let here = input.position;
    var p = world(here);
    var open = 0.25 + 0.25 * sea_state();
    var far = 1.0;
    if sea_known() {
        open = sea_open(input.shaded_tint.rgb);
        let still = input.material != M_WATER_FLOW && abs(input.normal.y) > 0.35 && abs(p.y - SEA_LEVEL) < 8.0;
        // The smallest mark is 1/63. Anything below that is the rounding of a colour without one, as on a stream.
        if still && open > 0.004 { p.y = SEA_LEVEL - 0.111; }
        far = smoothstep(0.86, 0.98, sea_rim(here));
    }
    let level = select(0.0, 1.0, abs(p.y - SEA_LEVEL) < 0.25);
    return vec4<f32>(p, select(level * open, mix(open, level, far), sea_known()));
}

// Wrinkles and threads of foam on the streams and the sea of Hydroflow, see river_map.wgsl. Ponds as high as the sea have
// none.
fn streams_seen(p: vec3<f32>, distance: f32, open: f32) -> vec3<f32> {
    let at = (p.xz - river_corner(frame.camera_position)) / RIVER_TEXEL - 0.5;
    let i = u32(at.y) * RIVER_TEXELS + u32(at.x);
    let f = fract(at);
    let map = mix(mix(unpack4x8unorm(river_map[i]), unpack4x8unorm(river_map[i + 1u]), f.x),
                  mix(unpack4x8unorm(river_map[i + RIVER_TEXELS]), unpack4x8unorm(river_map[i + RIVER_TEXELS + 1u]), f.x), f.y);
    return (map.xyz - LEVEL) * (step(abs(p.y - 62.89 - 255.0 * map.w), 1.7) * fade_out(94.0, 122.0, distance)
        * saturate(600.0 * map.w + 8.0 * open));
}

// Water a finger deep that runs over stone: the stone shows through, a little darker, under bright threads.
fn water_film(input: MaterialInput) -> vec4<f32> {
    let here = input.position;
    let levels = input.light;
    let screen = input.screen;
    let face = input.normal;
    let p = world(here);
    let distance = length(here);
    let view = -here / max(distance, 1e-3);
    let lying = abs(face.y) > 0.5;
    let detail = 1.0 / (1.0 + distance * 0.045);
    let t = frame.time;
    // Along the wall and down it, or across the top.
    let at = select(vec2<f32>((p.x + p.z) * 1.7, p.y * 1.5 + t * 1.9), p.xz * 1.7 + vec2<f32>(t * 0.21, -t * 0.16), lying);
    let strand = veil(at.x, at.y, 0.35, detail);
    let bump = vec2<f32>(veil(at.x + 0.1, at.y, 0.35, detail), veil(at.x, at.y + 0.2, 0.35, detail)) - strand;
    let tilt = -bump * select(1.4, 0.7, lying) * detail;
    let bend = select(vec3<f32>(abs(face.z), 0.0, abs(face.x)) * tilt.x + vec3<f32>(0.0, tilt.y, 0.0),
                      vec3<f32>(tilt.x, 0.0, tilt.y), lying);
    let normal = normalize(face + bend);
    let facing = saturate(dot(normal, view));

    let light = lit_surface(here, face, levels, 1.0, 0.0, screen);
    let threads = smoothstep(0.52, 0.86, strand);
    var color = behind_at(screen).color * FILM;
    color = mix(color, light.total * THREADS, 0.036 + 0.23 * threads);

    let share = water_fresnel(facing, WATER_INDEX) * select(0.08, 0.45, lying);
    let grain = moving_noise(screen * frame.resolution);
    let away = reflect(-view, normal);
    var reflected = mirrored_rough(away, 0.06, facing, grain, levels, light.lamps);
    if water_quality > 1u && share > 0.02 {
        let seen = on_screen(here, away, grain);
        reflected = mix(reflected, seen.color, seen.share);
    }
    return vec4<f32>(fogged(mix(color, reflected, share), here), 1.0);
}

// Where a falling side of the game's mesh leaves the water above (x) and where it reaches the water below (y), both 1 at the
// joint. The blocks are only known nearby.
fn stream_ends(p: vec3<f32>, face: vec3<f32>, distance: f32) -> vec2<f32> {
    let level = fract(p.y);
    let side = face * 0.1;
    var ends = vec2<f32>(0.0);
    if (surface_data(floor(p - side)) >> 30u) == 1u { ends.x = smoothstep(0.36, 0.88, level); }
    if (surface_data(floor(p + side) - UP) >> 30u) == 1u { ends.y = fade_out(0.0, 0.62, level); }
    return ends * fade_out(22.0, 30.0, distance);
}

// The mesh descends in facets. Snap their slope to eight ways, so
// one set of cords runs down the treads and risers of a staircase.
// The third value is 0 on a level facet and 1 on a wall.
fn mesh_current(input: MaterialInput) -> vec3<f32> {
    let facet = cross(dpdx(input.position), dpdy(input.position));
    let slope = normalize(faceForward(facet, facet, -input.normal).xz + vec2<f32>(1e-5, 0.0));
    return vec3<f32>(normalize(round(slope * 1.3)), length(facet.xz) / length(facet));
}

fn water(input: MaterialInput) -> vec4<f32> {
    let here = input.position;
    let face = input.normal;
    let levels = input.light;
    let open_sky = levels.y;
    let spot = sea_at(input);
    let p = spot.xyz;
    let place = p.xz;
    let height = p.y;
    let distance = length(here);
    let gaze = here / max(distance, 1e-3);
    let view = -gaze;
    let time = frame.time;
    let screen = input.screen;
    let under = frame.eye_in == 1u;
    let lying = abs(face.y) > 0.35;
    // Translucent ice leaves a water top in the mesh. It is not a
    // water/air interface. Keep the actual ice face, including at a hole.
    if under && lying && here.y > 0.0 {
        // Tops sit 1/9 below the lid and can dip another 0.55 at sea.
        let above = floor(p + vec3<f32>(0.0, 0.75, 0.0));
        if (surface_data(above) >> 20u) == SURFACE_ICE { return vec4<f32>(0.0); }
    }
    let garden = garden_in(input);
    let tint = input.shaded_tint.rgb / vanilla_shade(face);
    let peat = peat_in(tint);
    // Plain streams keep the sides of the game's mesh. Their tops are the same surface as still water.
    let sheer = !experimental_water && !lying;
    var course = Runoff();
    course.edge = 1.0;
    if !sheer && !under && water_quality > 0u {
        course = water_runoff(p, face, distance);
        if course.edge <= 0.001 { return vec4<f32>(0.0); }
    }
    var column = Fall();
    var bent = Turn();
    if experimental_water && !under && water_quality > 1u {
        if distance < 62.0 {
            // The light at the water goes along, or the streams of Compose would shine like the open day in a cave. So does
            // the kind of water, in steps from Fern Gardens to a swamp, which light_stream in post/cascade.wgsl takes apart.
            let kind = floor(7.99 * (peat - garden) + 7.99);
            set_surface(face, 0.984 + 0.001 * (kind + 0.005 + 0.98 * levels.x), select(0.984, 0.484, lying) + 0.016 * open_sky);
        }
        if distance < 58.0 {
            column = fall_at(p - face * select(0.10, 0.0, lying));
        }
        bent = liquid_turn(p, face, distance, false);
        if bent.cut { return vec4<f32>(0.0); }
    }
    let fall = column;
    let turn = bent;
    let tracked = fade_out(28.0, 36.0, distance);
    let plunge = turn.plunge;
    let measured = fade_out(48.0, 58.0, distance);
    let force = smoothstep(1.0, 12.0, fall.drop) * measured;
    let radius = length(fall.outward);
    // The scan of the riverbed ends 30 blocks away. Well before that the
    // mesh takes over and tells which way the water runs, so treads and
    // risers stay one slope with one set of cords as far as one can see.
    var far = 0.0;
    var stepped = sign(length(course.chute));
    if experimental_water && !under && distance > 14.0 && (!lying || input.material == M_WATER_FLOW) {
        let down = mesh_current(input);
        var steep = 1.0 - force * smoothstep(0.6, 0.1, radius);
        if lying {
            // A stream over flat ground drops a ninth of a block per block
            // and stays calm. Only the foot of a riser fills a whole block,
            // and there half of a tread can be level. Water already turns
            // on the last block before a high fall.
            let brim = smoothstep(0.06, 0.02, abs(fract(height + 0.5) - 0.5));
            let lip = measured * smoothstep(1.2, 0.5, radius) * step(1.0, min(fall.drop, height - fall.foot));
            steep = max(smoothstep(0.15, 0.30, down.z), max(brim, lip));
        }
        far = smoothstep(14.0, 22.0, distance) * steep;
        let own = height + dot(place, down.xy);
        course.plane = mix(select(own, course.plane, stepped > 0.0), own, far);
        course.chute = mix(course.chute, down.xy, far);
        stepped = max(stepped, far);
    }
    let run = course;
    let rapid = length(run.chute);
    let breakup = mix(mix(0.5, smoothstep(0.0, 6.5, plunge), tracked), 0.30, rapid);
    let outward = fall.outward / max(radius, 0.18);
    // On a slope the water runs on below the landing. Only the first
    // step down still belongs to the splash, so measure it faster there.
    let over = height - fall.foot;
    let foot = max(over, -2.5 * over);
    let impact = force * fade_out(0.44, 1.38, abs(over));
    let landing = select(0.0, turn.share * smoothstep(0.8, 4.5, turn.height), turn.landing);
    let air = 0.023 + 0.45 * breakup;
    // ---- The surface ----
    // The sides of a pixel on the water: narrow across the view and long along it.
    let pixel = distance * 2.0 / (frame.projection[1][1] * frame.resolution.y);
    let ahead = normalize(here.xz + vec2<f32>(1e-5, 0.0));
    let along = ahead * pixel / max(abs(view.y), 0.025);
    let across = vec2<f32>(-ahead.y, ahead.x) * pixel;
    let wind = climate[C_WAVES];
    var sea = Sea(wind.z * wave_height, wind.y, spot.w);
    // How wild the sea of Hydroflow is here, from 0 to 1.
    let rough = select(0.0, sea_state(), sea_known());
    let wild = rough * sea.open;
    let open = wind.x;
    var surface = face;
    var swell = Waves(vec2<f32>(0.0), vec2<f32>(0.0), 0.0, 0.0, 0.0, vec2<f32>(0.0), 0.0);
    var splashes = 0.0;
    // The visible fall field also works beyond the simulated patch.
    // Inside it, turn the outward surge along the actual banks.
    let distant = smoothstep(17.0, 23.0, distance);
    let surge = impact * fade_out(0.1, 4.8, radius);
    let velocity = run.velocity + outward * (2.1 * surge * distant);
    let rushing = max(rapid, smoothstep(0.08, 1.65, length(velocity)));
    let turbulence = max(rushing, max(surge, max(run.foam, landing)));
    var parcel = STILL_PARCEL;
    var white = 0.0;
    var threads = 0.0;
    var fold = 1.0;
    var compression = 0.0;
    var bend_ray = BLACK;
    var ramp = p;
    if lying {
        sea.steep *= 1.0 - 0.54 * run.film;
        swell = waves(place, sea, along, across, water_quality > 1u);
        if impact > 0.0 { swell = impact_waves(swell, fall.outward, impact, place); }
        if !under && face.y > 0.9 && water_quality > 0u {
            let rings = rain_ripples(here, open_sky, distance) * (1.0 - rushing);
            swell.slope += rings.xy;
            splashes = rings.z;
        }
        let drawn = streams_seen(p, distance, sea.open);
        swell.slope += drawn.xy * wave_height;
        threads = drawn.z;
        if turbulence + threads > 0.001 || run.bank > 0.0 || wind.w > 0.0 || wild > 0.2 {
            let drift = velocity + WAVE_WIND * (0.19 * (1.0 - rushing));
            parcel = drift_water(place - swell.broad * 0.36, drift, length(along), select(0.0, max(run.foam, max(surge, 0.7 * threads)), water_foam));
            // Small transverse ripples catch the sky on the forward face.
            let along_flow = velocity / max(length(velocity), 0.2);
            let push = along_flow * (run.front * 0.32 + 0.11 * run.bank);
            let chop = (parcel.xy * (turbulence * 0.43 + run.foam * 0.19) - push) * wave_height;
            swell.slope += chop;
            swell.broad += chop * 0.52;
            swell.lost += turbulence * 0.007;
            swell.height += run.lift;
        }
        let lean = run.slope - swell.slope;
        surface = normalize(vec3<f32>(lean.x, 1.0, lean.y)) * sign(face.y);
    }
    let curtain = select(0.0, max(rapid, select(1.0, turn.share * (1.0 - landing), lying)), experimental_water);
    if curtain > 0.0 {
        var flow = select(p, turn.position, turn.share > 0.0);
        if turn.jet > 0.0 {
            // Both perpendicular quads see the same point on the stream.
            // Carry the cords around that cylinder instead of folding
            // their phase in a chevron along the shared block edge.
            let center = floor(place - face.xz * 0.10) + 0.5;
            let point = center + turn.radial * 0.39;
            flow = mix(flow, vec3<f32>(point.x, height, point.y), turn.jet);
        }
        // Measure travel down the whole staircase, including the
        // horizontal part of each step in the falling sheet's phase.
        let downhill = run.chute / max(rapid, 1e-6);
        // Intersect the eye ray with the tangent plane of the run so
        // a single cord does not zigzag on every horizontal tread.
        let cosine = dot(view.xz, downhill) + view.y;
        let shift = (run.plane - height - dot(place, downhill)) / max(0.12, cosine);
        ramp = p + view * (clamp(shift, -2.0, 2.0) * smoothstep(0.035, 0.22, cosine));
        let step_phase = ramp.y - dot(ramp.xz, downhill) + time * 3.46;
        let phase = select(falling_phase(flow.y, plunge), step_phase, stepped >= 1.0);
        let transverse = dot(ramp.xz, vec2<f32>(downhill.y, -downhill.x));
        let lane = select(flow.x + flow.z, transverse, stepped >= 1.0);
        let bend = sin(phase * 1.37 + sin(phase * 0.71 + lane));
        let side = lane + 0.052 * bend * max(breakup, rapid);
        let detail = fade_out(0.012, 0.11, pixel);
        var wave = sheet_wave(vec2<f32>(side, phase), breakup, detail);
        // Beyond the scanned volume the lip height is unknown. Blend
        // samples, never the phases, so crossing it cannot reverse flow.
        if tracked < 1.0 && plunge > 0.0 && stepped < 1.0 {
            wave = mix(sheet_wave(vec2<f32>(side, falling_phase(flow.y, 0.0)), breakup, detail), wave, tracked);
        }
        if stepped > 0.0 && stepped < 1.0 {
            wave = mix(wave, sheet_wave(vec2<f32>(transverse, step_phase), breakup, detail), stepped);
        }
        compression = wave.a;
        white = saturate(0.5 + wave.z + 0.27 * compression);
        let radial = vec3<f32>(turn.radial.x, 0.0, turn.radial.y);
        let rounded = mix(surface, radial, turn.roundness);
        let arc = mix(rounded, turn.normal, turn.share);
        let curved = normalize(mix(arc, vec3<f32>(downhill.x, 1.12 + 0.98 * run.jump, downhill.y), rapid - select(0.6 * far, 0.0, lying)));
        let lateral = normalize(vec3<f32>(curved.z, 0.0, -curved.x) + vec3<f32>(1e-5, 0.0, 0.0));
        let uphill = cross(curved, lateral);
        let tilt = -wave.xy * vec2<f32>(2.46, 1.45 + 0.87 * rapid);
        surface = normalize(curved + (lateral * tilt.x + uphill * tilt.y) * curtain);
        bend_ray = surface - curved;
        fold = clamp(1.0 + 0.84 * wave.z, 0.68, 1.32);
        swell.lost = mix(swell.lost, 0.003 + 0.017 * air + 0.016 * (1.0 - detail), curtain);
    }
    var ends = vec2<f32>(0.0);
    if sheer && !under {
        ends = stream_ends(p, face, distance);
        // The water bends over its edge, so the mirror on top fades into the curtain.
        surface = normalize(face + UP * (1.6 * ends.x * ends.x));
    }
    if run.cap.w > 0.0 {
        surface = normalize(mix(surface, run.cap.xyz, 0.85 * run.cap.w));
    }
    // A wave that leans away from the eye would show its back.
    let away = dot(surface, view);
    if away < 0.02 { surface = normalize(surface + view * (0.02 - away)); }
    let normal = surface;
    let ripple = swell;
    let leans = ripple.slope;
    let facing = saturate(dot(normal, view));

    // Shadows of lamps lie on the bottom, on the water itself they are faint.
    lamps_quick(1.0);
    let light = lit_surface(here, UP, levels, 1.0, 0.0, screen);
    lamps_exact();
    let lit = light.total;
    let clouds = light.clouds;
    // Reflections and caustics must use the same visible lamps as the water.
    let near = light.lamps;
    let from_light = climate[C_LIGHT_FROM].xyz;
    let ceiling = climate[C_CEILING].rgb;
    let sun_light = climate[C_LIGHT].rgb * light.reach;
    // A lake inside a mountain gets its light from the opening or nearby lamps.
    let sky_access = smoothstep(0.0, 0.60, open_sky);
    let own = mix(mix(mix(LAKE, GARDEN_LAKE, garden), climate[C_WATER].rgb, sky_access), PEAT, peat);
    // A storm fills the water with bubbles and sand. Without them the eye would look through a wave at the sea behind it.
    let murk = mix(0.075, 0.016, sky_access) + 0.10 * wild * wild;
    let water_loss = climate[C_WATER_LOSS];
    let loss = mix(water_loss.rgb, PEAT_LOSS, peat);
    // Turquoise water scatters the light of the lamps, so their shadows have no edges in it.
    var glow = lit;
    if garden > 0.0 {
        let soft = lit - light.lamps + lamp_light(here, levels.x);
        glow = mix(glow, soft, 0.85 * garden);
    }
    let body = own * (0.30 * sky_access + 1.5 * glow) + glow * tint * TURBID;
    let grain = moving_noise(screen * frame.resolution);
    let bed = behind_at(screen);
    let churned = glow * STREAM_FOAM;
    var streak = 0.0;
    if !experimental_water && (sheer || input.material == M_WATER_FLOW) {
        // The sprite carries the current. Vary only the light on its
        // bright texels so adjacent blocks don't flash in lockstep.
        let downhill = mesh_current(input).xy;
        let strands = noise_at(vec2<f32>(dot(place, vec2<f32>(downhill.y, -downhill.x)) * 0.41, (height - dot(place, downhill) + time * 2.4) * 0.055));
        streak = smoothstep(0.23, 0.58, input.albedo.r) * strands.g;
        streak *= 0.27 * streak;
        if sheer {
            let hem = ends.x;
            let toe = ends.y;
            let depth = length(bed.position - here);
            // Further off the churned water blurs its bed. Average the rock over
            // one whole step, which leaves no stripes of its treads and risers.
            let far = smoothstep(7.0, 22.0, distance);
            let half = vec3<f32>(downhill.x, -1.0, downhill.y) * 0.5;
            let upper = here + half * (grain - 1.0);
            let seen = mix(bed.color, 0.5 * (sheet_background(upper, view, distance, bed.color)
                + sheet_background(upper + half, view, distance, bed.color)), 0.65 * far);
            // As clear as the still water it comes from and runs into, or a
            // river would look patched together out of two kinds of water.
            // A curtain is thin, however far behind it the cliff is.
            let path = min(depth, 1.5 + 3.0 * hem);
            var stream = seen * exp(-(1.8 * loss + murk) * path) + body * (1.0 - exp(-(loss * 0.45 + 0.085) * path))
                + churned * ((0.13 * input.albedo.r + streak) * (1.0 - hem));
            if !under {
                let sky = mirrored_air(reflect(gaze, normal), levels, near);
                stream = mix(stream, sky, water_fresnel(facing, WATER_INDEX) * (0.24 + 0.70 * hem));
            }
            // The foam on the pool is torn upwards along the strands.
            if water_foam { stream = mix(stream, churned, 0.55 * toe * smoothstep(0.55, 1.25, toe + 1.9 * (strands.r - 0.5))); }
            // Blending adds the bed once more, so take that off first. Far off
            // the stream also hides the other faces behind it. A curtain in the
            // open keeps what it hangs in front of, such as a lake.
            let alpha = mix(0.5 + 0.4 * hem, 1.0, far * smoothstep(4.0, 1.5, depth));
            stream = max(bed.color + (stream - bed.color) / alpha, BLACK);
            return vec4<f32>(fogged(stream, here), alpha);
        }
        // On top it comes up as the water leaves its level and is gone where it reaches the next one.
        let level = fract(height);
        streak *= saturate(5.0 * level * (0.889 - level));
    }

    if under {
        // Exposed sides of the last loaded water column are not windows to the sky.
        if !lying && bed.sky { return vec4<f32>(climate[C_FOG].rgb, 1.0); }
        return vec4<f32>(water_from_below(input, view, distance, normal, ripple, near, clouds.sun, grain), 1.0);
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
    let clear_sky = smoothstep(0.20, 0.88, open_sky);
    let mirror = mix(1.0 - 0.39 * turbulence, 0.94 - air * 0.41, curtain);
    let share = water_fresnel(dot(shown, view), WATER_INDEX) * mix(0.08, 1.0, mirror);
    var reflected = BLACK;
    if mirror > 0.0 {
        let straight = reflect(gaze, shown);
        if water_quality > 1u {
            reflected = mirrored_rough(straight, tilt, facing, grain, levels, near);
        } else {
            reflected = mirrored_air(straight, levels, near);
        }
        // Rays into the picture leave a rough surface in all directions it allows. The noise is smoothed over time.
        let turn = grain * 6.2831853;
        let spread = vec3<f32>(cos(turn), 0.0, sin(turn)) * tilt * 0.8 * fract(grain * 7.13);
        var way = reflect(gaze, normalize(shown + spread));
        var known = 1.0;
        var drawn = vec4<f32>(0.0);
        var clear = 0.0;
        let land = max(frame.fog_render.y, 128.0);
        if water_mirror && frame.has_reflection == 1u && clear_sky > 0.0 && abs(height - select(ripple.height, 0.0, sea_known()) - frame.water_plane) < 0.7 {
            // A crest that leans towards the eye lifts the mirrored ray. One that leans aside turns it only as much as the
            // view points down, so far away the picture is drawn out upwards and not torn sideways.
            let lean = vec2<f32>(dot(leans, vec2<f32>(ahead.y, -ahead.x)) * view.y, dot(leans, ahead)) * 2.4 / (20.0 + distance);
            // The game mirrors the world in level water. On a crest the ray starts higher and passes over the top of a post
            // that this picture still shows, as a loose stripe past the end of its reflection. Look up by as much. The
            // height counts for things about 12 blocks behind the wave. Of those further away nobody could tell.
            let raised = (height - frame.water_plane) * frame.projection[1].y / (distance + 12.0);
            let seen = textureSampleLevel(reflection, reflection_sampler, screen + lean + vec2<f32>(0.0, raised), 0.0);
            // The game draws this picture itself. Land at the end of its fog is a flat shape in vanilla's fog colour,
            // orange at dawn and dusk. Leave our own sky there: it is what the land fades into above the water.
            let fog = sqrt(frame.fog_color);
            clear = length(sqrt(seen.rgb) - fog) / length(fog);
            drawn = vec4<f32>(seen.rgb, smoothstep(0.03, 0.70 - 0.60 * fog.b, clear));
            // It has only the game's own light. What the screen shows too comes from there along the same ray, so snow
            // and white walls keep the glow of the evening. The mirror adds what stands outside the screen. Follow the
            // ray to the end of the land, or the far part of a wall would show the other picture.
            way = vec3<f32>(-view.x, view.y + 1.2 * lean.y, -view.z);
            // A ray over the picture can slip under a branch and take it for a wall. Where the mirror sees the sky there
            // is nothing to find.
            known = seen.a;
            sight = 1.3 * land;
        }
        if (water_quality > 1u || sight > 150.0) && share > 0.015 {
            way.y = max(way.y, 0.01);
            way = normalize(way);
            let seen = on_screen(here, way, mix(0.5, fract(grain * 3.7), smoothstep(0.01, 0.06, tilt)));
            var sure = seen.share;
            // Far away and straight down there is nothing to see of it.
            let near_enough = smoothstep(100.0, 70.0, distance) * smoothstep(0.021, 0.035, share);
            if sight > 150.0 {
                // Land that fades into the sky leaves the reflection as gently. Our own sky is there already.
                let path = distance + in_view;
                let haze = climate[C_FOG].w;
                sure *= known * smoothstep(land, 0.8 * land, path) * smoothstep(0.95, 0.5, fog_amount(path, haze));
                let rest = drawn.a * known;
                if rest * (1.0 - sure) > 0.01 {
                    // The rest of the mirror gets the light of the pack, and the air up to there instead of the game's fog.
                    // Rays would have found what is near. Of the rest only the colour tells how far it is: what looks like
                    // the fog stands far away.
                    let least = max(path, select(0.0, 128.0, rays_mirror()));
                    let far = smoothstep(0.60, 0.35, clear) * smoothstep(24.0, 64.0, least);
                    let there = mix(least, max(least, 64.0 + 0.5 * land), far);
                    let bare = max(drawn.rgb - frame.fog_color * (0.5 * vanilla_fog(way * there)), BLACK);
                    let day = climate[C_AMBIENT].rgb + clouds.sky + 0.35 * climate[C_BOUNCE].rgb + climate[C_LIGHT].rgb * (0.17 * max(-dot(way, from_light), 0.0));
                    reflected = mix(reflected, bare * day * 2.4 / max(input.lightmap, vec3<f32>(0.02)), rest * (1.0 - fog_amount(there, haze)));
                }
            }
            if rays_mirror() && near_enough > 0.0 && (sure < 0.98 || out_of_sight) {
                // Under something that floats, a ray goes on behind its lower edge. Drawn from there the edge would run out
                // into upright lines. The rays know what the water shows instead.
                if out_of_sight {
                    reflected = mix(reflected, seen.color, sure);
                    sure = 0.0;
                }
                // The waves move the surface up and down, the rays only know it at rest. From a trough of Hydroflow's sea
                // they would hit that flat sea from below.
                let sunk = p.y - world(here).y;
                let above = here + vec3<f32>(0.0, max(0.03 + 0.3 * open * saturate(wave_height), sunk + 0.03), 0.0);
                let beyond = ray_mirror(above, way, screen, share * (1.0 - sure));
                reflected = mix(reflected, beyond.color, beyond.share * near_enough);
            }
            reflected = mix(reflected, seen.color, sure);
        }
    }
    let diffuse = body + near * 0.10;
    reflected = mix(diffuse, reflected, mirror * mix(0.22, 1.0, clear_sky));

    // ---- What shines through ----
    let cap = max(run.cap.w, select(turn.share, 0.0, turn.landing));
    let coverage = max(cap, select(1.0, rapid, lying));
    var color = body;
    // One wave in front of another hides it. With both showing, the outline of the nearer one would lie on the water.
    let cover = max(share, min(4.0 * wild, 1.0));
    let alpha = select(1.0, mix(0.80, 1.0, cover), water_quality == 0u);
    var deep = 3.0;
    // A full sheet resolves its own background below.
    if water_quality > 0u && coverage < 1.0 {
        var broad = mix(leans, ripple.broad, 0.48) - run.slope;
        if water_quality < 3u { broad = mix(leans, ripple.broad, 0.90) * 1.35 - run.slope * 0.68; }
        let floor_seen = refracted_bed(input, view, broad, bed);
        // At a low angle the light bends down steeply and comes from deeper water than the straight line through it, or far
        // seagrass would seem to stand on the surface.
        let path = min(select(length(floor_seen.position - here) / clamp(8.0 * abs(dot(face, view)), 0.1, 1.0), 90.0, floor_seen.sky), 90.0);
        deep = select(max(here.y - floor_seen.position.y, 0.0), 90.0, floor_seen.sky);
        var picture = floor_seen.color;
        if !floor_seen.sky { picture *= floor_light(floor_seen.position, deep, light, near, sea); }
        // Light came down through the water before it came back up to the eye.
        // Preserve the colour of the bank in ankle-deep water. As the
        // bottom recedes, red falls away first and the basin goes dark.
        let basin = smoothstep(0.45, 5.2, deep) * sky_access;
        let sunlight = deep * inverseSqrt(1.0 - (1.0 - from_light.y * from_light.y) / (WATER_INDEX * WATER_INDEX));
        let incoming = mix(0.30 * deep, sunlight, sky_access * smoothstep(0.0, 1.8, deep));
        let clear = exp(-loss * (path * mix(0.78, 1.0, basin) + incoming) - murk * path);
        let filled = 1.0 - exp(-(loss * 0.45 + 0.085) * path);
        color = picture * clear + body * filled * (1.0 - 0.57 * basin);
        // Lime scatters the light back long before the floor does, so even a shallow pool is turquoise.
        let lime = lime_in(input);
        if lime > 0.0 {
            color = mix(color, lit * LIME, lime * 0.52 * (1.0 - exp(-0.9 * path)));
        }
        // The river of a garden glows from within and is still clear at its banks.
        if garden > 0.0 {
            color = mix(color, glow * GARDEN_GLOW, garden * 0.50 * (1.0 - exp(-0.55 * path)));
        }
    }

    // Light that enters the back of a wave leaves through its crest, greener than the deep because it went a shorter way.
    let against = pow(saturate(dot(gaze, normalize(vec3<f32>(from_light.x, 0.12, from_light.z)))), 3.0);
    // High seas approach the full light, they don't hit it: a flat top would show as a patch with an edge.
    // Waves of a storm are ten times as high as on a calm day, and only their upper part lets light through.
    let tall = 1.0 + 9.0 * wild * wild;
    let lifted = max(0.30 + ripple.height * 2.6 / tall + dot(leans, -ahead) * 1.6 / sqrt(tall), 0.0);
    let crest = select(lifted, 1.0 - 0.45 * exp((0.55 - lifted) / 0.45), lifted > 0.55);
    {
        let thin = own * mix(WHITE, BACKLIT, open);
        let through = sun_light * (0.35 + 2.2 * against) + clouds.sky * open_sky * 0.8;
        let sunk = smoothstep(0.2, 2.0, deep);
        color += through * thin * crest * crest * 1.05 * sunk;
        // The lamps of the Inner Earth shine from above, so there the light only shifts between crests and troughs.
        color += ceiling * own * (crest * crest - 0.12) * 0.9 * sunk;
    }
    // Transmit one distorted image through the entire sheet. Measure
    // the optical path inside the fluid, not all the way to a distant
    // cliff. At the lip the turning sheet still hides its supporting rock.
    if coverage > 0.0 && water_quality > 0u {
        let start = select(here, ramp - frame.camera_position, rapid > 0.0);
        let ray = refract(gaze, normal, 1.0 / WATER_INDEX);
        // A film over flat ground is thin from the side as well.
        let thick = 1.0 - 0.8 * run.film;
        let path = thick * fold * (1.24 - 0.54 * breakup) / max(0.56, -dot(normal, ray));
        // Exit through the back of the folded sheet. The two
        // interfaces bend in opposite directions around a crest.
        let exit = start + (ray - bend_ray * 0.25) * path * 1.63;
        // The sheet takes as much out of the light as the still water it comes
        // from and has its colour, or it would lie there like a grey cloth.
        let clear = exp(-path * (2.1 * loss + 0.11));
        let volume = mix(body, lit * SHEET, 0.7 * white) * (0.6 + 0.8 * white);
        // A bundle of diverging rays spreads along the current.
        // On a slope it samples both sides of a submerged step.
        // Further away average it over exactly one step, which leaves
        // no stripes of its treads and risers.
        let lane = vec3<f32>(run.chute.x, -1.0, run.chute.y);
        let spread = lane * 0.25;
        let middle = exit + lane * (0.5 * far * (grain - 0.5));
        let hidden = mix(volume, bed.color, far);
        let through = sheet_background(middle - spread, view, distance, hidden)
                    + sheet_background(middle + spread, view, distance, hidden);
        let tint = mix(through * (0.5 * clear), volume, thick * (0.24 + 0.28 * far));
        // A compressed crest presents small facets to the sky. Let
        // their reflection break up as each ripple turns away.
        let crests = smoothstep(0.08, 0.46, compression);
        let facet = saturate(dot(bend_ray, from_light) + 0.29);
        let sheen = crests * (0.12 + 0.52 * facet) * (1.0 - far);
        // Even in a cloud shadow the upper hem of a thin sheet
        // receives diffuse skylight. Scale it by the opening above.
        let sky = climate[C_SKY_LIGHT].rgb * clear_sky;
        let scatter = (0.086 * sky + 0.02 * lit) * smoothstep(0.23, 0.93, white);
        let stream = tint + scatter;
        color = mix(color, mix(stream, reflected, sheen), coverage);
    }
    color = mix(color, reflected, share);

    // ---- The sun's road ----
    {
        // The disc sets a minimum width. Individual flashes follow
        // the crests, with only the unresolved slopes widening each one.
        // The finest ripples drawn stand in for the still finer ones, so they lean further and leave less of a haze.
        let width = max(ripple.lost - 3.0 * ripple.sparks, 0.15 * ripple.lost) + 0.00052;
        let facets = normalize(normal - 1.73 * vec3<f32>(ripple.fine.x, 0.0, ripple.fine.y));
        let shine = min(glitter(facets, view, from_light, width), 24.0);
        color += sun_light * shine * water_loss.w * mirror * clear_sky;
        let low_sun = climate[C_WATER_DUSK];
        let dusk = low_sun.w * smoothstep(0.5, 0.95, open_sky);
        if dusk > 0.01 {
            let last = min(glitter(facets, view, low_sun.xyz, width), 24.0);
            color += climate[C_SUN_COLOR].rgb * last * dusk * mirror * clouds.sun;
        }
        if ceiling.r > 0.0 {
            color += ceiling * min(glitter(normal, view, CEILING_FROM, ripple.lost + 0.0116), 8.0) * 0.6 * mirror;
        }
    }
    // Thin water on stone darkens and lenses the bed. The contact line
    // tapers into the dry floor instead of leaving a row of vertical faces.
    if lying && run.film > 0.0 {
        color = mix(color, color * WET + reflected * (0.017 + 0.09 * run.front), run.film * (1.0 - rapid));
    }
    color += churned * streak;
    // White water is produced by breakup, impingement and compression.
    // Resolve the small bubbles only on top of the moving aerated volume.
    if water_foam && water_quality > 0u {
        var pale = (lit + vec3<f32>(0.006)) * FOAM;
        // Thick foam of a rough sea scatters every colour alike and takes in light from the whole sky.
        pale = mix(pale, STORM_FOAM * dot(pale, GREY), smoothstep(0.35, 0.9, max(wild, min(rough, 2.0 * threads))));
        var foam = 0.0;
        var flecks = parcel.w;
        if lying {
            let froth = parcel.z;
            let wet = smoothstep(0.25, 0.79, froth);
            let plume = surge * fade_out(0.0, 1.8, radius);
            let dam = run.bank * rushing * (0.45 + 0.42 * smoothstep(0.0, 0.13, run.lift));
            let load = saturate(max(run.foam * 1.53 + 0.48 * dam, max(plume, landing * 0.75)));
            let blown = smoothstep(0.56, 0.91, froth + 0.19 * parcel.x);
            let wake = saturate(1.9 * run.foam + 0.35 * surge + 0.32 * rushing * (run.bank + run.film));
            let fringe = smoothstep(0.61, 1.06, load + 0.78 * (froth - 0.28));
            foam = load * (0.07 + 0.28 * flecks) + fringe * (0.12 + 0.28 * wet + 0.36 * flecks) + 0.48 * wake * blown;
            // Sheltered water has no white outline. Waves leave broken
            // flecks against solid banks and on the crests in a storm.
            let breaker = smoothstep(0.54, 1.0, crest + 0.41 * (froth - 0.5));
            var breakers = wind.w * saturate(wave_height) * breaker;
            if sea_known() {
                // A wave breaks where its crest bends too sharply. That is a tenth of the sea in a storm and none of it on
                // a calm day, as observed from ships (Monahan and O'Muircheartaigh, 1980).
                let uneven = froth - 0.5;
                breakers = smoothstep(0.15, 0.32, ripple.breaking + 0.16 * uneven);
                // Where it topples the bubbles are dense. Around the camera river_map.wgsl has them already.
                threads = max(threads, smoothstep(0.28, 0.50, ripple.breaking) * smoothstep(94.0, 122.0, distance));
            }
            let shore = run.bank * smoothstep(0.055, 0.25, ripple.height + 0.08 * open + 0.14 * rushing);
            foam = max(foam, max(shore, breakers) * wet * (0.22 + 0.67 * flecks));
            // Thin foam is a few loose bubbles, not a white haze.
            foam = max(foam, saturate(2.5 * (flecks + threads) - 2.5));
        }
        if curtain > 0.0 {
            let spray = smoothstep(0.29, 0.84, white);
            let strands = air * smoothstep(0.48, 1.06, white + 0.40 * compression) * (0.31 + 0.36 * fold);
            let boil = force * fade_out(0.05, 0.44 + 2.45 * white * white, foot);
            let roll = smoothstep(0.0, 0.62, foot);
            foam = mix(foam, max(strands, (1.0 - rapid) * max(landing, boil) * mix(0.92, 0.45 + 0.51 * spray, roll)), curtain);
            flecks = mix(flecks, white, curtain);
        }
        // Both sides of the collision share one volume of churned water.
        // Measure from the footprint, with bubbles rising out of the pool.
        // This keeps the straight mesh joint out of the optical boundary.
        if force > 0.0 && radius < 1.7 && foot < 2.5 {
            // The pool and the falling faces must sample the same
            // parcel along a sightline, including at a diagonal corner.
            var pos = p;
            var shell = 0.0;
            if fall.isolated {
                let center = vec3<f32>(fall.axis.x, fall.foot + 0.14, fall.axis.y);
                let offset = (p - center) * PLUNGE_SHELL;
                let ray = view * PLUNGE_SHELL;
                let mid = -dot(ray, offset) / dot(ray, ray);
                let near = offset + ray * mid;
                let h = 0.90 - dot(near, near);
                let t = mid + sqrt(max(h, 0.0) / dot(ray, ray));
                shell = smoothstep(-0.15, 0.39, h) * smoothstep(-0.21, 0.06, t)
                    * fade_out(0.52, 1.32, radius);
                pos += view * mix(mid, t, 0.24);
            }
            let rise = pos.y - fall.foot;
            let whirl = PLUNGE_WHIRL * rise;
            let at = pos.xz + whirl + PLUNGE_DRIFT * time;
            let curl = noise_at(at * 0.72).rg;
            let beads = noise_at((pos.xz - whirl) * 2.85 + curl * 0.64 - time * 0.72).rb;
            let foamlet = dot(curl - 0.5, PLUNGE_CURLS) + dot(beads - 0.5, PLUNGE_BEADS);
            let span = length(vec2<f32>(radius, foot * 0.73)) - 0.64 * foamlet;
            let core = smoothstep(0.12, 0.64, force) * max(shell, fade_out(0.31, 0.96, span));
            foam = mix(foam, 0.58 + foamlet * 1.24, core);
            flecks = mix(flecks, 0.31 + 1.25 * foamlet, core);
            color = mix(color, body + pale * 0.25, core);
        }
        let foam_cover = saturate(foam);
        let scatter = mix(body * 1.4, pale * (0.70 + 0.33 * flecks), 0.54 + 0.44 * foam_cover);
        color = mix(color, scatter, foam_cover);
    }
    color += splashes * (clouds.sky + lit * 0.35);
    if run.front > 0.0 {
        // Grazing light on the meniscus outlines the moving front.
        let glint = pow(run.front, 3.0) * (0.075 + 0.34 * pow(1.0 - facing, 3.0));
        color = mix(color, lit * MENISCUS, glint);
    }
    // The dry bed in the opaque buffer already includes the air path.
    return vec4<f32>(mix(bed.color, fogged(color, here), run.edge), alpha);
}

// Looking up from under water: a round window with the whole sky in it, and around it the underside mirrors the deep.
fn water_from_below(input: MaterialInput, view: vec3<f32>, distance: f32, normal: vec3<f32>, ripple: Waves, near: vec3<f32>, transmission: f32, grain: f32) -> vec3<f32> {
    let here = input.position;
    let facing = saturate(dot(normal, view));
    let share = water_fresnel(facing, 1.0 / WATER_INDEX);
    // A facet that mirrors the deep is darker than one that mirrors the bright water under the surface.
    var inside = climate[C_FOG].rgb * (1.0 + 0.6 * reflect(-view, normal).y) + near * climate[C_WATER].rgb;
    if water_quality > 1u && share > 0.025 {
        // Bounced off every small ripple, the bed breaks into loose dots. Follow the longer waves more than those, and spread
        // the rays a little, so what is left of the steps between them blurs.
        let flat = (ripple.broad - ripple.slope) * 0.6 + (grain - 0.5) * 0.09;
        let seen = on_screen(here, reflect(-view, normalize(normal + vec3<f32>(flat.x, 0.0, flat.y))), grain);
        // Reflections of the bed already include a path through water.
        // Fade noisy intersections into the lake colour at long range.
        let reach = 0.5 * smoothstep(28.0, 10.0, distance);
        inside = mix(inside, seen.color, seen.share * reach * smoothstep(0.025, 0.12, share));
    }
    let out_way = refract(-view, normal, WATER_INDEX);
    let shift = ripple.slope * 0.35 / (1.0 + distance * 0.12);
    let outside = behind_at(input.screen + shift);
    var above = outside.color;
    if outside.sky && climate[C_SURFACE].x > 0.0 {
        let body = saturate(dot(out_way, climate[C_LIGHT_FROM].xyz));
        above = mirrored_sky(out_way) + climate[C_LIGHT].rgb * transmission * (smoothstep(0.996, 0.999, body) * 6.0 + pow(body, 60.0) * 0.8);
    }
    return fogged(mix(above, inside, share), here);
}
