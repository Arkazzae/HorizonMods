// Mobs, items, particles and the hand, lit as the terrain is.

fn entity(input: EntityInput) -> Surface {
    let base = input.albedo.rgb * input.tint.rgb;
    let alpha = input.albedo.a * input.tint.a;
    // The game lays its flash (a hurt mob, TNT) over the surface in its gamma, before the light.
    let gamma = vec3<f32>(1.0 / 2.2);
    let flashed = pow(mix(pow(base, gamma), pow(input.overlay.rgb, gamma), input.overlay.a), vec3<f32>(2.2));

    own_lamps = false && length(input.position) < 9.0;

    var color: vec3<f32>;
    // Full block and sky light at once is a layer that glows, unless it simply stands next to a lamp by day.
    let glows = input.full_light && climate[C_SURFACE].x * climate[C_SUN_COLOR].w < 0.4;
    if glows {
        color = flashed * (1.0 + 1.6 * climate[C_LOW_SHAPE].z);
    } else if input.kind == 4u {
        // Particles face the camera, so their normal says nothing. Light them from all sides.
        let light = lamp_light(input.position, input.light.x) + climate[C_AMBIENT].rgb
            + climate[C_SKY_LIGHT].rgb * input.light.y + climate[C_LIGHT].rgb * smoothstep(0.75, 1.0, input.light.y) * 0.5
            + climate[C_CEILING].rgb * 0.35 + climate[C_FOG].rgb * 2.0 * climate[C_CEILING].w;
        color = flashed * (light + input.colored_light);
    } else {
        // The hand would stand in the shadow of the player's own body, so its light is taken from two steps towards the sun.
        let hand = input.kind == 3u;
        let place = select(input.position, input.position + frame.light_direction * 2.0, hand);
        let light = lit_surface(place, input.normal, input.light, 1.0, select(0.25, 0.6, hand), input.screen);
        color = flashed * (light.total * select(1.0, 1.15, hand) + input.colored_light * 1.2);
    }

    if input.kind == 3u {
        // The hand is drawn over the finished picture, after every pass below, so it gets their curve here.
        return Surface(vec4<f32>(film(saturated(graded(exposed(color)), climate[C_SKY_LIGHT].w * saturation_scale)), alpha));
    }
    return Surface(vec4<f32>(fogged(color, input.position), alpha));
}
