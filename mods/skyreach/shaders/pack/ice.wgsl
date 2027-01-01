// Ice of the frozen bay and of the floes, seen from above under the open sky. The texture of the game repeats in every
// block, which shows badly on a sheet a thousand blocks wide, so here the ice gets the marks real ice has: clear ice with
// the dark sea under it, cracks and bubbles frozen inside, and snow the wind has laid down in drifts. All of it is drawn in
// the texels of the game. Only the snow cover depends on the sky reaching the ice.

// The colours of ice. As in material.wgsl, they are constants to save room in the stage.
const FLOE_SHALLOW: vec3<f32> = vec3<f32>(0.26, 0.53, 0.64);
const FLOE_DEEP: vec3<f32> = vec3<f32>(0.05, 0.23, 0.32);
const FLOE_EDGE: vec3<f32> = vec3<f32>(0.56, 0.78, 0.84);
const CAVE_ICE: vec3<f32> = vec3<f32>(0.10, 0.28, 0.39);
const BELOW_BARE: vec3<f32> = vec3<f32>(0.62, 1.15, 1.25);
const BELOW_SNOW: vec3<f32> = vec3<f32>(0.20, 0.42, 0.52);
const SUNK_CLEAR: vec3<f32> = vec3<f32>(0.12, 0.39, 0.53);
const SUNK_FROST: vec3<f32> = vec3<f32>(0.53, 0.84, 0.93);
const SUNK_CRACK: vec3<f32> = vec3<f32>(0.90, 1.12, 1.16);
const SHEET_CLEAR: vec3<f32> = vec3<f32>(0.020, 0.075, 0.105);
const SHEET_MILKY: vec3<f32> = vec3<f32>(0.13, 0.27, 0.34);
const SHEET_IN_CAVE: vec3<f32> = vec3<f32>(0.025, 0.068, 0.09);
const SHEET_CRACK: vec3<f32> = vec3<f32>(0.62, 0.76, 0.83);
const THIN_SNOW: vec3<f32> = vec3<f32>(0.56, 0.68, 0.79);
const THICK_SNOW: vec3<f32> = vec3<f32>(0.80, 0.84, 0.89);
const TIP_DARK: vec3<f32> = vec3<f32>(0.13, 0.34, 0.43);
const TIP_PALE: vec3<f32> = vec3<f32>(0.70, 0.92, 0.98);
const LAMP_ICE: vec3<f32> = vec3<f32>(0.54, 0.83, 0.92);
const ECHO_DEEP: vec3<f32> = vec3<f32>(0.20, 0.31, 0.60);
const ECHO_PALE: vec3<f32> = vec3<f32>(0.90, 1.05, 1.20);
const ECHO_LIGHT: vec3<f32> = vec3<f32>(0.16, 0.62, 1.0);

struct Ice {
    color: vec3<f32>,
    alpha: f32,
    // How much snow hides the surface, 0-1. Snow mirrors nothing.
    snow: f32,
    // Slight unevenness of the bare surface.
    slope: vec2<f32>,
}

const CRACK_ALONG: vec2<f32> = vec2<f32>(0.83, 0.56);
const CRACK_ACROSS: vec2<f32> = vec2<f32>(-0.56, 0.83);

