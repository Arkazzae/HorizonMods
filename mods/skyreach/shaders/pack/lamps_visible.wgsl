override shadows: bool = true;

// Bits 0..7 represent the occupied octants (x + 2y + 4z).
fn occupancy(block: GridBlock) -> u32 {
    // Values above 255 carry silhouettes, including waterlogged rails.
    if (block.material & 0x80u) != 0u { return 0x10000u | block.material; }
    let shape = block.material >> 8u;
    if shape != 0u { return shape; }
    if !block.filled || block.fluid != BLOCK_FLUID_NONE { return 0u; }
    // Neighbouring emitters form a single luminous panel. Otherwise
    // sampling through a clear window can draw their cell boundaries.
    let id = block.material;
    let clear = stained(id) || id == M_CLEAR_GLASS || id == M_ICE || id == M_ECHO_ICE || id == M_ICE_LAMP || id == M_LEAVES || id == M_PLANT ||
        id == M_ICICLE || id == M_ICE_CRYSTAL || id == M_PRISM || id == M_DROP || id == M_PLANT_TOP || id == M_VINE_STILL ||
        id == M_GRASS || id == M_GRASS_TOP || id == M_LANTERN || id == M_SOUL_LANTERN ||
        id == M_SEA_LANTERN || id == M_TORCH || id == M_RED_TORCH || id == M_LAMP || id == M_GLAND || id == M_BROOD_BIT ||
        id == M_SLIGHT || small_emitter(id) || id == M_GLOW_HANGING || id == M_SHAFT || id == M_SHAFT_FLASH;
    return select(255u, 0u, clear);
}

// Block state projections along x, y and z. See shape.rs.
fn fence_area(mask: u32) -> vec3<f32> {
    return vec3<f32>((vec3<u32>(mask) >> vec3<u32>(0u, 8u, 12u)) & vec3<u32>(15u)) / 15.0;
}

// A door or trapdoor occupies only one edge of its cell. Measure how
// close the beam gets to that edge between entry and exit, including
// grazing rays whose centres stay in the clear part of the block.
fn panel_depth(mask: u32) -> f32 {
    return f32((mask >> 10u) & 15u) / 16.0;
}

fn panel_side(mask: u32) -> i32 {
    return select(-1, 1, (mask & 16u) != 0u);
}

fn panel_coverage(mask: u32) -> f32 {
    return f32(mask & 15u) / 15.0;
}

// A beam carries eight samples, a quarter block to either side of its
// centre on each axis. At a face both samples along that axis see the
// same half of the cell. Duplicate its bits across the opposite half.
fn project_half(mask: u32, at: f32, low: u32, shift: u32) -> u32 {
    let lower = mask & low;
    let upper = (mask >> shift) & low;
    return select(lower, upper, at > 0.25) | (select(upper, lower, at < -0.25) << shift);
}

fn project_shape(mask: u32, at: vec3<f32>) -> u32 {
    let x = project_half(mask, at.x, 0x55u, 1u);
    let xy = project_half(x, at.y, 0x33u, 2u);
    return project_half(xy, at.z, 0x0fu, 4u);
}

// Walk once per lamp. Keep the same samples through successive shapes:
// matching half openings stay open, opposing halves close the beam.
fn transmission(start: vec3<i32>, way: vec3<f32>, first: GridBlock) -> vec4<f32> {
    let stride = vec3<i32>(sign(way));
    let step = 1.0 / max(abs(way), vec3<f32>(0.001));
    var next = step * 0.5;
    var at = start;
    var blocked = 0u;
    var through = 1.0;
    var entry = 0.0;
    var block = first;
    var tint = vec3<f32>(1.0);
    let extent = max(abs(way.x), max(abs(way.y), abs(way.z)));
    // A 15-block ray from a cell centre can cross 27 faces before its final cell.
    for (var i = 0; i < 28; i++) {
        let exit = min(1.0, min(next.x, min(next.y, next.z)));
        let mask = occupancy(block);
        // A ray can cross two neighbouring bars or panes in one block
        // of travel. Their combined attenuation should equal one full cell.
        let fraction = saturate((exit - entry) * extent);
        if stained(block.material) {
            tint *= pow(glass_tint(block.material), vec3<f32>(fraction));
        }
        if mask == 255u { return vec4<f32>(0.0); }
        if mask > 255u {
            if (mask & 32u) != 0u {
                let axis = (mask >> 8u) & 3u;
                let side = f32(panel_side(mask));
                // A diagonal can leave one panel partway through its
                // thickness and enter the next at the same depth. Divide
                // out the loss up to that join so it only counts once.
                let distance = side * (f32(start[axis] - at[axis]) + way[axis] * vec2<f32>(entry, exit));
                let depth = smoothstep(vec2<f32>(0.5 - 2.0 * panel_depth(mask)), vec2<f32>(0.5), distance);
                let remaining = 1.0 - panel_coverage(mask) * depth;
                through *= min(remaining.x, remaining.y) / max(max(remaining.x, remaining.y), 1e-5);
            } else {
                // Interpolate the three silhouettes as a lamp moves off axis.
                let coverage = dot(fence_area(mask), abs(way)) / dot(abs(way), vec3<f32>(1.0));
                through *= pow(saturate(1.0 - coverage), fraction);
            }
        } else if mask != 0u {
            let origin = vec3<f32>(start - at);
            blocked |= project_shape(mask, origin + way * entry);
            blocked |= project_shape(mask, origin + way * exit);
            if blocked == 255u { return vec4<f32>(0.0); }
        }
        if exit >= 1.0 {
            return vec4<f32>(tint, through * (1.0 - f32(countOneBits(blocked)) / 8.0));
        }
        let crossed = next <= vec3<f32>(exit);
        at += select(vec3<i32>(0), stride, crossed);
        block = block_at(at);
        entry = exit;
        next += select(vec3<f32>(0.0), step, crossed);
    }
    return vec4<f32>(0.0);
}

