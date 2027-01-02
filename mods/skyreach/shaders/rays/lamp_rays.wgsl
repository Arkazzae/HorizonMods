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

const NEXT_LAMP: vec3<f32> = vec3<f32>(0.38, 0.72, 0.55);
const NEXT_FRAME: vec3<f32> = vec3<f32>(47.0, 29.0, 17.0);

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

// On flat rock the last part of a grazing beam fades before it goes
// behind the face. Leaves and other thin surfaces pass diffuse light.
fn beam_weight(turned: f32, soft: f32) -> f32 {
    return (0.08 + 0.92 * turned) * smoothstep(0.0, 0.08, turned + soft);
}

// A dense group can fill Horizon's list before the lamp by the floor
// gets a slot. Hand the uncertain part to the block and visibility grids
// as coverage drops, including when several dim lights remain visible.
fn missing_light(total: f32, sampled: f32, whole: f32, cutoff: f32, peak: f32, slots: u32) -> f32 {
    let tail = smoothstep(0.0, 0.5, (total - sampled) / max(total, 0.001));
    let crowded = smoothstep(20.0, 24.0, f32(slots));
    let seen = smoothstep(0.0, 0.45, whole / max(sampled, 0.001));
    let strong = smoothstep(cutoff, max(2.0 * cutoff, 0.03), peak);
    return max(tail, crowded) * (1.0 - seen * strong);
}

// Water and reflections share the candidate scan but only trace the
// strongest lamp. A single blocked ray shadows the whole group.
fn quick_lamps(position: vec3<f32>, face: vec3<f32>, level: f32, known: f32, slots: u32,
    best: Candidate, around: vec4<f32>, whole: f32, strongest: f32) -> Traced {
    if strongest <= 0.0 { return no_rays(); }
    var direct = BLACK;
    var radial = level;
    var bounce = select(FLAME, around.rgb / max(around.a, 1e-4), around.a > 1e-4);
    // The single ray represents the group. Subtracting just the blocked
    // lamp would let every other lamp behind that wall light the water.
    if best.weight > 0.004 && sees_lamp(position + face * 0.02, best.center, vec3<f32>(0.5)) {
        let energy = min(whole, 2.0 * best.weight);
        direct = lamp_hue(best.color, 1.0) * MOST * (1.0 - exp(-1.3 * energy / MOST));
        bounce = best.color;
        radial = best.level;
    }
    radial = mix(level, radial, smoothstep(0.004, 0.012, best.weight));
    let missed = f32(slots > 1u && all(direct == BLACK));
    return Traced(direct, bounce, known * fade_out(0.12, 0.35, level - strongest), missed, radial);
}

// ---- Daylight out of fulgurite ----

// Every sixth block of a shaft is listed as a lamp and stands for the blocks around it.
const SHAFT_HALF: f32 = 3.0;
// How wide the light seems to be: wide enough for a shadow without an edge.
const SHAFT_WIDE: f32 = 1.5;
// The most light it gives. In a narrow cave every wall stands close to it, and pale sandstone has to keep its texture.
const SHAFT_MOST: f32 = 0.27;
// Light that the air and the walls scatter into its shadows.
const SHAFT_SCATTER: f32 = 0.30;

struct Shaft { light: vec3<f32>, hue: vec3<f32>, strongest: f32, count: u32 }

