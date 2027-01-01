struct Runoff {
    velocity: vec2<f32>,
    slope: vec2<f32>,
    foam: f32,
    lift: f32,
    bank: f32,
    block_flow: bool,
    film: f32,
    edge: f32,
    front: f32,
    chute: vec2<f32>,
    plane: f32,
    jump: f32,
    cap: vec4<f32>,
}

// Constants, because each part of a vector written inside a function counts
// towards the 24,000 expressions that a stage may hold.
const WET_LIFT: vec3<f32> = vec3<f32>(0.0, 0.002, 0.0);
const SPOUT_MIDDLE: vec3<f32> = vec3<f32>(0.5, 0.42, 0.5);
const WASH_DRIFT: vec2<f32> = vec2<f32>(0.041, -0.027);
const SWELL_WAY: vec2<f32> = vec2<f32>(1.38, 0.81);
const RIM_FOLD: vec2<f32> = vec2<f32>(0.12, 0.07);
const NEXT_PARCEL: vec2<f32> = vec2<f32>(3.7, 11.2);

// Quadratic B-spline weights for the three block centres around this point.
// At the next block the departing centre has zero weight and derivative.
fn bed_weights(u: f32) -> vec3<f32> {
    return vec3<f32>(0.5 * (1.0 - u) * (1.0 - u), 0.5 + u * (1.0 - u), 0.5 * u * u);
}

// The free boundary is an isocontour of fluid depth. A solid neighbour
// continues the level up to the rock. Only empty ground can dry out.
fn wet_depth(cell: vec3<f32>, uv: vec2<f32>) -> f32 {
    let wx = bed_weights(uv.x);
    let wz = bed_weights(uv.y);
    var level = 0.0;
    var weight = 0.0;
    for (var z = 0; z < 3; z++) {
        for (var x = 0; x < 3; x++) {
            let neighbor = surface_data(cell + vec3<f32>(f32(x - 1), 0.0, f32(z - 1)));
            let wet = (neighbor >> 30u) == 1u;
            // Do not drain through a stone bank. A missing diagonal
            // between two wet neighbours, however, really can be dry.
            if !wet && (neighbor & 0x80000u) != 0u { continue; }
            let w = wx[x] * wz[z];
            weight += w;
            if wet {
                let h = neighbor & 15u;
                let film = f32(h & 7u) - f32((neighbor >> 12u) & 15u) * 0.125;
                level += w * select(f32(h), max(0.0, film), h > 8u);
            }
        }
    }
    return level / max(0.001, weight);
}

fn bank_contact(uv: vec2<f32>, mask: u32) -> f32 {
    // The mask stores positive and negative faces in alternating bits.
    let walls = (vec4<u32>(mask) & vec4<u32>(1u, 4u, 2u, 8u)) != vec4<u32>(0u);
    let gap = select(vec4<f32>(1.0), vec4<f32>(1.0 - uv, uv), walls);
    let nearest = min(gap.xy, gap.zw);
    return fade_out(0.0, 0.42, min(nearest.x, nearest.y));
}

fn free_lip(bed: u32) -> bool {
    return (bed >> 30u) == 1u && (bed & 15u) <= 8u && (bed & 0xf0000u) == 0u && countOneBits(bed & 0xf000u) >= 2u;
}