// Cracks: the borders between the cells of random points (Worley, 1996), which is how a sheet under tension breaks. Not
// every border has given way, and `wander` keeps them from being straight. `width` is in blocks.
fn cracks(at: vec2<f32>, size: f32, width: f32, broken: f32) -> f32 {
    let wander = textureSampleLevel(noise, noise_sampler, at / (size * 7.0), 0.0).rg - 0.5;
    // Longer than wide, so that long lines run through the sheet and short ones join them.
    let q = vec2<f32>(dot(at, CRACK_ALONG), dot(at, CRACK_ACROSS) * 1.7) / size + wander * 0.22;
    let home = floor(q);
    var first = vec2<f32>(9.0);
    var second = vec2<f32>(9.0);
    var one = vec2<f32>(0.0);
    var two = vec2<f32>(0.0);
    for (var i = 0; i < 9; i += 1) {
        let cell = home + vec2<f32>(f32(i % 3 - 1), f32(i / 3 - 1));
        let point = cell + 0.15 + 0.7 * hash33(vec3<f32>(cell, size)).xy - q;
        let far = dot(point, point);
        if far < first.x {
            second = first; two = one;
            first = vec2<f32>(far); one = point;
        } else if far < second.x {
            second = vec2<f32>(far); two = point;
        }
    }
    let border = dot(0.5 * (one + two), normalize(two - one)) * size * 0.75;
    // Both sides of a border agree on whether it is broken.
    let whole = hash21(floor((q + 0.5 * (one + two)) * 1.3) + size);
    let grown = textureSampleLevel(noise, noise_sampler, at / (size * 6.0) + 0.21, 0.0).g;
    return smoothstep(width, width * 0.2, border) * smoothstep(broken + 0.12, broken - 0.12, whole * 0.60 + grown * 0.50);
}

const FLOE_STRIPES: vec2<f32> = vec2<f32>(0.06, 0.15);

// The side of a floe: what the sun leaves of its light after a way through ice. Deeper is darker, the edge on top is
// frosted. The light of the sky adds the blue, so the ice itself leans towards green.
fn floe_side(input: MaterialInput, sky: f32) -> vec3<f32> {
    let down = saturate(SEA_LEVEL - world(input.position).y);
    let own = luma(input.albedo.rgb) / 0.45;
    let deep = mix(FLOE_SHALLOW, FLOE_DEEP, sqrt(down)) * mix(1.0, own, 0.5);
    let frosted = mix(deep, FLOE_EDGE, smoothstep(0.22, 0.10, down) * 0.5);
    let p = world(input.position);
    let plane = select(p.xy, p.zy, abs(input.normal.x) > 0.5);
    let veins = textureSampleLevel(noise, noise_sampler, plane * FLOE_STRIPES, 0.0).g;
    return mix(CAVE_ICE * (0.72 + veins * 0.60), frosted, sky);
}

// How high the snow lies on the ice; below 0 it is bare. Drifts are long along the wind that brought them.
fn snow_height(at: vec2<f32>) -> f32 {
    let along = dot(at, WAVE_WIND);
    let across = dot(at, vec2<f32>(-WAVE_WIND.y, WAVE_WIND.x));
    let wide = textureSampleLevel(noise, noise_sampler, vec2<f32>(along / 190.0, across / 83.0), 0.0).r;
    let drifts = textureSampleLevel(noise, noise_sampler, vec2<f32>(along / 43.0, across / 12.0) + wide * 0.35, 0.0).r;
    let ridges = textureSampleLevel(noise, noise_sampler, vec2<f32>(along / 9.0, across / 2.6), 0.0).g;
    return wide * 0.55 + drifts * 0.50 + (ridges - 0.5) * 0.10 + climate[C_WEATHER].x * 0.10 - 0.60;
}

// Texels of the game close by, but none smaller than a pixel far away, where they would only flicker.
fn ice_texel(at: vec2<f32>, distance: f32) -> vec2<f32> {
    return mix((floor(at * 16.0) + 0.5) / 16.0, at, smoothstep(14.0, 34.0, distance));
}

// The underside seen from air, for example below an overhanging shelf.
fn floe_below(input: MaterialInput) -> vec3<f32> {
    let height = snow_height(ice_texel(world(input.position).xz, length(input.position)));
    return mix(BELOW_BARE, BELOW_SNOW, smoothstep(-0.02, 0.06, height));
}

