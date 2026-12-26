// The colour of block light, learned from the picture. Horizon has a grid for this (`block_light_color`), but the pinned
// build looks for light sources at the wrong height in worlds that don't start at Y -64, and ours starts at -2032: there
// its grid stays empty. So the pixels of glowing blocks put their colour into a grid of our own, and the colour spreads to the cells
// around, a cell a frame. Where Horizon's grid has an answer, light.wgsl prefers it.
//
// 32x32x32 cells of 4 blocks around the camera, kept as 32 slices in a 256x128 texture. `lamp_source` has a second half
// below the first: where in its cell the light sits, 0-1, and how well it is known by now.

// The light of a lantern, as in the table of lights in horizon-shaders.toml, and of every lamp nobody has looked at yet.
const FLAME: vec3<f32> = vec3<f32>(1.0, 0.64, 0.28);

const GRID: i32 = 32;
const GRID_CELL: f32 = 4.0;

// The cell at the grid's corner, for a camera at `camera`.
fn grid_corner(camera: vec3<f32>) -> vec3<f32> {
    return floor(camera / GRID_CELL) - f32(GRID / 2);
}

fn grid_texel(cell: vec3<i32>) -> vec2<i32> {
    return vec2<i32>(cell.x + (cell.y % 8) * GRID, cell.z + (cell.y / 8) * GRID);
}

fn grid_cell(texel: vec2<i32>) -> vec3<i32> {
    return vec3<i32>(texel.x % GRID, texel.x / GRID + texel.y / GRID * 8, texel.y % GRID);
}

// Ten numbers a cell in `lamp_seen`: red, green, blue, weight, highest light level, dark pixels, place in the cell (x, y, z), its
// weight.
fn grid_index(cell: vec3<i32>) -> u32 {
    return u32(cell.x + (cell.y + cell.z * GRID) * GRID);
}

fn grid_slot(cell: vec3<i32>) -> u32 {
    return grid_index(cell) * 10u;
}

// After the cells come 64 numbers more: the glowing cells nearest to the camera. A cell competes only with those that are a
// whole number of 16 blocks away from it along every axis, so lamps that stand close together never push each other out.
// Each number is how near the lamp is (a 32nd of a block each, more is nearer) and the index of its cell.
const NEAREST: u32 = 327680u;

fn nearest_slot(cell: vec3<i32>, corner: vec3<f32>) -> u32 {
    let world = vec3<u32>(cell + vec3<i32>(corner)) & vec3<u32>(3u);
    return NEAREST + world.x + world.y * 4u + world.z * 16u;
}

fn in_grid(cell: vec3<i32>) -> bool {
    return all(cell >= vec3<i32>(0)) && all(cell < vec3<i32>(GRID));
}
