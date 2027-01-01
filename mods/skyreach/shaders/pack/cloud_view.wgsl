// The clouds of the picture, before the world draws: half its size, a different grain every frame, and most of the result
// taken from the last frame. The sky stage lays them behind the terrain, so edges stay sharp and glass shows them too.

fn ray(uv: vec2<f32>) -> vec3<f32> {
    let clip = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.5, 1.0);
    let far = frame.projection_inverse * clip;
    let near = frame.projection_inverse * vec4<f32>(clip.xy, 1.0, 1.0);
    return normalize((frame.view_inverse * vec4<f32>(far.xyz / far.w - near.xyz / near.w, 0.0)).xyz);
}

fn dome_transmission(uv: vec2<f32>) -> f32 {
    return textureSampleLevel(sky_dome, linear_sampler, uv, 0.0).a;
}

// A point along the view ray sees sunlight through a different patch
// of the cloud layer. All those patches project onto the line through
// the pixel and the solar disc. The full sky dome also covers the part
// outside the viewport, including when the sun itself is out of frame.
fn sunbeams(direction: vec3<f32>, through: f32, dither: f32) -> vec3<f32> {
    let sun = climate[C_SUN].xyz;
    let cosine = dot(direction, sun);
    let below = smoothstep(0.0, 60.0, cloud_floor() - frame.camera_position.y);
    let strength = climate[C_GLOW].w * climate[C_CLOUD_DRIFT].z * below
        * smoothstep(0.0, 0.12, sun.y) * smoothstep(0.0, 0.16, direction.y)
        * smoothstep(0.50, 0.95, cosine) * through;
    if mist_quality < 2u || strength <= 0.0 || frame.eye_in != 0u { return vec3<f32>(0.0); }

    // At a fraction t of the climb to the cloud base the intersection
    // is proportional to (1-t) sun/sun.y + t direction/direction.y.
    // dome_uv divides by the vector length in the octahedral metric.
    let start = sun * direction.y;
    let end = direction * sun.y;
    var light = 0.0;
    const taps = 12u;
    for (var i = 0u; i < taps; i++) {
        // More of the air that scatters the light is near the ground.
        let u = (f32(i) + dither) / f32(taps);
        light += dome_transmission(dome_uv(mix(start, end, u * u)));
    }
    // The clear sky already has a solar halo. Let the shafts stand out
    // when the sun passes behind a broken cloud bank. Sample across the
    // disc so one moving cloud texel cannot make the whole sky pulse.
    let disk = dome_uv(sun);
    let offset = vec2<f32>(0.012, 0.0);
    let clear = 0.25 * (dome_transmission(disk + offset) + dome_transmission(disk - offset)
        + dome_transmission(disk + offset.yx) + dome_transmission(disk - offset.yx));
    let scatter = forward(cosine, 0.72);
    let phase = scatter / (1.0 + 0.09 * scatter);
    return climate[C_LIGHT].rgb * (mix(0.021, 0.0015, clear) * phase * strength * light / f32(taps));
}