// Water and ice have very similar refractive indices. Light diffuses through
// the sheet here, with the same fractures and snow cover as on its upper face.
fn submerged_ice(input: MaterialInput, view: vec3<f32>, distance: f32, sky: f32) -> vec3<f32> {
    let p = world(input.position).xz;
    let pixel = 2.0 * distance / (abs(frame.projection[1][1]) * frame.resolution.y * max(-view.y, 0.035));
    let grain = snow_noise(p / 37.0 + 0.37).r;
    let frost = smoothstep(0.35, 0.95, grain);
    let snow = smoothstep(-0.02, 0.07, snow_height(p)) * sky;
    var base = mix(SUNK_CLEAR, SUNK_FROST, frost);
    if pixel < 0.20 {
        let width = 0.026 + pixel;
        let fade = (0.026 / width) * (1.0 - smoothstep(0.06, 0.20, pixel));
        let line = cracks(p, 9.7, width, 0.62);
        let vein = cracks(p + 31.0, 3.4, width * 0.7, 0.46);
        let air = bubbles(p, vec2<f32>(0.0)) * (1.0 - smoothstep(0.008, 0.032, pixel));
        let white = max(max(line, vein * 0.52), air * 0.72) * fade;
        base = mix(base, SUNK_CRACK, white);
    }
    return base * (1.0 - 0.48 * snow) * mix(0.72, 1.0, saturate(-view.y));
}

const NEXT_BUBBLES: vec2<f32> = vec2<f32>(0.33, 0.61);

// Bubbles that froze on their way up: small pale discs, crowded in a few places. `shift` is how far the view moves aside
// for every block it goes down.
fn bubbles(at: vec2<f32>, shift: vec2<f32>) -> f32 {
    let crowd = smoothstep(0.62, 0.90, textureSampleLevel(noise, noise_sampler, at / 9.0, 0.0).g);
    if crowd <= 0.0 { return 0.0; }
    var sum = 0.0;
    for (var i = 0u; i < 3u; i += 1u) {
        let below = 0.10 + 0.22 * f32(i);
        // Stagger the layers even at normal incidence. Otherwise the three
        // centres crowd into the same spot in each cell and form visible rows.
        let q = (at + shift * below) * (8.5 + 0.73 * f32(i)) + NEXT_BUBBLES * f32(i);
        let chance = hash33(vec3<f32>(floor(q), f32(i) + 3.0));
        let radius = 0.045 + 0.21 * chance.z * chance.z;
        let far = length(fract(q) - 0.5 - (chance.xy - 0.5) * (0.98 - 2.0 * radius));
        // Light catches their rims.
        let disc = smoothstep(radius, radius * 0.5, far) * (0.70 + 0.30 * smoothstep(radius * 0.4, radius * 0.9, far));
        let seed = fract(chance.x * 17.0 + chance.y * 11.0);
        sum = max(sum, disc * smoothstep(0.95 - 0.42 * crowd, 1.0, seed) * crowd * (1.0 - 0.25 * f32(i)));
    }
    return sum;
}

