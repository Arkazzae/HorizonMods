// Distance to the footprint of a water column. Along a straight curtain the
// direction is perpendicular to it, and at its ends the waves fan out.
struct Fall {
    foot: f32,
    drop: f32,
    outward: vec2<f32>,
    light: f32,
}

fn fall_at(p: vec3<f32>) -> Fall {
    let cell = vec2<i32>(floor(p.xz));
    let entry = lamp_seen[FALL_GRID + 2u * FALL_AREA + fall_cell(cell)];
    if entry == 0u { return Fall(); }
    let delta = vec2<i32>(i32(entry & 15u), i32((entry >> 4u) & 15u)) - FALL_RADIUS;
    let index = FALL_HISTORY + fall_cell(cell + delta);
    let bottom = fall_foot(lamp_seen[index]);
    let state = unpack2x16float(lamp_seen[index + FALL_AREA]);
    let d = fract(p.xz) - 0.5 - vec2<f32>(delta);
    return Fall(bottom, state.x, d - clamp(d, vec2<f32>(-0.5), vec2<f32>(0.5)), state.y);
}

// Unroll the upper surface, wall and pool into a common pair of coordinates.
// The stream runs toward decreasing y on the wall and outward over the pool.
struct Turn {
    share: f32,
    landing: bool,
    plunge: f32,
    rise: f32,
    fringe: f32,
    roundness: f32,
    radial: vec2<f32>,
    cut: bool,
    position: vec3<f32>,
    normal: vec3<f32>,
}

fn lip_height(tag: u32) -> f32 {
    return f32((tag >> 2u) & 65535u) * 0.125 - 4096.0;
}

fn foot_height(tag: u32) -> f32 {
    return 4095.875 - f32(tag >> 2u) * 0.125;
}

// Follow a parcel from the lip. The same interval of travel time
// spans more blocks as gravity stretches the sheet.
fn falling_phase(y: f32, drop: f32) -> f32 {
    let speed = sqrt(3.2 * 3.2 + 19.62 * drop);
    let elapsed = 2.0 * drop / (3.2 + speed);
    return y + drop - 7.0 * elapsed + frame.time * 7.0;
}

