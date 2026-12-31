// The current grid sits eight cells inside the surface scan. Its halo
// lets us follow a short fall to both ends without using screen samples.
const CASCADE_SIDE: i32 = 56;
const CASCADE_BASE: u32 = POOL_MAP + POOLS * POOL_SIDE * POOL_SIDE;

fn covered_water(word: u32) -> bool {
    return (word & 0xc00ffff0u) == 0x40000u;
}

fn cascade_index(q: vec3<i32>) -> u32 {
    return CASCADE_BASE + u32(q.x + CASCADE_SIDE * (q.y + CASCADE_SIDE * q.z));
}
