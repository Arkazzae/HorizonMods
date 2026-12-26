// Shadows of lamps, for graphics cards that trace rays. Horizon lists the blocks that give off light near a place; a ray
// goes to the ones that matter most there, and to one of the others, picked by chance and averaged over the frames.

override lamp_shadows: u32 = 1u;

// Half the width of a flame: what makes the edge of a shadow soft.
const FLAME_SIZE: f32 = 0.17;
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
    return reach <= 0.0 || !trace_any_layers(start, to, reach, RAY_SOLID | RAY_ENTITY);
}

struct Candidate { center: vec3<f32>, weight: f32, color: vec3<f32>, telling: f32 }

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
    let known = quick_worth * smoothstep(QUICK_END, QUICK_FADE, away);
    if known <= 0.0 || level <= 0.0 { return NO_RAYS; }
    let list = ray_lights_near(position + face * 0.05);
    if list.y == 0u { return NO_RAYS; }
    var best = vec4<f32>(0.0);
    var best_color = vec4<f32>(0.0);
    var around = vec4<f32>(0.0);
    var hue = vec4<f32>(0.0);
    var whole = 0.0;
    var strongest = 0.0;
    for (var i = 0u; i < min(list.y, 24u); i += 1u) {
        let lamp = ray_light(ray_light_at(list.x + i));
        let way = lamp.position - position;
        let far = length(way);
        // No ray asks whether a wall hides the lamp, but there the game's own light is lower than the lamp would make it.
        let there = min(saturate((lamp.level - far * 1.12) / 15.0), level + 0.14);
        if there <= 0.0 { continue; }
        strongest = max(strongest, there);
        let plain = all(lamp.color > vec3<f32>(0.99));
        let color = select(lamp.color / max(max(lamp.color.r, lamp.color.g), max(lamp.color.b, 1e-3)), FLAME, plain);
        let tint = vec4<f32>(color, 1.0) * lamp_pool(there) * telling(color, lamp.level);
        around += tint;
        let turned = saturate((dot(normal, way) / max(far, 0.1) + soft) / (1.0 + soft));
        if turned <= 0.0 { continue; }
        let weight = lamp_pool(there) * (0.08 + 0.92 * turned);
        let tinted = tint * (0.08 + 0.92 * turned);
        hue += tinted;
        whole += weight;
        if weight > best.w {
            best = vec4<f32>(lamp.position, weight);
            best_color = tinted;
        }
    }
    if strongest <= 0.0 { return NO_RAYS; }
    if best.w > 0.004 && !sees_lamp(position + face * 0.02, best.xyz, vec3<f32>(0.5)) {
        hue -= best_color;
        whole -= best.w;
    }
    var direct = vec3<f32>(0.0);
    if whole > 1e-4 { direct = lamp_hue(hue.rgb / max(hue.a, 1e-4), 1.0) * MOST * (1.0 - exp(-1.3 * whole / MOST)); }
    return Traced(direct, around.rgb / max(around.a, 1e-4), known * (1.0 - smoothstep(0.12, 0.35, level - strongest)));
}

fn traced_lamps(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, screen: vec2<f32>) -> Traced {
    let away = length(position);
    if lamp_shadows == 0u || frame.has_ray_tracing == 0u || away >= select(RAYS_END, QUICK_END, quick) { return NO_RAYS; }
    if quick { return quick_lamps(position, face, normal, level, soft, away); }
    let list = ray_lights_near(position + face * 0.05);
    if list.y == 0u { return NO_RAYS; }

    let grain = moving_noise(screen * frame.resolution);
    let steady_rays = select(2u, 4u, lamp_shadows > 1u);
    var best: array<Candidate, 4>;
    var other = Candidate(vec3<f32>(0.0), 0.0, vec3<f32>(0.0), 0.0);
    var others = 0.0;
    var chance = fract(grain * 5.37 + 0.13);
    var strongest = 0.0;
    var glow = vec4<f32>(0.0);
    for (var i = 0u; i < min(list.y, 24u); i += 1u) {
        let lamp = ray_light(ray_light_at(list.x + i));
        let way = lamp.position - position;
        let far = length(way);
        let there = saturate((lamp.level - far * 1.12) / 15.0);
        if there <= 0.0 { continue; }
        let pool = lamp_pool(there);
        strongest = max(strongest, there);
        // A block that the table of lights doesn't know burns like a lantern.
        let plain = all(lamp.color > vec3<f32>(0.99));
        let color = select(lamp.color / max(max(lamp.color.r, lamp.color.g), max(lamp.color.b, 1e-3)), FLAME, plain);
        glow += vec4<f32>(color, 1.0) * pool * telling(color, lamp.level);
        let turned = saturate((dot(normal, way) / max(far, 0.1) + soft) / (1.0 + soft));
        var next = Candidate(lamp.position, pool * (0.08 + 0.92 * turned), color, telling(color, lamp.level));
        if dot(normal, way) <= 0.0 && soft <= 0.0 { continue; }
        // The strongest stay in order, what falls out of them goes to the lot.
        for (var k = 0u; k < steady_rays; k += 1u) {
            if next.weight > best[k].weight {
                let fallen = best[k];
                best[k] = next;
                next = fallen;
            }
        }
        if next.weight <= 0.0 { continue; }
        others += next.weight;
        let odds = next.weight / others;
        if chance < odds {
            other = next;
            chance = chance / odds;
        } else {
            chance = (chance - odds) / max(1.0 - odds, 1e-4);
        }
    }
    if glow.w <= 0.0 { return NO_RAYS; }

    let dice = select(vec3<f32>(0.5), vec3<f32>(grain, fract(grain * 7.13 + 0.31), fract(grain * 3.71 + 0.67)), temporal);
    let start = position + select(face * 0.02, vec3<f32>(0.0), soft > 0.6);
    var hue = vec4<f32>(0.0);
    var whole = 0.0;
    for (var k = 0u; k <= steady_rays; k += 1u) {
        var one = other;
        one.weight = others;
        if k < steady_rays { one = best[k]; }
        // Too faint to see whether it is there.
        if one.weight <= 0.004 { continue; }
        var origin = start;
        // The shadow of a leaf or a blade of grass would fall on itself, so the ray starts in front of it.
        if soft > 0.6 { origin += normalize(one.center - position) * min(0.9, distance(one.center, position) * 0.5); }
        if sees_lamp(origin, one.center, fract(dice + f32(k) * vec3<f32>(0.38, 0.72, 0.55))) {
            hue += vec4<f32>(lamp_hue(one.color, 1.0), 1.0) * one.weight * one.telling;
            whole += one.weight;
        }
    }
    // Two lamps are nearly twice as bright as one, so each has its shadow, but ten don't burn a white floor out.
    var direct = vec3<f32>(0.0);
    if whole > 0.0 { direct = hue.rgb / hue.a * MOST * (1.0 - exp(-1.3 * whole / MOST)); }
    // Light that no lamp in the list explains comes from lava or from something the mod draws. It has no shadow.
    let explained = 1.0 - smoothstep(0.12, 0.35, level - strongest);
    return Traced(direct, glow.rgb / glow.w, explained * smoothstep(RAYS_END, RAYS_FADE, away));
}
