// Store the downhill grade once per exposed cell. Its four neighbours
// give a centred difference in ninths of a block. Banks have no outflow.
fn liquid_height(cell: vec3<i32>, fluid: u32, level: u32) -> u32 {
    let b = block_at(cell);
    if b.fluid != fluid { return select(0u, level, b.filled); }
    return select(b.fluid_level, 9u, block_at(cell + vec3<i32>(0, 1, 0)).fluid == fluid);
}

// Bits 11 and 15 flank the two 3-bit offsets of the lava source.
// Mark a cascade (11) and whether it runs along Z (15).
// The top and the short exposed riser beside it should share one skin.
fn stepped(cell: vec3<i32>, fluid: u32) -> u32 {
    let up = vec3<i32>(0, 1, 0);
    if block_at(cell - 2 * up).fluid == fluid { return 0u; }
    for (var i = 0u; i < 4u; i++) {
        let dir = select(vec3<i32>(1, 0, 0), vec3<i32>(0, 0, 1), i >= 2u);
        let side = cell + select(dir, -dir, (i & 1u) != 0u);
        let other = block_at(side);
        // A tall jet feeds a pool. Only a single riser belongs to a run.
        if (other.fluid == fluid && block_at(side + up).fluid == fluid
                && block_at(side + 2 * up).fluid != fluid)
            || (!other.filled && block_at(side - up).fluid == fluid
                && block_at(side - 3 * up).fluid != fluid) {
            return select(0x800u, 0x8800u, i >= 2u);
        }
    }
    return 0u;
}

fn liquid_grade(cell: vec3<i32>, b: GridBlock) -> u32 {
    let x = vec3<i32>(1, 0, 0);
    let z = vec3<i32>(0, 0, 1);
    let dx = 9u + liquid_height(cell - x, b.fluid, b.fluid_level) - liquid_height(cell + x, b.fluid, b.fluid_level);
    let dz = 9u + liquid_height(cell - z, b.fluid, b.fluid_level) - liquid_height(cell + z, b.fluid, b.fluid_level);
    // Two fluid bits distinguish these samples from dry surface data.
    return dx | (dz << 5u) | (b.fluid << 10u);
}

// A level decreases once per cardinal move, so a point source fills
// a diamond. Look only on the possible source ring and compensate for
// the extra reach along its axes. Bends without a direct feed keep their
// local depth. Four spare bits hold the correction in eighths of a level.
fn stream_reach(cell: vec3<i32>, level: u32) -> u32 {
    let steps = 8 - i32(level);
    var shortest = 100;
    for (var i = 0; i < 7; i++) {
        if i >= steps { break; }
        let j = steps - i;
        let r2 = i*i + j*j;
        if r2 >= shortest { continue; }
        for (var side = 0; side < 4; side++) {
            let pair = select(vec2<i32>(i, j), vec2<i32>(j, -i), (side & 1) != 0);
            let d = select(pair, -pair, side >= 2);
            let b = block_at(cell + vec3<i32>(d.x, 0, d.y));
            if b.fluid == BLOCK_FLUID_WATER && b.fluid_level == 8u { shortest = r2; break; }
        }
    }
    if shortest == 100 { return 0u; }
    return u32(clamp(round(8.0 * (sqrt(2.0 * f32(shortest)) - f32(steps))), 0.0, 15.0));
}

