// The shadow map keeps one sheet of stained glass for each of its texels, the one nearest to the light. A second map holds
// what the sheets below it add. lamps_collect.wgsl draws it once a frame, seen from the light: a ray from every block of
// glass around the camera climbs through the grid of blocks. Each texel keeps the lowest sheet that the light still
// reaches, how far along the light it lies and the dye of all glass from there up, without the sheet in the shadow map.
// Where the light reaches none, a sheet in the shade colours the soft edge of the patch beside it.
const STACK: u32 = 67651u;
const STACK_SIDE: i32 = 256;
const STACK_MIDDLE: f32 = 128.0;
const STACK_LAST: vec2<i32> = vec2<i32>(255);
// The corner of the map lies outside the circle that it covers. Its first two texels say whether there is anything in the
// map and whether there is any stained glass around the camera at all.
const ANY_STACK: u32 = STACK;
const ANY_GLASS: u32 = STACK + 1u;
// The scan of blocks moves in steps of eight and reaches at least 56 blocks in every direction. The colours end there.
const STACK_REACH: vec2<f32> = vec2<f32>(44.0, 56.0);
// The dye fills the lower bits of a texel: how much of red, green and blue is left, and where each of them starts.
const DYE_STEPS: vec3<f32> = vec3<f32>(127.0, 255.0, 127.0);
const DYE_BITS: vec3<u32> = vec3<u32>(15u, 7u, 0u);

const SUNRISE: vec3<f32> = vec3<f32>(1.0, 0.0, 0.0);
// The sky turns around this axis.
const POLE: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);

// One axis of the map, square to the light. The other is square to both.
fn light_side(toward: vec3<f32>) -> vec3<f32> {
    // Noon and midnight can put the light exactly on the vertical axis.
    return normalize(cross(toward, select(POLE, SUNRISE, abs(toward.z) > 0.95)));
}

// Two texels to a block. They stay in place in the world while the camera moves.
fn stack_spot(position: vec3<f32>, right: vec3<f32>, up: vec3<f32>) -> vec2<f32> {
    let eye = vec2<f32>(dot(frame.camera_position, right), dot(frame.camera_position, up));
    return vec2<f32>(dot(position, right), dot(position, up)) * 2.0 + fract(eye * 2.0) + STACK_MIDDLE;
}

fn stack_index(texel: vec2<i32>) -> u32 {
    let at = clamp(texel, vec2<i32>(0), STACK_LAST);
    return STACK + u32(at.x + STACK_SIDE * at.y);
}
