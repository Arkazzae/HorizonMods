// Keep a fixed ray budget. A single random light carrying the whole remainder
// flickers between black and full intensity when an opening masks part of a cluster.

// Half the width of a flame: what makes the edge of a shadow soft.
const FLAME_SIZE: f32 = 0.23;
// The most light that lamps can add up to. A lantern alone gives about two thirds of it right next to it.
const MOST: f32 = 0.95;
// How far from the camera lamps throw shadows. The list of lights ends 56 blocks away.
const RAYS_FADE: f32 = 40.0;
const RAYS_END: f32 = 52.0;
// The same for water and for things seen in a mirror: far away the plain light looks close enough there.
const QUICK_FADE: f32 = 18.0;
const QUICK_END: f32 = 30.0;

// How far along the ray the block around `center` begins. A glowing block is a wall for rays too, so they stop there.
fn block_begins(from_here: vec3<f32>, to: vec3<f32>, center: vec3<f32>) -> f32 {
    let safe = select(to, vec3<f32>(1e-6), abs(to) < vec3<f32>(1e-6));
    let a = (center - 0.5 - from_here) / safe;
    let b = (center + 0.5 - from_here) / safe;
    let near = min(a, b);
    return max(near.x, max(near.y, near.z));
}

fn sees_lamp(start: vec3<f32>, center: vec3<f32>, dice: vec3<f32>) -> bool {
    let way = center + (dice - 0.5) * 2.0 * FLAME_SIZE - start;
    let far = length(way);
    let to = way / max(far, 1e-3);
    let reach = block_begins(start, to, center) - 0.01;
    return reach <= 0.0 || !lamp_blocked(start, to, reach);
}

struct Candidate {
    center: vec3<f32>,
    weight: f32,
    color: vec3<f32>,
    telling: f32,
    level: f32,
    spread: f32,
}

// How much a lamp's colour counts among others: a crystal must not drown in the light of the chandeliers around it.
fn telling(color: vec3<f32>, level: f32) -> f32 {
    return 1.0 + 2.0 * smoothstep(0.32, 0.62, distance(color, WARM)) * smoothstep(7.0, 14.0, level);
}

// Set where `quick_lamps` is enough: for water and for things in a mirror. The rest is how much of it the eye will see.
var<private> quick: bool = false;
var<private> quick_worth: f32 = 0.0;

fn lamps_quick(worth: f32) {
    quick = true;
    quick_worth = worth;
}

fn lamps_exact() { quick = false; }

// The same light with one ray, to the lamp that matters most. A list of the best ones, as below, would slow down every
// pixel of water, mirrored lamps or not.
fn quick_lamps(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, away: f32) -> Traced {
    let known = quick_worth * (1.0 - smoothstep(QUICK_FADE, QUICK_END, away));
    if known <= 0.0 { return NO_RAYS; }
    let list = ray_lights_near(position + face * 0.05);
    if list.y == 0u { return NO_RAYS; }
    var best = vec4<f32>(0.0);
    var best_color = FLAME;
    var best_level = 0.0;
    var around = vec4<f32>(0.0);
    var whole = 0.0;
    var strongest = 0.0;
    for (var i = 0u; i < min(list.y, 24u); i += 1u) {
        let lamp = ray_light(ray_light_at(list.x + i));
        let way = lamp.position - position;
        let far = length(way);
        let there = radial_level(lamp.level / 15.0, far);
        if there <= 0.0 { continue; }
        strongest = max(strongest, there);
        let plain = all(lamp.color > vec3<f32>(0.99));
        let color = select(lamp.color / max(max(lamp.color.r, lamp.color.g), max(lamp.color.b, 1e-3)), FLAME, plain);
        let confidence = reaches(level, way, lamp.level / 15.0);
        let pool = lamp_pool(there) * confidence;
        around += vec4<f32>(color, 1.0) * pool * telling(color, lamp.level);
        let turned = saturate((dot(normal, way) / max(far, 0.1) + soft) / (1.0 + soft));
        if turned <= 0.0 { continue; }
        let weight = pool * (0.08 + 0.92 * turned);
        whole += weight;
        if weight > best.w {
            best = vec4<f32>(lamp.position, weight);
            best_color = color;
            best_level = there;
        }
    }
    if strongest <= 0.0 { return NO_RAYS; }
    var direct = vec3<f32>(0.0);
    var radial = level;
    var bounce = select(FLAME, around.rgb / max(around.a, 1e-4), around.a > 1e-4);
    // The single ray represents the group. Subtracting just the blocked
    // lamp would let every other lamp behind that wall light the water.
    if best.w > 0.004 && sees_lamp(position + face * 0.02, best.xyz, vec3<f32>(0.5)) {
        let energy = min(whole, 2.0 * best.w);
        direct = lamp_hue(best_color, 1.0) * MOST * (1.0 - exp(-1.3 * energy / MOST));
        bounce = best_color;
        radial = best_level;
    }
    radial = mix(level, radial, smoothstep(0.004, 0.012, best.w));
    let missed = f32(list.y > 1u && all(direct == vec3<f32>(0.0)));
    return Traced(direct, bounce, known * (1.0 - smoothstep(0.12, 0.35, level - strongest)), missed, radial);
}

