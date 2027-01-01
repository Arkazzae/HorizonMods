// Shadows of lamps need ray tracing. This file is the pack without it: every lamp is still a guess, see light.wgsl.
// With "Ray Tracing: On" in the settings the mod installs shaders/rays/lamp_rays.wgsl in its place.

fn traced_lamps(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, screen: vec2<f32>) -> Traced {
    return no_rays();
}

// What the walls of the room give back, beside the light that lamps send straight to a surface. `bounce` comes from the map of
// lamps around the camera. A guessed lamp holds a part of it already, so only the rest is added.
fn lamp_returns(visible: vec3<f32>, seen: vec3<f32>, bounce: vec3<f32>) -> vec3<f32> {
    let diffuse = visible * 0.25;
    let lit = smoothstep(0.01, 0.06, max(visible.r, max(visible.g, visible.b)));
    return mix(mix(bounce, min(bounce, diffuse * 2.0 + 0.01), lit), diffuse, 0.65 * lit);
}

// Use the visibility map from pool_light.wgsl. Block light still limits the effect in dark caves.
fn pool_traced(position: vec3<f32>) -> f32 { return 0.0; }
fn pool_seen(position: vec3<f32>, water: vec3<f32>, level: f32, screen: vec2<f32>) -> f32 {
    return smoothstep(0.0, 0.14, level);
}
fn pool_dice(screen: vec2<f32>) -> f32 { return 0.5; }

// How carefully lamps are traced. Nothing to choose here.
fn lamps_quick(worth: f32) {}
fn lamps_exact() {}