fn ice_sheet(input: MaterialInput, view: vec3<f32>, normal: vec3<f32>, sky: f32) -> Ice {
    let p = world(input.position).xz;
    let distance = length(input.position);
    let texel = ice_texel(p, distance);
    let close = smoothstep(34.0, 14.0, distance);

    // What is frozen in moves against the surface as you walk past.
    let inward = refract(-view, normal, 0.76);
    let shift = inward.xz / max(-inward.y, 0.2);
    let milky = smoothstep(0.45, 0.95, textureSampleLevel(noise, noise_sampler, p / 37.0 + 0.37, 0.0).r);
    var line = 0.0;
    var dots = 0.0;
    if distance < 90.0 {
        // Never thinner than a pixel, but paler instead.
        let pixel = distance * 0.0016 / max(view.y, 0.06);
        let wide = 0.030 + pixel;
        let fade = 0.030 / wide * smoothstep(90.0, 45.0, distance);
        line = cracks(p + shift * 0.05, 9.7, wide, 0.62) * (0.35 + 0.65 * fade);
        // A crack goes down as a pale sheet, seen from the side.
        line = max(line, cracks(p + shift * 0.30, 9.7, 0.20 + pixel, 0.62) * 0.26 * fade);
        line = max(line, cracks(p + shift * 0.20 + 31.0, 3.4, wide * 0.6, 0.46) * 0.50 * fade);
        dots = bubbles(p, shift) * close;
    }

    var ice: Ice;
    ice.color = mix(SHEET_CLEAR, SHEET_MILKY, milky);
    ice.alpha = mix(0.34, 0.62, milky);
    // Keep the crystal structure continuous at a cave entrance. Only the tint and drift depth change.
    ice.color += SHEET_IN_CAVE * (1.0 - sky);
    let pale = max(line, dots * 0.5);
    ice.color = mix(ice.color, SHEET_CRACK, pale * 0.85);
    ice.alpha = mix(ice.alpha, 0.92, pale);

    // One kind of snow: thin at its edge, where the ice still darkens it, thick and white a step further in.
    let height = snow_height(texel);
    ice.snow = sky * smoothstep(0.0, 0.012 + 0.0009 * distance, height);
    let thick = smoothstep(0.0, 0.075, height);
    // The side of a drift that faces the light is brighter.
    let from_light = normalize(climate[C_LIGHT_FROM].xz + vec2<f32>(1e-4, 0.0));
    let relief = clamp((height - snow_height(texel + from_light * 0.19)) * 9.0, -1.0, 1.0);
    let grain = (hash21(floor(p * 16.0)) - 0.5) * 0.05 * close;
    let white = mix(THIN_SNOW, THICK_SNOW, thick) * (1.0 + 0.16 * relief + grain);
    ice.color = mix(ice.color, white, ice.snow);
    ice.alpha = mix(ice.alpha, 1.0, ice.snow);
    let bump = textureSampleLevel(noise, noise_sampler, p / 17.0, 0.0).rg - 0.5;
    ice.slope = bump * 0.020;
    return ice;
}

// The crystal sprite grows from its bottom edge on all six faces. On a
// multi-block icicle, measure from the support, or both supports for joined tips.
fn ice_point(id: u32, position: vec3<f32>, normal: vec3<f32>, tangent: vec4<f32>,
             value: f32, base: vec3<f32>) -> vec3<f32> {
    let p = world(position);
    let down = cross(normal, tangent.xyz) * tangent.w;
    var progress = saturate(0.5 - dot(fract(p) - 0.5, down));
    if id == M_ICICLE {
        // The narrow fringe around the root lies just inside the cell.
        let span = surface_data(floor(p - normal * 0.002)) >> 20u;
        let below = f32(span & 7u) + fract(p.y);
        let above = f32((span >> 4u) & 7u) + 1.0 - fract(p.y);
        let supports = span & 0x88u;
        var root = select(above, below, supports == 8u);
        if supports == 0x88u { root = 2.0 * min(above, below); }
        progress = root / (below + above);
        // The short fringe has its own tips even on a long icicle.
        if max(abs(normal.x), abs(normal.z)) > 0.99 {
            let rising = supports == 8u || (supports == 0x88u && below < above);
            progress = select(1.0 - fract(p.y), fract(p.y), rising);
        }
        progress = mix(progress, 0.5, smoothstep(20.0, 30.0, length(position)));
    }
    let facet = smoothstep(0.28, 0.88, value);
    let tip = mix(TIP_DARK, TIP_PALE, facet);
    // Fine highlights appear just past the joint, before the tip turns pale.
    let detail = smoothstep(0.01, 0.24, progress);
    return mix(base, tip, 0.24 * detail + 0.76 * smoothstep(0.08, 0.84, progress));
}

// A crossed crystal catches the warm light on both diagonal faces.
// Keep the blue of the ice while retaining the brightness of that light.
fn crystal_light(light: vec3<f32>) -> vec3<f32> {
    let warm = smoothstep(0.0, 0.05, light.r - light.b);
    return mix(light, vec3<f32>(luma(light)), 0.9 * warm);
}

fn crystal_glint(albedo: vec3<f32>, emission: f32) -> vec3<f32> {
    let tip = smoothstep(0.23, 0.65, luma(albedo));
    return albedo * tip * emission * climate[C_LOW_SHAPE].z * 0.12;
}

const SEAM_BITS: vec3<u32> = vec3<u32>(1u, 2u, 4u);

