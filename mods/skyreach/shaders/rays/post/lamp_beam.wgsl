// Shadows in the air around lamps: 1 where the lamp lights a point of the look, 0 where something stands between them.
// The point is picked by chance, more often where the light is strong (equiangular sampling, Kulla and Fajardo, 2012), so
// the frames add up to the share of the halo that is really there. `closest` is how far along the look it passes the lamp,
// `aside` how far from it, `begin` and `end` are the ends of the halo, counted from there.

override lamp_shadows: u32 = 1u;
override entity_shadows: bool = true;

// Tinted glass is visible through, but unlike ordinary glass it blocks light.
// Check all translucent candidates, even when there is water in front of the pane.
alias RayState = bool;

fn ray_step(c: RayCandidate, state: ptr<function, RayState>) -> u32 {
    if c.layer == RAY_TRANSLUCENT {
        if candidate_material(c) != M_TINTED_GLASS { return RAY_PASS; }
    } else if !candidate_stops(c) {
        return RAY_PASS;
    }
    *state = true;
    return RAY_END;
}

fn lamp_blocked(origin: vec3<f32>, direction: vec3<f32>, reach: f32) -> bool {
    var blocked = false;
    let layers = RAY_SOLID | RAY_TRANSLUCENT | select(0u, RAY_ENTITY, entity_shadows);
    _ = trace_step(origin, direction, reach, layers, &blocked);
    return blocked;
}

fn lamp_beam(direction: vec3<f32>, closest: f32, aside: f32, begin: f32, end: f32, lamp: vec3<f32>, dice: f32) -> f32 {
    if lamp_shadows == 0u || frame.has_ray_tracing == 0u { return 1.0; }
    let along = aside * tan(mix(atan(begin / aside), atan(end / aside), select(0.5, dice, temporal)));
    let point = direction * clamp(closest + along, closest + begin, closest + end - 0.05);
    let way = lamp - point;
    let far = length(way);
    // The lamp's own block, and a wall that the learned place of the lamp may touch, don't count.
    if far <= 0.9 { return 1.0; }
    return select(1.0, 0.0, lamp_blocked(point, way / far, far - 0.9));
}
