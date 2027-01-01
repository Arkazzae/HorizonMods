// Sky reflections, direct transmission along the light ray and diffuse skylight overhead.

const SHADOW_CELLS: f32 = 128.0;
const SHADOW_SPAN: f32 = 1024.0;
const FAR_SHADOW_SPAN: f32 = 4096.0;

// Reflections are too coarse for the air of a room.
fn sheltered(p: vec3<f32>) -> f32 { return 0.0; }

fn dome_direction(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 2.0 - 1.0;
    let flat_direction = vec2<f32>(p.x + p.y, p.x - p.y) * 0.5;
    return normalize(vec3<f32>(flat_direction.x, 1.0 - abs(flat_direction.x) - abs(flat_direction.y), flat_direction.y));
}

// How much sun or moon reaches a place at sea level, and how high over their feet the clouds in its way have their middle.
fn shadow_at(place: vec2<f32>) -> vec2<f32> {
    let layer = climate[C_CLOUDS];
    let from_light = climate[C_LIGHT_FROM].xyz;
    let way = from_light.xz / max(from_light.y, 0.09);
    let steps = array<u32, 4>(1u, 14u, 20u, 28u)[cloud_quality];
    let stride = (layer.y + HANGS) / f32(steps);
    var depth = 0.0;
    var middle = 0.0;
    for (var i = 0u; i < steps; i += 1u) {
        let y = (f32(i) + 0.5) * stride - HANGS;
        let p = vec3<f32>(place.x + way.x * (layer.x + y - SEA_LEVEL), layer.x + y, place.y + way.y * (layer.x + y - SEA_LEVEL));
        let heap = heap_over(p.xz, weather_over(p.xz));
        let rough = heap_inside(heap, y);
        if rough > -BILLOWS {
            let body = cloud_body(cloud_inside(p, y, rough, heap, false).x, y) * (1.0 + 0.45 * heap.storm);
            depth += body;
            middle += body * max(y, 0.0);
        }
    }
    // Light that a cloud scatters forward still arrives, so a thin one only dims the sun.
    let optical = depth * stride * sqrt(1.0 + dot(way, way)) * CLOUD_THICK;
    let transmission = (0.88 * exp(-optical * 0.22) + 0.12 * exp(-optical * 0.06)) * sand_shadow(place);
    return vec2<f32>(transmission, middle / max(depth, 1e-3));
}

// Indirect light comes from a wide sky above the receiver. Sample the cloud
// banks around its vertical, independently of the direction to the sun.
// The footprint is world-locked so turning the camera cannot change it.
fn sky_over(place: vec2<f32>) -> vec4<f32> {
    var shade = 0.0;
    var storm = 0.0;
    var middle = 0.0;
    var total = 0.0;
    var axis = vec2<f32>(1.0, 0.0);
    let taps = select(8u, 16u, cloud_quality >= 2u);
    for (var i = 0u; i < taps; i++) {
        let u = f32(i) / f32(taps);
        let at = place + axis * (u * 185.0);
        let heap = heap_over(at, weather_over(at));
        let cap = 2.0 * max(heap.cap, 0.0);
        let column = max(0.0, heap.height - heap.base) + cap;
        let anvil = smoothstep(0.0, 110.0, heap.anvil) * 2.0 * ANVIL_THICK;
        let thickness = column + anvil;
        let weight = 1.0 - u * 0.64;
        let blocked = weight * (1.0 - exp(-thickness * (0.012 + 0.006 * heap.storm)));
        let centre = (0.5 * (heap.height + heap.base) * column + 64.0 * cap + ANVIL * anvil) / max(thickness, 0.001);
        shade += blocked;
        middle += blocked * max(centre, 0.0);
        storm += blocked * heap.storm;
        total += weight;
        axis = vec2<f32>(-0.73737 * axis.x - 0.67549 * axis.y, 0.67549 * axis.x - 0.73737 * axis.y);
    }
    // By day the white belly of a cloud is brighter than the blue it hides, so its shade is lit by more than a clear sky,
    // and in a neutral colour. At night a cloud only hides stars. Under the closed cover of rain the palette already counts
    // that light, and a heavy bank takes some of it.
    let daylight = climate[C_SUN_COLOR].w;
    let closed = saturate((1.0 - climate[C_CLOUDS].w) * 5.0);
    let lent = mix(vec3<f32>(-0.26), mix(vec3<f32>(2.60, 2.00, 1.20), vec3<f32>(-0.44, -0.34, -0.20), closed), daylight);
    let light = 1.0 + (lent * shade - vec3<f32>(0.18) * storm) / total;
    return vec4<f32>(light, middle / max(shade, 0.001));
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let texel = vec2<i32>(input.cell.xy);
    if all(input.cell.xy < vec2<u32>(u32(SHADOW_CELLS))) {
        var through = vec4<f32>(1.0, 1.0, 0.0, 0.0);
        var skylight = vec4<f32>(1.0, 1.0, 1.0, 0.0);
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
            let overhead = far + round((frame.camera_position.xz - far) / FAR_SHADOW_SPAN) * FAR_SHADOW_SPAN;
            skylight = sky_over(overhead);
        }
        textureStore(cloud_shadow, texel, through);
        textureStore(cloud_skylight, texel, skylight);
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
        if climate[C_FRONT].x == 1.0 {
            let wall = sandstorm(direction, 1e5, dither, 14u, false);
            seen = vec4<f32>(seen.rgb * wall.a + wall.rgb, seen.a * wall.a);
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