// Only fade at a seam to another kind of ice. Ignore the axis normal to
// this face so that solid backing ice cannot wash out the whole face.
fn seam_depth(mask: u32, at: vec3<f32>, normal: vec3<f32>) -> f32 {
    let far = vec3<f32>(1.0);
    let lo = select(far, at, (SEAM_BITS & vec3<u32>(mask)) != vec3<u32>(0u));
    let hi = select(far, far - at, (SEAM_BITS & vec3<u32>(mask >> 3u)) != vec3<u32>(0u));
    let gap = max(abs(normal), min(lo, hi));
    return smoothstep(0.0, 0.28, min(gap.x, min(gap.y, gap.z)));
}

const STRATA: vec2<f32> = vec2<f32>(0.12, 0.26);

// World-space bands run across adjoining faces. Alpha carries the emissive fraction for the lamp.
fn mineral_ice(input: MaterialInput, base: vec3<f32>, snow: f32, distance: f32) -> vec4<f32> {
    let p = world(input.position);
    let cell = floor(p - input.normal * 0.01);
    let seams = surface_data(cell) >> 20u;
    let edge = seam_depth(seams, p - cell, input.normal);
    let near = 1.0 - smoothstep(18.0, 28.0, distance);
    let q = (floor(p * 16.0) + 0.5) / 16.0;
    let plane = vec2<f32>(q.x - q.z * 0.77, q.y + q.x * 0.36 + q.z * 0.42);
    let strata = snow_noise(plane * STRATA).rg;
    let detail = 1.0 - smoothstep(12.0, 34.0, distance);
    let band = smoothstep(0.35, 0.68, strata.g * 0.7 + strata.r * 0.3);
    if input.material == M_CALCITE {
        // Only a calcite face that meets ice picks up a frosted margin.
        let frost = (1.0 - edge) * (0.62 + 0.35 * band) * near;
        return vec4<f32>(mix(base, CAVE_ICE, frost), 0.0);
    }
    let value = luma(input.albedo.rgb);
    // Only the light in the lamp comes here. The ice around them is ordinary ice.
    let shard = mix(0.72, smoothstep(0.30, 0.95, value), detail);
    let core = (1.0 - snow) * (0.75 + 0.25 * band) * (0.16 + 0.84 * shard);
    let mineral = mix(base, LAMP_ICE, core * 0.64);
    return vec4<f32>(mineral, core);
}

// Echo ice is clear and dark. Its veins lie at several depths and move against the surface as you walk past. Now and then a
// wave runs through it and the veins light up on its way, like the echo that comes back when you knock on the ice.
struct Echo {
    color: vec3<f32>,
    // Light of the wave. It needs no lamp nearby.
    glow: vec3<f32>,
}

// Three crests, one behind the other, that spread from points in the ice. The points nearest to `p` on both sides of
// every axis are enough, because a wave has died down before it gets further than that.
fn echo_wave(p: vec3<f32>) -> f32 {
    if reduced_flashing { return 0.0; }
    let size = 8.0;
    let home = floor(p / size - 0.5);
    var sum = 0.0;
    for (var i = 0u; i < 8u; i += 1u) {
        let cell = home + vec3<f32>(f32(i & 1u), f32((i >> 1u) & 1u), f32(i >> 2u));
        let own = hash33(cell + 0.37);
        let far = length(p - (cell + 0.5) * size - (own - 0.5) * 2.0);
        let pause = 12.0 + 8.0 * own.y;
        let front = fract(frame.time / pause + own.z) * pause * 1.7;
        let behind = front - far;
        let crests = exp(-20.0 * behind * behind) + 0.55 * exp(-20.0 * (behind - 0.8) * (behind - 0.8))
            + 0.28 * exp(-20.0 * (behind - 1.6) * (behind - 1.6));
        sum += crests * smoothstep(7.0, 2.5, far);
    }
    return min(sum, 1.0);
}

// Thin lines where smooth noise crosses its middle, with gaps.
fn echo_veins(at: vec2<f32>, width: f32) -> f32 {
    let n = snow_noise(at).rg;
    return smoothstep(width, width * 0.25, abs(n.r - 0.5)) * smoothstep(0.38, 0.58, n.g);
}

