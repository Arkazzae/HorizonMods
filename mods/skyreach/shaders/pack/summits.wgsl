// Clouds in front of land that reaches up to them. cloud_view.wgsl works the clouds out before the world draws, so its
// picture can only lie behind the land. For a summit in the clouds the ray walks once more, and only as far as the rock.
// It does so where the rock gets its colour, so flakes stay in front. Needs what clouds.wgsl needs.

// How far billows hang below the foot of the clouds at most.
const HANGS: f32 = 24.0;

// Whether a point, relative to the camera, lies so high that clouds can be around it. While it snows around a camera up
// there, all land counts: compose.wgsl would lay the clouds over the flakes.
fn among_clouds(position: vec3<f32>) -> bool {
    let foot = climate[C_CLOUDS].x;
    let eye = frame.camera_position.y;
    return eye + position.y > foot - HANGS || (eye > foot - HANGS && climate[C_WEATHER].x > 0.01);
}

// The light that clouds add in front of such a point (rgb) and the share of it that gets through (a). In a blizzard its own
// fog hides all there is.
fn clouds_before(position: vec3<f32>, pixel: vec2<f32>) -> vec4<f32> {
    let calm = 1.0 - climate[C_WEATHER].y;
    if !among_clouds(position) || cloud_quality == 0u || climate[C_TOP].w <= 0.01 || calm <= 0.0 || frame.eye_in == 1u {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // Plain noise: the ordered one leaves stripes in clouds.
    let dither = fract(hash21(floor(pixel)) + select(0.0, f32(frame.frame_index % 64u), temporal) * 0.6180340);
    let distance = length(position);
    let direction = position / max(distance, 1e-3);
    let seen = clouds(frame.camera_position, direction, distance, 8u + 8u * cloud_quality, dither);
    var light = with_flash(seen);
    if frame.camera_position.y < climate[C_CLOUDS].x && seen.through < 0.98 {
        // From below there is falling snow in front of them. It lies over the land already, here it goes over the cloud.
        let falling = curtains(frame.camera_position, direction, distance, dither);
        light = light * falling.through + with_flash(falling) * (1.0 - seen.through);
    }
    return vec4<f32>(light * calm, mix(1.0, seen.through, calm));
}