// `near` is 0 where rays are no longer worth it. The light goes on without shadows there, in the same colour.
fn shafts_on(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, screen: vec2<f32>, list: vec2<u32>, near: f32) -> Shaft {
    var best: array<vec4<f32>, 4>;
    var tall: array<f32, 4>;
    var out = Shaft(BLACK, WHITE, 0.0, 0u);
    var total = 0.0;
    var flash = false;
    for (var i = 0u; i < min(list.y, 24u); i += 1u) {
        let lamp = ray_light(ray_light_at(list.x + i));
        if !is_shaft(lamp.material) { continue; }
        out.count += 1u;
        let half = select(0.4, SHAFT_HALF, lamp.material <= M_SHAFT_FLASH);
        flash = flash || lamp.material == M_SHAFT_FLASH || lamp.material == M_FULGURITE_FLASH;
        let up = clamp(position.y - lamp.position.y, -half, half);
        let way = lamp.position + vec3<f32>(0.0, up, 0.0) - position;
        let far = length(way);
        // The list ends where the light of the block does, counted from its middle.
        let ends = smoothstep(0.0, 0.18, lamp.level / 15.0 - distance(lamp.position, position) / 15.0);
        let there = radial_level(lamp.level / 15.0, far) * ends;
        if there <= 0.0 { continue; }
        out.strongest = max(out.strongest, there);
        // Half of the light comes from the side: a face that is turned away gets less and not nothing.
        let turned = saturate(0.5 + 0.5 * dot(normal, way) / max(far, 0.1) + 0.3 * soft);
        let weight = there * there * turned * turned;
        total += weight;
        var next = vec4<f32>(lamp.position, weight);
        var high = half;
        for (var k = 0u; k < 4u; k += 1u) {
            if next.w > best[k].w {
                let old = best[k];
                let was = tall[k];
                best[k] = next;
                tall[k] = high;
                next = old;
                high = was;
            }
        }
    }
    if total <= 0.0 { return out; }
    let dice = flame_sample(vec2<u32>(screen * frame.resolution));
    let start = position + select(face * 0.03, normalize(best[0].xyz - position) * 0.5, soft > 0.6);
    var seen = 0.0;
    var asked = 0.0;
    for (var k = 0u; k < 4u; k += 1u) {
        if near <= 0.0 || best[k].w <= 0.02 * total { continue; }
        let taps = select(1u, 2u, k == 0u);
        for (var j = 0u; j < taps; j += 1u) {
            let at = fract(dice + f32(k) * NEXT_LAMP + f32(j) * vec3<f32>(0.618, 1.0 / f32(taps), 0.414));
            let angle = at.x * 2.0 * PI;
            let aside = sqrt(at.z) * SHAFT_WIDE;
            let goal = best[k].xyz + vec3<f32>(cos(angle) * aside, (at.y * 2.0 - 1.0) * tall[k], sin(angle) * aside);
            let way = goal - start;
            let far = length(way);
            // What lies behind the face, or under the floor, isn't part of the shaft.
            if soft <= 0.6 && dot(face, way) <= 0.05 { continue; }
            asked += best[k].w;
            if !lamp_blocked(start, way / max(far, 1e-3), far - 0.05) { seen += best[k].w; }
        }
    }
    let share = mix(0.6, select(0.0, seen / asked, asked > 0.0), near);
    // Block light doesn't go through walls, so it says where there is anything to scatter.
    let lit = total * mix(SHAFT_SCATTER * smoothstep(0.02, 0.30, level), 1.0, share);
    let day = shaft_daylight(flash);
    out.hue = day.rgb;
    out.light = day.rgb * day.a * SHAFT_MOST * (1.0 - exp(-0.75 * lit / SHAFT_MOST));
    return out;
}

fn only_shafts(shafts: Shaft, level: f32) -> Traced {
    if shafts.strongest <= 0.0 { return no_rays(); }
    return Traced(shafts.light, shafts.hue, fade_out(0.30, 0.60, level - shafts.strongest), 0.0, min(level, 0.62));
}

fn pool_dice(screen: vec2<f32>) -> f32 { return flame_sample(vec2<u32>(screen * frame.resolution)).y; }

// How far rays decide about the light of a pool, and not the map of blocks around it.
fn pool_traced(position: vec3<f32>) -> f32 {
    return select(fade_out(RAYS_FADE, RAYS_END, length(position)), 0.0, lamp_shadows == 0u || frame.has_ray_tracing == 0u);
}

// How much of the light that a pool throws back gets here (pool_light.wgsl). The bright patch of water is wide, so what
// stands in the way has a soft shadow.
fn pool_seen(position: vec3<f32>, water: vec3<f32>, level: f32, screen: vec2<f32>) -> f32 {
    let near = pool_traced(position);
    let guess = smoothstep(0.0, 0.14, level);
    if near <= 0.0 { return guess; }
    let dice = flame_sample(vec2<u32>(screen * frame.resolution));
    let angle = dice.x * 2.0 * PI;
    let way = water + vec3<f32>(cos(angle), 0.0, sin(angle)) * (sqrt(dice.z) * 1.2) + POOL_RISE - position;
    let far = length(way);
    return mix(guess, select(1.0, 0.0, lamp_blocked(position, way / max(far, 1e-3), far)), near);
}

struct LocalLamp { position: vec3<f32>, level: f32, color: vec3<f32> }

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
    let turn = f32(frame.frame_index % 1024u) * NEXT_FRAME / 1024.0;
    return fract(shift + vec3<f32>(rank) * 0.25 + turn);
}

// What pack/lamp_rays.wgsl reads from the map of lamps. Here rays find out what is in sight, and block light stands in far away.
fn level_in_sight(at: vec4<f32>, level: f32, light: vec4<f32>, pull: vec4<f32>, tracked: f32) -> f32 { return 0.0; }
fn torch_in_sight(source: Source, level: f32, left: f32, passing: f32, share: f32) -> vec2<f32> {
    return vec2<f32>(share * smoothstep(0.0, max(1.0, level * 15.0), left), 0.0);
}
fn light_in_sight(source: Source, leaning: f32) -> vec3<f32> { return BLACK; }
fn lamps_seen(light: vec3<f32>, source: Source, share: f32) -> vec3<f32> { return light * (1.0 - source.shadow * share); }
fn lamps_near(light: vec3<f32>, shadow: f32, near: vec3<f32>) -> vec3<f32> { return light * (1.0 - shadow); }

