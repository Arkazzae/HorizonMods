// What running water does to a cave: the rock next to it is wet, dark and shiny, and the light it throws back wanders over
// the walls and the ceiling. The mod says where the surface of the water is, see `C_DAMP`.

// Direct skylight stays at level 15 down a shaft. Even one lateral
// step drops to 14. Fade across that last step at the edge of a roof.
fn rain_access(position: vec3<f32>, sky: f32, distance: f32) -> f32 {
    let sun = smoothstep(14.0 / 15.0, 1.0, sky);
    // Glass passes full skylight. Use the same roof as the falling drops,
    // allowing for partial blocks and wave displacement at the surface.
    if precipitation_quality > 0u && climate[C_SQUALL].z > 0.0 && distance < 15.0
        && rain_height[weather_column(position)] > position.y + 0.55 {
        return sun * smoothstep(13.0, 15.0, distance);
    }
    return sun;
}

const SEEP_LEAN: vec2<f32> = vec2<f32>(0.31, 0.17);

fn wetness(position: vec3<f32>, sky: f32, normal_y: f32, distance: f32) -> f32 {
    let at = world(position);
    let most = climate[C_DAMP].z * smoothstep(56.0, 30.0, distance);
    // Rain cannot reach an underside, but river banks can still get wet.
    let exposed = rain_access(position, sky, distance) * step(-0.01, normal_y);
    if most <= 0.0 || (exposed <= 0.0 && climate[C_DAMP].y <= 0.0) { return 0.0; }
    let flat_noise = textureSampleLevel(noise, noise_sampler, (at.xz + at.yy * SEEP_LEAN) / 19.0, 0.0);
    let height = at.y - climate[C_DAMP].x;
    let bank = climate[C_DAMP].y * smoothstep(2.0, 0.2, height + 2.6 * (flat_noise.r - 0.35)) * step(-0.2, height);
    let seep = smoothstep(0.56, 0.80, flat_noise.r * 0.7 + flat_noise.g * 0.4);
    let puddle = smoothstep(0.92, 0.99, normal_y) * smoothstep(0.46, 0.69, flat_noise.b);
    return most * max(bank, max(seep * 0.7, puddle) * exposed);
}

// Two staggered sets of impacts. The expanding crest and its trailing
// trough fit inside their cell until the last ripple dies away. XY is
// the slope for reflections, Z the brief glint of the splash.
fn rain_ripples(position: vec3<f32>, sky: f32, distance: f32) -> vec3<f32> {
    if precipitation_quality == 0u || climate[C_DAMP].z <= 0.0 || distance >= 15.0 { return vec3<f32>(0.0); }
    let rain = climate[C_DAMP].z * rain_access(position, sky, distance) * (1.0 - smoothstep(7.0, 15.0, distance));
    if rain <= 0.0 { return vec3<f32>(0.0); }
    let p = vec2<f32>(frame.camera_block.xz & vec2<i32>(255)) + frame.camera_fraction.xz + position.xz;
    let pixel = distance * 2.0 / (frame.resolution.y * frame.projection[1].y);
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < precipitation_quality; i++) {
        let tile = p * 2.0 + f32(i) * 0.5;
        let hit = rain_impact(vec2<i32>(floor(tile)), i, false);
        let age = hit.age;
        let delta = (fract(tile) - hit.centre) * 0.5;
        let r = length(delta);
        let radial = delta / max(0.003, r);
        let front = (0.091 + 0.038 * hit.size) * sqrt(age);
        let width = 0.005 + pixel * 0.52;
        let crest = (r - front) / width;
        let trough = (r - front * 0.69) / width;
        let wave = (1.0 - age) * hit.force * (0.005 / width);
        let leading = exp(-crest * crest);
        let tilt = wave * (crest * leading - 0.56 * trough * exp(-trough * trough));
        // Only the lip facing the eye returns a bright sliver of sky.
        let toward = dot(radial, position.xz / max(length(position.xz), 0.01));
        let glint = smoothstep(0.25, 0.94, toward) * (0.068 + 0.23 * exp(-age * 19.0));
        sum += vec3<f32>(radial * tilt * 0.69, wave * leading * glint);
    }
    return sum * rain;
}

const SHIMMER_LEAN: vec2<f32> = vec2<f32>(0.16, 0.09);

// The pattern of light above the water: what a mirror that ripples would throw at a wall, 0 between the lines.
fn shimmer(at: vec3<f32>, normal: vec3<f32>, distance: f32) -> f32 {
    let height = at.y - climate[C_DAMP].x;
    let strength = climate[C_DAMP].y * smoothstep(0.45, -0.25, normal.y) * smoothstep(-0.05, 0.4, height)
        * exp(-max(height, 0.0) * 0.16) * smoothstep(44.0, 26.0, distance);
    if strength <= 0.01 { return 0.0; }
    // Up a wall the lines come from water further and further out.
    let source = at.xz + normal.xz * height * 0.8 + SHIMMER_LEAN * height;
    let lines = caustics(vec3<f32>(source.x, at.y, source.y), clamp(3.0 + height * 0.4, 3.0, 6.0),
        UP, Sea(0.10 * wave_height, 0.0));
    let bright = max(lines - 0.62, 0.0);
    return strength * min(bright * bright * 3.2, 3.5);
}

// The glare of the lamps on a wet surface that is a little rough (Trowbridge and Reitz, 1975).
fn lamp_glare(position: vec3<f32>, normal: vec3<f32>, view: vec3<f32>, level: f32, rough: f32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    if level <= 0.0 { return sum; }
    for (var i = 0u; i < 8u; i += 1u) {
        let lamp = climate[C_LAMPS + i * 2u];
        if lamp.w <= 0.0 { break; }
        let way = lamp.xyz - frame.camera_position - position;
        let facing_way = dot(normal, way);
        let far2 = dot(way, way);
        if facing_way <= 0.0 || far2 > 225.0 { continue; }
        let far = sqrt(far2);
        let to = way / max(far, 0.1);
        let facing = facing_way / max(far, 0.1);
        let halfway = normalize(to + view);
        let h = saturate(dot(normal, halfway));
        // A flame has a size, which close by makes its mirror picture larger.
        let r = min(rough + 0.12 / max(far, 0.5), 0.6);
        let k = h * h * (r * r - 1.0) + 1.0;
        let shape = min(r * r / (PI * k * k), 40.0);
        let color = climate[C_LAMPS + i * 2u + 1u];
        sum += color.rgb * color.w * reaches(level, way, lamp.w) * shape * facing * fresnel(dot(halfway, view), 0.04) * lamp_falloff(saturate(lamp.w - far / 15.0), 0.0);
    }
    return sum * climate[C_SURFACE].w * 0.9;
}
