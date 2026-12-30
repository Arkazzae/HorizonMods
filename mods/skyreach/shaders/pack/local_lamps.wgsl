// Eleven 8-block bins per axis, centred on the camera's current bin. Each
// list includes the lamps within reach of any block in it.
const BIN_LIMIT: u32 = 32u;
const RED_SLOTS: u32 = 8u;
const BIN_SIZE: u32 = BIN_LIMIT + RED_SLOTS;
const GLASS_FLAG: u32 = 1331u * BIN_SIZE;
// Places where a shaft of fulgurite light meets water, nearest first. Collected behind the flag, then kept behind the
// surface cells for pool_light.wgsl.
const POOLS: u32 = 8u;
const POOL_SLOTS: u32 = GLASS_FLAG + 1u;
const POOL_CELLS: u32 = 373248u;
// Surface tag above sand (<= 512), mineral seams and icicles, below liquid grades (>= 1024).
const SURFACE_ICE: u32 = 768u;
const POOL_FLASH: u32 = 0x200000u;
// For each pool, lamps_visible.wgsl stores the distance to the first obstacle in each direction above the water.
const POOL_MAP: u32 = POOL_CELLS + POOLS;
const POOL_SIDE: u32 = 64u;
const POOL_FAR: f32 = 52.0;
// One sinew of a brood nest near the camera, see climate.wgsl. It lies behind the pools.
const NEST_CELL: u32 = GLASS_FLAG + 9u;
// Whether there is fulgurite around the camera.
const FULGURITE_FLAG: u32 = GLASS_FLAG + 10u;
fn bin_start(bin: vec3<i32>) -> u32 {
    return u32(bin.x + 11 * bin.y + 121 * bin.z) * BIN_SIZE;
}

const DYNAMIC_ROW: i32 = 1600;

fn torch_texel(bin: u32, slot: u32) -> vec2<i32> {
    return vec2<i32>(i32(bin), DYNAMIC_ROW + 200 + i32(slot));
}

fn source_cell(item: u32) -> vec3<i32> {
    return vec3<i32>((vec3<u32>(item) >> vec3<u32>(0u, 7u, 14u)) & vec3<u32>(127u)) - 16;
}

// The lamp scan includes one extra 16-block border on every side of
// the 88³ field. Pools and nests still use the original surface indices.
fn lamp_cell(item: u32) -> vec3<i32> {
    return source_cell(item) - 24;
}

// Two half pairs per vector. Keep the wide field out of the texture
// atlas so the filtered, close-range map fits even with both histories.
const LIGHT_ROW: i32 = 0;
const DIRECTION_ROW: i32 = 2;
const BOUNCE_ROW: i32 = 1808;
fn bounce_texel(at: vec3<i32>) -> vec2<i32> {
    return at.xz + vec2<i32>(88 * (at.y % 4), BOUNCE_ROW + 88 * (at.y / 4));
}
fn lamp_index(at: vec3<i32>) -> u32 {
    return u32(at.x + 88 * (at.z + 88 * at.y)) * 4u;
}

fn local_corner() -> vec3<f32> {
    return floor(frame.camera_position / 8.0) * 8.0 - 16.0;
}

// Where the water of a pool shines, just below the cell of its shaft.
fn pool_water(item: u32) -> vec3<f32> {
    return vec3<f32>(source_cell(item)) + local_corner() - frame.camera_position + vec3<f32>(0.5, -0.1, 0.5);
}

// The map starts a little above the water, or the rim of the pool would be in the way.
const POOL_RISE: vec3<f32> = vec3<f32>(0.0, 0.15, 0.0);

// The half sphere laid out on a square: an octahedron cut in half and turned by 45 degrees.
fn pool_way(at: vec2<f32>) -> vec3<f32> {
    let p = at * 2.0 - 1.0;
    let flat_way = vec2<f32>(p.x + p.y, p.x - p.y) * 0.5;
    return normalize(vec3<f32>(flat_way.x, 1.0 - abs(flat_way.x) - abs(flat_way.y), flat_way.y));
}

fn pool_spot(way: vec3<f32>) -> vec2<f32> {
    let p = way.xz / max(abs(way.x) + abs(way.y) + abs(way.z), 1e-5);
    return vec2<f32>(p.x + p.y, p.x - p.y) * 0.5 + 0.5;
}

fn small_emitter(id: u32) -> bool {
    return id == M_GLOW_STILL || id == M_CHANTERELLE || id == M_GLOWCAP;
}

fn local_reach(id: u32) -> f32 {
    if id == M_GLOW_STILL { return 7.0; }
    if id == M_CHANTERELLE { return 5.0; }
    if id == M_GLOWCAP { return 8.0; }
    if id == M_SOUL_LANTERN { return 10.0; }
    if id == M_ICE_LAMP { return 11.0; }
    if id == M_TORCH || id == M_GLAND { return 14.0; }
    if id == M_RED_TORCH { return 7.0; }
    return 15.0;
}

fn local_tint(id: u32) -> vec3<f32> {
    if id == M_GLOW_STILL { return vec3<f32>(0.72, 1.0, 0.66); }
    if id == M_CHANTERELLE { return vec3<f32>(1.0, 0.83, 0.46); }
    if id == M_GLOWCAP { return vec3<f32>(0.88, 1.0, 0.94); }
    if id == M_RED_TORCH { return vec3<f32>(1.0, 0.2, 0.14); }
    if id == M_TORCH { return vec3<f32>(1.0, 0.71, 0.38); }
    if id == M_SOUL_LANTERN { return vec3<f32>(0.36, 0.86, 1.0); }
    if id == M_GLAND { return vec3<f32>(0.94, 1.0, 0.72); }
    if id == M_SEA_LANTERN || id == M_ICE_LAMP { return vec3<f32>(0.62, 0.95, 1.0); }
    return vec3<f32>(1.0, 0.84, 0.57);
}

fn local_texel(pos: vec3<i32>) -> vec2<i32> {
    return pos.xz + vec2<i32>(pos.y % 8, pos.y / 8) * 40;
}

const M_SAND: u32 = 55u;

fn surface_index(cell: vec3<i32>) -> u32 {
    return u32(cell.x + 72 * (cell.y + 72 * cell.z));
}
