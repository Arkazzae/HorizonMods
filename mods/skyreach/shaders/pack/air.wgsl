// What the air does to colours: the gradient of the sky and the fog. Needs `climate` in the stage's `reads`.

override mist_quality: u32 = 1u;

const EARTH_SHADOW: vec3<f32> = vec3<f32>(0.50, 0.52, 0.20);

// How fast the dust over a desert thins out as the view climbs. Its red ends first and its green last, or gold would turn
// into blue by way of pink.
const DUST_ENDS: vec3<f32> = vec3<f32>(9.5, 6.0, 8.0);

// The sky without stars, aurora and bodies. Fog fades distant things into the same gradient, so there is no seam.
fn sky_gradient(direction: vec3<f32>) -> vec3<f32> {
    return calm_gradient(direction) + FLASH * climate[C_FLASH].w * flash_in_air(direction);
}

fn calm_gradient(direction: vec3<f32>) -> vec3<f32> {
    // Bends softly at the horizon. A plain max(y, 0) leaves a visible line there.
    let y = 0.5 * (direction.y + sqrt(direction.y * direction.y + 0.0016));
    let fog = climate[C_HORIZON].rgb;
    var color = mix(fog, climate[C_TOP].rgb, pow(min(y * 1.6, 1.0), 0.55));
    // Dust stays low over the horizon.
    let dust = climate[C_DUST];
    color = mix(color, dust.rgb, dust.a * exp(-y * DUST_ENDS));

    let flat_direction = normalize(direction.xz + vec2<f32>(1e-5, 0.0));
    let toward_sun = saturate(dot(flat_direction, normalize(climate[C_SUN].xz + vec2<f32>(1e-5, 0.0))) * 0.5 + 0.5);
    let away = 1.0 - toward_sun;
    // From a mountain you look down into the haze as well. It is lit less and less there, or it would be a bright wall.
    let below = exp(min(direction.y, 0.0) * 5.0);
    color += climate[C_GLOW].rgb * below * (pow(toward_sun, 5.0) * exp(-y * 6.0) + 0.25 * toward_sun * exp(-y * 14.0));
    // Below the pink belt lies the shadow of the earth. It is slate blue, so it loses more red and green than blue.
    color += climate[C_BELT].rgb * away * sqrt(away) * (bell(y - 0.17, 0.08) - EARTH_SHADOW * bell(y, 0.07));

    let wall = climate[C_WALL];
    if wall.z > 0.0 {
        let faces = smoothstep(-0.15, 0.75, dot(flat_direction, wall.xy));
        let edge = max(0.34 * faces + 0.05 * sin(atan2(direction.z, direction.x) * 9.0), 0.02);
        color = mix(color, climate[C_WALL_COLOR].rgb, wall.z * faces * smoothstep(edge, edge * 0.35, direction.y));
    }
    return max(color, vec3<f32>(0.0));
}

// Share of the mist near the ground between the camera and a point. The volumetric pass draws it when it is on.
fn low_mist(position: vec3<f32>, shape: vec4<f32>) -> f32 {
    let y = position.y + frame.camera_position.y;
    let thick = climate[C_LOW].w * (1.0 - exp(-length(position) * 0.07));
    return thick * smoothstep(shape.x + shape.y, shape.x, y);
}

// ---- Lightning, see `C_FLASH`. While there is none, nothing here costs anything. ----

fn flash_in_air(direction: vec3<f32>) -> f32 {
    if climate[C_FLASH].w <= 0.0 { return 0.0; }
    return flash_through_air(climate[C_FLASH].xyz, direction, climate[C_FOG].w) * climate[C_TOP].w * (1.0 - climate[C_CEILING].w);
}

// What falls on a surface under the open sky. No shadows: the light comes out of a whole cloud.
fn flash_light(position: vec3<f32>, normal: vec3<f32>, sky_level: f32) -> vec3<f32> {
    let flash = climate[C_FLASH];
    if flash.w <= 0.0 || sky_level <= 0.0 { return vec3<f32>(0.0); }
    let way = flash.xyz - frame.camera_position - position;
    let facing = 0.35 + 0.65 * saturate(dot(normal, way / max(length(way), 1.0)) * 0.8 + 0.2);
    return FLASH * flash.w * climate[C_TOP].w * facing * flash_upon(flash.xyz, position, sky_level);
}
