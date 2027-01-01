// The highest solid block of each column around the camera, collected with the lamps and kept behind them in
// `local_sources`: its top above the foot of the scan, 0 where the column is open. Leaves are no roof.
const COVER: u32 = 53251u;
const COVER_SIDE: i32 = 120;

fn cover_corner() -> vec3<f32> {
    return floor(frame.camera_position / 8.0) * 8.0 - 56.0;
}

// Past the edge the last column goes on. The game hands out blocks by whole chunks, so the outer eight columns can be empty.
fn cover_index(column: vec2<i32>) -> u32 {
    let at = clamp(column, vec2<i32>(8), vec2<i32>(COVER_SIDE - 9));
    return COVER + u32(at.x + COVER_SIDE * at.y);
}