// A single ray to a moving flame switches an entire cell on or off
// as it grazes a corner. Interpolate visibility from fixed cell centres.
// Ignore solid endpoints so walking beside a wall doesn't dim the flame.
fn moving_beam(start: vec3<i32>, way: vec3<f32>, first: GridBlock) -> vec3<f32> {
    let base = vec3<i32>(floor(way));
    let part = fract(way);
    var sum = vec3<f32>(0.0);
    var weights = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let corner = vec3<i32>((vec3<u32>(i) >> vec3<u32>(0u, 1u, 2u)) & vec3<u32>(1u));
        let blend = select(1.0 - part, part, corner != vec3<i32>(0));
        let w = blend.x * blend.y * blend.z;
        if w <= 0.0 { continue; }
        let delta = base + corner;
        if occupancy(block_at(start + delta)) == 255u { continue; }
        weights += w;
        if all(delta == vec3<i32>(0)) {
            sum += vec3<f32>(w);
        } else {
            let beam = transmission(start, vec3<f32>(delta), first);
            sum += mix(vec3<f32>(1.0), beam.rgb, colored_lamps) * (w * beam.a);
        }
    }
    return sum / max(weights, 0.001);
}

// Keep both the filtered power and what Horizon supplied before shadows.
// Neither value enters the history of stationary emitters.
fn moving_light(start: vec3<i32>, first: GridBlock, solid: bool) -> vec4<f32> {
    let center = block_corner(start) + 0.5;
    var light = vec4<f32>(0.0);
    for (var i = 0u; i < frame.dynamic_light_count; i++) {
        let source = frame.dynamic_lights[i];
        let way = source.xyz - center;
        let level = source.w - length(way);
        if level <= 0.0 { continue; }
        // As with block light, overlapping sources take the brightest
        // level. Dropping a stack of torches cannot blow out the room.
        let power = lamp_falloff(level / 15.0, 0.0);
        // Even a solid cell receives the engine's unfiltered level.
        // Keep its denominator as the blocked fraction approaches one.
        light.a = max(light.a, power);
        if solid { continue; }
        // Visibility can only reduce each channel. Skip all eight rays
        // if even an unobstructed source cannot change this cell.
        if all(light.rgb >= vec3<f32>(power)) { continue; }
        let beam = moving_beam(start, way, first);
        light = vec4<f32>(max(light.rgb, beam * power), light.a);
    }
    return light;
}

// Project a partial block onto the footprint of one sky slice.
// A closed panel covers its whole face even when the sun is oblique.
fn sky_open(mask: u32, slope: vec3<f32>) -> f32 {
    if mask == 0u { return 1.0; }
    if mask == 255u { return 0.0; }
    if mask > 255u {
        if (mask & 32u) != 0u {
            let axis = (mask >> 8u) & 3u;
            let edge = dot(slope, vec3<f32>(1.0)) - slope[axis];
            return saturate(1.0 - slope[axis] * panel_coverage(mask) - edge * panel_depth(mask));
        }
        return saturate(1.0 - dot(fence_area(mask), slope));
    }
    let paired = vec3<u32>(mask) | (vec3<u32>(mask) >> vec3<u32>(1u, 2u, 4u));
    let faces = countOneBits(paired & vec3<u32>(0x55u, 0x33u, 0x0fu));
    return saturate(1.0 - 0.25 * dot(vec3<f32>(faces), slope));
}

