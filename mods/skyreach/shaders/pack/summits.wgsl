// Only march to the summit. The full column in cloud_view includes
// clouds behind it. Compose this before the nearby flakes in the lens pass.

// Whether a point, relative to the camera, lies so high that clouds can be around it. While it snows around a camera up
// there, trace to the land below too so distant snowfall is attenuated at its own depth.
fn among_clouds(position: vec3<f32>) -> bool {
    let foot = climate[C_CLOUDS].x;
    let eye = frame.camera_position.y;
    return eye + position.y > foot - HANGS || (eye > foot - HANGS && climate[C_WEATHER].x > 0.01);
}

// The light that clouds add in front of such a point (rgb) and the share of it that gets through (a). A blizzard hides
// all there is from whoever stands in it.
fn clouds_before(position: vec3<f32>, pixel: vec2<f32>) -> vec4<f32> {
    let below = 1.0 - up_in_clouds();
    let calm = 1.0 - climate[C_WEATHER].y * below;
    if climate[C_TOP].w <= 0.01 || calm <= 0.0 || frame.eye_in == 1u {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // Plain noise: the ordered one leaves stripes in clouds.
    let dither = fract(hash21(floor(pixel)) + select(0.0, f32(frame.frame_index % 64u), temporal) * 0.6180340);
    let distance = length(position);
    let direction = position / max(distance, 1e-3);
    let seen = clouds(frame.camera_position, direction, distance, 8u + 8u * cloud_quality, dither);
    var light = with_flash(seen);
    if showers[0] != 0u && below > 0.0 && seen.through < 0.98 {
        // From below there is falling snow in front of them. It lies over the land already, here it goes over the cloud.
        let falling = curtains(frame.camera_position, direction, distance, dither);
        light = light * mix(1.0, falling.through, below) + with_flash(falling) * (1.0 - seen.through) * below;
    }
    return vec4<f32>(light * calm, mix(1.0, seen.through, calm));
}
