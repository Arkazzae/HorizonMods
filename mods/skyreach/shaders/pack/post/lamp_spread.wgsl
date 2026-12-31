// Second half of the lamp grid: remembers the glowing cells, spreads measured block light, one cell a frame, and tells
// climate.wgsl which lamps are the nearest.

fn moved(cell: vec3<i32>) -> vec3<i32> {
    // The grid follows the camera, so last frame's cell may have had another place.
    return cell + vec3<i32>(climate[C_GRID].xyz - climate[C_GRID_BEFORE].xyz);
}

fn spread_at(cell: vec3<i32>) -> vec4<f32> {
    if !in_grid(cell) { return vec4<f32>(0.0); }
    return textureLoad(lamp_tint_previous, grid_texel(cell), 0);
}

// A sliver of a side face can end in mid-air at the edge of the screen
// or behind another strand. Only start spray at a nearby horizontal surface.
fn pool_height(at: vec2<u32>, bottom: u32) -> u32 {
    var lowest = 65535u;
    for (var z = -2; z <= 2; z++) {
        for (var x = -2; x <= 2; x++) {
            let neighbor = fall_cell(vec2<i32>(at) + vec2<i32>(x, z));
            let h = 65535u - atomicLoad(&lamp_seen[FALL_POOL + neighbor]);
            if abs(i32(h) - i32(bottom)) <= 12 { lowest = min(lowest, h); }
        }
    }
    return lowest;
}

fn column_offset(at: vec2<u32>) -> vec2<f32> {
    let local = vec2<f32>(at) + 0.5 - frame.camera_position.xz;
    return local - 128.0 * floor(local / 128.0 + 0.5);
}

// A clipped sheet can start at the top of the screen. Follow that
// column back to the real lip so looking down does not restart the flow.
fn liquid_source(at: vec2<u32>, measured: u32, fluid: u32) -> u32 {
    if block_grid.w == 0.0 { return measured; }
    let xz = column_offset(at);
    let y = f32(measured) * 0.125 - 4096.0;
    let cell = block_cell(vec3<f32>(xz.x, y - frame.camera_position.y - 0.0625, xz.y));
    var head = block_at(cell);
    if head.fluid != fluid { return measured; }
    for (var i = 1; i <= 32; i++) {
        let next = block_at(cell + vec3<i32>(0, i, 0));
        if next.fluid != fluid {
            let surface = floor(y - 0.0625) + f32(i - 1) + f32(head.fluid_level) / 9.0;
            return u32(round((surface + 4096.0) * 8.0));
        }
        head = next;
    }
    return measured;
}

// A cap narrows the silhouette. It needs clearance on every exposed
// side, including behind a one-block-wide stream against a cliff.
fn row_cap(cell: vec3<i32>, fluid: u32) -> u32 {
    // Distinguish a missing row from a row joined to a bank.
    if block_at(cell).fluid != fluid { return 1u; }
    let x = vec3<i32>(1, 0, 0);
    let z = vec3<i32>(0, 0, 1);
    let east = block_at(cell + x);
    let west = block_at(cell - x);
    let south = block_at(cell + z);
    let north = block_at(cell - z);
    let joined = vec4<u32>(east.fluid, west.fluid, south.fluid, north.fluid) == vec4<u32>(fluid);
    let filled = vec4<bool>(east.filled, west.filled, south.filled, north.filled);
    if all(joined.xy) || all(joined.zw) || any(filled & !joined) { return 0u; }
    return TURN_CAP | select(0u, TURN_JOIN_X, any(joined.xy)) | select(0u, TURN_JOIN_Z, any(joined.zw))
        | select(0u, TURN_WEST, joined.y) | select(0u, TURN_NORTH, joined.w);
}