// The window frame clips a moving beam. Rails within the opening
// reduce its energy but leave the colour of the gaps intact.
struct SkySample {
    beam: vec4<f32>, // transmission premultiplied by the visible area
    window: f32,     // area before the rails or cutouts
    glass: f32,      // area that stained glass fills
}

struct SkyRay {
    beam: vec4<f32>,
    window: f32,
    below: vec3<f32>, // dye of the sheets of glass that the shadow map misses
}

// The shadow map holds the colour of the sheet nearest to the light. A ray
// adds up the others on its way there, starting from the surface.
struct Stack {
    all: vec3<f32>,
    below: vec3<f32>,
    // Both as they were before this sheet, and the share of the ray it covers.
    lower: vec3<f32>,
    lowest: vec3<f32>,
    share: f32,
    id: u32, // material of the sheet, 0 in clear air
}

fn sky_texel(at: vec3<i32>, slope: vec3<f32>) -> SkySample {
    let block = block_at(at);
    if stained(block.material) {
        return SkySample(vec4<f32>(glass_tint(block.material), 1.0), 1.0, 1.0);
    }
    let mask = occupancy(block);
    return SkySample(vec4<f32>(sky_open(mask, slope)), f32(mask != 255u), 0.0);
}

fn mix_sky_samples(a: SkySample, b: SkySample, t: f32) -> SkySample {
    return SkySample(mix(a.beam, b.beam, t), mix(a.window, b.window, t), mix(a.glass, b.glass, t));
}

// A ray along a window crosses several of its panes. Glass that is open
// on two opposite sides belongs to such a sheet and not to a stack.
fn single_sheet(at: vec3<i32>) -> bool {
    for (var axis = 0u; axis < 3u; axis++) {
        var step = vec3<i32>(0);
        step[axis] = 1;
        if !block_at(at + step).filled && !block_at(at - step).filled { return true; }
    }
    return false;
}

fn cross_glass(stack: Stack, layer: SkySample, at: vec3<i32>) -> Stack {
    var next = stack;
    next.id = 0u;
    if layer.glass <= 0.0 { return next; }
    // The middle of the ray can pass beside a pane that covers its edge.
    let id = block_at(at).material;
    let middle = stained(id);
    next.id = select(max(stack.id, 1u), id, middle);
    if stack.id == 0u || (middle && stack.id > 1u && id != stack.id && !single_sheet(at)) {
        next.lower = stack.all;
        next.lowest = stack.below;
        next.share = 0.0;
    }
    next.share = max(next.share, layer.glass);
    next.below = mix(next.lowest, next.lower, next.share);
    // As pale as the light that comes through the nearest sheet (stained.wgsl), or the order of two panes would show.
    let dye = layer.beam.rgb / max(layer.beam.a, 0.001);
    next.all = next.lower * mix(vec3<f32>(max(dye.r, max(dye.g, dye.b))), dye, 0.70);
    return next;
}

// A cell sees a patch of the window. Project it one slice at a time
// along the dominant axis so its overlap with a frame changes continuously.
fn sky_filter(start: vec3<i32>, id: u32, mask: u32) -> SkyRay {
    let dir = frame.light_direction;
    let major = max(abs(dir.x), max(abs(dir.y), abs(dir.z)));
    let axis = select(select(2u, 1u, abs(dir.y) == major), 0u, abs(dir.x) == major);
    // A rounded reciprocal can make the leading step 0.99999994.
    // floor() would then move the entire footprint back one slice.
    var stride = dir / major;
    stride[axis] = sign(dir[axis]);
    let slope = abs(stride);
    let u = (axis + 1u) % 3u;
    let v = (axis + 2u) % 3u;
    var right = vec3<i32>(0);
    var up = vec3<i32>(0);
    right[u] = 1;
    up[v] = 1;
    var ray = vec4<f32>(1.0);
    var window = 1.0;
    let clear = vec3<f32>(1.0);
    var stack = Stack(clear, clear, clear, clear, 0.0, 0u);
    if stained(id) { ray = vec4<f32>(sqrt(glass_tint(id)), 1.0); }
    // A probe in the same cell as a panel can sit behind its outer face.
    if mask > 255u && (mask & 32u) != 0u && ((mask >> 8u) & 3u) == axis {
        ray *= open_boundary(mask, axis, i32(stride[axis]));
    }
    for (var i = 1.0; i < 15.0 * major + 0.5; i += 1.0) {
        let delta = stride * i;
        let at = start + vec3<i32>(floor(delta));
        let f = fract(delta);
        var layer = sky_texel(at, slope);
        if f[u] > 0.0 { layer = mix_sky_samples(layer, sky_texel(at + right, slope), f[u]); }
        if f[v] > 0.0 {
            var next = sky_texel(at + up, slope);
            if f[u] > 0.0 { next = mix_sky_samples(next, sky_texel(at + right + up, slope), f[u]); }
            layer = mix_sky_samples(layer, next, f[v]);
        }
        let thickness = saturate(15.0 * major + 0.5 - i);
        ray *= mix(vec4<f32>(1.0), layer.beam, thickness);
        window *= mix(1.0, layer.window, thickness);
        stack = cross_glass(stack, layer, start + vec3<i32>(round(delta)));
        if ray.a < 0.001 { return SkyRay(vec4<f32>(0.0), 0.0, clear); }
    }
    return SkyRay(ray, window, select(stack.all, stack.below, shadows));
}

