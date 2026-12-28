// What running water does to a cave: the rock next to it is wet, dark and shiny, and the light it throws back wanders over
// the walls and the ceiling. The mod says where the surface of the water is, see `C_DAMP`.

// How wet the rock is, 0-1: all along the water, and in streaks where it seeps through.
fn wetness(at: vec3<f32>, sky: f32, normal_y: f32, distance: f32) -> f32 {
    let most = climate[C_DAMP].z * smoothstep(56.0, 30.0, distance);
    // Direct skylight stays at level 15 down a shaft. Even one lateral
    // step drops to 14. Fade across that last step at the edge of a roof.
    // Rain cannot reach an underside, but river banks can still get wet.
    let exposed = smoothstep(14.0 / 15.0, 1.0, sky) * step(-0.01, normal_y);
    if most <= 0.0 || (exposed <= 0.0 && climate[C_DAMP].y <= 0.0) { return 0.0; }
    let flat_noise = textureSampleLevel(noise, noise_sampler, (at.xz + at.yy * vec2<f32>(0.31, 0.17)) / 19.0, 0.0);
    let height = at.y - climate[C_DAMP].x;
    let bank = climate[C_DAMP].y * smoothstep(2.0, 0.2, height + 2.6 * (flat_noise.r - 0.35)) * step(-0.2, height);
    let seep = smoothstep(0.56, 0.80, flat_noise.r * 0.7 + flat_noise.g * 0.4);
    return most * max(bank, seep * 0.7 * exposed);
}

// The pattern of light above the water: what a mirror that ripples would throw at a wall, 0 between the lines.
fn shimmer(at: vec3<f32>, normal: vec3<f32>, distance: f32) -> f32 {
    let height = at.y - climate[C_DAMP].x;
    let strength = climate[C_DAMP].y * smoothstep(0.45, -0.25, normal.y) * smoothstep(-0.05, 0.4, height)
        * exp(-max(height, 0.0) * 0.16) * smoothstep(44.0, 26.0, distance);
    if strength <= 0.01 { return 0.0; }
    // Up a wall the lines come from water further and further out.
    let source = at.xz + normal.xz * height * 0.8 + vec2<f32>(0.16, 0.09) * height;
    let lines = caustics(vec3<f32>(source.x, 0.0, source.y), clamp(3.0 + height * 0.4, 3.0, 6.0), vec3<f32>(0.0, 1.0, 0.0), Sea(0.10, 0.0));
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
