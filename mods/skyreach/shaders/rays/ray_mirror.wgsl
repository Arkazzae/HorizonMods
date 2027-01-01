// What a mirrored ray meets in the world, on the screen or not. The surface there gets the light of the pack without the
// finer things: no waves, no wet rock, no second mirror and no shadows of lamps.

const ICE_DEPTH: vec3<f32> = vec3<f32>(0.10, 0.28, 0.39);

// What the surface gives off by itself, close to what material.wgsl makes of it.
fn mirrored_glow(hit: RayHit, id: u32, albedo: vec3<f32>) -> vec3<f32> {
    let strength = 6.0 * climate[C_LOW_SHAPE].z;
    if hit.material == M_ICE_LAMP {
        let facets = smoothstep(0.37, 0.75, luma(hit.albedo.rgb));
        return albedo * strength * mix(0.24, 0.08 + 0.28 * facets, climate[C_SURFACE].z) * hit.emission;
    }
    if hit.material == M_ICE_CRYSTAL { return crystal_glint(albedo, hit.emission); }
    if id == M_CRYSTAL { return albedo * strength * 0.45 * hit.emission; }
    if id == M_MOLTEN || hit.fluid == 2u { return albedo * strength; }
    if id == M_GLOW_PLANT { return albedo * strength * 0.25 * hit.emission; }
    let flame = smoothstep(0.30, 0.75, max(albedo.r, max(albedo.g, albedo.b)));
    return albedo * flame * strength * hit.emission * step(0.01, hit.emission);
}

// `worth` is how much of it the eye will see: the light of every lamp is worked out only where that shows.
fn ray_mirror(origin: vec3<f32>, direction: vec3<f32>, screen: vec2<f32>, worth: f32) -> Seen {
    let nothing = Seen(vec3<f32>(0.0), 0.0);
    if !rays_mirror() { return nothing; }
    var first = trace_layers(origin, direction, 160.0, RAY_SOLID | RAY_TRANSLUCENT | RAY_ENTITY);
    if first.distance >= 0.0 && first.translucent && first.fluid == 0u && first.albedo.a < 0.6 {
        // Clear glass: what stands behind it counts.
        let before = first.distance + 0.01;
        first = trace_layers(origin + direction * before, direction, 160.0 - before, RAY_SOLID | RAY_ENTITY);
        if first.distance >= 0.0 { first.distance += before; }
    }
    let hit = first;
    if hit.distance < 0.0 { return nothing; }

    let id = looks_like(hit.material);
    let tint = hit.shaded_tint.rgb / select(vanilla_shade(hit.normal), max(hit.shade, 0.1), hit.entity);
    var albedo = hit.albedo.rgb * min(tint, vec3<f32>(1.0));
    if hit.material == M_ICICLE || hit.material == M_ICE_CRYSTAL {
        albedo = ice_point(hit.material, hit.position, hit.normal, hit.tangent,
                           luma(hit.albedo.rgb), ICE_DEPTH);
    }
    var soft = 0.0;
    if id == M_SNOW { soft = 0.45; }
    if id == M_PLANT || id == M_LEAVES || id == M_GLOW_PLANT { soft = 0.7; }
    if hit.entity { soft = 0.25; }
    lamps_quick(smoothstep(0.05, 0.10, worth));
    var light = lit_surface(hit.position, hit.normal, hit.light, 1.0, soft, screen).total;
    if hit.material == M_ICE_CRYSTAL { light = crystal_light(light); }
    lamps_exact();
    var color = albedo * light;
    if hit.fluid == 1u {
        let air = mirrored_air(reflect(direction, hit.normal), hit.light, vec3<f32>(0.0));
        color = mix(climate[C_WATER].rgb * (0.30 + 1.5 * light), air, fresnel(saturate(dot(-direction, hit.normal)), 0.02));
    }
    let glow = mirrored_glow(hit, id, albedo);
    if any(glow > vec3<f32>(0.0)) { color = (color + glow) * held_back(color + glow, albedo); }
    // The air between the mirror and the thing. The one between the eye and the mirror comes with the surface itself.
    color = mix(color, sky_gradient(direction), fog_amount(hit.distance, climate[C_FOG].w));
    // The scene of the rays ends somewhere, the sky takes over before that.
    let reach = max(frame.ray_distance, 32.0);
    let there = max(abs(hit.position.x), abs(hit.position.z));
    return Seen(min(color, vec3<f32>(8.0)), smoothstep(reach, reach * 0.8, there));
}
