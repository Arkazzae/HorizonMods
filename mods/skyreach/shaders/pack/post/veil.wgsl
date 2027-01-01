// The clouds between the camera and the land behind them, half the size of the picture. A ray meets the rim of a cloud
// now a little earlier, now a little later. One ray for every pixel left that as grain on the mountains: compose takes the
// mean of the rays around a pixel that end at the same distance, as it does with mist.

fn post(input: PostInput) -> vec4<f32> {
    // Sky pixels have their clouds from cloud_view, and precipitation comes later.
    let depth = depth_at(input.uv - 0.25 / frame.resolution);
    if depth <= 0.0 || climate[C_TOP].w <= 0.0 { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let point = view_position(input.uv - frame.jitter * vec2<f32>(0.5, -0.5), depth);
    if !among_clouds(point) {
        if frame.camera_position.y <= climate[C_CLOUDS].x - HANGS { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
        // Looking down out of the clouds, all of them end before this land does. The whole column is in cloud_view already,
        // and far smoother there.
        return textureSampleLevel(cloud_view, linear_sampler, input.uv, 0.0);
    }
    // Houses stand on peaks too, and no cloud drifts through a closed room. The map of roofs is whole up to 48 blocks: a
    // way that is still indoors by then doesn't come out either.
    let eye = frame.camera_position;
    let at = eye + point * min(1.0, 48.0 / max(length(point.xz), 1.0)) - cover_corner();
    let roof = f32(local_sources[cover_index(vec2<i32>(floor(at.xz)))]);
    // The ceiling is the underside of a block, open ground the top of one.
    let room = indoors_at(eye) * smoothstep(0.25, 0.75, roof - at.y);
    if room >= 1.0 { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    return mix(clouds_before(point, input.pixel), vec4<f32>(0.0, 0.0, 0.0, 1.0), room);
}
