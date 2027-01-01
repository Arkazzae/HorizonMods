// Hot air over lava in the Nether. heat.wgsl keeps a map of it, post/hot_air.wgsl follows the view rays through the map,
// and post/lens.wgsl bends the picture. Cells of four blocks lie at fixed places in the world and wrap every 128 blocks.

const HOT_SIDE: i32 = 32;
const HOT_CELL: i32 = 4;

fn hot_index(cell: vec3<i32>) -> u32 {
    let c = vec3<u32>(cell & vec3<i32>(HOT_SIDE - 1));
    return c.x + 32u * (c.y + 32u * c.z);
}

// Tells a cell from the others that share its word.
fn hot_mark(cell: vec3<i32>) -> u32 {
    let page = vec3<u32>((cell >> vec3<u32>(5u)) & vec3<i32>(31));
    return 0x8000u | page.x | (page.y << 5u) | (page.z << 10u);
}

// 0 to 1.
fn heat_in(cell: vec3<i32>) -> f32 {
    let word = heat[hot_index(cell)];
    return select(0.0, f32(word & 0xffffu) / 65535.0, word >> 16u == hot_mark(cell));
}
