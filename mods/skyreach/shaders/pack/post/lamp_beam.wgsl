// Whether a lamp lights the air on the way of a look. Without ray tracing nobody knows, so it does; with it the mod
// installs shaders/rays/post/lamp_beam.wgsl in the place of this file.

fn lamp_beam(direction: vec3<f32>, closest: f32, aside: f32, begin: f32, end: f32, lamp: vec3<f32>, dice: f32) -> f32 {
    return 1.0;
}