struct LocalLamp { position: vec3<f32>, level: f32, color: vec3<f32> }

// A wall of emitters can occupy all of Horizon's 24 slots. Reserve
// one ray for the strongest lamp with a clear path to this cell. The
// block grid is coarse, so the ray still checks visibility at the pixel.
fn nearby_lamp(position: vec3<f32>) -> LocalLamp {
    let pos = vec3<i32>(floor(position + (frame.camera_position - local_corner())));
    if any(pos < vec3<i32>(0)) || any(pos >= vec3<i32>(40)) {
        return LocalLamp(vec3<f32>(0.0), 0.0, vec3<f32>(0.0));
    }
    let lamp = textureLoad(local_light, local_texel(pos) + vec2<i32>(0, 400), 0);
    let id = u32(lamp.w);
    let reach = select(local_reach(id), 0.0, id == 0u);
    return LocalLamp(lamp.xyz + (local_corner() - frame.camera_position), reach, horizon_decode(local_tint(id)));
}

// Share a random shift across four pixels. Each axis samples all four
// quarters of the flame, without repeating a diagonal across the screen.
fn flame_sample(pixel: vec2<u32>) -> vec3<f32> {
    let tile = pixel >> vec2<u32>(1u);
    let shift = hash33(vec3<f32>(vec2<f32>(tile), 0.5));
    // Cycle the four samples between neighbours, moving the set a
    // little each frame. Odd strides keep the rotation continuous.
    let x = (pixel.x ^ frame.frame_index) & 1u;
    let y = (pixel.y ^ (frame.frame_index >> 1u)) & 1u;
    let rank = vec3<u32>(2u * x + y, 2u * y + x, 2u * (x ^ y) + x);
    let turn = f32(frame.frame_index % 1024u) * vec3<f32>(47.0, 29.0, 17.0) / 1024.0;
    return fract(shift + vec3<f32>(rank) * 0.25 + turn);
}

