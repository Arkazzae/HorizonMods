// Heights of the highest surviving spans, in world space. A standalone
// shader pack, an empty cell or a view outside the map never casts a shadow.
fn terrain_height(cell: vec2<i32>, y: f32) -> f32 {
    if any(cell < vec2<i32>(0)) || any(cell >= vec2<i32>(512)) { return -1024.0; }
    let h = far_relief[4u + u32(cell.y)*512u + u32(cell.x)];
    return select(-1024.0, f32(h) - 32769.0 - y, h != 0u);
}

// Where a position lies in the grid whose header starts at `head`: its cell and its height.
fn terrain_grid(position: vec3<f32>, head: u32, cells: f32) -> vec3<f32> {
    let origin = vec2<f32>(vec2<i32>(bitcast<i32>(far_relief[head]), bitcast<i32>(far_relief[head + 1u])));
    let xy = (frame.camera_position.xz - origin + position.xz) * cells;
    return vec3<f32>(xy, frame.camera_position.y + position.y);
}

// Both grids fade out before they end.
fn grid_weight(at: vec2<f32>) -> f32 {
    let away = abs(at - 256.0);
    return 1.0 - smoothstep(188.0, 248.0, max(away.x, away.y));
}

// Keep clear daylight mist on the ground even in flight. A missing
// height sample and the standalone pack share the same lowland layer.
// Dense weather keeps its original local height.
fn mist_layer(offset: vec3<f32>, layer: vec4<f32>, clear_air: f32) -> vec4<f32> {
    if clear_air <= 0.0 { return layer; }
    var ground = SEA_LEVEL + 6.0;
    if far_relief[2] == 512u {
        let height = terrain_height(vec2<i32>(floor(terrain_grid(offset, 0u, 0.5).xy)), 0.0);
        if height > -1024.0 { ground = height; }
    }
    return vec4<f32>(mix(layer.x, ground, clear_air), layer.yzw);
}

// How much of the sun's (or moon's) light the land behind the shadow map takes away, even when the blocker is behind the
// camera. The mod walks over two height fields, cells of two blocks around the camera and of eight out to two kilometres,
// and notes how high the shade stands in each cell and how far away the block is that casts it. Less than `reach` blocks
// from its foot the shadow map knows better.
fn terrain_sun(position: vec3<f32>, sun: vec3<f32>, reach: f32) -> f32 {
    let along = abs(sun.x);
    if along < 0.06 || sun.y <= 0.0 { return 1.0; }
    let slope = sun.y / along;
    let side = sign(sun.x);
    var open = 1.0;
    var shade = 0.0;
    for (var level = 0u; level < 2u; level += 1u) {
        let head = level * 262148u;
        let noted = bitcast<f32>(far_relief[head + 3u]) * side;
        if noted <= 0.0 { continue; }
        let cell = 2.0 + 6.0 * f32(level);
        let here = terrain_grid(position, head, 1.0 / cell);
        let weight = open * grid_weight(here.xy);
        if weight <= 0.0 { continue; }
        open -= weight;
        // Heights of shade count from -1024. Stay half a block above the ground.
        let foot = here.z + 1024.52;
        // One cell up the ray, or a wall would stand in its own light.
        let at = here.xy + vec2<f32>(side - 0.5, -0.5);
        let low = floor(at);
        for (var i = 0u; i < 4u; i += 1u) {
            let corner = vec2<f32>(vec2<u32>(i & 1u, i >> 1u));
            let tap = low + corner;
            let index = u32(tap.y * 512.0 + tap.x);
            let word = far_relief[524296u + level * 262144u + index];
            let run = f32(word >> 16u);
            // The light has moved on since, and the cell notes the height in its middle.
            let high = f32(word & 65535u) / 16.0 + run * (noted - slope) - slope * side * cell * (tap.x + 0.5 - here.x);
            // A cell is as high as the highest block in it. Count a slope below that as its top.
            let top = f32(far_relief[head + 4u + index]) - 31744.48;
            let share = abs(1.0 - corner - (at - low));
            shade += weight * share.x * share.y * smoothstep(0.0, 0.65 + 0.034 * run, high - max(foot, min(top, foot + cell)))
                * smoothstep(reach * 0.5, reach + 0.001, run);
        }
    }
    return 1.0 - 0.82 * shade;
}

const FOUR_SIDES = array<vec2<f32>, 4>(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), vec2<f32>(-1.0, 0.0), vec2<f32>(0.0, -1.0));

// Local sky coverage from nearby slopes and crowns. A flat plateau
// receives no extra shade. Keep the lamp contribution entirely separate.
fn terrain_sky(position: vec3<f32>, normal: vec3<f32>) -> f32 {
    let fade = smoothstep(52.0, 112.0, length(position));
    if fade <= 0.0 { return 1.0; }
    let p = terrain_grid(position + normal*0.6, 0u, 0.5);
    let share = fade * grid_weight(p.xy);
    if share <= 0.0 || far_relief[2] != 512u { return 1.0; }
    var shelter = 0.0;
    for (var i = 0; i < 4; i++) {
        let d = FOUR_SIDES[i];
        let near = terrain_height(vec2<i32>(floor(p.xy + d*1.6)), p.z);
        let far = terrain_height(vec2<i32>(floor(p.xy + d*5.2)), p.z);
        let rise = max(near/3.2,far/10.4);
        shelter += smoothstep(0.0, 1.0, rise) * saturate(1.0 + dot(d, normal.xz));
    }
    return 1.0 - share * min(0.47, 0.18 * shelter);
}
