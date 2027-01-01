// The Brood Warrens of Deepwild: a heartbeat that runs through the walls, the light in them, and acid.

// Seconds from one beat to the next, and how many blocks a beat runs in a second.
const BEAT: f32 = 3.2;
const BEAT_SPEED: f32 = 13.0;

const FAR_MOTHER: vec3<f32> = vec3<f32>(0.74, 0.31, 0.60);
// What a block of acid takes from the light, as an exponent. Blue is gone within one.
const ACID_TAKES: vec3<f32> = vec3<f32>(-0.30, -0.24, -1.60);
const ACID_BODY: vec3<f32> = vec3<f32>(1.0, 0.98, 0.50);

// How hard the nest beats at a place, 0 to 1. The beat starts at the mother and runs outwards: two crests close to each
// other, then a rest. Before her hall has been seen it comes from somewhere far off.
fn heartbeat(p: vec3<f32>) -> f32 {
    if reduced_flashing { return 0.0; }
    // It moves from pixel to pixel, like everything on a wall.
    let q = (floor(p * 16.0) + 0.5) / 16.0;
    let nest = climate[C_NEST];
    var far = dot(q, FAR_MOTHER);
    if nest.w > 0.5 { far = length(q - nest.xyz); }
    far += (snow_noise((q.xz + q.y * 0.7) / 23.0).r - 0.5) * 5.0;
    let since = fract(frame.time / BEAT - far / (BEAT * BEAT_SPEED)) * BEAT;
    let second = since - 0.45;
    return smoothstep(0.0, 0.07, since) * exp(-4.2 * since)
        + 0.70 * smoothstep(0.0, 0.07, second) * exp(-3.2 * max(second, 0.0));
}

// Which texels of a wall, an egg or a gland have acid in them. Skin and flesh have at least as much blue as green.
fn acid_in(albedo: vec3<f32>) -> f32 {
    return smoothstep(0.22, 0.42, (albedo.g - albedo.b) / max(albedo.g, 1e-3));
}

// Acid is thick and shines from within. The bottom shows through where it is shallow.
fn acid(input: MaterialInput) -> vec4<f32> {
    let p = world(input.position);
    let distance = length(input.position);
    let view = -input.position / max(distance, 1e-3);
    let lying = abs(input.normal.y) > 0.35;
    let detail = 1.0 / (1.0 + distance * 0.045);
    let t = frame.time;
    var bend = vec3<f32>(0.0);
    if lying {
        // Broad slow folds and no ripples.
        let a = p.xz;
        bend.x = 0.060 * cos(a.x * 0.90 + a.y * 0.50 + t * 0.50) + 0.045 * cos(a.x * 2.30 - a.y * 1.40 - t * 0.70);
        bend.z = 0.060 * cos(a.y * 1.10 - a.x * 0.40 - t * 0.45) + 0.045 * cos(a.y * 2.10 + a.x * 1.70 + t * 0.62);
    } else {
        // It falls in ropes, at half the speed of water.
        let side = (p.x + p.z) * 1.3;
        let fall = p.y * 0.9 + t * 1.1;
        let strand = veil(side, fall, 0.2, detail);
        let tilt = strand - vec2<f32>(veil(side + 0.1, fall, 0.2, detail), veil(side, fall + 0.2, 0.2, detail));
        bend = vec3<f32>(abs(input.normal.z) * tilt.x, tilt.y * 0.5, abs(input.normal.x) * tilt.x) * 2.0;
    }
    let normal = normalize(input.normal + bend * detail);
    let facing = saturate(dot(normal, view));

    let light = lit_surface(input.position, input.normal, input.light, 1.0, 0.0, input.screen);
    // The tile has one colour. Its patches are in the alpha, and only bubbles and drops are brighter.
    var texel = input.albedo.rgb;
    // Bubbles rise here and there. In every block they would draw a grid on a lake.
    if lying && hash21(floor(p.xz) + 0.37) > 0.22 { texel *= min(0.55 / max(luma(texel), 1e-3), 1.0); }
    let own = texel * (0.64 + 0.20 * smoothstep(0.42, 0.58, input.albedo.a)) * ACID_BODY;
    let body = own * light.total * 0.55;
    let glow = own * 6.0 * climate[C_LOW_SHAPE].z * input.emission * 0.025;
    var color = body;
    var filled = 1.0;
    if water_quality > 0u {
        let behind = behind_at(input.screen);
        var path = 24.0;
        if !behind.sky { path = min(length(behind.position - input.position), 24.0); }
        if !lying { path = min(path, 1.2); }
        // Blue is gone within a block, so whatever lies in it turns yellow.
        let clear = exp(ACID_TAKES * path);
        filled = 0.10 + 0.82 * (1.0 - exp(-0.24 * path));
        color = mix(behind.color * clear, body, filled);
    }
    let share = water_fresnel(facing, WATER_INDEX);
    let grain = moving_noise(input.screen * frame.resolution);
    let away = reflect(-view, normal);
    var reflected = mirrored_rough(away, 0.05, facing, grain, input.light, light.lamps);
    if water_quality > 1u && lying && share > 0.02 {
        let seen = on_screen(input.position, away, grain);
        reflected = mix(reflected, seen.color, seen.share);
    }
    color = mix(color, reflected, share * 0.8);
    set_surface(input.normal, 0.0, lamp_data(input, own));
    return vec4<f32>(fogged_lamp(color, glow * filled * (1.0 - share), input.position), 1.0);
}