// Water owns the low 20 bits on its tops. Three four-bit masks in
// +X, -X, +Z, -Z order mark banks, free edges on land and incoming falls.
// Checking the height here lets a jet keep feeding a pool behind the eye.
fn water_bed(cell: vec3<i32>, level: u32) -> u32 {
    let up = vec3<i32>(0, 1, 0);
    let floor_block = block_at(cell - up);
    let supported = floor_block.fluid == BLOCK_FLUID_NONE && floor_block.filled;
    var bed = level;
    var drop = 0u;
    var spill = 0u;
    var air = 0u;
    for (var i = 0u; i < 4u; i++) {
        let axis = select(vec3<i32>(1, 0, 0), vec3<i32>(0, 0, 1), i >= 2u);
        let side = cell + select(axis, -axis, (i & 1u) != 0u);
        let b = block_at(side);
        if b.fluid == BLOCK_FLUID_WATER {
            if block_at(side + up).fluid != BLOCK_FLUID_WATER { continue; }
            bed |= 4096u << i;
            if !experimental_water { continue; }
            var h = 1u;
            while h < 15u && block_at(side + i32(h + 1u) * up).fluid == BLOCK_FLUID_WATER { h++; }
            drop = max(drop, h);
        } else if b.filled {
            bed |= 16u << i;
        } else if experimental_water {
            air |= 1u << i;
            let below = block_at(side - up);
            if supported && below.filled && below.fluid == BLOCK_FLUID_NONE { bed |= 256u << i; }
            if below.fluid == BLOCK_FLUID_WATER { spill |= 4096u << (i ^ 1u); }
        }
    }
    // Both styles need the same banks for waves at the shore, and the same falls for the foam below them.
    if !experimental_water { return bed; }
    // A one-block run uses the upstream mask even on the first ledge,
    // where only the open downstream face identifies its direction.
    if drop == 0u && spill != 0u {
        bed |= spill;
        drop = 1u;
    }
    // On steps the outlet uses the same bit as its upstream feed.
    // The perpendicular pair records the two free sides of the run.
    if drop == 1u {
        let feed = (bed >> 12u) & 15u;
        var sides = 0u;
        if countOneBits(feed) == 1u { sides = air & select(3u, 12u, feed < 4u); }
        // A lateral spill is encoded opposite its outflow, whereas
        // exposed sides point outwards. Keep only the downstream spill
        // or a wet neighbour below will mirror a rim inside the sheet.
        let outlet = (spill >> 12u) & feed;
        bed = (bed & ~0xf00u) | ((outlet | sides) << 8u);
    }
    if supported && drop == 0u && level <= 4u {
        // Values 9..12 mark a tapering film (ordinary levels end at 8).
        // Even a cell with no open faces can share the moving contour.
        bed |= 8u | (stream_reach(cell, level) << 12u);
    }
    // At a free lip the inlet nibble instead names the faces open to
    // air. Keep a square joint wherever the lip rests against rock.
    if drop == 0u && floor_block.fluid == BLOCK_FLUID_WATER && (bed & 0xf0u) == 0u {
        // One open face rolls over the cliff. Two perpendicular faces
        // form an end cap. Opposite faces belong to a straight channel.
        if countOneBits(air) >= 3u || (air != 0u && air != 3u && air != 12u
            && block_at(cell - 2 * up).fluid == BLOCK_FLUID_WATER) {
            bed |= air << 12u;
        }
    }
    return bed | (drop << 16u);
}

