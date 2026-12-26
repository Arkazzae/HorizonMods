// First half of the lamp grid: a sparse net of pixels, another one every frame, reports what glows and where.

// Reuse the sparse screen samples for the exposed height of each waterfall.
fn measure_drop(uv: vec2<f32>) {
    let texel = vec2<i32>(uv * frame.resolution);
    var face = translucent_surface_at(texel);
    var lava = false;
    if !face.present {
        face = surface_at(texel);
        lava = face.present && abs(face.smoothness - 0.063) < 0.01;
        if !lava { return; }
    }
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

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let uv0 = (vec2<f32>(input.cell.xy) + 0.5) / vec2<f32>(input.size.xy);
    if frame.eye_in == 0u { measure_drop(uv0); }
    if colored_lamps <= 0.0 || frame.min_y == -64 { return; }
    let shift = vec2<f32>(hash21(vec2<f32>(input.cell.xy) + f32(frame.frame_index % 511u)), hash21(vec2<f32>(input.cell.yx) * 1.7 + f32(frame.frame_index % 509u) + 40.0));
    let uv = (vec2<f32>(input.cell.xy) + shift) / vec2<f32>(input.size.xy);
    let depth = depth_at(uv);
    if depth <= 0.0 { return; }
    let position = view_position(uv, depth);
    // Half a block towards the camera would leave the glowing block; a hair into it stays inside.
    let inside = position * 1.0005 + frame.camera_position;
    let cell = vec3<i32>(floor(inside / GRID_CELL) - climate[C_GRID].xyz);
    if !in_grid(cell) { return; }
    let index = grid_slot(cell);

    let color = max(textureSampleLevel(scene_color, nearest_sampler, uv, 0.0).rgb, vec3<f32>(0.0));
    let brightest = max(max(color.r, color.g), max(color.b, 1e-4));
    // Terrain says itself how much light its glowing texels give (material.wgsl).
    let surface = surface_at(vec2<i32>(uv * frame.resolution));
    var weight = u32(round(saturate(surface.data) * 15.0));
    if !surface.present {
        // Things the mod draws itself, glass and mobs don't. There only what is brighter than anything lit can be a lamp,
        // and on the surface by day the snow is bright.
        let threshold = mix(1.1, 3.2, climate[C_SURFACE].x * climate[C_SUN_COLOR].w);
        let glow = smoothstep(threshold, threshold * 2.0, brightest);
        weight = u32(ceil(glow * glow * 12.0));
    }
    if weight > 0u {
        // A richer hue than the pixel's: the hottest texels of a lamp are nearly white. Flames are drawn yellow, but the
        // light we want from them is a warm one.
        let pixel = color / brightest;
        let rich = saturate(mix(vec3<f32>(luma(pixel)), pixel, select(1.8, 1.25, surface.present)));
        // What is redder than a flame and a little pink, like a flare or a ruby, is meant to be red. Fire and lava are
        // not pink, and violet is too blue.
        let red = smoothstep(0.02, 0.16, FLAME.g - pixel.g) * smoothstep(0.18, 0.36, pixel.b / max(pixel.g, 1e-3))
            * (1.0 - smoothstep(0.35, 0.60, pixel.b));
        let hue = mix(mix(FLAME, rich, smoothstep(0.32, 0.62, distance(rich, WARM))), rich * vec3<f32>(1.0, 0.45, 0.6), red);
        // The light of a paper lantern is that of its flame more than that of its stripes. The white heart of a flare says
        // little about its colour, the sparks around it do.
        let telling = mix(0.2, 1.0, smoothstep(0.05, 0.45, 1.0 - min(pixel.r, min(pixel.g, pixel.b))));
        let counts = u32(ceil(f32(weight) * saturate(mix(luma(color), brightest * 1.5, red) * climate[C_AMBIENT].w) * telling));
        let share = vec3<u32>(hue * 255.0) * counts;
        atomicAdd(&lamp_seen[index], share.r);
        atomicAdd(&lamp_seen[index + 1u], share.g);
        atomicAdd(&lamp_seen[index + 2u], share.b);
        atomicAdd(&lamp_seen[index + 3u], counts);
        atomicMax(&lamp_seen[index + 4u], weight);
        // Where the lamp is: next to a lantern a patch of lichen hardly counts.
        let place = vec3<u32>(fract(inside / GRID_CELL) * 255.0) * weight * weight;
        atomicAdd(&lamp_seen[index + 6u], place.x);
        atomicAdd(&lamp_seen[index + 7u], place.y);
        atomicAdd(&lamp_seen[index + 8u], place.z);
        atomicAdd(&lamp_seen[index + 9u], weight * weight);
    } else {
        atomicAdd(&lamp_seen[index + 5u], 1u);
    }
}