// A clipped corner can hide the last sample on one face on alternate
// frames. Both faces need the same anchor. Where the sheet hits a shelf,
// use the actual top of the rock, independent of the screen sample phase.
fn shelf_foot(at: vec2<u32>, measured: u32) -> u32 {
    if block_grid.w == 0.0 { return measured; }
    let xz = column_offset(at);
    let y = f32(measured / 8u) - 4096.0;
    let here = block_cell(vec3<f32>(xz.x, y + 0.5 - frame.camera_position.y, xz.y));
    let up = vec3<i32>(0, 1, 0);
    for (var i = 0; i < 2; i++) {
        let cell = here - i * up;
        if block_at(cell).fluid != BLOCK_FLUID_WATER { break; }
        let bed = block_at(cell - up);
        if bed.fluid != BLOCK_FLUID_NONE || !bed.filled { continue; }
        // A pool on a shallow bed must still meet the surface of the
        // adjoining water, even if the floor is less than a block away.
        for (var j = 0u; j < 4u; j++) {
            let axis = select(vec3<i32>(1,0,0), vec3<i32>(0,0,1), j >= 2u);
            let side = cell + select(axis, -axis, (j & 1u) != 0u);
            if block_at(side).fluid == BLOCK_FLUID_WATER && block_at(side + up).fluid != BLOCK_FLUID_WATER {
                return measured;
            }
        }
        return (measured / 8u - u32(i)) * 8u;
    }
    return measured;
}

// Lip and foot are extrema of a sparse screen scan. They can span
// several separate steps or a stream that changes width. A single
// midpoint sample would trim through their shared edges.
fn stream_cap(at: vec2<u32>, lip: u32, foot: u32, fluid: u32) -> u32 {
    if block_grid.w == 0.0 || lip <= foot + 16u || lip > foot + 512u { return 0u; }
    let xz = column_offset(at);
    let first = (foot + 7u) / 8u;
    let bottom = f32(first) - 4096.0;
    let base = block_cell(vec3<f32>(xz.x, bottom + 0.5 - frame.camera_position.y, xz.y));
    // A projecting rock or the shelf supporting a source should only
    // square off the part touching it. Keep the longest continuous span
    // with the same neighbours. A hole still disqualifies the column.
    let rows = lip / 8u - first;
    var longest = 0u;
    var span = 0u;
    var last = 0u;
    var cap = 0u;
    var end = 0u;
    for (var y = 0u; y < 64u; y++) {
        if y >= rows { break; }
        let cell = base + vec3<i32>(0, i32(y), 0);
        let tag = row_cap(cell, fluid);
        if tag == 1u { return 0u; }
        span = select(1u, span + 1u, tag == last);
        last = tag;
        if tag != 0u && span > longest {
            longest = span;
            end = y + 1u;
            cap = tag;
        }
    }
    if longest != rows && (fluid == BLOCK_FLUID_LAVA || longest < 3u) { return 0u; }
    let lo = end - longest;
    let hi = rows - end;
    if lo >= 32u || hi >= 16u { return 0u; }
    return cap | (lo << 23u) | (hi << 28u);
}