// Only exposed surfaces need a flow direction. Find the nearest column
// feeding this pool, including when its wall is outside the picture.
fn lava_surface(cell: vec3<i32>, level: u32) -> u32 {
    let up = vec3<i32>(0, 1, 0);
    if block_at(cell + up).filled { return 0u; }
    let east = vec3<i32>(1, 0, 0);
    let south = vec3<i32>(0, 0, 1);
    var shape = level;
    let below = block_at(cell - up);
    if level < 8u && below.filled && below.fluid == BLOCK_FLUID_NONE {
        // Lava stepping down one block can have air beside it. Keep
        // that edge full width until the lower stream has ended too.
        if !block_at(cell + east).filled && block_at(cell + east - up).fluid != BLOCK_FLUID_LAVA { shape |= 16u; }
        if !block_at(cell - east).filled && block_at(cell - east - up).fluid != BLOCK_FLUID_LAVA { shape |= 32u; }
        if !block_at(cell + south).filled && block_at(cell + south - up).fluid != BLOCK_FLUID_LAVA { shape |= 64u; }
        if !block_at(cell - south).filled && block_at(cell - south - up).fluid != BLOCK_FLUID_LAVA { shape |= 128u; }
    }
    var best = 12;
    var offset = vec3<i32>(0);
    for (var z = -3; z <= 3; z++) {
        for (var x = -3; x <= 3; x++) {
            let r = x * x + z * z;
            if r == 0 || r >= best { continue; }
            let delta = vec3<i32>(x, 0, z);
            if block_at(cell + delta + up).fluid != BLOCK_FLUID_LAVA { continue; }
            if block_at(cell + delta + 2 * up).fluid != BLOCK_FLUID_LAVA { continue; }
            offset = delta;
            best = r;
        }
    }
    if best == 12 { return shape; }
    let source = cell + offset + 2 * up;
    // Extend the centreline through adjoining columns, leaving a round
    // end wherever a sheet breaks off into open air.
    let joins = select(0u, 1u, block_at(source + east).fluid == BLOCK_FLUID_LAVA)
        | select(0u, 2u, block_at(source - east).fluid == BLOCK_FLUID_LAVA)
        | select(0u, 4u, block_at(source + south).fluid == BLOCK_FLUID_LAVA)
        | select(0u, 8u, block_at(source - south).fluid == BLOCK_FLUID_LAVA);
    return shape | (u32(offset.x + 4) << 8u) | (u32(offset.z + 4) << 12u) | (joins << 16u);
}

// Three bits count adjacent segments and the high bit marks a support.
// Measure once per icicle cell so the colour can run across block boundaries.
fn icicle_run(cell: vec3<i32>, dy: i32) -> u32 {
    for (var n = 0; n < 8; n++) {
        let next = block_at(cell + vec3<i32>(0, dy * (n + 1), 0));
        if next.material != M_ICICLE {
            return u32(n) | select(0u, 8u, next.filled && next.fluid == BLOCK_FLUID_NONE);
        }
    }
    return 7u;
}

// Ordinary ice across the twelve edges of a block, where a wall meets the floor, the ceiling or another wall. Four bits for
// each pair of axes: x with y, y with z, z with x. Echo ice holds no lava, so the low bits of its word are free.
fn ice_corners(cell: vec3<i32>) -> u32 {
    var found = 0u;
    for (var axis = 0u; axis < 3u; axis++) {
        for (var i = 0u; i < 4u; i++) {
            var step = vec3<i32>(0);
            step[axis] = i32(i & 1u) * 2 - 1;
            step[(axis + 1u) % 3u] = i32(i >> 1u) * 2 - 1;
            if block_at(cell + step).material == M_ICE { found |= 1u << (axis * 4u + i); }
        }
    }
    return found;
}

// Climb from the middle of a block of glass towards the light: the dye of this sheet and of all above it but the last. `w`
// is 1 there and 0 with a single sheet. Behind a wall it is -1, and the colour is that of the sheets up to it.
fn glass_above(cell: vec3<i32>, id: u32) -> vec4<f32> {
    let way = frame.light_direction;
    let stride = vec3<i32>(sign(way));
    let step = 1.0 / max(abs(way), vec3<f32>(1e-4));
    var next = step * 0.5;
    var at = cell;
    var color = vec3<f32>(1.0);
    var last = stacked_dye(glass_tint(id));
    var sheet = id;
    var share = 0.0;
    // Far enough for two windows at the ends of a hall.
    for (var i = 0; i < 96; i++) {
        let crossed = next <= vec3<f32>(min(next.x, min(next.y, next.z)));
        at += select(vec3<i32>(0), stride, crossed);
        next += select(vec3<f32>(0.0), step, crossed);
        let block = block_at(at);
        let dyed = stained(block.material);
        if dyed && block.material != sheet && (sheet == 0u || open_axis(at) == 3u) {
            color *= last;
            last = stacked_dye(glass_tint(block.material));
            share = 1.0;
        }
        sheet = select(0u, block.material, dyed);
        // Slabs, fences and doors have a shape in their material and leave some of the light.
        if block.filled && block.fluid == BLOCK_FLUID_NONE && block.material < 0x80u && !lets_light_through(block.material) {
            return vec4<f32>(color * last, -1.0);
        }
    }
    return vec4<f32>(color, share);
}