fn traced_lamps(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, screen: vec2<f32>) -> Traced {
    let away = length(position);
    if lamp_shadows == 0u || frame.has_ray_tracing == 0u || away >= select(RAYS_END, QUICK_END, quick) { return NO_RAYS; }
    if quick { return quick_lamps(position, face, normal, level, soft, away); }
    let list = ray_lights_near(position + face * 0.05);
    if list.y == 0u { return NO_RAYS; }

    // Trace small groups in full, including a 3 by 3 panel. Larger groups
    // use a bounded set of the brightest lights.
    let budget = select(9u, 12u, lamp_shadows > 1u);
    var count = 0u;
    var best: array<Candidate, 12>;
    var total_weight = 0.0;
    var cutoff = 0.0;
    var strongest = 0.0;
    var glow = vec4<f32>(0.0);
    var nearby: LocalLamp;
    // A close torch normally gets four samples across its base. Keep
    // them when a group behind a partition would take the spare rays.
    let close_view = temporal && away < 18.0;
    if list.y > budget || (close_view && list.y > budget - 3u) {
        let local = nearby_lamp(position + face * 0.05);
        if list.y > budget || local.level == local_reach(M_RED_TORCH) { nearby = local; }
    }
    let keep_flame = nearby.level == local_reach(M_RED_TORCH);
    let limit = budget - select(0u, 3u, keep_flame && close_view && distance(nearby.position, position) < 4.0);
    let extra_lamp = u32(nearby.level > 0.0);
    var reserved = 0u;
    for (var i = 0u; i < min(list.y, 24u) + extra_lamp; i++) {
        var lamp = nearby;
        if i >= extra_lamp {
            let candidate = ray_light(ray_light_at(list.x + i - extra_lamp));
            lamp = LocalLamp(candidate.position, candidate.level, candidate.color);
            if extra_lamp != 0u && distance(lamp.position, nearby.position) < 0.1 { continue; }
        }
        let way = lamp.position - position;
        let far = length(way);
        let there = radial_level(lamp.level / 15.0, far);
        if there <= 0.0 { continue; }
        let pool = lamp_pool(there);
        strongest = max(strongest, there);
        // A block that the table of lights doesn't know burns like a lantern.
        let plain = all(lamp.color > vec3<f32>(0.99));
        let color = select(lamp.color / max(max(lamp.color.r, lamp.color.g), max(lamp.color.b, 1e-3)), FLAME, plain);
        // In full shadow, only borrow a tint from sources consistent with the
        // receiver's block light. A closer lamp can be in a different room.
        let confidence = reaches(level, way, lamp.level / 15.0);
        glow += vec4<f32>(color, 1.0) * pool * telling(color, lamp.level) * confidence;
        let turned = saturate((dot(normal, way) / max(far, 0.1) + soft) / (1.0 + soft));
        // Widen the penumbra under a weak flame. A narrow, dark band
        // there becomes a hard edge when seen through moving water.
        let spread = select(1.0, 1.55, lamp.level == local_reach(M_RED_TORCH));
        let next = Candidate(lamp.position, pool * (0.08 + 0.92 * turned), color, telling(color, lamp.level), there, spread);
        if dot(normal, way) <= 0.0 && soft <= 0.0 { continue; }
        if next.weight <= 0.001 { continue; }
        if i < extra_lamp { reserved = 1u; }
        total_weight += next.weight;
        if count < limit {
            best[count] = next;
            count += 1u;
        } else {
            var least = reserved;
            for (var k = reserved + 1u; k < limit; k += 1u) {
                if best[k].weight < best[least].weight { least = k; }
            }
            cutoff = max(cutoff, min(next.weight, best[least].weight));
            if next.weight > best[least].weight { best[least] = next; }
        }
    }
    if strongest <= 0.0 { return NO_RAYS; }

    let dice = flame_sample(vec2<u32>(screen * frame.resolution));
    let start = position + select(face * 0.02, vec3<f32>(0.0), soft > 0.6);
    var hue = vec4<f32>(0.0);
    var whole = 0.0;
    var sampled = 0.0;
    var visible = vec3<f32>(0.0);
    var radial = 0.0;
    var peak = 0.0;
    var spare = budget - count;
    // The cloud pass tracks frames since a camera cut. Spend one spare
    // ray in partial shadows for two frames, while history fills in.
    // Leave room for all four taps on close lights. The local light
    // volume covers at least 16 blocks around the camera.
    var partial = false;
    if temporal && climate[C_CLOUD_HISTORY].w <= 2.0 && away < 15.0 && count > 0u && 4u * count <= budget {
        let cell = local_texel(vec3<i32>(start + (frame.camera_position - local_corner())));
        partial = min(textureLoad(local_light, cell, 0).a,
            textureLoad(local_light, cell + vec2<i32>(0, 200), 0).a) > 0.001;
    }
    // A ray to the torch that hits its support is a real shadow.
    // Falling back to screen light here would fill that shadow back in.
    var found = keep_flame && reserved > 0u;
    for (var k = 0u; k < count; k += 1u) {
        let one = best[k];
        sampled += one.weight;
        var origin = start;
        // The shadow of a leaf or a blade of grass would fall on itself, so the ray starts in front of it.
        if soft > 0.6 { origin += normalize(one.center - position) * min(0.9, distance(one.center, position) * 0.5); }
        let offset = select(vec3<f32>(0.5), fract(dice + f32(k) * vec3<f32>(0.38, 0.72, 0.55)), temporal);
        // Spend unused rays on the extent of a nearby flame. Sample
        // different heights so the base of a torch casts a penumbra.
        let close = away < 18.0 && distance(origin, one.center) < 4.0;
        // A lantern in front of another can mask part of the flame,
        // even where the light grid treats both blocks as open. Test
        // the centre line before jittering so the ray count cannot
        // depend on whether the first sample hit the lantern.
        var overlap = false;
        if temporal && !close && away < 18.0 && count > 1u && 2u * count <= budget && spare > 0u {
            let beam = one.center - origin;
            for (var n = 0u; n < count; n++) {
                if n == k { continue; }
                let other = best[n].center - origin;
                let t = dot(other, beam) / dot(beam, beam);
                let gap = other - t * beam;
                if t > 0.0 && t < 1.0 && dot(gap, gap) < 0.64 { overlap = true; break; }
            }
        }
        let extra = min(spare, select(u32(partial), 3u, close || overlap));
        spare -= extra;
        let taps = 1u + extra;
        var hits = 0.0;
        for (var j = 0u; j < taps; j += 1u) {
            let at = fract(offset + f32(j) * vec3<f32>(0.618, 1.0 / f32(taps), 0.414));
            if sees_lamp(origin, one.center, (at - 0.5) * one.spread + 0.5) { hits += 1.0; }
        }
        if hits > 0.0 {
            if k < reserved { found = true; }
            let weight = one.weight * (hits / f32(taps));
            // Combine the visible contributions before taking the square root,
            // as in the light volume. Picking the brightest leaves a crease.
            radial += one.level * one.level * (hits / f32(taps));
            peak = max(peak, weight);
            visible += one.color * weight * one.telling;
            hue += vec4<f32>(lamp_hue(one.color, 1.0), 1.0) * weight * one.telling;
            whole += weight;
        }
    }
    // Two lamps are nearly twice as bright as one, so each has its shadow, but ten don't burn a white floor out.
    var direct = vec3<f32>(0.0);
    if whole > 0.0 {
        // Estimate the dimmer lights from the visible fraction of the strongest.
        // Cap their contribution so a cluster behind a wall cannot amplify one torch.
        let visible_share = whole / sampled;
        let energy = whole * min(total_weight / sampled, 1.0 + visible_share * visible_share);
        direct = hue.rgb / hue.a * MOST * (1.0 - exp(-1.3 * energy / MOST));
    }
    // Light that no lamp in the list explains comes from lava or from something the mod draws. It has no shadow.
    let explained = 1.0 - smoothstep(0.12, 0.35, level - strongest);
    radial = mix(level, sqrt(min(radial, 1.0)), smoothstep(0.001, 0.008, whole));
    let indirect = select(FLAME, glow.rgb / max(glow.w, 1e-4), glow.w > 1e-4);
    let bounce = select(indirect, visible / max(hue.a, 1e-4), whole > 0.0);
    // Where a visible torch just enters the list, blend out the screen
    // estimate gradually. A hard switch draws the cutoff across the wall.
    let missed = f32(list.y > budget && !found) * (1.0 - smoothstep(cutoff, max(2.0 * cutoff, 0.001), peak));
    return Traced(direct, bounce, explained * (1.0 - smoothstep(RAYS_FADE, RAYS_END, away)), missed, radial);
}
