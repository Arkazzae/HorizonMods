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