fn water_runoff(p: vec3<f32>, n: vec3<f32>, distance: f32) -> Runoff {
    var flow = Runoff();
    flow.edge = 1.0;
    if distance >= 30.0 { return flow; }
    let wall = abs(n.y) < 0.35;
    if wall && !experimental_water { return flow; }
    let shift = select(WET_LIFT, n * 0.018, wall);
    let first = floor(p - shift);
    var cell = first;
    var bed = surface_data(cell);
    let empty = bed == 0u;
    if wall && (bed >> 30u) != 1u {
        cell = floor(p + shift);
        bed = surface_data(cell);
    }
    let local = fade_out(18.0, 23.0, distance) * select(0.0, 1.0, experimental_water && water_quality > 1u);
    let origin = current_origin(frame.camera_position);
    let bank = frame.frame_index & 1u;
    if local > 0.0 && empty && bed == 0u && (surface_data(first - UP) & 0xc0080000u) == 0x80000u {
        // Mesh vertices can arrive before their grid update. Extend
        // the same moving contour across them using the forecast.
        let clock = wet_clock(vec3<i32>(first - origin), bank);
        if wall || clock <= 1u {
            flow.edge = 1.0 - local;
            return flow;
        }
        bed = 0x40000008u;
    }
    if (bed >> 30u) != 1u {
        if !wall { return flow; }
        // The side of a step extends below the exposed top. Pick up
        // the same sloping sheet on the submerged part of that block.
        cell = floor(p - shift) + UP;
        bed = surface_data(cell);
        if (bed >> 30u) != 1u {
            cell = floor(p + shift) + UP;
            bed = surface_data(cell);
        }
        if (bed >> 30u) != 1u || (((bed >> 16u) & 15u) != 1u && !free_lip(bed)) { return flow; }
    }
    let uv = p.xz - cell.xz;
    let rise = p.y - cell.y;
    let amount = bed & 15u;
    let near = fade_out(22.0, 30.0, distance);
    if !wall {
        flow.bank = bank_contact(uv, bed >> 4u) * near;
    }
    if !experimental_water {
        // A shallow step can have the still sprite where opposing
        // currents cancel. Never mistake a wave trough for such a step.
        flow.block_flow = amount != 8u;
        return flow;
    }
    if !wall { flow.slope = fluid_slope(p, 1u, distance); }
    // A trough in a full lake cell is still deep water.
    if amount != 8u { flow.film = fade_out(0.25, 0.86, rise) * near; }
    if free_lip(bed) {
        // A free spout ends in a dome. Project the same half-cylinder
        // through the top and the walls so a grazing ray sees one rim.
        let open = water_faces(bed >> 12u);
        let point = p - cell - SPOUT_MIDDLE;
        let eye = normalize(frame.camera_position - p);
        let along = dot(eye.xz, point.xz) / max(0.00001, dot(eye.xz, eye.xz));
        let closest = point - vec3<f32>(0.0, min(0.0, point.y - along * eye.y), 0.0);
        let miss = closest - dot(closest, eye) * eye;
        var free = smoothstep(-0.50, -0.04, dot(point.xz, open));
        var width = 0.486 + 0.095 * smoothstep(0.35, 0.89, abs(dot(eye.xz, open)));
        if all(open != vec2<f32>(0.0)) {
            // Keep the joined sides tangent at their shared corners.
            let exposed = point.xz * open;
            free = smoothstep(-0.17, 0.18, min(exposed.x, exposed.y)) * smoothstep(-0.40, 0.17, point.y);
            width = 0.51;
        }
        let fade = free * near * smoothstep(-1.0, -0.28, rise);
        let radius = mix(0.95, width + 0.012 * sin(4.0 * frame.time + cell.x + cell.z), fade);
        let h = radius * radius - dot(miss, miss);
        flow.edge = smoothstep(-0.018, 0.014, h);
        flow.cap = vec4<f32>((miss + eye * sqrt(max(h, 0.0))) / radius, fade);
        flow.film = 0.0;
    }
    if ((bed >> 16u) & 15u) == 1u {
        let step = rapid_at(cell, bed);
        let dir = step.direction;
        let along = 0.5 + dot(uv - 0.5, dir);
        let toe = (along - rise) * 0.5 + select(0.5, -0.5, step.upper);
        let join = select(toe, -1.0, step.through);
        if !step.sideways {
            flow.chute = dir * (near * fade_out(-0.26, 0.45, join));
            flow.jump = near * fade_out(0.04, 0.54, abs(join));
        }
        flow.plane = cell.y + 0.62 + dot(cell.xz + 0.5, dir);
    }
    if amount > 8u {
        let depth = wet_depth(cell, uv);
        let wash = noise_at(p.xz * 0.14 + WASH_DRIFT * frame.time).rg - 0.5;
        let swell = sin(dot(p.xz, SWELL_WAY) + 1.65 * frame.time + wash.x);
        let rim = depth + 0.29 * wash.x + 0.115 * wash.y + 0.085 * swell - 1.04;
        flow.edge = mix(1.0, smoothstep(0.0, 0.24, rim), near);
        flow.front = fade_out(0.02, 0.64, rim) * near;
        if wall && bank_contact(uv, bed >> 8u) > 0.99 { flow.edge = 1.0 - near; }
    }
    if local > 0.0 {
        let clock = wet_clock(vec3<i32>(cell - origin), bank);
        if clock > 1u {
            // The first drop rounds off inside its source cell. Let
            // the next diagonal fill before accelerating across it.
            let age = f32(clock & 65535u) / 4096.0;
            let radius = max(0.21 + 0.81 * age, 2.86 * age - 0.87);
            let d = uv - 0.5 - vec2<f32>(source_delta(clock));
            let fold = noise_at(p.xz * 0.23 + frame.time * 0.055).rg - 0.5;
            let rim = radius - length(d) + dot(fold, RIM_FOLD);
            let running = local * fade_out(2.07, 2.48, age);
            flow.edge = min(flow.edge, mix(1.0, smoothstep(0.0, 0.14, rim), running));
            flow.front = max(flow.front, running * fade_out(0.0, 0.46, rim));
        }
    }
    if wall { return flow; }
    flow.velocity = 5.2 * flow.slope;
    if local <= 0.0 { return flow; }
    let at = (p.xz - origin.xz) * 2.0 - 0.5;
    let q = vec3<i32>(i32(floor(at.x)), i32(cell.y - origin.y), i32(floor(at.y)));
    let a = current_at(q, bank);
    let b = current_at(q + vec3<i32>(1, 0, 0), bank);
    let c = current_at(q + vec3<i32>(0, 0, 1), bank);
    let d = current_at(q + vec3<i32>(1, 0, 1), bank);
    let f = fract(at);
    let state = mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
    let grad = 2.0 * vec2<f32>(mix(b.z - a.z, d.z - c.z, f.y), mix(c.z - a.z, d.z - b.z, f.x));
    flow.velocity = mix(flow.velocity, state.xy, local);
    flow.slope -= local * 0.44 * grad;
    flow.lift = local * state.z;
    flow.foam = local * state.w;
    return flow;
}

