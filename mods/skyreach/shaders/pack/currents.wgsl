// Damped shallow water on the exposed tops. The world supplies the
// underlying slope and inlets. Only the disturbance is integrated, so a
// steady river can keep running without draining the game's source blocks.
override water_quality: u32 = 2u;

fn water_grade(word: u32) -> vec2<f32> {
    return (vec2<f32>(f32((word >> 20u) & 31u), f32((word >> 25u) & 31u)) - 9.0) / 18.0;
}

fn current_step(c: vec4<f32>, east: vec4<f32>, west: vec4<f32>, south: vec4<f32>, north: vec4<f32>,
                grade: vec2<f32>, walls: vec2<f32>, jet: vec2<f32>, power: f32, dt: f32) -> vec4<f32> {
    // Centred differences over two half-blocks. Upwind transport and a
    // small amount of diffusion suppress the checkerboard pressure mode.
    let grad = vec2<f32>(east.z - west.z, south.z - north.z);
    let divergence = east.x - west.x + south.y - north.y;
    let upstream = select(east - c, west - c, c.x >= 0.0) * abs(c.x)
                 + select(south - c, north - c, c.y >= 0.0) * abs(c.y);
    let spread = east + west + south + north - 4.0 * c;
    let moved = c + dt * (2.0 * upstream + 0.74 * spread);
    let inlet = power * length(jet);
    // Split the current along banks. The part that was stopped raises
    // the surface and entrains air on the upstream side of the obstacle.
    let speed = length(c.xy);
    var v = (moved.xy + dt * (10.5 * grade - 8.0 * grad + 7.5 * power * jet))
            / (1.0 + dt * (0.62 + 0.46 * speed));
    let blocked = max(v * walls, vec2<f32>(0.0));
    let incoming = vec2<f32>(select(east.x, west.x, walls.x > 0.0),
                             select(south.y, north.y, walls.y > 0.0));
    let hit = length(max(walls * incoming, vec2<f32>(0.0)));
    v -= walls * blocked * (1.0 - exp(-78.0 * dt));
    v *= min(1.0, 3.8 / max(length(v), 0.001));
    let elevation = (moved.z + dt * (0.54 * inlet - 0.31 * divergence + 0.65 * hit)) / (1.0 + dt * 2.0);
    let curl = abs(east.y - west.y - south.x + north.x);
    let strain = smoothstep(0.35, 2.0, curl - min(divergence, 0.0)) * smoothstep(0.38, 1.8, speed);
    let bubbles = 8.0 * inlet + 6.7 * hit + 0.90 * strain;
    let foam = (moved.w + dt * bubbles) / (1.0 + dt * (bubbles + 0.94));
    return vec4<f32>(v, clamp(elevation, -0.22, 0.32), saturate(foam));
}

// Reflect the normal velocity at a solid boundary. A dry outlet instead
// lets the wave leave the grid. A falling neighbour feeds the lower layer.
fn previous_current(q: vec3<i32>, dir: vec3<i32>, center: vec4<f32>, wall: bool) -> vec4<f32> {
    if !wall { return current_at(q + dir, 1u - (frame.frame_index & 1u)); }
    return vec4<f32>(center.xy * (1.0 - 2.0 * abs(vec2<f32>(dir.xz))), center.zw);
}

// A new source on dry ground sends its clock downstream. Meshes can
// precede the block grid by several ticks, so keep a short forecast
// on bare ground. Its high byte counts the dry cells crossed. Rebuild
// this fringe every frame. No water, velocity or foam is stored there.
fn flood_clock(word: u32, at: vec3<i32>, prev: u32, dt: f32, ground: bool) -> u32 {
    let wet = (word >> 30u) == 1u;
    if !wet && !ground { return 0u; }
    if frame.frame_index < 2u || (word & 0xf0000u) != 0u || length(frame.camera_motion) > 8.0 {
        return select(0u, 1u, wet);
    }
    let old = wet_clock(at, prev);
    let step = u32(round(dt * 4096.0));
    if wet {
        if old == 1u { return 1u; }
        if old > 1u {
            let time = (old & 65535u) + step;
            return select((old & 0xff0000u) | time, 1u, time >= 10240u);
        }
        if (word & 15u) == 8u {
            return select(1u, 0x880000u | step, (word & 0xf00u) != 0u);
        }
    }
    var result = select(0u, 1u, wet);
    var shortest = 500;
    for (var k = 0u; k < 4u; k++) {
        let dir = select(vec3<i32>(1, 0, 0), vec3<i32>(0, 0, 1), k >= 2u);
        let side = select(dir, -dir, (k & 1u) != 0u);
        let clock = wet_clock(at + side, prev);
        let dry = clock >> 24u;
        if clock <= 1u || dry >= 3u { continue; }
        let offset = source_delta(clock) + side.xz;
        let rank = i32(dry) * 100 + dot(offset, offset);
        let time = (clock & 65535u) + step;
        if rank < shortest && all(abs(offset) <= vec2<i32>(7)) && time < 10240u {
            shortest = rank;
            result = (u32(offset.x + 8) << 16u) | (u32(offset.y + 8) << 20u) | time;
            if !wet { result |= (dry + 1u) << 24u; }
        }
    }
    return result;
}

