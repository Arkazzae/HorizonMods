// Reflections of things outside the picture need ray tracing. This file is the pack without it: what the screen doesn't
// know stays sky or cave air. With "Ray Tracing: On" the mod installs shaders/rays/ray_mirror.wgsl in its place.

fn ray_mirror(origin: vec3<f32>, direction: vec3<f32>, screen: vec2<f32>, worth: f32) -> Seen {
    return Seen(vec3<f32>(0.0), 0.0);
}
