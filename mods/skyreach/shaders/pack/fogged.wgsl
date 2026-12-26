// What the air between the camera and a surface does to its colour. Needs what summits.wgsl needs.

fn fogged(lit: vec3<f32>, position: vec3<f32>) -> vec3<f32> {
    return fogged_lamp(lit, vec3<f32>(0.0), position);
}

// The same for a surface that shines with light of its own.
fn fogged_lamp(lit: vec3<f32>, own: vec3<f32>, position: vec3<f32>) -> vec3<f32> {
    let distance = length(position);
    let direction = position / max(distance, 1e-3);
    var color = lit;
    if mist_quality == 0u {
        color = mix(color, climate[C_LOW].rgb, low_mist(position));
    }
    // Terrain ends at the render distance, so the fog closes there whatever the density is.
    let reach = max(length(position.xz), abs(position.y));
    let edge = smoothstep(frame.fog_render.x * 0.9, frame.fog_render.y, reach) * step(1.0, frame.fog_render.y);
    let clip = frame.projection * frame.view * vec4<f32>(position, 1.0);
    let pixel = (clip.xy / clip.w * 0.5 + 0.5) * frame.resolution;
    var snow = Falling(0.0, 900.0, distance);
    if distance > CURTAINS_FROM * 0.5 && climate[C_TOP].w > 0.0 && frame.eye_in == 0u {
        snow = falling(frame.camera_position, direction, distance, 5u, moving_noise(pixel));
    }
    var amount = max(fog_amount(thick_way(distance, snow.here), 1.0), edge);
    let wall = climate[C_WALL];
    if wall.z > 0.0 {
        // A blizzard on its way swallows the land on the side that it comes from, further and closer.
        let ahead = dot(position.xz, wall.xy) - mix(1900.0, 160.0, wall.z);
        amount = max(amount, 1.0 - exp(-max(ahead, 0.0) * 0.012));
    }
    color = mix(color, sky_gradient(direction), amount);
    if snow.depth > 0.0 {
        let falls_there = curtain(frame.camera_position, direction, snow);
        color = mix(falls_there.light + FLASH * climate[C_FLASH].w * falls_there.flash, color, exp(-snow.depth));
    }
    let clouded = clouds_before(position, pixel);
    color = color * clouded.a + clouded.rgb;

    let engine = engine_fog_only();
    if engine > 0.0 {
        color = mix(color, frame.fog_color, vanilla_fog(position) * engine);
    }
    return color + through_fog(own, position) * clouded.a;
}

// What is left of a lamp's own light at a distance. It gets through fog better than a lit wall does, so a lantern
// leads you home through a blizzard.
fn through_fog(own: vec3<f32>, position: vec3<f32>) -> vec3<f32> {
    let reach = max(length(position.xz), abs(position.y));
    let edge = smoothstep(frame.fog_render.x * 0.9, frame.fog_render.y, reach) * step(1.0, frame.fog_render.y);
    let amount = max(fog_amount(length(position) * 0.62, climate[C_FOG].w), edge);
    return own * (1.0 - amount) * (1.0 - engine_fog_only());
}