fn advance_water(cell: vec3<i32>) {
    if water_quality < 2u || any(cell >= vec3<i32>(FLOW_SIDE)) { return; }
    let word = surface_cells[surface_index(cell + 8)];
    let bank = frame.frame_index & 1u;
    let scale = vec3<i32>(2, 1, 2);
    let corner = cell * scale;
    let wet = (word >> 30u) == 1u;
    let old = current_origin(frame.camera_position - frame.camera_motion);
    let origin = current_origin(frame.camera_position);
    let offset = vec3<i32>(origin - old) * scale;
    let dt = clamp(frame.delta_time, 0.0, 0.05);
    let ground = word == 0u && (surface_cells[surface_index(cell + vec3<i32>(8, 7, 8))] & 0xc0080000u) == 0x80000u;
    currents[wet_index(cell, bank)] = flood_clock(word, cell + vec3<i32>(origin - old), 1u - bank, dt, ground);
    let x = vec3<i32>(1, 0, 0);
    let z = vec3<i32>(0, 0, 1);
    var grade = water_grade(word);
    var stream = vec2<f32>(0.0);
    if wet {
        // A stream pushes as hard as the bed holds it back at its own speed. Whatever stands in it then parts the water.
        stream = river_current(origin + vec3<f32>(cell) + vec3<f32>(0.5, 0.89, 0.5)).xy;
        grade += stream * (0.62 + 0.46 * length(stream)) / 10.5;
    }
    let drop = (word >> 16u) & 15u;
    var power = smoothstep(0.0, 11.0, f32(drop));
    if wet && power > 0.0 {
        // Uneven slugs in the falling sheet launch waves downstream.
        let at = origin.xz + vec2<f32>(cell.xz);
        let beat = 6.2 * frame.time + dot(at, vec2<f32>(1.31, 1.17));
        power *= 1.0 + 0.23 * sin(beat + sin(1.63 * beat + 0.89 * at.x));
    }
    for (var k = 0u; k < 4u; k++) {
        let q = corner + vec3<i32>(i32(k & 1u), 0, i32(k >> 1u));
        let index = current_index(q, bank);
        var state = vec4<f32>(0.0);
        if wet {
            let at = q + offset;
            var c = current_at(at, 1u - bank);
            // Water that comes into the grid is already running.
            if all(c == vec4<f32>(0.0)) { c = vec4<f32>(stream, 0.0, 0.0); }
            let edges = select(2u, 1u, (k & 1u) != 0u) | select(8u, 4u, k >= 2u);
            let wall = (word >> 4u) & edges;
            let jet = -water_faces((word >> 12u) & edges);
            let east = previous_current(at, x, c, (wall & 1u) != 0u);
            let west = previous_current(at, -x, c, (wall & 2u) != 0u);
            let south = previous_current(at, z, c, (wall & 4u) != 0u);
            let north = previous_current(at, -z, c, (wall & 8u) != 0u);
            var feed = power;
            if drop == 1u && any(jet != vec2<f32>(0.0)) {
                // A step carries momentum and bubbles from the edge
                // immediately upstream. Only sample the previous bank.
                let source = at + vec3<i32>(-i32(jet.x), 1, -i32(jet.y));
                let higher = current_at(source, 1u - bank);
                let speed = max(0.0, dot(higher.xy, jet));
                feed += min(0.36, 0.045 + 0.092 * speed + 0.15 * higher.w);
            }
            state = current_step(c, east, west, south, north, grade, water_faces(wall), jet, feed, dt);
        }
        currents[index] = pack2x16float(state.xy);
        currents[index + 1u] = pack2x16float(state.zw);
    }
}
