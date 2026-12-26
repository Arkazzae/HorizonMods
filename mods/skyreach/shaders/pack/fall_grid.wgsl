// Three words per visible column after the lamp buckets. World coordinates wrap every 128 blocks.
// The scan only accepts columns within 58 blocks so opposite edges cannot alias.
const FALL_GRID: u32 = 327744u;
const FALL_AREA: u32 = 16384u;
// A signed offset fits in each nibble of an impact entry. Leave a cell
// beyond the outermost crest for the last ripples to fade.
const FALL_RADIUS: i32 = 7;
const FALL_BOUNDS: u32 = FALL_GRID + 3u * FALL_AREA;
fn fall_cell(xz: vec2<i32>) -> u32 {
    let ij = vec2<u32>(xz) & vec2<u32>(127u);
    return ij.x + ij.y * 128u;
}
