// Needs cover.wgsl, and `local_sources` to read from.

const AROUND: array<vec2<i32>, 5> = array<vec2<i32>, 5>(vec2<i32>(0), vec2<i32>(5, 0), vec2<i32>(-5, 0), vec2<i32>(0, 5), vec2<i32>(0, -5));

// 1 in a room or a cave, 0 under the open sky. `p` is a place in the world. A hole in a roof belongs to the room below it,
// and what lies at the foot of a wall is still outside.
fn indoors_at(p: vec3<f32>) -> f32 {
    let at = p - cover_corner();
    let column = vec2<i32>(floor(at.xz));
    let around = AROUND;
    var sum = 0.0;
    for (var i = 0u; i < 5u; i += 1u) {
        let top = f32(local_sources[cover_index(column + around[i])]);
        sum += saturate((top - at.y - 1.0) * 0.5) * select(0.15, 0.40, i == 0u);
    }
    return smoothstep(0.30, 0.80, sum);
}
