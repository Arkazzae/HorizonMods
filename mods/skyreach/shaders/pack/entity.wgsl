// Mobs, items, particles and the hand, lit as the terrain is.

// Water in the air or under the surface, and the two blues that the game gives its particles: falling drops, and the
// specks that float in water.
const DRIP: vec3<f32> = vec3<f32>(0.25, 0.37, 0.43);
const DROP_BLUE: vec3<f32> = vec3<f32>(0.033, 0.073, 1.0);
const SPECK_BLUE: vec3<f32> = vec3<f32>(0.133, 0.133, 0.448);

// How much of the sun or moon gets to a particle. It is so small that one look at the map of shadows is enough.
fn sun_on_particle(position: vec3<f32>, sky_level: f32) -> f32 {
    let open = smoothstep(0.75, 1.0, sky_level);
    if !shadows || open <= 0.0 { return open; }
    let p = shadow_position(position + frame.light_direction * 0.1);
    let off = abs(p * 2.0 - 1.0);
    let known = climate[C_LIGHT].w * fade_out(0.84, 0.985, max(off.x, max(off.y, off.z)));
    return open * mix(1.0, textureSampleCompareLevel(shadow_map, shadow_sampler, p.xy, p.z), known);
}

fn entity(raw: EntityInput) -> Surface {
    sky_there = raw.light.y;
    var input = raw;
    let face = select(input.normal, vec3<f32>(0.0), input.kind == 4u);
    let filtered = filter_moving(input.position, face, input.light.x, input.colored_light);
    input.light.x = filtered.a;
    input.colored_light = filtered.rgb;
    // Next to the water of the pack those blues look like paint and ink.
    let drop = input.kind == 4u && min(distance(input.tint.rgb, DROP_BLUE), distance(input.tint.rgb, SPECK_BLUE)) < 0.04;
    let base = input.albedo.rgb * select(input.tint.rgb, DRIP, drop);
    let alpha = input.albedo.a * input.tint.a;
    // The game lays its flash (a hurt mob, TNT) over the surface in its gamma, before the light.
    let gamma = vec3<f32>(1.0 / 2.2);
    let flashed = pow(mix(pow(base, gamma), pow(input.overlay.rgb, gamma), input.overlay.a), vec3<f32>(2.2));

    var color: vec3<f32>;
    // Both light channels can reach 15 on an ordinary mob near a lamp.
    // Horizon tags emissive layers such as eyes separately from the body.
    if input.light_source_tier > 0u || (input.kind == 4u && input.full_light) {
        let strength = select(1.0, 1.6, input.light_source_tier >= 3u);
        color = flashed * (1.0 + strength * climate[C_LOW_SHAPE].z);
    } else if input.kind == 4u {
        // Particles face the camera, so their normal says nothing. Light them from all sides.
        let clouds = cloud_light(input.position, input.light.y);
        let light = lamp_light(input.position, input.light.x) + climate[C_AMBIENT].rgb
            + clouds.sky * input.light.y + climate[C_LIGHT].rgb * (0.5 * clouds.sun * sun_on_particle(input.position, input.light.y))
            + climate[C_CEILING].rgb * 0.35 + climate[C_FOG].rgb * 2.0 * climate[C_CEILING].w;
        color = flashed * (light + input.colored_light);
    } else {
        // Move only the sun-shadow probe past the player. A lamp should
        // stay the same distance from the hand as the sun moves.
        let hand = input.kind == 3u;
        let light = lit_relief(input.position, input.normal, input.normal, input.light,
            1.0, select(0.25, 0.6, hand), input.screen, select(0.0, 2.0, hand), false);
        color = flashed * (light.total * select(1.0, 1.15, hand) + input.colored_light * 1.2);
    }

    if input.kind == 3u {
        // The hand is drawn over the finished picture, after every pass below, so it gets their curve here.
        return Surface(vec4<f32>(film(saturated(graded(exposed(color)), climate[C_SKY_LIGHT].w * saturation_scale)), alpha));
    }
    return Surface(vec4<f32>(fogged(color, input.position), alpha));
}
