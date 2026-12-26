fn transmits(block: GridBlock) -> bool {
    if !block.filled || block.fluid != BLOCK_FLUID_NONE { return true; }
    // Neighbouring emitters form a single luminous panel. Otherwise
    // sampling through a clear window can draw their cell boundaries.
    let id = block.material;
    return id == M_CLEAR_GLASS || id == M_ICE || id == M_LEAVES || id == M_PLANT ||
        id == M_PLANT_TOP || id == M_VINE_STILL || id == M_LANTERN || id == M_SOUL_LANTERN ||
        id == M_SEA_LANTERN || id == M_LAMP;
}

// Walk from cell centre to cell centre. At a shared edge advance all
// tied axes together so the result is symmetric in both directions.
fn clear_path(start: vec3<i32>, delta: vec3<i32>) -> bool {
    let stride = sign(delta);
    let step = 1.0 / max(vec3<f32>(abs(delta)), vec3<f32>(0.001));
    var next = step * 0.5;
    var at = start;
    for (var i = 0; i < 27; i++) {
        let crossed = next <= vec3<f32>(min(next.x, min(next.y, next.z)));
        at += select(vec3<i32>(0), stride, crossed);
        if all(at == start + delta) { return true; }
        if !transmits(block_at(at)) { return false; }
        next += select(vec3<f32>(0.0), step, crossed);
    }
    return false;
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let pos = vec3<i32>(input.cell);
    let texel = local_texel(pos);
    let start = block_cell(local_corner() - frame.camera_position + 0.5) + pos;
    var light = vec4<f32>(0.0);
    var direction = vec4<f32>(0.0);
    var closest = vec4<f32>(0.0);
    var strongest = 0.0;
    let base = bin_start(pos / 8);
    if atomicLoad(&local_sources[base]) != 0u && transmits(block_at(start)) {
        for (var i = 0u; i < BIN_LIMIT; i++) {
            let item = atomicLoad(&local_sources[base + i]);
            if item == 0u { break; }
            let delta = vec3<i32>((vec3<u32>(item) >> vec3<u32>(0u, 7u, 14u)) & vec3<u32>(127u)) - 16 - pos;
            let id = ((item >> 21u) & 3u) + M_LANTERN;
            let reach = select(15.0, 10.0, id == M_SOUL_LANTERN);
            let d = length(vec3<f32>(delta));
            if d >= reach { continue; }
            let falloff = 1.0 - d / reach;
            let w = falloff * falloff;
            if d > 1.0 && !clear_path(start, delta) {
                direction.w += w;
                continue;
            }
            if w > strongest {
                closest = vec4<f32>(vec3<f32>(delta + pos) + 0.5, f32(id));
                strongest = w;
            }
            light += vec4<f32>(local_tint(id), 1.0) * w;
            direction = vec4<f32>(direction.xyz + vec3<f32>(delta) * (w * 15.0 / (reach * max(d, 1.0))), direction.w);
        }
    }
    textureStore(local_light, texel + vec2<i32>(0, 400), closest);
    textureStore(local_light, texel, light);
    textureStore(local_light, texel + vec2<i32>(0, 200), direction);
}
