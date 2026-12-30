// Soft shade where things meet: under eaves, between branches, along the foot of a wall. Vanilla's own shade of corners
// knows only whole blocks. For each pixel a few points around it on the screen say how much of the sky they hide
// (the estimator of McGuire's "Alchemy" ambient occlusion, 2011). Only under the open sky.

override nooks: bool = true;

const AROUND: f32 = 1.4;

// Always at the middle of a pixel of the depth. Between them flat ground seems to have steps.
fn place_at(uv: vec2<f32>) -> vec3<f32> {
    let at = (floor(uv * frame.resolution) + 0.5) / frame.resolution;
    return view_position(at, max(depth_at(at), 1e-6));
}

// The shorter of the two steps lies on the same surface, the longer one may cross an edge.
fn step_along(here: vec3<f32>, uv: vec2<f32>, o: vec2<f32>) -> vec3<f32> {
    let a = place_at(uv + o) - here;
    let b = here - place_at(uv - o);
    return select(b, a, dot(a, a) < dot(b, b));
}

// Water records the original wall and pool faces for the flow scan.
// Their right angle is inside a single curved sheet, not a solid corner.
fn water_face(uv: vec2<f32>) -> bool {
    let face = translucent_surface_at(vec2<i32>(uv * frame.resolution));
    return face.present && face.smoothness > 0.98
        && (abs(face.data - 0.5) < 0.02 || abs(face.data - 1.0) < 0.02);
}

fn post(input: PostInput) -> vec4<f32> {
    if input.depth <= 0.0 || climate[C_SURFACE].x <= 0.01 { return vec4<f32>(1.0); }
    // A pixel of this half-size picture lies on the corner of four, which rounds now here, now there. Take one of them.
    let at = (floor(input.uv * frame.resolution - 0.25) + 0.5) / frame.resolution;
    let here = place_at(at);
    let distance = length(here);
    // Compose attenuates contact shade with the air along the view ray.
    // Fade the last traces out where the terrain itself blends into sky.
    let extent = max(length(here.xz), abs(here.y));
    let end = max(frame.fog_render.y, 1.0);
    let edge = smoothstep(0.78, 1.0, extent / end) * step(1.0, frame.fog_render.y);
    let haze = smoothstep(1.55, 2.15, distance * climate[C_FOG].w * fog_scale);
    let visible = climate[C_SURFACE].x * (1.0 - max(edge, haze));
    if visible <= 0.0 { return vec4<f32>(1.0); }
    let water = distance < 62.0 && water_face(at);
    let px = 1.0 / frame.resolution;
    // Distant tiles lack corner light. Gradually widen the same nine taps
    // from a block corner to the foot of a tree and then a fold in a hill.
    let distant = max(smoothstep(48.0, 144.0, distance), detail_blend(here) * 0.72);
    let radius = mix(AROUND, clamp(distance * 0.016, AROUND, 16.0), distant);
    let size = radius / AROUND;
    let dx = step_along(here, at, vec2<f32>(px.x, 0.0));
    let dy = step_along(here, at, vec2<f32>(0.0, px.y));
    // Even the shorter step may cross a silhouette or an isolated leaf.
    // Avoid projecting its normal onto a different ridge behind it.
    let jump = max(dot(dx, dx), dot(dy, dy)) / (radius * radius);
    let stable = 1.0 - distant * smoothstep(0.36, 1.44, jump);
    if stable <= 0.0 { return vec4<f32>(1.0); }
    let face = cross(dy, dx);
    let normal = face * inverseSqrt(max(dot(face, face), 1e-20));
    let reach = clamp(radius * 0.5 * frame.projection[1][1] / max(distance, 0.001), 6.0 * px.y, 0.22);
    let bias = mix(0.015 + distance * 0.0015, radius * 0.036, distant);
    // Outside the detailed shadow map a neighbour on the sunward side
    // blocks more incident light. Under cloud cover the response is softer.
    let sun = distant * smoothstep(0.12, 0.95, luma(climate[C_LIGHT].rgb));
    let turn = moving_noise(input.pixel) * 2.0 * PI;
    var hidden = 0.0;
    for (var i = 0; i < 9; i += 1) {
        let angle = f32(i) * 2.39996 + turn;
        let r = (f32(i) + 0.6) / 9.0 * reach;
        let uv = at + vec2<f32>(cos(angle) * frame.resolution.y / frame.resolution.x, sin(angle)) * r;
        if any(uv <= vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0)) { continue; }
        // Measure offsets in units of the growing footprint. This keeps
        // the falloff and the maximum contribution of one tap bounded.
        let v = (place_at(uv) - here) / size;
        let far = dot(v, v);
        let above = dot(v, normal) - bias / size;
        if above <= 0.0 || far >= AROUND * AROUND * 3.0 || (water && water_face(uv)) { continue; }
        let toward = dot(v, climate[C_LIGHT_FROM].xyz) * inverseSqrt(max(far, 1e-6));
        let weight = 1.0 + 0.75 * sun * smoothstep(0.45, 0.95, toward);
        hidden += weight * above / (far + 0.06) * (1.0 - smoothstep(AROUND * AROUND * 0.4, AROUND * AROUND * 3.0, far));
    }
    let shade = min(hidden / 9.0 * 1.6, 1.0 - 0.38 * distant);
    return vec4<f32>(vec3<f32>(1.0 - shade * visible * stable), 1.0);
}