fn liquid_turn(p: vec3<f32>, n: vec3<f32>, distance: f32, lava: bool) -> Turn {
    if distance >= 36.0 || n.y < -0.35 { return Turn(); }
    let wall = abs(n.y) < 0.35;
    let here = vec2<i32>(floor(p.xz - select(vec2<f32>(0.0), n.xz * 0.10, wall)));
    var result = Turn();
    var joint = vec3<f32>(0.0);
    var total = 0.0;
    // A horizontal fragment can be in the block immediately across the edge.
    for (var k = 0u; k < select(6u, 1u, wall); k++) {
        let along_z = select(k >= 3u, abs(n.z) > 0.5, wall);
        let axis = select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), along_z);
        let step = select(i32(k % 3u) - 1, 0, wall);
        let cell = here + vec2<i32>(axis) * step;
        let index = select(TURN_GRID, TURN_Z, along_z) + fall_cell(cell);
        // A liquid face is double-sided. Once the outside is trimmed,
        // its reverse can show through from the next cell along the ray.
        if wall {
            let inside = here + vec2<i32>(round(n.xz));
            let reverse = select(TURN_GRID, TURN_Z, along_z) + fall_cell(inside);
            let near = lamp_seen[reverse];
            if (near & TURN_SINGLE) != 0u && ((near & 2u) != 0u) == lava {
                let far = lamp_seen[reverse + FALL_AREA];
                let high = lip_height(near);
                let low = foot_height(far);
                if p.y > low && p.y < high {
                    result.cut = true;
                    return result;
                }
            }
        }
        let lip = lamp_seen[index];
        if lip == 0u || ((lip & 2u) != 0u) != lava { continue; }
        let base = lamp_seen[index + FALL_AREA];
        if (base & 2u) != (lip & 2u) { continue; }
        let top = lip_height(lip);
        let foot = foot_height(base);
        let height = top - foot;
        if height < 0.45 { continue; }
        let landing = abs(p.y - foot) < abs(p.y - top);
        let tag = select(lip, base, landing);
        let face = axis * select(-1.0, 1.0, (tag & 1u) != 0u);
        let center = vec2<f32>(cell) + 0.5;
        let offset = dot(p.xz - center, face) - 0.5;
        if wall && abs(offset) > 0.05 { continue; }
        if wall {
            result.plunge = max(top - p.y, 0.0);
            if (lip & TURN_SINGLE) != 0u {
                // Intersect the view ray with a tapering circular jet. The
                // radius opens back into the square mesh at both contacts.
                let at = p.xz - center;
                let ray = normalize(frame.camera_position.xz - p.xz + vec2<f32>(0.00001));
                let side = vec2<f32>(-ray.y, ray.x);
                let free = smoothstep(0.0, 1.3, min(top - p.y, p.y - foot));
                let amount = free * (1.0 - smoothstep(22.0, 35.0, distance));
                let phase = select(falling_phase(p.y, result.plunge), p.y + frame.time * 0.48, lava);
                let width = select(0.34, 0.40, lava) + 0.042 * sin(phase * 2.4 + sin(phase * 1.3));
                let radius = mix(0.71, width, amount);
                let lateral = dot(at, side);
                result.cut = abs(lateral) > radius;
                result.roundness = amount;
                result.radial = (side * lateral + ray * sqrt(max(0.0, radius * radius - lateral * lateral))) / radius;
            }
        }
        if !wall && select(offset, -offset, landing) > 0.08 { continue; }
        let rise = p.y - select(top, foot, landing);
        let r = length(vec2<f32>(offset, rise * select(0.75, 1.0, wall)));
        // Include the slope behind the top corner. Its upstream end is
        // another full block away from the vertical face.
        // The apron in front of the wall ends one block from its edge.
        // Taper before that boundary and where the stream ends sideways.
        let along = dot(p.xz, axis.yx);
        let surge = sin(along * 2.45 + frame.time * 2.2 + sin(along * 4.1 - frame.time));
        var reach = select(select(1.86, 0.87 + 0.11 * surge, landing), 1.12, wall);
        if !lava && wall { reach = select(1.55, 1.35 + 0.42 * surge, landing); }
        let radius = max(0.25, reach * smoothstep(0.0, 1.4, height));
        var blend = 1.0 - smoothstep(0.12, radius, r);
        let margin = fract(along);
        if (blend > 0.0 || (wall && !lava)) && abs(margin - 0.5) > 0.20 {
            let neighbor = cell + vec2<i32>(axis.yx) * select(-1, 1, margin > 0.5);
            let other = select(TURN_GRID, TURN_Z, along_z) + fall_cell(neighbor);
            let next = lamp_seen[select(other, other + FALL_AREA, landing)];
            if (next & 3u) != (tag & 3u) || abs(lip_height(next) - lip_height(tag)) > 1.25 {
                let fade = smoothstep(0.0, 0.30, min(margin, 1.0 - margin));
                blend *= fade;
                if wall && !lava && next == 0u { result.fringe = 1.0 - fade; }
            }
        }
        if blend <= 0.0 { continue; }
        // At an outside corner both directions meet. The nearer edge wins
        // continuously as the stream approaches its vertical wall.
        let weight = blend * blend / (0.008 + offset * offset);
        total += weight;
        let share = weight / total;
        let angle = 0.785398 * select(blend, 2.0 - blend, wall);
        let curved = vec3<f32>(face.x * sin(angle), cos(angle), face.y * sin(angle));
        result.normal = mix(result.normal, curved, share);
        let on_edge = p.xz - face * offset;
        let spread = select(0.0, offset * offset * 0.26 * surge, landing);
        let flow = vec3<f32>(on_edge.x + axis.y * spread, p.y - offset, on_edge.y + axis.x * spread);
        result.position = mix(result.position, flow, share);
        if blend > result.share {
            joint = vec3<f32>(on_edge.x, select(top, foot, landing), on_edge.y);
            result.share = blend;
            result.landing = landing;
            result.rise = rise;
            if !wall { result.plunge = max(0.0, top - flow.y); }
        }
    }
    if result.share > 0.0 {
        result.normal = normalize(result.normal);
        // The last measured point at the frame border can be a clipped
        // strand rather than a bend. Do not paint a lip across the screen.
        let clip = frame.projection * frame.view * vec4<f32>(joint - frame.camera_position, 1.0);
        let border = max(abs(clip.x), abs(clip.y)) / max(clip.w, 1e-4);
        result.share *= (1.0 - smoothstep(0.89, 0.985, border)) * (1.0 - smoothstep(22.0, 36.0, distance));
    }
    return result;
}