// The block grid gives material IDs, without texture pixels. Approximate
// diffuse reflectance in linear RGB and use a neutral colour for stone.
fn wall_reflectance(id: u32) -> vec3<f32> {
    if id == M_ABSORBER || id == M_TINTED_GLASS { return vec3<f32>(0.035); }
    if id == M_RED_WALL { return vec3<f32>(0.52, 0.045, 0.028); }
    if id == M_BLUE_WALL { return vec3<f32>(0.04, 0.08, 0.5); }
    if id == M_GREEN_WALL || id == M_MOSS { return vec3<f32>(0.12, 0.32, 0.04); }
    if id == M_WHITE_WALL || id == M_CALCITE || id == M_SNOW { return vec3<f32>(0.82); }
    if id == M_WOOD || (id & 0xc0u) == 0xc0u { return vec3<f32>(0.42, 0.25, 0.12); }
    return vec3<f32>(0.45);
}

fn previous_bounce(pos: vec3<i32>, row: i32) -> vec3<f32> {
    if row == BOUNCE_ROW {
        let at = pos + 24;
        if any(at < vec3<i32>(0)) || any(at >= vec3<i32>(88)) { return vec3<f32>(0.0); }
        return textureLoad(local_light_previous, bounce_texel(at), 0).rgb;
    }
    if any(pos < vec3<i32>(0)) || any(pos >= vec3<i32>(40)) { return vec3<f32>(0.0); }
    return textureLoad(local_light_previous, local_texel(pos) + vec2<i32>(0, row), 0).rgb;
}

fn open_boundary(mask: u32, axis: u32, signum: i32) -> f32 {
    if (mask & 32u) != 0u {
        if ((mask >> 8u) & 3u) != axis { return 1.0 - panel_depth(mask); }
        return select(1.0, 1.0 - panel_coverage(mask), signum == panel_side(mask));
    }
    // A rail spans both boundaries. Split its attenuation across them.
    return sqrt(1.0 - fence_area(mask)[axis]);
}

// Only matching empty quadrants exchange light across a shared face.
fn open_face(mask: u32, neighbor: u32, axis: u32, signum: i32) -> f32 {
    let a = select(mask, 0u, mask > 255u);
    let b = select(neighbor, 0u, neighbor > 255u);
    let low = array<u32, 3>(0x55u, 0x33u, 0x0fu)[axis];
    let shift = 1u << axis;
    let aligned = select((a >> shift) | b, a | (b >> shift), signum < 0);
    var area = 0.25 * f32(countOneBits(low & ~aligned));
    if mask > 255u { area *= open_boundary(mask, axis, signum); }
    if neighbor > 255u { area *= open_boundary(neighbor, axis, -signum); }
    return area;
}

// Diffuse one cell per frame. An open neighbour passes its last value on.
// A wall reflects this cell's light back into it, never sampling across it.
fn bounce_at(start: vec3<i32>, mask: u32, old: vec3<i32>, light: vec4<f32>, dir: vec3<f32>, transmitted: vec3<f32>) -> vec3<f32> {
    let weight = max(light.a, 0.0001);
    let power = lamp_falloff(0.84 * sqrt(min(light.a, 1.0)), 0.0);
    let incident = horizon_decode(light.rgb / weight) * power * transmitted;
    let scattered = previous_bounce(old, BOUNCE_ROW);
    // When a passage closes, cells in shadow can keep feeding each other
    // stale light for dozens of frames. Limit that feedback smoothly as
    // the last direct lamp fades out, keeping lit cells at full reach.
    let transfer = mix(0.92, 0.975, smoothstep(0.0, 0.01, light.a));
    var result = vec3<f32>(0.0);
    for (var axis = 0u; axis < 3u; axis++) {
        for (var signum = -1; signum <= 1; signum += 2) {
            var step = vec3<i32>(0);
            step[axis] = signum;
            let block = block_at(start + step);
            let area = open_face(mask, occupancy(block), axis, signum);
            if area < 1.0 {
                let cosine = saturate(-f32(signum) * dir[axis] / weight);
                result += (1.0 - area) * (incident * (0.25 + 0.75 * cosine) + scattered) * wall_reflectance(block.material & 255u);
            }
            if area > 0.0 {
                var incoming = previous_bounce(old + step, BOUNCE_ROW);
                if stained(block.material) {
                    incoming *= mix(vec3<f32>(1.0), glass_tint(block.material), colored_lamps);
                }
                result += area * incoming * transfer;
            }
        }
    }
    return result / 6.0;
}