fn spread_drop(at: vec2<u32>) {
    let column = at.x + 128u * at.y;
    let cell = FALL_GRID + column;
    var top = atomicLoad(&lamp_seen[cell]);
    let history = FALL_HISTORY + column;
    let state = atomicLoad(&lamp_seen[history]);
    let remaining = state >> 24u;

    let sample = atomicLoad(&lamp_seen[cell + FALL_AREA]);
    let bottom = 65535u - (sample >> 16u);
    var isolated = false;
    if top > bottom + 3u { top = liquid_source(at, top, BLOCK_FLUID_WATER); }
    var anchor = bottom;
    if top > bottom + 16u { anchor = shelf_foot(at, bottom); }
    for (var axis = 0u; axis < 2u; axis++) {
        let index = select(TURN_GRID, TURN_Z, axis == 1u) + column;
        let tag = atomicLoad(&lamp_seen[index]);
        if tag == 0u { continue; }
        let base = atomicLoad(&lamp_seen[index + FALL_AREA]);
        if (tag & 2u) != (base & 2u) { continue; }
        let fluid = select(BLOCK_FLUID_WATER, BLOCK_FLUID_LAVA, (tag & 2u) != 0u);
        var lip = tag >> 2u;
        if fluid == BLOCK_FLUID_WATER && top > bottom + 3u {
            lip = top;
        } else if fluid == BLOCK_FLUID_LAVA && lip > 65535u - (base >> 2u) + 3u {
            lip = liquid_source(at, lip, fluid);
        }
        var foot = 65535u - (base >> 2u);
        if fluid == BLOCK_FLUID_WATER && top > bottom + 16u {
            foot = anchor;
            atomicStore(&lamp_seen[index + FALL_AREA], ((65535u - foot) << 2u) | (base & 3u));
        }
        let cap = stream_cap(at, lip, foot, fluid);
        if fluid == BLOCK_FLUID_WATER && (cap & (TURN_CAP | TURN_JOIN_X | TURN_JOIN_Z)) == TURN_CAP {
            isolated = ((cap >> 23u) & 31u) == 0u;
        }
        atomicStore(&lamp_seen[index], (lip << 2u) | (tag & 3u) | cap);
    }
    if top == 0u && remaining == 0u { return; }
    var pool = 65535u;
    if top >= bottom + 16u { pool = pool_height(at, bottom); }
    // On sloping ground the lowest sample in the neighbourhood may
    // lie well below the actual junction. Launch the splash at the jet.
    if isolated && pool < bottom { pool = max(pool, bottom - 1u); }
    let last = unpack2x16float(atomicLoad(&lamp_seen[history + FALL_AREA]));
    let nearby = length(frame.camera_motion) < 4.0 && frame.eye_in == 0u;
    var foot = fall_foot(state);
    var height = last.x;
    var light = last.y;
    var hold = remaining;
    if pool != 65535u && top > pool + 16u {
        let surface = f32(pool) * 0.125 - 4096.0;
        let drop = min(127.0, f32(top - pool) * 0.125);
        let brightness = f32(sample & 65535u) / 32767.0;
        if remaining > 0u && nearby && abs(foot - surface) < 1.5 {
            let weight = 1.0 - exp(-frame.delta_time * 7.0);
            foot = mix(foot, surface, weight);
            height = mix(height, drop, weight);
            light = mix(light, brightness, weight * 0.5);
            hold = FALL_HOLD;
        } else {
            // Require a second observation before a new edge displaces an existing one.
            foot = surface;
            height = drop;
            light = brightness;
            hold = 1u;
        }
    } else {
        let elapsed = max(1u, u32(round(frame.delta_time * 1000.0)));
        if !nearby || remaining <= elapsed + 1u {
            atomicStore(&lamp_seen[history], 0u);
            return;
        }
        hold -= elapsed;
    }
    let packed = u32(round((foot + 4096.0) * 2048.0));
    atomicStore(&lamp_seen[history], packed | (hold << 24u));
    atomicStore(&lamp_seen[history + FALL_AREA], pack2x16float(vec2<f32>(height, light)));
    if hold == 1u { return; }
    // Recover the camera-relative foot from the wrapped grid. A single box
    // bounds the half-resolution march even if there are many waterfalls.
    let xz = column_offset(at);
    let point = vec3<f32>(xz.x, foot - frame.camera_position.y, xz.y);
    if length(point) < 64.0 {
        for (var axis = 0u; axis < 3u; axis++) {
            atomicMax(&lamp_seen[FALL_BOUNDS + axis], u32(ceil(64.0 - point[axis])));
            atomicMax(&lamp_seen[FALL_BOUNDS + 3u + axis], u32(ceil(64.0 + point[axis])));
        }
    }
    let span = FALL_RADIUS;
    for (var z = -span; z <= span; z++) {
        for (var x = -span; x <= span; x++) {
            let r2 = x*x + z*z;
            if r2 > span * span { continue; }
            let index = fall_cell(vec2<i32>(at) + vec2<i32>(x,z));
            let offset = u32(span - x) + 16u * u32(span - z);
            // A slightly taller sample must not steal a neighbour's impact.
            let priority = (64u - u32(r2)) * 256u + u32(min(height, 14.0));
            // Bit 12 is above the four-bit height tie breaker.
            let point = select(0u, 4096u, isolated);
            atomicMax(&lamp_seen[FALL_GRID + 2u * FALL_AREA + index], priority * 256u + offset + point);
        }
    }
}

