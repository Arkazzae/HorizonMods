// The lamp can stay in the world list while a wall hides it. Test the
// segment between the scattering point and the lamp, not the segment
// between the camera and the lamp. Light in an open doorway stays visible.

fn lamp_beam(direction: vec3<f32>, closest: f32, aside: f32, begin: f32, end: f32, lamp: vec3<f32>, dice: f32) -> f32 {
    let along = aside * tan(mix(atan(begin / aside), atan(end / aside), 0.5));
    let point = direction * (closest + along);
    let way = lamp - point;
    let last = block_cell(lamp);
    var cell = block_cell(point);
    if all(cell == last) || block_grid.w == 0.0 { return 1.0; }
    let stride = vec3<i32>(sign(way));
    let step = 1.0 / max(abs(way), vec3<f32>(1e-5));
    let next = block_corner(cell) + select(vec3<f32>(0.0), vec3<f32>(1.0), way > vec3<f32>(0.0));
    var hit = abs(next - point) * step;
    // The halo is seven blocks in radius. A diagonal crosses at most
    // fifteen cell faces. Ordinary glass, water and ice transmit light.
    for (var i = 0; i < 15; i++) {
        let block = block_at(cell);
        let id = block.material;
        if block.filled && block.fluid == BLOCK_FLUID_NONE && id < 128u &&
            !stained(id) && id != M_CLEAR_GLASS && looks_like(id) != M_ICE &&
            looks_like(id) != M_LAMP && id != M_LEAVES && id != M_PLANT && id != M_GRASS {
            return 0.0;
        }
        let t = min(hit.x, min(hit.y, hit.z));
        if t >= 1.0 { break; }
        let advance = hit <= vec3<f32>(t);
        cell += select(vec3<i32>(0), stride, advance);
        if all(cell == last) { break; }
        hit += select(vec3<f32>(0.0), step, advance);
    }
    return 1.0;
}