// Skylight levels alone give a narrow shaft the same bounce as open
// ground. Estimate how much open space a nearby surface can see.
// Spread only across open faces. The current light level still gates
// the result, so closing the last opening cuts off daylight immediately.
fn sky_access(start: vec3<i32>, old: vec3<i32>, mask: u32) -> f32 {
    if mask == 255u { return 0.0; }
    var vertical = 1.0;
    if mask != 0u { vertical = open_face(mask, 0u, 1u, 1); }
    for (var y = 1; y <= 8 && vertical > 0.0; y++) {
        let above = occupancy(block_at(start + vec3<i32>(0, y, 0)));
        vertical *= sky_open(above, vec3<f32>(0.0, 1.0, 0.0));
    }
    if vertical == 1.0 { return 1.0; }
    var strongest = 0.0;
    var total = 0.0;
    for (var axis = 0u; axis < 3u; axis++) {
        for (var side = -1; side <= 1; side += 2) {
            var step = vec3<i32>(0);
            step[axis] = side;
            let at = old + step;
            if any(at < vec3<i32>(0)) || any(at >= vec3<i32>(40)) { continue; }
            let area = open_face(mask, occupancy(block_at(start + step)), axis, side);
            if area <= 0.0 { continue; }
            let light = textureLoad(local_light_previous, local_texel(at) + vec2<i32>(0, 1000), 0).a * area;
            total += light;
            strongest = max(strongest, light);
        }
    }
    // A narrow opening should still contribute in a wide passage.
    let spread = 0.58 * strongest + 0.26 * total / 6.0;
    return max(vertical, spread);
}

struct Daylight {
    loss: vec3<f32>,
    bounce: vec3<f32>,
}

// A beam loses light to the dye of the cells it crosses. The diffuse cast
// also depends on how much of the room each window lights.
fn glass_scatter(start: vec3<i32>, old: vec3<i32>, mask: u32, id: u32, beam: vec3<f32>, access: f32, ray: SkyRay) -> Daylight {
    let visible = ray.beam.a;
    // Limit the reflected colour to the filtered part of the footprint.
    // A clear ray beside a thin strip of glass must not light the room twice.
    let filtered = max(beam.r, max(beam.g, beam.b));
    let incident = filtered - beam;
    var bounce = vec3<f32>(0.0);
    let previous = previous_bounce(old, 1400);
    // The projected area controls energy. Keep the hue of light through
    // a cutout, fading only the smallest slivers at the edge of a shadow.
    var seed = beam * min(8.0, ray.window / max(visible, 0.001));
    let pane = stained(id);
    var strongest = 0.0;
    var weight = 0.0;
    var sum = vec3<f32>(0.0);
    var energy = 0.0;
    var opening = 0.0;
    for (var axis = 0u; axis < 3u; axis++) {
        for (var side = -1; side <= 1; side += 2) {
            var step = vec3<i32>(0);
            step[axis] = side;
            let at = old + step;
            let neighbour = block_at(start + step);
            let shape = occupancy(neighbour);
            let area = open_face(mask, shape, axis, side);
            if area < 1.0 {
                // A beam deposits light only where it hits a surface.
                let cosine = saturate(-f32(side) * frame.light_direction[axis]);
                let albedo = wall_reflectance(neighbour.material & 255u);
                bounce += (incident * cosine + previous) * albedo * (1.0 - area);
            }
            if area <= 0.0 || any(at < vec3<i32>(0)) || any(at >= vec3<i32>(40)) { continue; }
            var reflected = textureLoad(local_light_previous, local_texel(at) + vec2<i32>(0, 1400), 0).rgb;
            if stained(neighbour.material) {
                reflected *= glass_tint(neighbour.material);
            }
            bounce += reflected * (0.96 * area);
            // A side window has glass or a frame along its width.
            // A free-standing post next to a skylight only filters
            // rays that actually hit it.
            if pane && !stained(neighbour.material) {
                let jamb = vec3<i32>(step.z, 0, step.x);
                let lateral = axis != 1u && access < 1.0 &&
                    (block_at(start + jamb).filled || block_at(start - jamb).filled);
                // A raised shutter can admit diffuse light from its sides
                // even when it hides the entire solar disc.
                let shutter = axis == 1u && side > 0 && shape > 255u;
                if lateral || shutter || (axis == 1u && side > 0 && access >= 1.0) {
                    let outside = textureLoad(local_light_previous, local_texel(at) + vec2<i32>(0, 1000), 0).a;
                    let sky = select(smoothstep(0.90, 1.0, outside), smoothstep(0.08, 0.5, outside), shutter);
                    seed = max(seed, (1.0 - glass_tint(id)) * sky * area);
                }
            }
            let incoming = textureLoad(local_light_previous, local_texel(at) + vec2<i32>(0, 1200), 0).rgb * area;
            let power = max(incoming.r, max(incoming.g, incoming.b));
            sum += incoming * power;
            weight += power * power;
            strongest = max(strongest, power);
            energy += power;
            opening += area;
        }
    }
    // A wide window supplies several neighbours. Let one narrow ray
    // retain its own hue without spreading at full strength in all directions.
    let range = mix(strongest, energy / max(1.0, opening), 0.32);
    let spread = sum * (range / max(weight, 0.0001));
    // Fade a grazing ray into the surrounding colour as the sun moves.
    let unlit = spread * mix(0.94, 0.62, visible * access);
    let lit = mix(seed, spread, 0.67 * smoothstep(0.0, 0.1, strongest));
    let loss = mix(unlit, lit, smoothstep(0.0, 0.25, max(seed.r, max(seed.g, seed.b))));
    return Daylight(loss, bounce / 6.0);
}

