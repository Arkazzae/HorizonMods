// The plain pack has no sampled lamp shadows to denoise.
fn traced_shadows() -> bool { return false; }

fn shadow_sample(now: vec3<f32>, mean: vec3<f32>, position: vec3<f32>, flatness: f32, age: f32) -> vec3<f32> {
    return now;
}
