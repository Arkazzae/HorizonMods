// Five 8-block bins per axis, centred on the camera's current bin. Each
// list includes the lamps within reach of any block in it.
const BIN_LIMIT: u32 = 32u;
const RED_SLOTS: u32 = 8u;
const BIN_SIZE: u32 = BIN_LIMIT + RED_SLOTS;
const GLASS_FLAG: u32 = 125u * BIN_SIZE;
// Places where a shaft of fulgurite light meets water, nearest first. Collected behind the flag, then kept behind the
// surface cells for pool_light.wgsl.
const POOLS: u32 = 8u;
const POOL_SLOTS: u32 = GLASS_FLAG + 1u;
const POOL_CELLS: u32 = 373248u;
const POOL_FLASH: u32 = 0x200000u;
// One sinew of a brood nest near the camera, see climate.wgsl. It lies behind the pools.
const NEST_CELL: u32 = GLASS_FLAG + 9u;
// Whether there is fulgurite around the camera.
const FULGURITE_FLAG: u32 = GLASS_FLAG + 10u;
fn bin_start(bin: vec3<i32>) -> u32 {
    return u32(bin.x + 5 * bin.y + 25 * bin.z) * BIN_SIZE;
}

const DYNAMIC_ROW: i32 = 1600;

fn torch_texel(bin: u32, slot: u32) -> vec2<i32> {
    return vec2<i32>(i32(bin), DYNAMIC_ROW + 200 + i32(slot));
}

fn source_cell(item: u32) -> vec3<i32> {
    return vec3<i32>((vec3<u32>(item) >> vec3<u32>(0u, 7u, 14u)) & vec3<u32>(127u)) - 16;
}

fn local_corner() -> vec3<f32> {
    return floor(frame.camera_position / 8.0) * 8.0 - 16.0;
}

fn local_reach(id: u32) -> f32 {
    if id == M_SOUL_LANTERN { return 10.0; }
    if id == M_ICE_LAMP { return 11.0; }
    if id == M_TORCH || id == M_GLAND { return 14.0; }
    if id == M_RED_TORCH { return 7.0; }
    return 15.0;
}

fn local_tint(id: u32) -> vec3<f32> {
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
