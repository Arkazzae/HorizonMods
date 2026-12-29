// How far the light of the sun prism gets before something stops it: 512 columns around the prism and 256 rows from
// straight down to straight up.

const TOO_FAR: f32 = 80.0;

fn stops_light(block: GridBlock, far: f32) -> bool {
    // A lake holds the light on its surface.
    if block.fluid != BLOCK_FLUID_NONE { return true; }
    if !block.filled { return false; }
    let id = block.material;
    let look = looks_like(id);
    let clear = stained(id) || id == M_CLEAR_GLASS || look == M_CRYSTAL || look == M_ICE || look == M_LEAVES || look == M_PLANT || look == M_GLOW_PLANT;
    // The tree around the prism doesn't shade its own rainbow.
    return !clear && !(id == M_TRUNK && far < 12.0);
}

fn light_reach(start: vec3<f32>, way: vec3<f32>, before: f32) -> f32 {
    let to = select(way, vec3<f32>(1e-5), abs(way) < vec3<f32>(1e-5));
    var cell = block_cell(start);
    let step = vec3<i32>(sign(to));
    let each = abs(1.0 / to);
    let corner = block_corner(cell);
    var next = (corner + max(sign(to), vec3<f32>(0.0)) - start) / to;
    for (var i = 0; i < 160; i += 1) {
        let far = min(next.x, min(next.y, next.z));
        if far > TOO_FAR { break; }
        if next.x <= far {
            cell.x += step.x;
            next.x += each.x;
        } else if next.y <= far {
            cell.y += step.y;
            next.y += each.y;
        } else {
            cell.z += step.z;
            next.z += each.z;
        }
        // Outside the blocks around the camera, what was seen before still holds.
        if any(cell < vec3<i32>(0)) || any(cell > vec3<i32>(127)) { return before; }
        if stops_light(block_at(cell), far) { return far; }
    }
    return TOO_FAR;
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    let state = climate[C_PRISM_MAP];
    if state.x < 0.5 { return; }
    // A new prism gets its whole map at once, later a sixteenth of the rows follows the world in every frame.
    let fresh = state.y > 0.5;
    if !fresh && (input.cell.y + frame.frame_index) % 16u != 0u { return; }
    let turn = (f32(input.cell.x) + 0.5) / 512.0 * 6.2831853;
    let down = (f32(input.cell.y) + 0.5) / 256.0 * 3.1415927;
    let way = vec3<f32>(cos(turn) * sin(down), -cos(down), sin(turn) * sin(down));
    let at = input.cell.y * 512u + input.cell.x;
    prism_map[at] = light_reach(climate[C_PRISM].xyz, way, select(prism_map[at], TOO_FAR, fresh));
}