// The lowest sheet gets the largest number, and 0 stays free for clear air.
fn pack_stack(depth: f32, color: vec3<f32>, lit: bool) -> u32 {
    let steps = vec3<u32>(round(saturate(color) * DYE_STEPS)) << DYE_BITS;
    return select(0u, 0x80000000u, lit) | (u32(clamp(256.0 - depth * 4.0, 1.0, 511.0)) << 22u) | steps.r | steps.g | steps.b;
}

// Draw a block of glass into the map of other_sheets().
fn stack_glass(cell: vec3<i32>, corner: vec3<f32>, id: u32) {
    let way = frame.light_direction;
    let near = colored_lamps * (1.0 - smoothstep(STACK_REACH.x, STACK_REACH.y, length(corner + 0.5)));
    if way.y <= 0.0 || near <= 0.0 { return; }
    atomicStore(&local_sources[ANY_GLASS], 1u);
    let above = glass_above(cell, id);
    if above.w == 0.0 { return; }
    // Sheets in the shade only matter next to a lit stack.
    if above.w > 0.0 { atomicStore(&local_sources[ANY_STACK], 1u); }
    let word = pack_stack(dot(corner + 0.5, way), mix(vec3<f32>(1.0), above.rgb, near), above.w > 0.0);
    let right = light_side(way);
    let up = cross(right, way);
    var axis = open_axis(cell);
    if axis == 3u {
        let steep = abs(way);
        axis = select(select(2u, 1u, steep.y >= max(steep.x, steep.z)), 0u, steep.x > max(steep.y, steep.z));
    }
    var across = vec3<i32>(0);
    var along = vec3<i32>(0);
    across[(axis + 1u) % 3u] = 1;
    along[(axis + 2u) % 3u] = 1;
    // The dye runs on behind a frame, or the soft edge of a patch of light would be pale.
    let low = -vec2<i32>(frame_steps(cell, -across), frame_steps(cell, -along));
    let high = 4 + vec2<i32>(frame_steps(cell, across), frame_steps(cell, along));
    for (var y = low.y; y < high.y; y++) {
        for (var x = low.x; x < high.x; x++) {
            let point = corner + 0.5 + vec3<f32>(across) * (f32(x) * 0.25 - 0.375) + vec3<f32>(along) * (f32(y) * 0.25 - 0.375);
            atomicMax(&local_sources[stack_index(vec2<i32>(floor(stack_spot(point, right, up))))], word);
        }
    }
}

// Quarters of a block: a whole block behind a wall, and half of a bar between two windows.
fn frame_steps(cell: vec3<i32>, step: vec3<i32>) -> i32 {
    return select(0, select(2, 4, framed(cell + 2 * step)), framed(cell + step));
}

