// Places in the lists of local_lamps.wgsl, for the passes that fill and read them. The material has no room for these.
fn bin_start(bin: vec3<i32>) -> u32 {
    return u32(bin.x + 11 * bin.y + 121 * bin.z) * BIN_SIZE;
}

// The lamp scan includes one extra 16-block border on every side of
// the 88³ field. Pools and nests still use the original surface indices.
fn lamp_cell(item: u32) -> vec3<i32> {
    return source_cell(item) - 24;
}