fn compute(input: ComputeInput) {
    let size = textureDimensions(cloud_view);
    let texel = input.cell.xy;
    if !input.in_bounds || any(texel >= size) { return; }
    var seen = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    // How far away the clouds here are, 0 where there are none. The temporal pass follows them by it.
    var away = 0.0;
    let layer = climate[C_CLOUDS];
    if cloud_quality == 0u || climate[C_TOP].w <= 0.01 {
        textureStore(cloud_view, vec2<i32>(texel), seen);
        textureStore(cloud_away, vec2<i32>(texel), vec4<f32>(away));
        return;
    }
    // Retain a complete sky behind the wall in case it opens this frame.
    // Cycle whole workgroups so the expensive march stays coherent. The
    // five-frame rotation visits every phase of the 64-frame jitter.
    const interval = 5u;
    let history = climate[C_CLOUD_HISTORY];
    let visible = u32(history.y) | (u32(history.z) << 16u);
    let center = vec2<f32>(texel / 8u * 8u + 4u) / vec2<f32>(size);
    let covered = history.x >= 8.0 && (visible & sky_tile(center)) == 0u;
    if covered && (texel.x / 8u + 2u * (texel.y / 8u) + frame.frame_index) % interval != 0u {
        textureStore(cloud_view, vec2<i32>(texel), textureLoad(cloud_view_previous, vec2<i32>(texel), 0));
        textureStore(cloud_away, vec2<i32>(texel), textureLoad(cloud_away_previous, vec2<i32>(texel), 0));
        return;
    }
    // Every frame looks through another corner of the texel (Roberts' R2 sequence, 2018).
    let turn = f32(frame.frame_index % 64u);
    let corner = fract(vec2<f32>(0.7548777, 0.5698403) * turn);
    let direction = ray((vec2<f32>(texel) + corner) / vec2<f32>(size));
    if direction.y > -0.2 || frame.camera_position.y > cloud_floor() {
        let dither = fract(hash21(vec2<f32>(texel)) + turn * 0.6180340);
        let steps = array<u32, 4>(0u, 20u, 34u, 56u)[cloud_quality];
        let now = clouds(frame.camera_position, direction, CLOUD_REACH, steps, dither);
        var falling = Clouds(vec3<f32>(0.0), 1.0, 900.0, 0.0);
        if showers[0] != 0u {
            falling = curtains(frame.camera_position, direction, CLOUD_REACH, dither);
        }
        let past = mix(vec2<f32>(falling.through, 1.0), vec2<f32>(1.0, now.through), up_in_clouds());
        seen = vec4<f32>(now.light * past.x + falling.light * past.y, now.through * falling.through);
        // The light of lightning on the cloud and the rain or snow that this ray found, each by its own share.
        let of_cloud = (1.0 - now.through) * past.x;
        let of_snow = (1.0 - falling.through) * past.y;
        let flash = FLASH * (now.flash * of_cloud + falling.flash * of_snow);
        seen = vec4<f32>(seen.rgb + flash * climate[C_FLASH].w, seen.a);
        seen = vec4<f32>(seen.rgb + sunbeams(direction, seen.a, dither), seen.a);

        // The sky behind is smooth. What seems to move is the cloud, however thin it is.
        if now.through < 0.95 { away = now.distance; }

        // Where was this piece of cloud a frame ago? Close to the eye it is fog without shapes, and through a wisp of it one
        // sees what is behind. Followed there, it would bring in bright flecks of clouds from another part of the sky.
        let straight = ray((vec2<f32>(texel) + 0.5) / vec2<f32>(size));
        let motion = frame.camera_motion * smoothstep(60.0, 160.0, now.distance);
        let before = frame.previous_view_projection * vec4<f32>(straight * now.distance + motion, 1.0);
        let uv = before.xy / before.w * vec2<f32>(0.5, -0.5) + 0.5;
        if frame.reset_reasons == 0u && frame.delta_time > 0.0 && before.w > 0.0 && all(uv > vec2<f32>(0.0)) && all(uv < vec2<f32>(1.0)) {
            var old = textureSampleLevel(cloud_view_previous, linear_sampler, uv, 0.0);
            // Lightning mustn't lag: the old picture gets as much more or less of it as there is now. Its cloud counts, not
            // that of this ray, and where it shows only rain, no cloud may shine: the closest one changes from ray to ray,
            // and its light on the rain would draw the outline of a mountain in the sky.
            let cloud_then = saturate(1.0 - old.a / max(falling.through, 1e-3));
            let snow_then = (1.0 - falling.through) * mix(1.0, 1.0 - cloud_then, up_in_clouds());
            let flash_then = FLASH * (now.flash * cloud_then * past.x + falling.flash * snow_then);
            old = vec4<f32>(max(old.rgb + flash_then * (climate[C_FLASH].w - climate[C_BOLT].w), vec3<f32>(0.0)), old.a);
            // One distance can't be right for all of a ray. The more the clouds shift against each other, the less of the old
            // picture is kept, or edges would trail behind in fast flight. What was there may have been closer and gone by now.
            let last = textureLoad(cloud_away_previous, vec2<i32>(uv * vec2<f32>(size)), 0).r;
            let closest = select(now.distance, min(now.distance, last), last > 0.0);
            let shift = length(frame.camera_motion) / closest * frame.projection[1].y * f32(size.y) * 0.5;
            let elapsed = frame.delta_time * select(1.0, f32(interval), covered);
            let fresh = mix(clamp(1.0 - exp2(-elapsed / 0.11), 0.045, 0.20), 0.60, saturate(shift / 2.5));
            // Average the first few samples equally after a turn so
            // the first frame cannot dominate the next dozen.
            seen = mix(old, seen, max(fresh, 1.0 / history.w));
        }
    }
    textureStore(cloud_view, vec2<i32>(texel), seen);
    textureStore(cloud_away, vec2<i32>(texel), vec4<f32>(away));
}