fn framed(at: vec3<i32>) -> bool {
    let block = block_at(at);
    return block.filled && !stained(block.material);
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    if input.cell.z == 0u && all(input.cell.xy < vec2<u32>(WEATHER_SIDE)) && precipitation_quality > 0u && climate[C_SQUALL].z > 0.0 {
        catch_precipitation(input.cell.xy);
    }
    let at = vec3<i32>(input.cell) - 24;
    let pos = at - 16;
    let origin = block_cell(local_corner() - frame.camera_position + 0.5);
    let block = block_at(origin + pos);
    let id = block.material;
    if id == M_RED_TORCH || small_emitter(id) || id == M_ICE_LAMP || id == M_GLAND || (id >= M_LANTERN && id <= M_TORCH) {
        collect_lamp(id, pos);
    }
    if stained(id) && frame.has_skylight != 0u {
        stack_glass(origin + pos, local_corner() - frame.camera_position + vec3<f32>(pos), id);
    }
    // Beams in the air ask what stands over them (post/mist.wgsl). Glass and lanterns count, foliage does not.
    let look = looks_like(id);
    if block.filled && look != M_LEAVES && look != M_PLANT && look != M_GLOW_PLANT && id != M_SLIGHT {
        atomicMax(&local_sources[COVER + input.cell.x + u32(COVER_SIDE) * input.cell.z], input.cell.y + 1u);
    }
    if any(at < vec3<i32>(0)) || any(at >= vec3<i32>(72)) { return; }
    var lava = 0u;
    if experimental_lava && block.fluid == BLOCK_FLUID_LAVA {
        lava = lava_surface(origin + pos, block.fluid_level);
    }
    // At most six grid reads per mineral block, and twelve more for echo ice, independent of screen size.
    // The low three seam bits face -XYZ, the next three face +XYZ.
    var surface = 0u;
    if id == M_ECHO_ICE || id == M_ICE_LAMP || id == M_CALCITE {
        for (var axis = 0u; axis < 3u; axis++) {
            var step = vec3<i32>(0);
            step[axis] = 1;
            let lo = block_at(origin + pos - step).material;
            let hi = block_at(origin + pos + step).material;
            if lo != id && looks_like(lo) == M_ICE { surface |= 1u << axis; }
            if hi != id && looks_like(hi) == M_ICE { surface |= 8u << axis; }
        }
    } else if id == M_ICE {
        surface = SURFACE_ICE;
    } else if id == M_SAND {
        // Store the shoreline once per block in the same word as mineral
        // seams. Bit 9 marks submerged sand, bits 0..8 the water footprints.
        let cell = origin + pos;
        let above = block_at(cell + vec3<i32>(0, 1, 0));
        if above.fluid == BLOCK_FLUID_WATER {
            surface = 512u;
        } else if !above.filled {
            for (var i = 0u; i < 9u; i++) {
                if i == 4u { continue; }
                let offset = vec3<i32>(i32(i % 3u) - 1, 0, i32(i / 3u) - 1);
                if block_at(cell + offset).fluid == BLOCK_FLUID_WATER { surface |= 1u << i; }
            }
        }
    } else if id == M_ICICLE {
        surface = icicle_run(origin + pos, -1) | (icicle_run(origin + pos, 1) << 4u);
    } else if (lava != 0u || block.fluid == BLOCK_FLUID_WATER)
        && block_at(origin + pos + vec3<i32>(0, 1, 0)).fluid != block.fluid {
        surface = liquid_grade(origin + pos, block);
    }
    var low = lava;
    if surface >> 10u == BLOCK_FLUID_WATER {
        low = water_bed(origin + pos, block.fluid_level);
    } else if experimental_water && block.fluid == BLOCK_FLUID_WATER {
        // A submerged cell is not bare ground, even when it rests on rock.
        low = 0x40000u;
        // A falling wall can end on a shelf without feeding a pool.
        // Mark only its exposed outlets so a flooded cave stays dark.
        let cell = origin + pos;
        let up = vec3<i32>(0, 1, 0);
        let below = block_at(cell - up);
        if below.filled && below.fluid == BLOCK_FLUID_NONE && block_at(cell + 2 * up).fluid == BLOCK_FLUID_WATER {
            for (var i = 0u; i < 4u; i++) {
                let axis = select(vec3<i32>(1, 0, 0), vec3<i32>(0, 0, 1), i >= 2u);
                let out = block_at(cell + select(axis, -axis, (i & 1u) != 0u));
                if !out.filled && out.fluid == BLOCK_FLUID_NONE { low |= 1u << i; }
            }
        }
    } else if surface >> 10u == BLOCK_FLUID_LAVA {
        low |= stepped(origin + pos, block.fluid);
    }
    if id == M_ECHO_ICE { low = ice_corners(origin + pos); }
    // Reserve bit 19 on non-liquid cells for the shore stencil. Each
    // tap must see the same bank from either side of a cell boundary.
    if block.filled && block.fluid == BLOCK_FLUID_NONE { low |= 0x80000u; }
    surface_cells[surface_index(at)] = low | (surface << 20u);
    if id == M_BROOD_SINEW {
        atomicMax(&local_sources[NEST_CELL], u32(at.x | (at.y << 7u) | (at.z << 14u)) + 1u);
    }
    if stained(id) { atomicStore(&local_sources[GLASS_FLAG], 1u); }
    if id >= M_SHAFT && id <= M_FULGURITE_FLASH { atomicStore(&local_sources[FULGURITE_FLAG], 1u); }
    if (id == M_SHAFT || id == M_SHAFT_FLASH) && block_at(origin + pos - vec3<i32>(0, 1, 0)).fluid == BLOCK_FLUID_WATER {
        let d = vec3<f32>(pos) - (frame.camera_position - local_corner());
        var item = u32(at.x | (at.y << 7u) | (at.z << 14u)) | select(0u, POOL_FLASH, id == M_SHAFT_FLASH)
            | ((1023u - u32(min(length(d) * 12.0, 1022.0))) << 22u);
        for (var i = 0u; i < POOLS && item != 0u; i++) {
            item = min(item, atomicMax(&local_sources[POOL_SLOTS + i], item));
        }
    }
}

