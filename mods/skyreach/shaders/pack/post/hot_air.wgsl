// How much hot air a view ray has crossed after 12, 28, 60 and 130 blocks. It doesn't stop at surfaces, so it has no edges
// and a small picture is enough. post/lens.wgsl looks up the distance of its pixel.

fn heat_at(offset: vec3<f32>) -> f32 {
    let place = (vec3<f32>(frame.camera_block & vec3<i32>(HOT_CELL - 1)) + frame.camera_fraction + offset) / f32(HOT_CELL) - 0.5;
    let base = floor(place);
    let k = place - base;
    let cell = (frame.camera_block >> vec3<u32>(2u)) + vec3<i32>(base);
    var sum = 0.0;
    for (var i = 0; i < 8; i += 1) {
        let corner = vec3<i32>(i & 1, (i >> 1u) & 1, i >> 2u);
        let share = mix(1.0 - k, k, vec3<f32>(corner));
        sum += heat_in(cell + corner) * share.x * share.y * share.z;
    }
    // The map ends 64 blocks away. Further out every gap in the land at the height of the lava sea is taken for lava.
    let away = max(abs(offset.x), max(abs(offset.y), abs(offset.z)));
    let over_sea = frame.camera_position.y + offset.y - 31.0;
    let sea = select(0.0, 0.9 * exp(-over_sea / 14.0), over_sea > 0.0);
    return mix(sum, sea, smoothstep(44.0, 58.0, away));
}

fn post(input: PostInput) -> vec4<f32> {
    if climate[C_PLACE].z <= 0.01 || frame.dimension != -1 { return vec4<f32>(0.0); }
    let direction = normalize(view_position(input.uv, 0.01));
    var ends = vec4<f32>(12.0, 28.0, 60.0, 130.0);
    var crossed = vec4<f32>(0.0);
    var start = 0.0;
    var sum = 0.0;
    for (var band = 0; band < 4; band += 1) {
        let way = (ends[band] - start) / 3.0;
        for (var i = 0; i < 3; i += 1) {
            sum += heat_at(direction * (start + (f32(i) + 0.5) * way)) * way;
        }
        crossed[band] = sum;
        start = ends[band];
    }
    return crossed;
}