// Where a ray enters a box between two distances, or nowhere.
fn box_entry(start: vec3<f32>, way: vec3<f32>, low: vec3<f32>, high: vec3<f32>, near: f32, far: f32) -> f32 {
    let one = (low - start) / way;
    let two = (high - start) / way;
    let first = min(one, two);
    let last = max(one, two);
    let into = max(near, max(first.x, max(first.y, first.z)));
    return select(POOL_FAR, into, into < min(far, min(last.x, min(last.y, last.z))));
}

// Where a ray that crosses a cell between two distances meets what is in it. Bars and fences are too thin to stop it.
fn met_in(mask: u32, corner: vec3<f32>, start: vec3<f32>, way: vec3<f32>, near: f32, far: f32) -> f32 {
    if mask == 0u { return POOL_FAR; }
    if mask == 255u { return near; }
    var met = POOL_FAR;
    if mask < 255u {
        for (var i = 0u; i < 8u; i++) {
            if (mask & (1u << i)) == 0u { continue; }
            let low = corner + 0.5 * vec3<f32>((vec3<u32>(i) >> vec3<u32>(0u, 1u, 2u)) & vec3<u32>(1u));
            met = min(met, box_entry(start, way, low, low + 0.5, near, far));
        }
    } else if (mask & 32u) != 0u && panel_coverage(mask) > 0.6 {
        let axis = (mask >> 8u) & 3u;
        var low = corner;
        var high = corner + 1.0;
        if panel_side(mask) > 0 { low[axis] = high[axis] - panel_depth(mask); } else { high[axis] = low[axis] + panel_depth(mask); }
        met = box_entry(start, way, low, high, near, far);
    }
    return met;
}

// How far the light that a pool throws up gets before a block stops it.
fn pool_reach(start: vec3<f32>, to: vec3<f32>) -> f32 {
    let way = select(to, vec3<f32>(1e-5), abs(to) < vec3<f32>(1e-5));
    let stride = vec3<i32>(sign(way));
    let each = abs(1.0 / way);
    var cell = block_cell(start);
    var next = (block_corner(cell) + max(sign(way), vec3<f32>(0.0)) - start) / way;
    var near = 0.0;
    // At most 3 + sqrt(3) * 52 grid crossings, including ties.
    for (var i = 0; i < 94 && near < POOL_FAR; i++) {
        // A wall beyond the known grid cannot be ruled out.
        if any(cell < vec3<i32>(0)) || any(cell > vec3<i32>(127)) { return near; }
        let far = min(next.x, min(next.y, next.z));
        let met = met_in(occupancy(block_at(cell)), block_corner(cell), start, way, near, far);
        if met < POOL_FAR { return met; }
        let crossed = next <= vec3<f32>(far);
        cell += select(vec3<i32>(0), stride, crossed);
        next += select(vec3<f32>(0.0), each, crossed);
        near = far;
    }
    return POOL_FAR;
}

// Update the entire map every frame so closing a doorway cuts off the light immediately.
fn look_from_pool(at: u32) {
    let area = POOL_SIDE * POOL_SIDE;
    let item = atomicLoad(&local_sources[POOL_SLOTS + at / area]);
    if item == 0u { return; }
    let spot = vec2<f32>(vec2<u32>(at % POOL_SIDE, at / POOL_SIDE % POOL_SIDE)) + 0.5;
    let reach = pool_reach(pool_water(item) + POOL_RISE, pool_way(spot / f32(POOL_SIDE)));
    surface_cells[POOL_MAP + at] = bitcast<u32>(reach);
}

