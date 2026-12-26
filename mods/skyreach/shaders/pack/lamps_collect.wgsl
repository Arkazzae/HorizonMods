fn compute(input: ComputeInput) {
    if !input.in_bounds || block_grid.w == 0.0 || frame.min_y != -64 { return; }
    let at = vec3<i32>(input.cell);
    let pos = at - 16;
    let origin = block_cell(local_corner() - frame.camera_position + 0.5);
    let id = block_at(origin + pos).material;
    if id < M_LANTERN || id > M_SEA_LANTERN { return; }
    let range = select(15, 10, id == M_SOUL_LANTERN);
    let first = clamp((pos - range) / 8, vec3<i32>(0), vec3<i32>(4));
    let last = min((pos + range) / 8, vec3<i32>(4));
    let key = u32(at.x | (at.y << 7u) | (at.z << 14u)) | ((id - M_LANTERN) << 21u);
    for (var y = first.y; y <= last.y; y++) {
        for (var z = first.z; z <= last.z; z++) {
            for (var x = first.x; x <= last.x; x++) {
                let bin = vec3<i32>(x, y, z);
                let d = vec3<f32>(pos - bin * 8) - 3.5;
                let gap = max(abs(d) - 3.5, vec3<f32>(0.0));
                if dot(gap, gap) >= f32(range * range) { continue; }
                let base = bin_start(bin);
                // Keep a deterministic order even when a panel fills a bin.
                var item = key | ((511u - u32(dot(d, d))) << 23u);
                for (var i = 0u; i < BIN_LIMIT && item != 0u; i++) {
                    item = min(item, atomicMax(&local_sources[base + i], item));
                }
            }
        }
    }
}
