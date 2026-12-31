// Heights of the highest surviving spans, in world space. A standalone
// shader pack, an empty cell or a view outside the map never casts a shadow.
fn terrain_height(cell: vec2<i32>, y: f32) -> f32 {
    if any(cell < vec2<i32>(0)) || any(cell >= vec2<i32>(512)) { return -1024.0; }
    let h = far_relief[4u + u32(cell.y)*512u + u32(cell.x)];
    return select(-1024.0, f32(h) - 32769.0 - y, h != 0u);
}

fn terrain_grid(position: vec3<f32>) -> vec3<f32> {
    let origin = vec2<f32>(vec2<i32>(bitcast<i32>(far_relief[0]), bitcast<i32>(far_relief[1])));
    let xy = (frame.camera_position.xz - origin + position.xz) * 0.5;
    return vec3<f32>(xy, frame.camera_position.y + position.y);
}

// Keep clear daylight mist on the ground even in flight. A missing
// height sample and the standalone pack share the same lowland layer.
// Dense weather keeps its original local height.
fn mist_layer(offset: vec3<f32>, layer: vec4<f32>, clear_air: f32) -> vec4<f32> {
    if clear_air <= 0.0 { return layer; }
    var ground = SEA_LEVEL + 6.0;
    if far_relief[2] == 512u {
        let height = terrain_height(vec2<i32>(floor(terrain_grid(offset).xy)), 0.0);
        if height > -1024.0 { ground = height; }
    }
    return vec4<f32>(mix(layer.x, ground, clear_air), layer.yzw);
}

fn relief_weight(position: vec3<f32>) -> f32 {
    if frame.dimension != 0 || far_relief[2] != 512u { return 0.0; }
    let at = terrain_grid(position).xy;
    let extent = max(abs(at.x-256.0), abs(at.y-256.0));
    return 1.0 - smoothstep(188.0, 248.0, extent);
}

// In the transition band, the height field begins where the detailed
// shadow map loses resolution. Follow the actual sun (or moon), even
// when the blocker is behind the camera. The footprint widens with range.
fn terrain_sun(position: vec3<f32>, sun: vec3<f32>) -> f32 {
    let weight = relief_weight(position);
    let along = length(sun.xz);
    if weight <= 0.0 || along < 0.06 || sun.y <= 0.0 { return 1.0; }
    let p = terrain_grid(position);
    let dir = sun.xz / along;
    let slope = sun.y / along;
    let across = vec2<f32>(-dir.y,dir.x);
    var blocked = 0.0;
    // Keep the steps narrower than a tower, or it leaves loose pieces of
    // shade. Every pixel starts at another place within the first step,
    // so the tip of a spire fades out instead of breaking up.
    var run = 2.8 + 1.72 * moving_noise(position.xz * 43.0 + position.y);
    for (var i = 0; i < 24; i++) {
        let q = p.xy + dir * (run * 0.5);
        let width = min(1.75, 0.28 + 0.015 * run);
        let y = p.z + run*slope + 0.52;
        let penumbra = 0.65 + 0.034*run;
        let l = terrain_height(vec2<i32>(floor(q - across*width)), y);
        let r = terrain_height(vec2<i32>(floor(q + across*width)), y);
        let cover = smoothstep(vec2<f32>(0.0), vec2<f32>(penumbra), vec2<f32>(l,r));
        blocked = max(blocked, dot(cover,vec2<f32>(0.5)));
        if blocked >= 0.999 || run*slope > 96.0 { break; }
        run = run * 1.08 + 1.5;
    }
    return 1.0 - 0.82 * blocked * weight;
}

// Local sky coverage from nearby slopes and crowns. A flat plateau
// receives no extra shade. Keep the lamp contribution entirely separate.
fn terrain_sky(position: vec3<f32>, normal: vec3<f32>) -> f32 {
    let fade = smoothstep(52.0, 112.0, length(position));
    if fade <= 0.0 { return 1.0; }
    let share = fade * relief_weight(position);
    if share <= 0.0 { return 1.0; }
    let p = terrain_grid(position + normal*0.6);
    var shelter = 0.0;
    for (var i = 0; i < 4; i++) {
        let d = array<vec2<f32>,4>(vec2<f32>(1,0),vec2<f32>(0,1),vec2<f32>(-1,0),vec2<f32>(0,-1))[i];
        let near = terrain_height(vec2<i32>(floor(p.xy + d*1.6)), p.z);
        let far = terrain_height(vec2<i32>(floor(p.xy + d*5.2)), p.z);
        let rise = max(near/3.2,far/10.4);
        shelter += smoothstep(0.0, 1.0, rise) * saturate(1.0 + dot(d, normal.xz));
    }
    return 1.0 - share * min(0.47, 0.18 * shelter);
}
