// Daylight that falls through fulgurite into water and wanders over the walls and the ceiling. lamps_collect.wgsl finds
// the places where a shaft meets water, so this works with and without rays.

const BEND_A: vec2<f32> = vec2<f32>(0.9, 1.1);
const DRIFT_A: vec2<f32> = vec2<f32>(0.31, -0.27);
const BEND_B: vec2<f32> = vec2<f32>(2.3, 1.9);
const DRIFT_B: vec2<f32> = vec2<f32>(-0.43, 0.39);
const WAVE_SHARES: vec3<f32> = vec3<f32>(1.0, 0.55, 0.25);
const POOL_TINT: vec3<f32> = vec3<f32>(0.80, 1.0, 0.97);

// The net of light that a rippled mirror throws, about 0.25 on average and 1 where threads cross. Two smooth fields
// slide over each other, and there is a thread wherever one of them crosses zero. They are sines and not a map, for the
// stage has no texture read to spare. A higher `fine` makes thinner threads.
fn water_net(at: vec2<f32>, fine: f32) -> f32 {
    let t = frame.time;
    // Bent a little, or the threads would repeat.
    let p = at + 0.45 * sin(at.yx * BEND_A + t * DRIFT_A)
        + 0.22 * sin(at.yx * BEND_B + t * DRIFT_B);
    let one = dot(sin(vec3<f32>(1.35 * p.x + 0.55 * p.y + t * 0.50, 1.9 * p.y - 0.8 * p.x - t * 0.62 + 1.3,
        3.1 * p.x + 1.7 * p.y + t * 0.9)), WAVE_SHARES);
    let two = dot(sin(vec3<f32>(1.45 * p.y - 0.50 * p.x - t * 0.45 + 2.1, 2.0 * p.x + 0.9 * p.y + t * 0.57 + 4.0,
        2.6 * p.y - 2.3 * p.x - t * 0.8)), WAVE_SHARES);
    let threads = 1.0 / (1.0 + fine * vec2<f32>(one * one, two * two));
    let breath = 0.75 + 0.25 * sin(at.x * 0.7 - at.y * 0.5 + t * 0.2);
    return max((0.42 * (threads.x + threads.y) + 0.75 * threads.x * threads.y) * breath - 0.04, 0.0);
}

// Whether the light of a pool gets here past the blocks around it, from the map that lamps_visible.wgsl draws. A step of
// that map is about a block wide where the light has come 25 blocks, so shadows get softer on the way.
fn pool_open(slot: u32, way: vec3<f32>, face: vec3<f32>) -> f32 {
    let far = length(way);
    let at = pool_spot(vec3<f32>(way.x, max(way.y, 0.0), way.z)) * f32(POOL_SIDE) - 0.5;
    let part = fract(at);
    let low = vec2<i32>(floor(at));
    let depth = dot(face, way);
    var open = 0.0;
    for (var i = 0; i < 4; i += 1) {
        let step = vec2<i32>(i & 1, i >> 1u);
        let spot = vec2<u32>(clamp(low + step, vec2<i32>(0), vec2<i32>(i32(POOL_SIDE) - 1)));
        // This way ends on the same face as the pixel, though somewhat nearer or further.
        let slant = dot(face, pool_way((vec2<f32>(spot) + 0.5) / f32(POOL_SIDE)));
        let need = select(far, min(far, depth / min(slant, -1e-3)), depth < 0.0 && slant < 0.0);
        let reach = bitcast<f32>(surface_cells[POOL_MAP + (slot * POOL_SIDE + spot.y) * POOL_SIDE + spot.x]);
        let share = mix(1.0 - part, part, vec2<f32>(step));
        open += share.x * share.y * saturate((reach - need + 0.8) * 2.0);
    }
    return open;
}

fn pool_light(position: vec3<f32>, normal: vec3<f32>, level: f32, screen: vec2<f32>) -> vec3<f32> {
    var total = 0.0;
    var pick = vec3<f32>(0.0);
    var flash = false;
    let dice = pool_dice(screen);
    let traced = pool_traced(position);
    // The moon is a good deal weaker than the sun, and its net would stand out more in the dark.
    let sun = mix(0.45, 1.0, climate[C_SUN_COLOR].w);
    for (var i = 0u; i < POOLS; i += 1u) {
        let item = surface_cells[POOL_CELLS + i];
        if item == 0u { break; }
        let water = pool_water(item);
        let way = position - water;
        if way.y <= 0.05 { continue; }
        let far = length(way);
        let turned = dot(normal, -way) / far;
        // The blocks around the camera are known 32 blocks far. Fade before a pool drops out.
        let known = 1.0 - smoothstep(22.0, 31.0, max(abs(water.x), max(abs(water.y), abs(water.z))));
        // Still water would throw the light straight up. Ripples spread it over the walls.
        let up = way.y / far;
        var strength = known * saturate(0.15 + 0.85 * turned) * mix(0.25, 1.0, smoothstep(0.05, 0.75, up))
            * smoothstep(0.05, 0.8, way.y) * smoothstep(POOL_FAR, 30.0, far) / (1.0 + far * far / 520.0);
        if strength <= 0.01 { continue; }
        if traced < 1.0 { strength *= mix(pool_open(i, way - POOL_RISE, normal), 1.0, traced); }
        if strength <= 0.0 { continue; }
        // The threads get wider the further the light has come. Up a wall they come from water further and further out.
        let net = water_net((way.xz + normal.xz * way.y * 0.8) / (way.y * 0.035 + 0.55), mix(14.0, 8.0, saturate(far / 30.0)));
        let weight = strength * (0.16 + 1.9 * net);
        total += weight;
        flash = flash || (item & POOL_FLASH) != 0u;
        // One pool a pixel is asked whether it can be seen, the brighter ones more often. Frames add up to the rest.
        if fract(dice + f32(i) * 0.618) * total < weight { pick = water; }
    }
    if total <= 0.0 { return BLACK; }
    let day = shaft_daylight(flash);
    return day.rgb * day.a * select(sun, 1.0, flash) * POOL_TINT * (total * pool_seen(position + normal * 0.05, pick, level, screen));
}
