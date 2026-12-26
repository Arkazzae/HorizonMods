fn transmits(block: GridBlock) -> bool {
    if !block.filled || block.fluid != BLOCK_FLUID_NONE { return true; }
    // Neighbouring emitters form a single luminous panel. Otherwise
    // sampling through a clear window can draw their cell boundaries.
    let id = block.material;
    return id == M_CLEAR_GLASS || id == M_ICE || id == M_LEAVES || id == M_PLANT ||
        id == M_PLANT_TOP || id == M_VINE_STILL || id == M_LANTERN || id == M_SOUL_LANTERN ||
        id == M_SEA_LANTERN || id == M_TORCH || id == M_LAMP;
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

// The block grid gives material IDs, without texture pixels. Approximate
// diffuse reflectance in linear RGB and use a neutral colour for stone.
fn wall_reflectance(id: u32) -> vec3<f32> {
    if id == M_ABSORBER || id == M_TINTED_GLASS { return vec3<f32>(0.035); }
    if id == M_RED_WALL { return vec3<f32>(0.52, 0.045, 0.028); }
    if id == M_BLUE_WALL { return vec3<f32>(0.04, 0.08, 0.5); }
    if id == M_GREEN_WALL || id == M_MOSS { return vec3<f32>(0.12, 0.32, 0.04); }
    if id == M_WHITE_WALL || id == M_SNOW { return vec3<f32>(0.82); }
    if id == M_WOOD { return vec3<f32>(0.42, 0.25, 0.12); }
    return vec3<f32>(0.45);
}

fn previous_bounce(pos: vec3<i32>) -> vec3<f32> {
    if any(pos < vec3<i32>(0)) || any(pos >= vec3<i32>(40)) { return vec3<f32>(0.0); }
    return textureLoad(local_light_previous, local_texel(pos) + vec2<i32>(0, 600), 0).rgb;
}

// Diffuse one cell per frame. An open neighbour passes its last value on.
// A wall reflects this cell's light back into it, never sampling across it.
fn bounce_at(start: vec3<i32>, pos: vec3<i32>, light: vec4<f32>, dir: vec3<f32>) -> vec3<f32> {
    // A camera crossing a bin boundary moves the grid by eight blocks.
    let old_corner = floor((frame.camera_position - frame.camera_motion) / 8.0) * 8.0 - 16.0;
    let old = pos + vec3<i32>(local_corner() - old_corner);
    let weight = max(light.a, 0.0001);
    let power = lamp_falloff(0.84 * sqrt(min(light.a, 1.0)), 0.0);
    let incident = horizon_decode(light.rgb / weight) * power;
    let scattered = previous_bounce(old);
    var result = vec3<f32>(0.0);
    for (var axis = 0u; axis < 3u; axis++) {
        for (var signum = -1; signum <= 1; signum += 2) {
            var step = vec3<i32>(0);
            step[axis] = signum;
            let block = block_at(start + step);
            if !transmits(block) {
                let cosine = saturate(-f32(signum) * dir[axis] / weight);
                result += (incident * (0.25 + 0.75 * cosine) + scattered) * wall_reflectance(block.material);
            } else {
                result += previous_bounce(old + step) * 0.975;
            }
        }
    }
    return result / 6.0;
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
    var bounce = vec3<f32>(0.0);
    if atomicLoad(&local_sources[base]) != 0u && transmits(block_at(start)) {
        for (var i = 0u; i < BIN_LIMIT; i++) {
            let item = atomicLoad(&local_sources[base + i]);
            if item == 0u { break; }
            let delta = vec3<i32>((vec3<u32>(item) >> vec3<u32>(0u, 7u, 14u)) & vec3<u32>(127u)) - 16 - pos;
            let id = ((item >> 21u) & 3u) + M_LANTERN;
            let reach = local_reach(id);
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
        bounce = bounce_at(start, pos, light, direction.xyz);
    }
    textureStore(local_light, texel + vec2<i32>(0, 600), vec4<f32>(bounce, 0.0));
    textureStore(local_light, texel + vec2<i32>(0, 400), closest);
    textureStore(local_light, texel, light);
    textureStore(local_light, texel + vec2<i32>(0, 200), direction);
}