fn write_lamp(index: u32, row: i32, value: vec4<f32>) {
    lamp_field[index + u32(row)] = pack2x16float(value.xy);
    lamp_field[index + u32(row) + 1u] = pack2x16float(value.zw);
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    if experimental_water {
        advance_water(vec3<i32>(input.cell));
        collect_cascade(vec3<i32>(input.cell), current_origin(frame.camera_position), frame.time);
    }
    if all(input.cell < vec3<u32>(WEATHER_SIDE)) && near_weather() > 0.0 && climate[C_SQUALL].z > 0.0 {
        seed_particles(input.cell);
    }
    let field = vec3<i32>(input.cell);
    let pos = field - 24;
    let inner = all(pos >= vec3<i32>(0)) && all(pos < vec3<i32>(40));
    let base = bin_start(field / 8);
    let active_bin = atomicLoad(&local_sources[base]) != 0u;
    let tile = lamp_index(field);
    // Outside the original room volume only static lamps are needed.
    // Empty bins skip the block and ray work, including in the open sky.
    if !inner && !active_bin {
        write_lamp(tile, LIGHT_ROW, vec4<f32>(0.0));
        write_lamp(tile, DIRECTION_ROW, vec4<f32>(0.0));
        textureStore(local_light, bounce_texel(field), vec4<f32>(0.0));
        return;
    }
    let count = input.cell.x + 40u * (input.cell.y + 40u * input.cell.z);
    if count < POOLS * POOL_SIDE * POOL_SIDE { look_from_pool(count); }
    if pos.x < i32(POOLS) && pos.y == 0 && pos.z == 0 {
        surface_cells[POOL_CELLS + input.cell.x] = atomicLoad(&local_sources[POOL_SLOTS + input.cell.x]);
    }
    // A camera crossing a bin boundary moves the grid by eight blocks.
    let old_corner = floor((frame.camera_position - frame.camera_motion) / 8.0) * 8.0 - 16.0;
    let old = pos + vec3<i32>(local_corner() - old_corner);
    let texel = local_texel(pos);
    let start = block_cell(local_corner() - frame.camera_position + 0.5) + pos;
    var light = vec4<f32>(0.0);
    var direction = vec4<f32>(0.0);
    var closest = vec4<f32>(0.0);
    var strongest = 0.0;
    var small_level = 0.0;
    var flicker = 0.0;
    var bounce = vec3<f32>(0.0);
    let first = block_at(start);
    let mask = occupancy(first);
    if inner && frame.dynamic_light_count > 0u {
        let moving = moving_light(start, first, mask == 255u);
        textureStore(local_light, texel + vec2<i32>(0, DYNAMIC_ROW), moving);
    }
    var absorbed = vec3<f32>(0.0);
    if active_bin && mask != 255u {
        for (var i = 0u; i < BIN_LIMIT; i++) {
            let item = atomicLoad(&local_sources[base + i]);
            if item == 0u { break; }
            let delta = lamp_cell(item) - pos;
            var id = ((item >> 21u) & 3u) + M_LANTERN;
            if id == M_SEA_LANTERN || id == M_LANTERN {
                id = block_at(start + delta).material;
            }
            let reach = local_reach(id);
            let d = length(vec3<f32>(delta));
            if d >= reach { continue; }
            // The colour grid normalises each source to one at its centre.
            // Preserve a small emitter's actual level in the visibility grid.
            let falloff = select(1.0 - d / reach, (reach - d) / (15.0 * 0.84), small_emitter(id));
            var beam = vec4<f32>(1.0);
            if mask != 0u || d > 1.0 || stained(first.material) {
                beam = transmission(start, vec3<f32>(delta), first);
            }
            let open = beam.a;
            direction.w += falloff * falloff * (1.0 - open);
            let w = falloff * falloff * open;
            if w <= 0.0 { continue; }
            // Block light takes the strongest emitter, even on a wall
            // covered in lichen. Store its visible level before filtering.
            if small_emitter(id) {
                small_level = max(small_level, (reach - d) * open / 15.0);
            }
            if w > strongest {
                closest = vec4<f32>(vec3<f32>(delta + pos) + 0.5, f32(id));
                strongest = w;
            }
            // Only confirmed flames fluctuate. Each torch has one phase
            // across all surfaces, even when the camera crosses a bin.
            if !reduced_flashing && (id == M_TORCH || id == M_SOUL_LANTERN) {
                let cell = local_corner() + vec3<f32>(pos + delta);
                flicker += w * sin(frame.time * 2.1 + 6.2831853 * hash31(cell));
            }
            let color = local_tint(id);
            light += vec4<f32>(color, 1.0) * w;
            absorbed += color * (vec3<f32>(1.0) - beam.rgb) * w;
            direction = vec4<f32>(direction.xyz + vec3<f32>(delta) * (w * 15.0 / (reach * max(d, 1.0))), direction.w);
        }
    }
    write_lamp(tile, LIGHT_ROW, light);
    write_lamp(tile, DIRECTION_ROW, direction);
    if active_bin && mask != 255u {
        // Filter each lamp before blending. Keep a separate ratio for
        // the traced path and the engine's own block-light colour.
        let loss = absorbed / max(light.rgb, vec3<f32>(0.0001));
        bounce = bounce_at(start, mask, old, light, direction.xyz, 1.0 - loss * colored_lamps);
    }
    textureStore(local_light, bounce_texel(field), vec4<f32>(bounce, flicker / max(light.a, 0.0001)));
    if !inner { return; }
    var torch_loss = 0.0;
    // Copy the eight slots once per bin. A cell can refer to several
    // flames with a bit mask instead of snapping to the nearest one.
    let slot = input.cell.x % 8u;
    let core = pos / 8;
    let bin = u32(core.x + 5 * core.y + 25 * core.z);
    if pos.y % 8 == 0 && pos.z % 8 == 0 {
        let item = atomicLoad(&local_sources[base + BIN_LIMIT + slot]);
        textureStore(local_light, torch_texel(bin, slot), vec4<f32>(vec3<f32>(lamp_cell(item)) + 0.5, 0.0));
    }
    if strongest == 0.0 && mask != 255u {
        var group = 0u;
        var open = 0u;
        var power = 0.0;
        for (var i = 0u; i < RED_SLOTS; i++) {
            let item = atomicLoad(&local_sources[base + BIN_LIMIT + i]);
            if item == 0u { break; }
            let d = vec3<f32>(lamp_cell(item) - pos);
            if dot(d, d) >= 81.0 { continue; }
            group |= 1u << i;
            var through = 1.0;
            if any(d != vec3<f32>(0.0)) { through = transmission(start, d, first).a; }
            if through <= 0.0 { continue; }
            open |= 1u << i;
            let weight = 1.0 / (1.0 + dot(d, d));
            torch_loss += weight * (1.0 - through);
            power += weight;
        }
        // Interpolate partial occlusion separately from the bit masks.
        torch_loss /= max(power, 0.001);
        // Keep blocked flames for RT so the support casts a shadow.
        // The z flag allows fewer shadow samples only when several
        // torches reach this cell without crossing a partial block.
        let clear_group = countOneBits(group) > 1u && group == open && torch_loss == 0.0;
        closest = vec4<f32>(f32(bin), f32(open), f32(clear_group), -f32(group));
    }
    // Shadow maps already decide visibility and the colour of the nearest
    // glass (stained.wgsl). The sun needs only the dye of the sheets below it.
    var sky = vec3<f32>(0.0);
    var stacked = vec3<f32>(0.0);
    var reflected = vec3<f32>(0.0);
    var scatter = vec4<f32>(0.0);
    var access = 1.0;
    if frame.has_skylight != 0u && frame.has_ceiling == 0u {
        access = sky_access(start, old, mask);
        if mask != 255u && colored_lamps > 0.0 && atomicLoad(&local_sources[GLASS_FLAG]) != 0u {
            var ray: SkyRay;
            if frame.light_direction.y > 0.0 {
                ray = sky_filter(start, first.material, mask);
                sky = max(ray.beam.a - ray.beam.rgb, vec3<f32>(0.0));
                stacked = (1.0 - ray.below) * ray.beam.a;
            }
            let daylight = glass_scatter(start, old, mask, first.material, sky, access, ray);
            scatter = vec4<f32>(daylight.loss, ray.beam.a);
            reflected = daylight.bounce;
        }
    }
    textureStore(local_light, texel + vec2<i32>(0, 1400), vec4<f32>(reflected, torch_loss));
    textureStore(local_light, texel + vec2<i32>(0, 1200), scatter);
    textureStore(local_light, texel + vec2<i32>(0, 1000), vec4<f32>(stacked, access));
    textureStore(local_light, texel + vec2<i32>(0, 800), vec4<f32>(absorbed, f32(mask != 255u)));
    textureStore(local_light, texel + vec2<i32>(0, SMALL_LIGHT_ROW), vec4<f32>(small_level, f32(mask != 255u), 0.0, 0.0));
    textureStore(local_light, texel + vec2<i32>(0, 400), closest);
    textureStore(local_light, texel, light);
    textureStore(local_light, texel + vec2<i32>(0, 200), direction);
}
