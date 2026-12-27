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
    if distance > 90.0 { return vec4<f32>(1.0); }
    let water = distance < 62.0 && water_face(at);
    let px = 1.0 / frame.resolution;
    let normal = normalize(cross(step_along(here, at, vec2<f32>(0.0, px.y)), step_along(here, at, vec2<f32>(px.x, 0.0))));
    let reach = clamp(AROUND * 0.5 * frame.projection[1][1] / distance, 6.0 * px.y, 0.22);
    let turn = moving_noise(input.pixel) * 2.0 * PI;
    var hidden = 0.0;
    for (var i = 0; i < 9; i += 1) {
        let angle = f32(i) * 2.39996 + turn;
        let r = (f32(i) + 0.6) / 9.0 * reach;
        let uv = at + vec2<f32>(cos(angle) * frame.resolution.y / frame.resolution.x, sin(angle)) * r;
        if any(uv <= vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0)) { continue; }
        let v = place_at(uv) - here;
        let far = dot(v, v);
        let above = dot(v, normal) - 0.015 - distance * 0.0015;
        if above <= 0.0 || (water && water_face(uv)) { continue; }
        hidden += above / (far + 0.06) * smoothstep(AROUND * AROUND * 3.0, AROUND * AROUND * 0.4, far);
    }
    let open = saturate(1.0 - hidden / 9.0 * 1.6);
    return vec4<f32>(vec3<f32>(mix(1.0, open, smoothstep(90.0, 50.0, distance) * climate[C_SURFACE].x)), 1.0);
}