// A broken raft of bubbles. Film gathers in the narrow gaps between
// neighbouring air pockets. Fade to their mean as they become subpixel.
fn bubble_film(q: vec2<f32>) -> f32 {
    let grid = floor(q);
    let uv = fract(q);
    var first = 4.0;
    var second = 4.0;
    for (var k = 0; k < 9; k++) {
        let o = vec2<f32>(f32(k % 3), f32(k / 3)) - 1.0;
        let seed = hash33(vec3<f32>(grid + o, 0.31));
        let d = uv - o - 0.13 - 0.74 * seed.xy;
        let r = dot(d, d) * (0.78 + 0.44 * seed.z);
        second = min(second, max(first, r));
        first = min(first, r);
    }
    return fade_out(0.016, 0.16, second - first);
}

// A parcel carries a rolling fold, smaller knots of bubbles and a broken
// filament. The warp travels with the parcel, even around a bend.
fn water_parcel(q: vec2<f32>, detail: f32, foam: f32) -> vec4<f32> {
    let wide = noise_at(q * 0.117).rg - 0.5;
    let at = q + vec2<f32>(wide.y, -wide.x) * 0.43;
    let folds = noise_at(at * 0.37).rgb;
    let beads = noise_at(at * 1.22).gb;
    var flecks = mix(0.5, beads.x * 0.55 + beads.y * 0.45, detail);
    if foam > 0.0 {
        let film = bubble_film(q * 7.3 + wide * 1.67 + 0.38 * folds.br);
        flecks += (film - 0.22) * foam * 0.64;
    }
    let lather = 0.55 * wide.x + 0.30 * folds.g + 0.36 * folds.b + 0.34 * flecks;
    return vec4<f32>(wide * 0.6 + (folds.rg - 0.5) * 0.55, lather, flecks);
}

// Alternate two backtraces. The resetting sample has zero weight and
// zero rate of change. This bounds stretching without reversing the flow.
fn drift_water(at: vec2<f32>, velocity: vec2<f32>, pixel: f32, bubbles: f32) -> vec4<f32> {
    let phase = fract(frame.time * 0.8);
    let age = vec2<f32>(phase, fract(phase + 0.5)) - 0.5;
    let detail = fade_out(0.014, 0.085, pixel);
    let foam = smoothstep(0.08, 0.58, bubbles) * fade_out(0.008, 0.035, pixel);
    let a = water_parcel(at - velocity * (age.x * 1.25), detail, foam);
    let b = water_parcel(at - velocity * (age.y * 1.25) + NEXT_PARCEL, detail, foam);
    return mix(a, b, smoothstep(0.0, 0.5, abs(age.x)));
}
