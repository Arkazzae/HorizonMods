// Keep the optical centre and half the distance travelled during the
// exposure. The lens projects this 3D segment for the current view.
fn moving_particle(cell: vec3<u32>, layer: u32, snow: bool) {
    let index = particle_index(cell, layer);
    particles[index] = vec4<f32>(0.0);
    let offset = particle_offset(layer);
    let scale = particle_scale(layer);
    let origin = frame.camera_block * i32(1.0 / scale) + vec3<i32>(floor(offset));
    let delta = vec3<i32>(cell) - 16;
    let key = (origin + delta) & vec3<i32>(i32(256.0 / scale) - 1);
    let seed = vec3<f32>(key) + f32(layer) * 123.0;
    let random = hash33(seed);
    let size = hash31(seed + 47.0);
    // Pockets of heavier precipitation move with the particles.
    // Both texture axes wrap exactly at the grid's 256-block period.
    let q = vec3<f32>(key) * scale;
    let band = textureSampleLevel(noise, noise_sampler, q.xz / 64.0 + q.yy / 256.0, 0.0).g;
    let density = climate[C_SQUALL].z * mix(0.66, 1.34, band);
    let count = smoothstep(0.0, 0.14, density - hash31(seed + 11.0) + 0.07);
    if count <= 0.0 { return; }

    let phase = particle_motion(layer).w;
    var local = (random - 0.5) * 0.66;
    var velocity = precipitation_velocity(layer, snow);
    var exposure = 0.0;
    var radius = 0.0;
    var opacity = 0.0;
    if snow {
        // A falling flake rocks from side to side and slows on the upstroke.
        // Integer harmonics keep the tangent continuous across a full turn.
        let angles = phase * vec3<f32>(1.0, 2.0, 1.0) + hash33(seed + 34.0) * (2.0 * PI);
        let sway = vec3<f32>(0.125, 0.091, 0.125) * (0.52 + 0.48 * random.x);
        local = local * 0.68 + sin(angles) * sway;
        velocity += scale * tumble_rate(layer) * cos(angles) * sway * vec3<f32>(1.0, 2.0, 1.0);
        let width = array<f32, 3>(0.0082, 0.013, 0.0038)[layer];
        radius = width * mix(0.39, 1.14, size * size);
        opacity = 0.52 + 0.39 * random.z;
        exposure = mix(0.0033, 0.0061, random.y);
    } else {
        // Small turbulent deflections have independent phases. Differentiate
        // the actual motion so the streak always points along the trajectory.
        let rate = array<f32, 3>(7.1, 4.9, 10.3)[layer];
        let angle = phase + hash33(seed + 34.0) * (2.0 * PI);
        let sway = vec3<f32>(0.091, 0.096, 0.091) * (0.53 + 0.47 * climate[C_WEATHER].z);
        local = local * 0.79 + sin(angle) * sway;
        velocity += rate * scale * cos(angle) * sway;
        let width = array<f32, 3>(0.00162, 0.00236, 0.00088)[layer];
        radius = width * mix(0.53, 1.24, size * size);
        let sheen = 0.5 + 0.5 * cos(angle.z - angle.x * 2.0);
        opacity = (0.24 + 0.16 * random.y + 0.18 * sheen * sheen) * select(1.0, 0.64, layer == SPRAY);
        exposure = mix(0.0058, 0.0117, random.z) * mix(0.85, 1.15, size);
    }
    let place = (vec3<f32>(delta) + 0.5 + local - fract(offset)) * scale;
    let distance = length(place);
    let above = place.y - rain_height[weather_column(place)];
    if snow && layer == SPRAY {
        let lifted = 1.0 - smoothstep(0.4, 1.9 + climate[C_WEATHER].z, above);
        opacity *= climate[C_WEATHER].y * (0.18 + 0.72 * lifted);
    }
    let near = select(smoothstep(0.38, 1.42, distance), smoothstep(0.72, 1.95, distance), snow);
    let fade = near * (1.0 - smoothstep(9.0, 14.0, distance / scale));
    let clearance = select(0.30, 0.10, snow || precipitation_quality <= 1u);
    opacity *= count * fade * smoothstep(0.0, clearance, above) * (1.0 - fog_amount(distance, climate[C_FOG].w));
    if opacity <= 0.001 { return; }
    // The shutter sees motion relative to the moving eye. Ignore a
    // teleport or the first frame after a cut.
    let eye = frame.camera_motion / max(frame.delta_time, 0.001);
    if frame.reset_reasons == 0u && dot(eye, eye) < 400.0 { velocity -= eye; }
    // Leave enough margin for both ends of a drop inside its moving cell.
    let segment = velocity * min(exposure, scale * 0.125 / max(length(velocity), 0.001));
    particles[index] = vec4<f32>(place, opacity);
    particles[index + 1u] = vec4<f32>(segment, radius);
}

