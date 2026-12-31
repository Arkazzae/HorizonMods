// Classify connected drops once, from the world, before shading either
// the sloping tops or the walls. A sample contains occupancy, downstream
// XZ and fall strength. A negative strength marks a landing on rock.
fn stream_water(word: u32) -> bool {
    return (word >> 30u) == 1u || covered_water(word);
}

fn stream_rock(word: u32) -> bool {
    return (word & 0xc0080000u) == 0x80000u;
}

fn stream_cell(at: vec3<i32>) -> u32 {
    return surface_cells[surface_index(at)];
}

// On broad, parallel treads the analytic ramp already gives one plane
// and one travel time all the way across. Include both outer lanes.
fn parallel_treads(head: vec3<i32>, top: u32) -> bool {
    let feed = top & 0xf000u;
    if countOneBits(feed) != 1u { return false; }
    let cross_step = select(vec3<i32>(0,0,1), vec3<i32>(1,0,0), feed >= 0x4000u);
    // At a fork the feeds can agree while the middle outlet is blocked.
    let mask = 0xc00ff000u | (feed >> 4u);
    let key = top & mask;
    let left = (stream_cell(head - cross_step) & mask) == key;
    let right = (stream_cell(head + cross_step) & mask) == key;
    return (left && right) || (left && (stream_cell(head - 2 * cross_step) & mask) == key)
        || (right && (stream_cell(head + 2 * cross_step) & mask) == key);
}

fn cascade_sample(q: vec3<i32>) -> vec4<f32> {
    let bed = stream_cell(q);
    if !stream_water(bed) {
        return vec4<f32>(select(0.0, -1.0, stream_rock(bed)), 0.0, 0.0, 0.0);
    }
    let up = vec3<i32>(0, 1, 0);
    let exposed = (bed >> 30u) == 1u;
    let level = bed & 15u;
    let h = select(1.0, f32(select(level, level & 7u, level > 8u)) / 9.0, exposed);
    let still = vec4<f32>(h, 0.0, 0.0, 0.0);
    // Deep pools and the middle of high waterfalls keep their own
    // materials. A short column touches a ledge within six blocks.
    var rise = 0;
    for (; rise < 6; rise++) {
        if !stream_water(stream_cell(q + up * (rise + 1))) { break; }
    }
    if rise == 6 { return still; }
    var drop = 0;
    for (; drop + rise < 6; drop++) {
        if !stream_water(stream_cell(q - up * (drop + 1))) { break; }
    }
    if drop + rise >= 6 { return still; }
    let head = q + up * rise;
    let foot = q - up * drop;
    let top = stream_cell(head);
    let step = (top >> 16u) & 15u;
    let shelf = rise + drop == 0;
    if step > 5u || (shelf && (level < 4u || level > 8u)) { return still; }
    if step == 1u && drop + rise <= 1 && parallel_treads(head, top) { return still; }
    var incoming = vec2<f32>(0.0);
    var outgoing = vec2<f32>(0.0);
    var open = 0;
    var joined = 0;
    var landing = false;
    for (var k = 0u; k < 4u; k++) {
        let axis = select(vec3<i32>(1,0,0), vec3<i32>(0,0,1), k >= 2u);
        let side = select(axis, -axis, (k & 1u) != 0u);
        let dir = vec2<f32>(side.xz);
        let next = stream_cell(head + side);
        if stream_water(next) {
            joined++;
            let upstream = stream_cell(head + side + up);
            let higher = stream_water(upstream);
            let below = stream_cell(head + side - up);
            if shelf {
                // A short, level shelf can join two drops around a
                // bend. Carry the last irregular riser one cell into
                // the pool. Wide treads already have a continuous wake.
                let prior = (next >> 16u) & 15u;
                if higher && step == 1u && !parallel_treads(head + side + up, upstream) {
                    landing = true;
                }
                if higher || (step == 0u && prior > 0u && prior <= 5u && !stream_water(below)) {
                    incoming -= dir;
                } else if stream_water(below)
                    || (step > 0u && stream_water(stream_cell(head + 2 * side - up))) {
                    outgoing += dir;
                }
            } else if higher || stream_rock(below) {
                incoming -= dir;
            }
        } else if !stream_rock(next) {
            open++;
            if stream_water(stream_cell(foot + side)) || stream_water(stream_cell(foot + side - up)) {
                outgoing += dir;
            }
        }
    }
    if shelf {
        if !landing && (all(outgoing == vec2<f32>(0.0)) || (step == 0u && all(incoming == vec2<f32>(0.0)))) {
            return still;
        }
    } else if open == 0 || (joined == 0 && step == 0u) { return still; }
    // Let a bend develop through the fall. The top retains its inlet
    // momentum and the bottom spreads towards the lower outlet.
    let along = f32(rise) / max(1.0, f32(rise + drop));
    let heading = mix(incoming, outgoing, 0.22 + 0.56 * along);
    let down = heading / max(1.0, length(heading));
    let slows = landing && all(outgoing == vec2<f32>(0.0));
    let speed = select(min(1.0, sqrt(0.30 + 0.18 * f32(rise))), 0.37, slows);
    // Consecutive single risers form one slope. They must not shed
    // a separate bar of white water at each block boundary.
    let impact = drop == 0 && rise > 1 && stream_rock(stream_cell(foot - up));
    return vec4<f32>(h, down, select(speed, -speed, impact));
}

fn collect_cascade(cell: vec3<i32>, origin: vec3<f32>, time: f32) {
    if water_quality < 2u || any(cell >= vec3<i32>(CASCADE_SIDE)) { return; }
    var s = cascade_sample(cell + 8);
    if s.w > 0.0 {
        // A faster sheet thins between the lip and the landing. Vary
        // its width before filtering, with travelling waves anchored
        // in world space so they continue across camera grid changes.
        let p = origin + vec3<f32>(cell);
        let pulse = sin(p.y * 1.93 + time * 6.6 + sin(dot(p.xz, vec2<f32>(0.79, 1.08))));
        let surge = sin(p.y * 1.21 + time * 5.2 + dot(p.xz, vec2<f32>(-1.17, 0.65)));
        s.x *= 1.0 - 0.15 * (s.w - 0.48) + 0.026 * pulse + 0.017 * surge;
    }
    surface_cells[cascade_index(cell)] = pack4x8snorm(s);
}