fn collect_lamp(id: u32, pos: vec3<i32>) {
    let weak = id == M_RED_TORCH;
    let at = pos + 40;
    // Reserve the high bits of the peak-level word. A known block
    // anchors the halo even while a pillar hides its luminous face.
    let relative = local_corner() + vec3<f32>(pos) - climate[C_GRID].xyz * GRID_CELL;
    let cell = vec3<i32>(floor(relative / GRID_CELL));
    if in_grid(cell) {
        let level = u32(local_reach(id));
        let slot = grid_slot(cell) + 5u + select(0u, 9u, level > 10u);
        let p = vec3<u32>(relative) & vec3<u32>(3u);
        let location = p.x | (p.y << 2u) | (p.z << 4u);
        atomicMax(&lamp_seen[slot], (level << 16u) | (id << 8u) | location);
    }
    // A redstone torch's radial falloff extends beyond its vanilla level.
    let range = select(i32(local_reach(id)), 9, weak);
    let offset = select(0u, BIN_LIMIT, weak);
    let slots = select(BIN_LIMIT, RED_SLOTS, weak);
    let first = max((pos + 24 - range) / 8, vec3<i32>(0));
    let last = min((pos + 24 + range) / 8, vec3<i32>(10));
    // Two type bits fit below the distance key. Read the exact material
    // from the grid for the two codes shared by several emitters.
    let slot_id = select(select(id, M_SEA_LANTERN, id == M_ICE_LAMP), M_LANTERN, id == M_GLAND || small_emitter(id));
    let key = u32(at.x | (at.y << 7u) | (at.z << 14u)) | (select(slot_id - M_LANTERN, 0u, weak) << 21u);
    for (var y = first.y; y <= last.y; y++) {
        for (var z = first.z; z <= last.z; z++) {
            for (var x = first.x; x <= last.x; x++) {
                let bin = vec3<i32>(x, y, z);
                let d = vec3<f32>(pos + 24 - bin * 8) - 3.5;
                let gap = max(abs(d) - 3.5, vec3<f32>(0.0));
                if dot(gap, gap) >= f32(range * range) { continue; }
                let base = bin_start(bin) + offset;
                // Keep a deterministic order even when a panel fills a bin.
                var item = key | ((511u - u32(dot(d, d))) << 23u);
                for (var i = 0u; i < slots && item != 0u; i++) {
                    item = min(item, atomicMax(&local_sources[base + i], item));
                }
            }
        }
    }
}
