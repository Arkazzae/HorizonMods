const MOLD_GLOW: vec3<f32> = vec3<f32>(0.75, 1.0, 0.35);

// Ripe mold breathes, every patch in its own time. Whoever carries no light sees where not to step.
fn mold_glow(input: MaterialInput, albedo: vec3<f32>) -> vec3<f32> {
    let cell = floor(world(input.position) - input.normal * 0.01);
    let own = fract(sin(dot(cell.xz, vec2<f32>(12.99, 78.23))) * 437.5) * 2.0 * PI;
    let breath = select(0.55 + 0.45 * sin(frame.time * 0.8 + own + 0.35 * (cell.x + cell.z)), 0.6, reduced_flashing);
    let dark = 1.0 - smoothstep(0.0, 0.35, max(input.light.x, input.light.y));
    return albedo * MOLD_GLOW * breath * dark;
}
