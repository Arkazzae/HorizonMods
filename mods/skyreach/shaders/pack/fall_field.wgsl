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
    height: f32,
    rise: f32,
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
        var cell = here + vec2<i32>(axis) * step;
        let grid = select(TURN_GRID, TURN_Z, along_z);
        let index = grid + fall_cell(cell);
        var lip = lamp_seen[index];
        if !wall && lip == 0u { continue; }
        var base = lamp_seen[index + FALL_AREA];
        var upstream = false;
        if wall {
            // The reverse side of a trimmed face can otherwise show through.
            let inside = here + vec2<i32>(round(n.xz));
            var reverse = grid + fall_cell(inside);
            var near = lamp_seen[reverse];
            // At a convex corner the back of the perpendicular face
            // can be hidden from the screen scan until we trim the front.
            if (near & TURN_CAP) == 0u {
                let other = select(TURN_Z, TURN_GRID, along_z) + fall_cell(inside);
                let corner = lamp_seen[other];
                let both = TURN_JOIN_X | TURN_JOIN_Z;
                if (corner & both) == both {
                    reverse = other;
                    near = corner;
                }
            }
            if near != 0u && ((near & 2u) != 0u) == lava {
                let far = lamp_seen[reverse + FALL_AREA];
                let high = lip_height(near);
                let low = foot_height(far);
                if (near & TURN_CAP) != 0u && p.y > low && p.y < high {
                    result.cut = true;
                    return result;
                }
                // A thin vertical riser can split the slope one block
                // upstream. Sample the same bend as on the adjacent slope.
                let short = lip == 0u || lip_height(lip) - foot_height(base) < 0.75;
                let aligned = (near & 1u) == select(0u, 1u, dot(n.xz, axis) > 0.0);
                if short && aligned && high - low > 1.4 && abs(p.y - high) < 1.25 {
                    cell = inside;
                    lip = near;
                    base = far;
                    upstream = true;
                }
            }
        }
        if lip == 0u || ((lip & 2u) != 0u) != lava || (base & 2u) != (lip & 2u) { continue; }
        let vertical = wall && !upstream;
        let top = lip_height(lip);
        let foot = foot_height(base);
        let height = top - foot;
        if height < 0.45 { continue; }
        let landing = abs(p.y - foot) < abs(p.y - top);
        let tag = select(lip, base, landing);
        let face = axis * select(-1.0, 1.0, (tag & 1u) != 0u);
        let center = vec2<f32>(cell) + 0.5;
        let offset = dot(p.xz - center, face) - 0.5;
        if vertical && abs(offset) > 0.05 { continue; }
        if vertical {
            result.plunge = max(top - p.y, 0.0);
            result.height = height;
            if (lip & TURN_CAP) != 0u {
                let at = p.xz - center;
                let ray = normalize(frame.camera_position.xz - p.xz + vec2<f32>(0.00001));
                // Looking down a stream, the far side of the block can be
                // below the pool by the time the ray crosses the column.
                // Open the outline earlier to keep the ground covered.
                let sight = frame.camera_position - p;
                let slope = min(8.0, max(0.0, sight.y) / max(0.01, length(sight.xz)));
                let bottom = smoothstep(0.32 * slope, 1.3 + 0.95 * slope, p.y - foot);
                let free = min(bottom, smoothstep(0.0, 1.3, top - p.y));
                let amount = free * (1.0 - smoothstep(22.0, 35.0, distance));
                let phase = select(falling_phase(p.y, result.plunge), p.y + frame.time * 0.48, lava);
                let ripple = sin(phase * 2.4 + sin(phase * 1.3 + center.x + center.y));
                let join = vec2<f32>(select(0.0, 1.0, (lip & TURN_JOIN_X) != 0u),
                                     select(0.0, 1.0, (lip & TURN_JOIN_Z) != 0u))
                    * vec2<f32>(select(1.0, -1.0, (lip & TURN_WEST) != 0u),
                                select(1.0, -1.0, (lip & TURN_NORTH) != 0u));
                if all(join != vec2<f32>(0.0)) {
                    // A quarter circle tangent to both walls. Trace inward
                    // from either face in the same local corner coordinates.
                    let radius = amount * (0.65 + ripple * select(0.21, 0.11, lava));
                    let q = -at * join + (radius - 0.5);
                    if radius > 0.001 && all(q > vec2<f32>(0.0)) {
                        let toward = -ray * join;
                        let b = dot(q, toward);
                        let d = b * b + radius * radius - dot(q, q);
                        result.cut = b <= 0.0 || d < 0.0;
                        let hit = q - toward * (b - sqrt(max(d, 0.0)));
                        result.radial = -join * hit / radius;
                        result.roundness = amount;
                    }
                } else {
                    // A thin sheet ends in a half cylinder. Trim only its
                    // exposed half so it stays joined to the next column.
                    let side = vec2<f32>(-ray.y, ray.x);
                    let lateral = dot(at, side);
                    let outer = -lateral * dot(join, side);
                    let end = any(join != vec2<f32>(0.0));
                    let width = select(0.34, 0.40, lava) + ripple * select(0.085, 0.042, lava);
                    // Projection alone can put a shared corner on the
                    // outside when looking along the sheet. Keep the
                    // connected half full-width at every viewing angle.
                    let free_end = select(1.0, smoothstep(0.0, 0.32, -dot(at, join)), end);
                    let radius = mix(0.71, width, amount * free_end);
                    result.cut = abs(lateral) > radius && (!end || outer > 0.0);
                    result.roundness = amount * free_end;
                    result.radial = (side * lateral + ray * sqrt(max(0.0, radius * radius - lateral * lateral))) / radius;
                }
            }
        }
        if !vertical && select(offset, -offset, landing) > 0.08 { continue; }
        let rise = p.y - select(top, foot, landing);
        let r = length(vec2<f32>(offset, rise * select(0.75, 1.0, vertical)));
        // Include the slope behind the top corner. Its upstream end is
        // another full block away from the vertical face.
        // The apron in front of the wall ends one block from its edge.
        // Taper before that boundary and where the stream ends sideways.
        let along = dot(p.xz, axis.yx);
        let surge = sin(along * 2.45 + frame.time * 2.2 + sin(along * 4.1 - frame.time));
        var reach = select(select(1.86, 0.87 + 0.11 * surge, landing), 1.12, vertical);
        if !lava && vertical { reach = select(2.28 + 0.24 * surge, 1.35 + 0.42 * surge, landing); }
        let radius = max(0.25, reach * smoothstep(0.0, 1.4, height));
        let arc = 1.0 - smoothstep(0.12, radius, r);
        var blend = arc;
        if lava && !landing && !vertical {
            // Keep the flowing skin over the whole tread before cooling.
            blend = 1.0 - smoothstep(1.18, 1.98, r);
            blend *= smoothstep(0.45, 1.4, height);
        }
        // A short riser can be in reach of both ends. Fade the two
        // bends into the same sheet before switching to the other end.
        blend *= smoothstep(0.0, min(0.85, height * 0.40), abs(p.y - (top + foot) * 0.5));
        let margin = fract(along);
        if blend > 0.0 && abs(margin - 0.5) > 0.20 {
            let neighbor = cell + vec2<i32>(axis.yx) * select(-1, 1, margin > 0.5);
            let other = grid + fall_cell(neighbor);
            let next = lamp_seen[select(other, other + FALL_AREA, landing)];
            if (next & 3u) != (tag & 3u) || abs(lip_height(next) - lip_height(tag)) > 1.25 {
                let fade = smoothstep(0.0, 0.30, min(margin, 1.0 - margin));
                // Keep the foam wrapped around both sides of a free end.
                let cap = (lip & TURN_CAP) != 0u && !lava && landing;
                if !cap { blend *= fade; }
            }
        }
        if blend <= 0.0 { continue; }
        // At an outside corner both directions meet. The nearer edge wins
        // continuously as the stream approaches its vertical wall.
        let weight = blend * blend / (0.008 + offset * offset);
        total += weight;
        let share = weight / total;
        let angle = 0.785398 * select(arc, 2.0 - arc, vertical);
        let curved = vec3<f32>(face.x * sin(angle), cos(angle), face.y * sin(angle));
        result.normal = mix(result.normal, curved, share);
        let on_edge = p.xz - face * offset;
        let spread = select(0.0, offset * offset * 0.26 * surge, landing);
        let flow = vec3<f32>(on_edge.x + axis.y * spread, p.y - offset, on_edge.y + axis.x * spread);
        result.position = mix(result.position, flow, share);
        if blend > result.share {
            joint = vec3<f32>(on_edge.x, select(top, foot, landing), on_edge.y);
            result.share = blend;
            result.height = height;
            result.landing = landing;
            result.rise = rise;
            if !vertical { result.plunge = max(0.0, top - flow.y); }
        }
    }
    if result.share > 0.0 {
        result.normal = normalize(result.normal);
        // Only vertical clipping truncates the measured drop. Moving a
        // bend toward a side of the screen must not split the tread.
        let clip = frame.projection * frame.view * vec4<f32>(joint - frame.camera_position, 1.0);
        let border = abs(clip.y) / max(clip.w, 1e-4);
        result.share *= (1.0 - smoothstep(0.89, 0.985, border)) * (1.0 - smoothstep(22.0, 36.0, distance));
    }
    return result;
}