// What the walls of the room give back, beside the light that lamps send straight to a surface. They give back about a quarter
// of it. Where more than that comes round from the rest of the room, a lamp in sight adds to it only slowly. So no wall gets
// darker for standing in more light.
fn lamp_returns(visible: vec3<f32>, seen: vec3<f32>, bounce: vec3<f32>) -> vec3<f32> {
    return max(visible * 0.25, bounce - seen * 0.75);
}

fn traced_lamps(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, screen: vec2<f32>) -> Traced {
    let away = length(position);
    if lamp_shadows == 0u || frame.has_ray_tracing == 0u || (quick && away >= QUICK_END) { return no_rays(); }
    let worth = quick_worth * fade_out(QUICK_FADE, QUICK_END, away);
    if quick && worth <= 0.0 { return no_rays(); }
    let list = ray_lights_near(position + face * 0.05);
    if list.y == 0u { return no_rays(); }

    let fades = fade_out(RAYS_FADE, RAYS_END, away);
    var shafts = Shaft(BLACK, WHITE, 0.0, 0u);
    if !quick && climate[C_FULGURITE].w > 0.5 { shafts = shafts_on(position, face, normal, level, soft, screen, list, fades); }
    let lamps = list.y - min(list.y, shafts.count);
    if lamps == 0u || fades <= 0.0 { return only_shafts(shafts, level); }
    // Trace small groups in full, including a 3 by 3 panel. Larger groups
    // use a bounded set of the brightest lights. Leaves get a third of the
    // rays: in a thicket most of them end up behind other leaves, every ray
    // has to look through the holes of all leaves on its way, and nobody can
    // tell the shadow of the fourth lamp on a fern.
    let budget = select(9u, 12u, lamp_shadows > 1u) / select(1u, 3u, soft > 0.6);
    var count = 0u;
    var best: array<Candidate, 12>;
    var total_weight = 0.0;
    var cutoff = 0.0;
    var strongest = 0.0;
    var glow = vec4<f32>(0.0);
    // A panel behind a wall can fill all 24 slots. Put the local
    // flames first, leaving at least one ray for other lights.
    var local = vec4<f32>(0.0);
    let close_view = temporal && away < 18.0;
    if !quick && (lamps > budget || (close_view && lamps > 1u)) {
        local = local_emitters(position + face * 0.05);
    }
    let clear_group = local.w < 0.0 && local.z > 0.0;
    // Small groups already fit. Read their sampling flag without
    // inserting a second copy of the torches into the ray list.
    var group = select(0u, u32(max(-local.w, 0.0)), lamps > budget - 3u);
    let keep_flame = group != 0u;
    let extra = countOneBits(group) + u32(local.w > 0.0 && lamps > budget);
    var limit = budget;
    var reserved = 0u;
    for (var i = 0u; i < min(list.y, 24u) + extra; i++) {
        var lamp: LocalLamp;
        if i < extra {
            if keep_flame {
                let slot = firstTrailingBit(group);
                group &= group - 1u;
                lamp.position = torch_center(u32(local.x), slot);
                lamp.level = local_reach(M_RED_TORCH);
                lamp.color = horizon_decode(local_tint(M_RED_TORCH));
            } else {
                lamp.position = local.xyz + (local_corner() - frame.camera_position);
                lamp.level = local_reach(u32(local.w));
                lamp.color = horizon_decode(local_tint(u32(local.w)));
            }
        } else {
            let candidate = ray_light(ray_light_at(list.x + i - extra));
            lamp = LocalLamp(candidate.position, candidate.level, candidate.color);
            if is_shaft(candidate.material) { continue; }
            if keep_flame && candidate.material == M_RED_TORCH { continue; }
            if !keep_flame && extra != 0u {
                let center = local.xyz + (local_corner() - frame.camera_position);
                if distance(lamp.position, center) < 0.1 { continue; }
            }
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
        let next = Candidate(lamp.position, pool * beam_weight(turned, soft), color, telling(color, lamp.level), there, spread);
        if quick {
            let weight = next.weight * confidence;
            total_weight += weight;
            if weight > best[0].weight {
                best[0] = next;
                best[0].weight = weight;
            }
            continue;
        }
        if next.weight <= 0.001 { continue; }
        if i < extra {
            reserved += 1u;
            if keep_flame && close_view {
                limit = max(extra + 1u, limit - min(limit, 3u));
            }
        }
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
    if quick { return quick_lamps(position, face, level, worth, list.y, best[0], glow, total_weight, strongest); }
    if strongest <= 0.0 { return only_shafts(shafts, level); }

    let dice = flame_sample(vec2<u32>(screen * frame.resolution));
    let start = position + select(face * 0.02, BLACK, soft > 0.6);
    var hue = vec4<f32>(0.0);
    var whole = 0.0;
    var sampled = 0.0;
    var torch_light = 0.0;
    var visible = BLACK;
    var radial = 0.0;
    var peak = 0.0;
    // Several redstone torches next to a plant may take more than its budget.
    var spare = budget - min(count, budget);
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
    var found = f32(keep_flame && reserved > 0u);
    for (var k = 0u; k < count; k += 1u) {
        let one = best[k];
        sampled += one.weight;
        var origin = start;
        // The shadow of a leaf or a blade of grass would fall on itself, so the ray starts in front of it.
        if soft > 0.6 { origin += normalize(one.center - position) * min(0.9, distance(one.center, position) * 0.5); }
        let offset = select(vec3<f32>(0.5), fract(dice + f32(k) * NEXT_LAMP), temporal);
        // Spend unused rays on the extent of a nearby flame. Sample
        // different heights so the base of a torch casts a penumbra.
        // A redstone flame still lights the floor past four blocks.
        // Dropping to one sample there draws a ring behind a fence.
        let close = away < 18.0 && (one.spread > 1.0 || distance(origin, one.center) < 4.0);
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
        let more = min(spare, select(u32(partial), 3u, close || overlap));
        spare -= more;
        // A moving entity can still cover part of an unobstructed flame.
        // Leave the spare-ray allocation of the other lamps unchanged.
        let pair = clear_group && count > 1u && one.spread > 1.0;
        let taps = 1u + select(more, min(more, 1u), pair);
        var hits = 0.0;
        for (var j = 0u; j < taps; j += 1u) {
            let at = fract(offset + f32(j) * vec3<f32>(0.618, 1.0 / f32(taps), 0.414));
            if sees_lamp(origin, one.center, (at - 0.5) * one.spread + 0.5) { hits += 1.0; }
        }
        if hits > 0.0 {
            let weight = one.weight * (hits / f32(taps));
            if k < reserved { found = max(found, smoothstep(0.0, 0.04, weight)); }
            // Combine the visible contributions before taking the square root,
            // as in the light volume. Picking the brightest leaves a crease.
            radial += one.level * one.level * (hits / f32(taps)) * smoothstep(0.001, 0.012, weight);
            peak = max(peak, weight);
            visible += one.color * weight * one.telling;
            hue += vec4<f32>(lamp_hue(one.color, 1.0), 1.0) * weight * one.telling;
            whole += weight;
            if keep_flame && k < reserved { torch_light += weight; }
        }
    }
    // Two lamps are nearly twice as bright as one, so each has its shadow, but ten don't burn a white floor out.
    var direct = BLACK;
    if whole > 0.0 {
        // Estimate the dimmer lights from the visible fraction of the strongest.
        // Cap their contribution so a cluster behind a wall cannot amplify one torch.
        let visible_share = whole / sampled;
        // Every reserved flame was traced. Only extrapolate the rest.
        let gain = min(total_weight / sampled, 1.0 + visible_share * visible_share);
        let energy = torch_light + (whole - torch_light) * gain;
        direct = hue.rgb / hue.a * MOST * (1.0 - exp(-1.3 * energy / MOST));
    }
    // Light that no lamp in the list explains comes from lava or from something the mod draws. It has no shadow.
    // Next to a shaft a weak lamp keeps its own small pool and doesn't tint the daylight.
    let by_shaft = shafts.strongest * shafts.strongest / (shafts.strongest * shafts.strongest + strongest * strongest);
    // At the end of the last lamp's reach the rays hand over to the plain light bit by bit.
    let known = max(strongest, shafts.strongest);
    let explained = fade_out(mix(0.12, 0.30, by_shaft), mix(0.35, 0.60, by_shaft), level - known) * smoothstep(0.0, 0.2, known);
    radial = mix(level, sqrt(min(radial, 1.0)), smoothstep(0.001, 0.008, whole));
    radial = mix(radial, min(level, 0.62), by_shaft);
    let indirect = select(FLAME, glow.rgb / max(glow.w, 1e-4), glow.w > 1e-4);
    let reflected = mix(indirect, visible / max(hue.a, 1e-4), smoothstep(0.0, 0.025, whole));
    let bounce = mix(reflected, shafts.hue, by_shaft);
    // Where a visible torch just enters the list, blend out the screen
    // estimate gradually. A hard switch draws the cutoff across the wall.
    // A list that is not full holds every light in reach, so no more can be missing than the lights without a ray.
    let missed = (1.0 - found) * missing_light(total_weight, sampled, whole, cutoff, peak, lamps);
    return Traced(direct + shafts.light, bounce, explained * mix(fades, 1.0, by_shaft), missed, radial);
}
