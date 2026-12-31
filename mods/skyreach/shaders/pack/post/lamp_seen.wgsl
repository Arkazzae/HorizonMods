// First half of the lamp grid: a sparse net of pixels, another one every frame, reports what glows and where.

// Reuse the sparse screen samples for the exposed height of each waterfall.
fn measure_drop(uv: vec2<f32>) {
    let texel = vec2<i32>(uv * frame.resolution);
    var face = translucent_surface_at(texel);
    var lava = false;
    if !face.present {
        if !experimental_lava { return; }
        face = surface_at(texel);
        lava = face.present && abs(face.smoothness - 0.063) < 0.01;
        if !lava { return; }
    } else if !experimental_water { return; }
    let pool = !lava && abs(face.data - 0.5) < 0.02;
    if !lava && ((!pool && face.data < 0.98) || face.smoothness < 0.98) { return; }
    let center = (vec2<f32>(texel) + 0.5) / frame.resolution;
    let relative = view_position(center - frame.jitter * vec2<f32>(0.5, -0.5), depth_at(center));
    if length(relative.xz) > 58.0 { return; }
    let p = relative + frame.camera_position - face.normal * select(0.10, 0.0, pool);
    let cell = FALL_GRID + fall_cell(vec2<i32>(floor(p.xz)));
    // An edge straddling a whole block can land on either side under
    // temporal jitter. Measure eighths, then filter the result in spread_drop.
    let height = u32(clamp(round((p.y + 4096.0) * 8.0), 1.0, 65534.0));
    if pool {
        atomicMax(&lamp_seen[FALL_POOL + (cell - FALL_GRID)], 65535u - height);
        return;
    }
    // Keep the side direction with each end, even when the pool is out of view.
    if length(relative) < 38.0 {
        let side = select(0u, 1u, face.normal.x + face.normal.z > 0.0) | select(0u, 2u, lava);
        let edge = select(TURN_GRID, TURN_Z, abs(face.normal.z) > 0.5) + (cell - FALL_GRID);
        atomicMax(&lamp_seen[edge], (height << 2u) | side);
        atomicMax(&lamp_seen[edge + FALL_AREA], ((65535u - height) << 2u) | side);
    }
    if lava { return; }
    atomicMax(&lamp_seen[cell], height);
    // The highest 16 bits select the lowest visible sample, breaking ties by brightness.
    let color = textureSampleLevel(scene_color, nearest_sampler, center, 0.0).rgb;
    let light = u32(clamp(luma(color) * 32767.0, 0.0, 65535.0));
    atomicMax(&lamp_seen[cell + FALL_AREA], ((65535u - height) << 16u) | light);
}

fn mark_sky(uv: vec2<f32>) {
    if climate[C_CLOUD_HISTORY].x > 0.0 {
        atomicOr(&lamp_seen[SKY_IN_VIEW], sky_tile(uv));
    }
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let uv0 = (vec2<f32>(input.cell.xy) + 0.5) / vec2<f32>(input.size.xy);
    if (experimental_water || experimental_lava) && frame.eye_in == 0u { measure_drop(uv0); }
    // Direction and halos need lamp positions even when colour is disabled.
    let shift = vec2<f32>(hash21(vec2<f32>(input.cell.xy) + f32(frame.frame_index % 511u)), hash21(vec2<f32>(input.cell.yx) * 1.7 + f32(frame.frame_index % 509u) + 40.0));
    let uv = (vec2<f32>(input.cell.xy) + shift) / vec2<f32>(input.size.xy);
    // The scene depth follows the frontmost translucent surface. A reflection
    // of a torch on water must not create another lamp at the water's surface.
    let texel = vec2<i32>(uv * frame.resolution);
    let surface = surface_at(texel);
    // A window can show the sky even when the camera receives no skylight.
    // Reuse the moving screen samples and err on the side of keeping clouds.
    if !surface.present || translucent_surface_at(texel).present {
        mark_sky(uv);
        return;
    }
    let center = (vec2<f32>(texel) + 0.5) / frame.resolution;
    let depth = depth_at(center);
    if depth <= 0.0 {
        mark_sky(uv);
        return;
    }
    let position = view_position(center - frame.jitter * vec2<f32>(0.5, -0.5), depth);
    if dot(position, position) > 24.0 * 24.0 {
        mark_sky(uv);
    }
    // Half a block towards the camera would leave the glowing block; a hair into it stays inside.
    let inside = position * 1.0005 + frame.camera_position;
    let cell = vec3<i32>(floor(inside / GRID_CELL) - climate[C_GRID].xyz);
    if !in_grid(cell) { return; }
    let base = grid_slot(cell);

    let data = u32(surface.data);
    let weight = data & 15u;
    if weight > 0u {
        let rgb = (vec3<u32>(data) >> vec3<u32>(16u, 10u, 4u)) & vec3<u32>(63u);
        let index = base + 1u + select(0u, 9u, weight > 10u);
        let share = (rgb * 255u / 63u) * weight;
        atomicAdd(&lamp_seen[index], share.r);
        atomicAdd(&lamp_seen[index + 1u], share.g);
        atomicAdd(&lamp_seen[index + 2u], share.b);
        atomicAdd(&lamp_seen[index + 3u], weight);
        atomicMax(&lamp_seen[index + 4u], weight);
        // Where the lamp is: next to a lantern a patch of lichen hardly counts.
        let place = vec3<u32>(fract(inside / GRID_CELL) * 255.0) * weight * weight;
        atomicAdd(&lamp_seen[index + 5u], place.x);
        atomicAdd(&lamp_seen[index + 6u], place.y);
        atomicAdd(&lamp_seen[index + 7u], place.z);
        atomicAdd(&lamp_seen[index + 8u], weight * weight);
    } else {
        // Reserve zero for a cell with no samples.
        atomicMax(&lamp_seen[base], (data >> 4u) + 1u);
    }
}
