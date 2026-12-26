// Fills `sky_dome`, the map of the sky for reflections, see dome.wgsl, and `cloud_shadow`, see cloud_shade.wgsl.

const SHADOW_CELLS: f32 = 128.0;
const SHADOW_SPAN: f32 = 1024.0;
const FAR_SHADOW_SPAN: f32 = 4096.0;

// How much sun or moon reaches a place at sea level, and how high over their feet the clouds in its way have their middle.
fn shadow_at(place: vec2<f32>) -> vec2<f32> {
    let layer = climate[C_CLOUDS];
    let from_light = climate[C_LIGHT_FROM].xyz;
    let way = from_light.xz / max(from_light.y, 0.09);
    let stride = layer.y / 14.0;
    var depth = 0.0;
    var middle = 0.0;
    for (var i = 0u; i < 14u; i += 1u) {
        let y = (f32(i) + 0.5) * stride;
        let p = vec3<f32>(place.x + way.x * (layer.x + y - SEA_LEVEL), layer.x + y, place.y + way.y * (layer.x + y - SEA_LEVEL));
        let heap = heap_over(p.xz, weather_over(p.xz));
        let rough = heap_inside(heap, y);
        if rough > -BILLOWS {
            let body = cloud_body(cloud_inside(p, y, rough, heap.storm, false).x, y);
            depth += body;
            middle += body * y;
        }
    }
    // Light that a cloud scatters forward still arrives, so a thin one only dims the sun.
    return vec2<f32>(exp(-depth * stride * sqrt(1.0 + dot(way, way)) * CLOUD_THICK * 0.16), middle / max(depth, 1e-3));
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let texel = vec2<i32>(input.cell.xy);
    if all(input.cell.xy < vec2<u32>(u32(SHADOW_CELLS))) {
        var through = vec4<f32>(1.0, 1.0, 0.0, 0.0);
        if cloud_quality > 0u && climate[C_CLOUD_DRIFT].z > 0.0 {
            // The map repeats, so every texel stands for the place nearest to the camera.
            let from_light = climate[C_LIGHT_FROM].xyz;
            let middle = frame.camera_position.xz - from_light.xz / max(from_light.y, 0.09) * (frame.camera_position.y - SEA_LEVEL);
            let home = (vec2<f32>(texel) + 0.5) / SHADOW_CELLS;
            let near = home * SHADOW_SPAN;
            let far = home * FAR_SHADOW_SPAN;
            let fine = shadow_at(near + round((middle - near) / SHADOW_SPAN) * SHADOW_SPAN);
            let coarse = shadow_at(far + round((middle - far) / FAR_SHADOW_SPAN) * FAR_SHADOW_SPAN);
            through = vec4<f32>(fine.x, coarse.x, fine.y, coarse.y);
        }
        textureStore(cloud_shadow, texel, through);
    }
    var seen = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if climate[C_TOP].w > 0.01 {
        let turn = f32(frame.frame_index % 64u);
        let corner = fract(vec2<f32>(0.7548777, 0.5698403) * turn);
        let dither = fract(screen_noise(vec2<f32>(texel)) + turn * 0.6180340);
        let direction = dome_direction((vec2<f32>(texel) + corner) / DOME);
        if aurora_quality > 0u && climate[C_MOON].w > 0.0 {
            seen = vec4<f32>(aurora(direction, dither) * climate[C_MOON].w * aurora_brightness, 1.0);
        }
        // Lightning: its light on the clouds, and the bolt.
        var lit = 0.0;
        var streak = vec3<f32>(0.0);
        let high = cirrus(direction);
        seen = vec4<f32>(seen.rgb * (1.0 - high.a) + high.rgb, 1.0 - high.a);
        if cloud_quality > 0u {
            let low = clouds(frame.camera_position, direction, CLOUD_REACH, 14u, dither);
            seen = vec4<f32>(seen.rgb * low.through + low.light, seen.a * low.through);
            lit = low.flash;
        }
        if climate[C_FLASH].w > 0.0 { streak = bolt(frame.camera_position, direction, 1e5, 2.0 / DOME).rgb; }
        seen = vec4<f32>(seen.rgb + (FLASH * lit * (1.0 - seen.a) + streak) * climate[C_FLASH].w, seen.a);
        if frame.reset_reasons == 0u && frame.delta_time > 0.0 {
            let old = textureLoad(sky_dome_previous, texel, 0);
            let flashed = max(old.rgb + (FLASH * lit * (1.0 - old.a) + streak) * (climate[C_FLASH].w - climate[C_BOLT].w), vec3<f32>(0.0));
            seen = mix(vec4<f32>(flashed, old.a), seen, clamp(1.0 - exp2(-frame.delta_time / 0.12), 0.05, 0.4));
        }
    }
    textureStore(sky_dome, texel, seen);
}