// How far it is on this face to the nearest ordinary ice, in blocks: beside the face or across a corner, where the wall
// meets the floor and the ceiling. `word` comes from `ice_corners` and the seams in lamps_collect.wgsl.
fn echo_gap(word: u32, at: vec3<f32>, normal: vec3<f32>) -> f32 {
    let own = select(select(2u, 1u, abs(normal.y) > 0.5), 0u, abs(normal.x) > 0.5);
    let side = select(0u, 1u, normal[own] > 0.0);
    let seams = word >> 20u;
    var gap = 1.0;
    for (var i = 1u; i < 3u; i += 1u) {
        let axis = (own + i) % 3u;
        // The bits of the corners below and above on this axis.
        let low = select(axis * 4u + side * 2u, own * 4u + side, i == 1u);
        let high = low + select(1u, 2u, i == 1u);
        if (((seams >> axis) | (word >> low)) & 1u) != 0u { gap = min(gap, at[axis]); }
        if (((seams >> (axis + 3u)) | (word >> high)) & 1u) != 0u { gap = min(gap, 1.0 - at[axis]); }
    }
    return gap;
}

// How deep the three layers of veins lie, and how strong each of them is.
const ECHO_DEPTHS = array<f32, 3>(0.06, 0.40, 1.0);
const ECHO_SHARES = array<f32, 3>(0.85, 0.50, 0.26);

fn echo_ice(input: MaterialInput, base: vec3<f32>, view: vec3<f32>, snow: f32, distance: f32) -> Echo {
    let p = world(input.position);
    let normal = input.normal;
    let cell = floor(p - normal * 0.01);
    let near = 1.0 - smoothstep(18.0, 28.0, distance);
    let detail = 1.0 - smoothstep(14.0, 40.0, distance);
    let q = (floor(p * 16.0) + 0.5) / 16.0;
    // It passes into the ordinary ice around it, further in some places than in others.
    let face = select(select(q.xy, q.zy, abs(normal.x) > 0.5), q.xz, abs(normal.y) > 0.5);
    let uneven = snow_noise(face / 9.0).r * 0.7 + snow_noise(face / 2.7).g * 0.3;
    let gap = echo_gap(surface_data(cell), p - cell, normal);
    let inside = mix(1.0, smoothstep(0.0, 0.62, gap + (0.5 - uneven) * 0.7 * smoothstep(0.0, 0.2, gap)), near) * (1.0 - snow);
    let refracted = refract(-view, normal, 0.76);
    let inward = refracted / max(-dot(refracted, normal), 0.35);
    var veins = 0.0;
    var milk = 0.0;
    for (var i = 0u; i < 3u; i += 1u) {
        let down = ECHO_DEPTHS[i];
        let there = floor((q + inward * down) * 16.0) / 16.0;
        let plane = select(select(there.xy, there.zy, abs(normal.x) > 0.5), there.xz, abs(normal.y) > 0.5);
        // Longer along the grain of the ice than across it.
        let along = vec2<f32>(plane.x + plane.y, (plane.y - plane.x) * 2.1) + f32(i) * 7.3;
        veins = max(veins, echo_veins(along / 19.0, 0.030 + 0.022 * f32(i)) * ECHO_SHARES[i]);
        milk += snow_noise(along / 47.0).g * 0.333;
    }
    // The sprite has the short scratches and the frozen ripples.
    let scratch = smoothstep(0.22, 0.60, luma(input.albedo.rgb)) * 0.62;
    let pale = max(veins, scratch) * detail;

    let deep = base * ECHO_DEEP * mix(0.65, 1.35, smoothstep(0.35, 0.65, milk));
    var echo: Echo;
    echo.color = mix(base, mix(deep, base * ECHO_PALE, pale), inside * 0.94);
    echo.glow = ECHO_LIGHT * echo_wave(q) * (0.10 + 0.90 * pale) * inside;
    return echo;
}
