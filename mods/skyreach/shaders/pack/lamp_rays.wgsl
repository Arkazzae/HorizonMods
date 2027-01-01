// Shadows of lamps need ray tracing. This file is the pack without it: every lamp is still a guess, see light.wgsl.
// With "Ray Tracing: On" in the settings the mod installs shaders/rays/lamp_rays.wgsl in its place.

fn traced_lamps(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, screen: vec2<f32>) -> Traced {
    return no_rays();
}

// Without rays the map of lamps around the camera says how much light gets here. Block light falls off along the axes, in a
// diamond, and passes through fences. The map measures straight distances and knows what stands in the way.

// The level of the light from the lamps in sight, if the map knows them (`tracked`). `at` is the place in the map, `light` and
// `pull` are what it says there: the squared shares of full light, added up, and the directions that they come from.
fn level_in_sight(at: vec4<f32>, level: f32, light: vec4<f32>, pull: vec4<f32>, tracked: f32) -> f32 {
    // Block light takes only the strongest lamp, but the map adds all of them up. A hall full of lanterns or a wall of lichen
    // would glare as soon as it comes within reach of the map. So let a crowd count for little more than its strongest lamp.
    // The list of lamps from tile_source knows how far they are. A sum of high powers stays close to the strongest one and has
    // no seam halfway between two.
    var crowd = 0.0;
    let origin = vec3<f32>(bitcast<vec3<i32>>(vec3<u32>(far_lamps[0], far_lamps[1], far_lamps[2])));
    let probe = at.xyz - 23.5 + (local_corner() - origin);
    let bin = vec3<i32>(floor(probe / 8.0));
    if light.a > 0.0 && far_lamps[3u] != 0u && all(bin >= vec3<i32>(0)) && all(bin < TILES) {
        let list = far_lamps[4u + u32(bin.x + 48 * (bin.y + 32 * bin.z))];
        for (var i = 0u; i < (list & 15u); i++) {
            let item = far_lamps[(list >> 4u) + i * 2u];
            let lamp = vec3<f32>((vec3<u32>(item) >> TILE_BITS) & vec3<u32>(511u)) + 0.5;
            crowd += pow(max(f32(item >> 27u) - distance(lamp, probe), 0.0) / 15.0, 6.0);
        }
    }
    // Without the list, allow as much as one lamp may add along a diagonal, where block light lags behind.
    let most = 1.05 * max(level, select(0.47 + 0.67 * level, pow(crowd, 1.0 / 6.0), crowd > 0.0));
    // A single lamp pulls 15 / reach of its share, so this tells a weak one. Lichen and small mushrooms are measured against a
    // level of 12.6, see lamps_visible.wgsl.
    let full = light.a / max(length(pull.xyz), max(light.a, 0.0001));
    let radial = sqrt(light.a) * mix(0.84, full, smoothstep(0.55, 0.64, full));
    return mix(level, radial * pow(1.0 + pow(radial / most, 16.0), -1.0 / 16.0), tracked);
}

// The share of a redstone torch in the light here, and the level of all the light in sight with it. `left` counts the blocks
// that its light still has to go.
fn torch_in_sight(source: Source, level: f32, left: f32, passing: f32, share: f32) -> vec2<f32> {
    let reach = local_reach(M_RED_TORCH);
    let clear = radial_level(reach / 15.0, reach - left);
    // Block light that no lamp in the map explains comes from the torch, unless it is stronger than a torch can make it.
    let others = source.near * mix(1.0, source.known, fade_out(0.03, 0.13, level - clear));
    let near = clear * sqrt(passing);
    return vec2<f32>(smoothstep(0.5 * others, max(others, 0.08), near) * share, mix(source.near, max(others, near), share));
}

fn light_in_sight(source: Source, leaning: f32) -> vec3<f32> {
    return lamp_hue(source.color, source.share) * (lamp_pool(source.near) * leaning);
}
fn lamps_seen(light: vec3<f32>, source: Source, share: f32) -> vec3<f32> {
    return mix(light, light_in_sight(source, 1.0), share);
}
fn lamps_near(light: vec3<f32>, shadow: f32, near: vec3<f32>) -> vec3<f32> { return near; }

// What the walls of the room give back, beside the light that lamps send straight to a surface. They give back about a quarter
// of it. Where more than that comes round from the rest of the room, a lamp adds to it only slowly. So no wall gets darker for
// standing in more light. The turn from one to the other is soft, or it would draw a ring on the floor.
fn lamp_returns(visible: vec3<f32>, seen: vec3<f32>, bounce: vec3<f32>) -> vec3<f32> {
    let over = bounce - visible;
    return visible * 0.25 + 0.5 * (over + sqrt(over * over + 0.06 * bounce * bounce));
}

// Use the visibility map from pool_light.wgsl. Block light still limits the effect in dark caves.
fn pool_traced(position: vec3<f32>) -> f32 { return 0.0; }
fn pool_seen(position: vec3<f32>, water: vec3<f32>, level: f32, screen: vec2<f32>) -> f32 {
    return smoothstep(0.0, 0.14, level);
}
fn pool_dice(screen: vec2<f32>) -> f32 { return 0.5; }

// How carefully lamps are traced. Nothing to choose here.
fn lamps_quick(worth: f32) {}
fn lamps_exact() {}
