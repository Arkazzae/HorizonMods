// What wet rock and ice mirror. The material stage says how shiny a surface is and which way it leans; here a ray follows
// the finished picture until it passes behind something, as `on_screen` in reflect.wgsl does for water.

override water_quality: u32 = 2u;

// How far a ray may go on beside the screen, as a share of its width. The last column stands in for what is there.
const BESIDE: f32 = 0.10;

fn distance_at(uv: vec2<f32>) -> f32 {
    let p = frame.projection_inverse * vec4<f32>(0.0, 0.0, max(depth_at(uv), 1e-6), 1.0);
    return -p.z / p.w;
}

// The mirrored colour, and how much of the surface it takes.
fn mirror(uv: vec2<f32>, depth: f32, pixel: vec2<f32>) -> vec4<f32> {
    if water_quality < 2u || depth <= 0.0 || frame.eye_in != 0u || rays_mirror() { return vec4<f32>(0.0); }
    let surface = surface_at(vec2<i32>(uv * frame.resolution));
    if !surface.present || surface.smoothness < 0.1 { return vec4<f32>(0.0); }
    let position = view_position(uv, depth);
    let far = length(position);
    let view = -position / max(far, 1e-3);
    let facing = saturate(dot(view, surface.normal));
    let share = mix(0.045, 1.0, pow(1.0 - facing, 5.0)) * surface.smoothness * smoothstep(70.0, 40.0, far);
    if share < 0.012 { return vec4<f32>(0.0); }

    let grain = moving_noise(pixel);
    let blur = (vec3<f32>(grain, fract(grain * 7.13 + 0.31), fract(grain * 3.71 + 0.67)) - 0.5) * 0.10 * (1.0 - surface.smoothness);
    let way = normalize(reflect(-view, surface.normal) + blur);
    let origin = position + surface.normal * (0.02 + far * 0.002);
    let to_clip = frame.projection * frame.view;
    let steps = select(16u, 26u, water_quality > 2u);
    var near = 0.0;
    var hit = -1.0;
    for (var i = 0u; i < steps; i += 1u) {
        let k = (f32(i) + 0.3 + grain * 0.7) / f32(steps);
        let t = 0.08 + 1.4 * k + 34.0 * k * k * k;
        let clip = to_clip * vec4<f32>(origin + way * t, 1.0);
        if clip.w <= 0.05 { break; }
        let at = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
        if any(abs(at - 0.5) >= vec2<f32>(0.5 + BESIDE, 0.5)) { break; }
        let behind = clip.w - distance_at(at);
        if behind > 0.0 && behind < 0.4 + (t - near) * 1.3 {
            hit = t;
            break;
        }
        near = t;
    }
    if hit < 0.0 { return vec4<f32>(0.0); }
    for (var i = 0u; i < 5u; i += 1u) {
        let middle = (near + hit) * 0.5;
        let clip = to_clip * vec4<f32>(origin + way * middle, 1.0);
        if clip.w > distance_at(clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5) { hit = middle; } else { near = middle; }
    }
    let clip = to_clip * vec4<f32>(origin + way * hit, 1.0);
    let at = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
    let margin = min((min(at.x, 1.0 - at.x) + BESIDE) * 1.6, min(at.y, 1.0 - at.y));
    let color = textureSampleLevel(scene_color, linear_sampler, saturate(at), 0.0).rgb;
    return vec4<f32>(min(color, vec3<f32>(8.0)), share * smoothstep(0.0, 0.08, margin));
}