fn update_source(cell: vec3<i32>, old: vec3<i32>, layer: u32, sampled: bool) {
    var source = vec4<f32>(0.0);
    var middle = vec4<f32>(0.0);
    if in_grid(old) {
        source = textureLoad(lamp_source_previous, source_texel(old, layer), 0);
        middle = textureLoad(lamp_source_previous, source_texel(old, layer) + vec2<i32>(0, 128), 0);
    }

    let index = grid_slot(cell) + 1u + layer * 9u;
    var seen: array<f32, 9>;
    for (var i = 0u; i < 9u; i += 1u) {
        seen[i] = f32(atomicLoad(&lamp_seen[index + i]));
        atomicStore(&lamp_seen[index + i], 0u);
    }
    let dt = min(frame.delta_time, 0.1);
    // A block source needs no persistence once it is removed. Only
    // emitters inferred from pixels need confidence across frames.
    if middle.w > 1.0 { middle.w = 0.0; }
    if seen[4] >= 65536.0 {
        // lamps_collect knows the actual emitter. Averaging the visible
        // pixels would move its centre to whichever face is in view.
        let packed = u32(seen[4]);
        let id = (packed >> 8u) & 255u;
        let p = (vec3<u32>(packed) >> vec3<u32>(0u, 2u, 4u)) & vec3<u32>(3u);
        source = vec4<f32>(horizon_decode(local_tint(id)), f32(packed >> 16u) / 15.0);
        middle = vec4<f32>((vec3<f32>(p) + 0.5) / GRID_CELL, 2.0);
    } else if seen[3] > 0.0 {
        let color = vec4<f32>(vec3<f32>(seen[0], seen[1], seen[2]) / (seen[3] * 255.0), seen[4] / 15.0);
        let place = vec3<f32>(seen[5], seen[6], seen[7]) / (seen[8] * 255.0);
        let fresh = middle.w <= 0.0;
        source = mix(source, color, select(1.0 - exp2(-dt / 0.12), 1.0, fresh));
        middle = vec4<f32>(mix(middle.xyz, place, select(1.0 - exp2(-dt / 0.18), 1.0, fresh)),
            min(middle.w + dt * 2.0, 1.0));
    } else if sampled && middle.w > 0.0 {
        // A cell can straddle the screen edge. Its visible wall tells us
        // nothing about a lamp whose centre is already outside the view.
        let place = (climate[C_GRID].xyz + vec3<f32>(cell) + middle.xyz) * GRID_CELL;
        let clip = frame.projection * frame.view * vec4<f32>(place - frame.camera_position, 1.0);
        if all(abs(clip.xy) < vec2<f32>(clip.w)) {
            middle.w = max(0.0, middle.w - dt);
        }
    }
    let texel = source_texel(cell, layer);
    textureStore(lamp_source, texel, source);
    textureStore(lamp_source, texel + vec2<i32>(0, 128), middle);

    if source.a > 0.12 && middle.w > 0.0 {
        let place = (climate[C_GRID].xyz + vec3<f32>(cell) + middle.xyz) * GRID_CELL;
        // A newly visible lamp moves up the list as its confidence grows.
        // Inserting by distance alone can evict a steady lamp on the first sample.
        let proximity = max(0.0, LAMP_RANGE - length(place - frame.camera_position));
        let near = u32(proximity * smoothstep(0.0, 0.8, middle.w) * 1024.0);
        if near > 0u {
            var key = (near << 16u) | (layer << 15u) | grid_index(cell);
            // Each slot keeps the larger key and passes the smaller one on.
            // The cutoff can only increase until the next frame.
            if key > atomicLoad(&lamp_seen[NEAREST + LAMPS]) {
                for (var i = 0u; i <= LAMPS && key > 0u; i++) {
                    key = min(key, atomicMax(&lamp_seen[NEAREST + i], key));
                }
            }
        }
    }
}

fn compute(input: ComputeInput) {
    if (experimental_water || experimental_lava) && input.cell.x < 128u && input.cell.y < 128u {
        spread_drop(input.cell.xy);
    }
    if !input.in_bounds { return; }
    let texel = vec2<i32>(input.cell.xy);
    let cell = grid_cell(texel);
    let old = moved(cell);

    let sample = f32(atomicExchange(&lamp_seen[grid_slot(cell)], 0u));
    update_source(cell, old, 0u, sample > 0.0);
    update_source(cell, old, 1u, sample > 0.0);

    var around = spread_at(old + vec3<i32>(1, 0, 0)) + spread_at(old - vec3<i32>(1, 0, 0));
    around += spread_at(old + vec3<i32>(0, 1, 0)) + spread_at(old - vec3<i32>(0, 1, 0));
    around += spread_at(old + vec3<i32>(0, 0, 1)) + spread_at(old - vec3<i32>(0, 0, 1));
    // Measured peak (R) and its spread into nearby cells (G).
    let local = spread_at(old);
    let fresh = max(0.0, (sample - 1.0) / 255.0);
    let retain = exp2(-min(frame.delta_time, 0.1) / 0.45);
    let peak = max(fresh, local.r * retain);
    let fill = max(peak, around.g * 0.14);
    textureStore(lamp_tint, texel, vec4<f32>(peak, fill, 0.0, 0.0));
}
