// Shadows of lamps need ray tracing. This file is the pack without it: every lamp is still a guess, see light.wgsl.
// With "Ray Tracing: On" in the settings the mod installs shaders/rays/lamp_rays.wgsl in its place.

fn traced_lamps(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, screen: vec2<f32>) -> Traced {
    return no_rays();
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
