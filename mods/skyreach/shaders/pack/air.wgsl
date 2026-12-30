// What the air does to colours: the gradient of the sky and the fog. Needs `climate` in the stage's `reads`.

override mist_quality: u32 = 1u;

// The sky without stars, aurora and bodies. Fog fades distant things into the same gradient, so there is no seam.
fn sky_gradient(direction: vec3<f32>) -> vec3<f32> {
    return calm_gradient(direction) + FLASH * climate[C_FLASH].w * flash_in_air(direction);
}

fn calm_gradient(direction: vec3<f32>) -> vec3<f32> {
    // Bends softly at the horizon. A plain max(y, 0) leaves a visible line there.
    let y = 0.5 * (direction.y + sqrt(direction.y * direction.y + 0.0016));
    let fog = climate[C_HORIZON].rgb;
    var color = mix(fog, climate[C_TOP].rgb, pow(min(y * 1.6, 1.0), 0.55));

    let flat_direction = normalize(direction.xz + vec2<f32>(1e-5, 0.0));
    let toward_sun = saturate(dot(flat_direction, normalize(climate[C_SUN].xz + vec2<f32>(1e-5, 0.0))) * 0.5 + 0.5);
    let away = 1.0 - toward_sun;
    // From a mountain you look down into the haze as well. It is lit less and less there, or it would be a bright wall.
    let below = exp(min(direction.y, 0.0) * 5.0);
    color += climate[C_GLOW].rgb * below * (pow(toward_sun, 5.0) * exp(-y * 6.0) + 0.25 * toward_sun * exp(-y * 14.0));
    color += climate[C_BELT].rgb * away * sqrt(away) * (bell(y - 0.17, 0.08) - 0.55 * bell(y, 0.07));

    let wall = climate[C_WALL];
    if wall.z > 0.0 {
        let faces = smoothstep(-0.15, 0.75, dot(flat_direction, wall.xy));
        let edge = max(0.34 * faces + 0.05 * sin(atan2(direction.z, direction.x) * 9.0), 0.02);
        color = mix(color, climate[C_WALL_COLOR].rgb, wall.z * faces * smoothstep(edge, edge * 0.35, direction.y));
    }
    return max(color, vec3<f32>(0.0));
}

// Share of the mist near the ground between the camera and a point. The volumetric pass draws it when it is on.
fn low_mist(position: vec3<f32>) -> f32 {
    let shape = climate[C_LOW_SHAPE];
    let y = position.y + frame.camera_position.y;
    let thick = climate[C_LOW].w * (1.0 - exp(-length(position) * 0.07));
    return thick * smoothstep(shape.x + shape.y, shape.x, y);
}

// Exposure, and on the surface a soft hand on what is brighter than snow in the shade: the film curve alone would turn
// every sunny snowfield into flat white. The colour is pressed as a whole, so it keeps its hue.
fn exposed(color: vec3<f32>) -> vec3<f32> {
    let c = color * climate[C_AMBIENT].w * exposure_scale;
    let peak = max(c.r, max(c.g, c.b));
    let knee = 0.42;
    if peak <= knee || climate[C_SURFACE].x <= 0.0 { return c; }
    let over = peak - knee;
    let pressed = knee + over / (1.0 + over * 0.42);
    return c * mix(1.0, pressed / peak, climate[C_SURFACE].x);
}

// The same scene-linear grade feeds the hand and the world. Contrast follows
// luminance so it cannot change the hue, even close to black. The film curve
// still handles display white and HDR headroom in the final pass.
fn graded(color: vec3<f32>) -> vec3<f32> {
    let y = max(luma(color), 0.0);
    let shade = climate[C_SHADE];
    let shine = climate[C_SHINE];
    let lean = mix(shade.rgb, shine.rgb, smoothstep(0.02, 0.50, y));
    let tone = y / (y + 0.17);
    // Keep detail in shaded bark and leaves below the contrast pivot.
    let toe = 0.23 * (1.0 - smoothstep(0.0, 0.066, y));
    let contrast = 1.0 + shade.w * (0.56 * tone - 0.33 + toe) * (1.0 - smoothstep(0.45, 1.20, y));

    // Restore colour to muted midtones. Leave flowers, deep greens, bright
    // snow and the cores of specular highlights close to their original hue.
    let peak = max(color.r, max(color.g, color.b));
    let low = min(color.r, min(color.g, color.b));
    let chroma = (peak - low) / max(peak, 0.001);
    let vivid = shine.w * (1.0 - smoothstep(0.32, 0.82, chroma)) * (4.0 * tone * (1.0 - tone));
    let tint = mix(lean, vec3<f32>(1.0), shade.w * smoothstep(0.48, 1.05, y));
    return (color + (color - vec3<f32>(y)) * vivid) * tint * contrast;
}

// ---- Lightning, see `C_FLASH`. While there is none, nothing here costs anything. ----

fn flash_in_air(direction: vec3<f32>) -> f32 {
    if climate[C_FLASH].w <= 0.0 { return 0.0; }
    return flash_through_air(climate[C_FLASH].xyz, direction, climate[C_FOG].w) * climate[C_TOP].w * (1.0 - climate[C_CEILING].w);
}

// What falls on a surface under the open sky. No shadows: the light comes out of a whole cloud.
fn flash_light(position: vec3<f32>, normal: vec3<f32>, sky_level: f32) -> vec3<f32> {
    if climate[C_FLASH].w <= 0.0 || sky_level <= 0.0 { return vec3<f32>(0.0); }
    let way = climate[C_FLASH].xyz - frame.camera_position - position;
    let facing = 0.35 + 0.65 * saturate(dot(normal, way / max(length(way), 1.0)) * 0.8 + 0.2);
    return FLASH * climate[C_FLASH].w * climate[C_TOP].w * facing * flash_upon(climate[C_FLASH].xyz, position, sky_level);
}
