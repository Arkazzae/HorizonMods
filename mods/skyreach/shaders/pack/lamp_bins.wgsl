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

// Peak block light plus one,
// then nine sums per layer (RGB, weight,
// maximum light level, XYZ and position weight).
fn grid_index(cell: vec3<i32>) -> u32 {
    return u32(cell.x + (cell.y + cell.z * GRID) * GRID);
}

fn grid_slot(cell: vec3<i32>) -> u32 {
    return grid_index(cell) * 19u;
}

fn source_texel(cell: vec3<i32>, layer: u32) -> vec2<i32> {
    return grid_texel(cell) + vec2<i32>(0, i32(layer) * 256);
}

// The low 16 bits hold a layer bit and a 15-bit cell index.
// The extra key after the visible lights sets the fade at capacity.
const NEAREST: u32 = 622592u;
const LAMP_RANGE: f32 = 60.0;

fn lamp_distance(key: u32) -> f32 {
    return LAMP_RANGE - f32(key >> 16u) / 1024.0;
}

fn in_grid(cell: vec3<i32>) -> bool {
    return all(cell >= vec3<i32>(0)) && all(cell < vec3<i32>(GRID));
}