fn seed_particles(cell: vec3<u32>) {
    let snow = climate[C_WEATHER].x > 0.0;
    moving_particle(cell, DROPS, snow);
    if precipitation_quality > 1u {
        moving_particle(cell, HEAVY, snow);
        if has_spray(snow) { moving_particle(cell, SPRAY, snow); }
        if !snow && cell.y == 0u { surface_drops(cell.xz); }
    }
}

// A short incoming segment ends at the same spot and time as the water
// ripple. The beads ejected from the rim then follow separate arcs.
fn surface_drops(tile: vec2<u32>) {
    let index = impact_index(tile);
    particles[index] = vec4<f32>(0.0);
    let offset = vec2<i32>(tile) - 16;
    let hit = rain_impact(frame.camera_block.xz * 2 + offset, 0u, true);
    let seconds = hit.age / IMPACT_RATE;
    if hit.force <= 0.0 || seconds > 0.25 { return; }
    let xz = (vec2<f32>(offset) + hit.centre) * 0.5 - frame.camera_fraction.xz;
    let surface = rain_height[weather_column(vec3<f32>(xz.x, 0.0, xz.y))];
    let foot = vec3<f32>(xz.x, surface, xz.y);
    let distance = length(foot);
    let force = hit.force * smoothstep(0.35, 0.94, distance) * (1.0 - smoothstep(4.0, 6.2, distance));
    if force <= 0.0 { return; }

    if seconds < 0.0 {
        let v = precipitation_velocity(HEAVY, false);
        let point = foot + seconds * v;
        // The entire exposure stays within the half-block square.
        let margin = 1.0 - smoothstep(0.078, 0.119, length(seconds * v.xz));
        let fade = smoothstep(-0.078, -0.035, seconds) * margin;
        particles[index] = vec4<f32>(point, -force * fade);
        particles[index + 1u] = vec4<f32>(v * min(-seconds, 0.005), 0.00155 + hit.size * 0.001);
        return;
    }
    particles[index] = vec4<f32>(foot, seconds);
    let downwind = climate[C_SQUALL].xy * 0.033;
    for (var i = 0u; i < 3u; i++) {
        let random = hash33(vec3<f32>(hit.centre * 83.0, f32(i)));
        let angle = (hit.size + (f32(i) + random.x * 0.6) / 3.0) * 2.0 * PI;
        let up = 0.47 + 0.48 * random.y + 0.27 * hit.size;
        let out = vec2<f32>(cos(angle), sin(angle)) * (0.18 + 0.24 * random.z);
        let delta = seconds * (out + downwind * seconds);
        let rise = seconds * (up - 4.905 * seconds);
        let radius = (0.00165 + 0.00185 * random.x) * smoothstep(0.0, 0.009, rise) * force;
        particles[index + 1u + i] = vec4<f32>(foot + vec3<f32>(delta.x, rise, delta.y), radius);
    }
}
