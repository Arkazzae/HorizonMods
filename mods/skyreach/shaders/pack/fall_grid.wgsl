// Ten words per visible column after the ranked lamps. World coordinates wrap every 128 blocks.
// The scan only accepts columns within 58 blocks so opposite edges cannot alias.
const FALL_GRID: u32 = 622617u;
const FALL_AREA: u32 = 16384u;
// A signed offset fits in each nibble of an impact entry. Leave a cell
// beyond the outermost crest for the last ripples to fade.
const FALL_RADIUS: i32 = 7;
// Only clear the raw measurements and impact entries. Two history planes
// hold a filtered foot height, and the drop and light packed together.
const FALL_POOL: u32 = FALL_GRID + 3u * FALL_AREA;
const FALL_HISTORY: u32 = FALL_POOL + FALL_AREA;
// Lip tags have 16 bits of height above two bits of face and fluid.
// A round cap can join a sheet along one axis or both at a convex corner.
const TURN_CAP: u32 = 1u << 18u;
const TURN_JOIN_X: u32 = 1u << 19u;
const TURN_JOIN_Z: u32 = 1u << 20u;
const TURN_WEST: u32 = 1u << 21u;
const TURN_NORTH: u32 = 1u << 22u;
const TURN_BOTH: u32 = TURN_JOIN_X | TURN_JOIN_Z;
const TURN_JOINS: vec4<u32> = vec4<u32>(TURN_JOIN_X, TURN_JOIN_Z, TURN_WEST, TURN_NORTH);
// Lip bits 23..27 and 28..31 count whole rows to leave attached
// at the bottom and top respectively. Heights stay in bits 2..17.
const TURN_GRID: u32 = FALL_HISTORY + 2u * FALL_AREA;
// Vertical faces meeting at a corner need independent flow directions.
const TURN_Z: u32 = TURN_GRID + 2u * FALL_AREA;
const FALL_BOUNDS: u32 = TURN_Z + 2u * FALL_AREA;
const SKY_IN_VIEW: u32 = FALL_BOUNDS + 6u;

fn fall_cell(xz: vec2<i32>) -> u32 {
    let ij = vec2<u32>(xz) & vec2<u32>(127u);
    return ij.x + ij.y * 128u;
}

// A frame can miss a column at a grazing angle. The high byte measures
// how long to keep a confirmed impact, in milliseconds. One is provisional.
const FALL_HOLD: u32 = 120u;
fn fall_foot(state: u32) -> f32 {
    return f32(state & 0x00ffffffu) / 2048.0 - 4096.0;
}
