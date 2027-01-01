// Places in the lists of local_lamps.wgsl, for the passes that fill and read them. The material has no room for these.
fn bin_start(bin: vec3<i32>) -> u32 {
    return u32(bin.x + 11 * bin.y + 121 * bin.z) * BIN_SIZE;
}

// Solid blocks that let light through all the same.
fn lets_light_through(id: u32) -> bool {
    return stained(id) || id == M_CLEAR_GLASS || id == M_ICE || id == M_ECHO_ICE || id == M_ICE_LAMP || id == M_LEAVES || id == M_PLANT ||
        id == M_ICICLE || id == M_ICE_CRYSTAL || id == M_PRISM || id == M_DROP || id == M_PLANT_TOP || id == M_VINE_STILL ||
        id == M_GRASS || id == M_GRASS_TOP || id == M_LANTERN || id == M_SOUL_LANTERN ||
        id == M_SEA_LANTERN || id == M_TORCH || id == M_RED_TORCH || id == M_LAMP || id == M_GLAND || id == M_BROOD_BIT ||
        id == M_SLIGHT || small_emitter(id) || id == M_GLOW_HANGING || (id >= M_BEAM && id <= M_SHAFT_FLASH);
}

// Glass that is open on two opposite sides belongs to one sheet, whatever its neighbours look like. The result is the axis
// from one side to the other, 3 when there is none.
fn open_axis(at: vec3<i32>) -> u32 {
    for (var axis = 0u; axis < 3u; axis++) {
        var step = vec3<i32>(0);
        step[axis] = 1;
        if !block_at(at + step).filled && !block_at(at - step).filled { return axis; }
    }
    return 3u;
}

// The part of the dye that a sheet of glass adds to another. Taken as pale as the light through the nearest sheet
// (stained.wgsl), or the order of two panes would show.
fn stacked_dye(dye: vec3<f32>) -> vec3<f32> {
    return mix(vec3<f32>(max(dye.r, max(dye.g, dye.b))), dye, 0.70);
}

// The lamp scan includes one extra 16-block border on every side of
// the 88³ field. Pools and nests still use the original surface indices.
fn lamp_cell(item: u32) -> vec3<i32> {
    return source_cell(item) - 24;
}
