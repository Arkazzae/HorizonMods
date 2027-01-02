// How a surface is lit. Used by the terrain and by entities, so a mob standing in the snow matches the snow.
// The sum is lamps, the light of the ground and the sky, and the sun, times the colour of the surface.

override shadows: bool = true;
override shadow_softness: u32 = 1u;
override lamp_relief: bool = true;

// The lamps in the ceiling of the Inner Earth stand in for a sun there.
const CEILING_FROM: vec3<f32> = vec3<f32>(0.520, 0.720, 0.460);
// No light at all. WHITE is in stained.wgsl.
const BLACK: vec3<f32> = vec3<f32>(0.0);

// Weak flames lose their last few levels quickly. Let their light spread
// across a diagonal before it fades, even where block light is quantized.
fn radial_level(lamp: f32, distance: f32) -> f32 {
    let slope = mix(0.86, 1.0, smoothstep(7.0, 14.0, lamp * 15.0));
    return max(0.0, lamp - distance * slope / 15.0);
}

// What the glands and the acid of a brood nest shine with. Paler than they are, so that violet flesh stays violet.
const NEST_LIGHT: vec3<f32> = vec3<f32>(0.87, 1.0, 0.48);

// 1 on the flesh and the shells of a nest, wherever the camera is.
var<private> of_the_nest: f32 = 0.0;

fn in_a_nest() -> f32 { return max(climate[C_NEST_FROM].w, of_the_nest); }

// The colours of the engine come through walls, and lava often lies right behind those of a brood nest.
fn without_lava(color: vec3<f32>) -> vec3<f32> {
    return mix(color, NEST_LIGHT, in_a_nest() * smoothstep(0.04, 0.30, color.r - color.g));
}

// Horizon can omit sections outside its fixed height window. Use a
// measured colour only when the volume actually covers the surface.
fn lamp_color(position: vec3<f32>) -> vec4<f32> {
    let known = block_light_color(position);
    let color = known.rgb / max(max(known.r, known.g), max(known.b, 0.08));
    return vec4<f32>(without_lava(color), max(smoothstep(0.02, 0.45, known.a), in_a_nest()));
}

// The lamp whose light a place gets, where that can be told.
struct Source {
    color: vec3<f32>,
    // The light there would be if it fell off evenly to all sides, 0-1.
    level: f32,
    // How much the surface faces the lamp, 0-1.
    turned: f32,
    // How sure it is that the light comes from there and nowhere else.
    share: f32,
    // Fraction hidden at full local resolution. Apply after falloff so
    // fading the probe cannot change the shape of the light response.
    shadow: f32,
    // How well the map of lamps around the camera accounts for the block light here, 0-1. It leaves out lava and redstone torches.
    known: f32,
    // The level of what the lamps in sight send here, as far as that map reaches. Only the picture without rays needs it.
    near: f32,
}

// Metal cannot initialize these structure values with a global constructor.
fn no_source() -> Source { return Source(WHITE, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0); }

// How well the block light at a place agrees with a lamp of level `lamp` so far away. It spreads in steps along the axes,
// so behind a wall or round a corner there is less of it than the distance promises.
fn reaches(level: f32, way: vec3<f32>, lamp: f32) -> f32 {
    let steps = dot(abs(way), vec3<f32>(1.0));
    let expected = max(0.0, lamp - max(steps - 0.5, 0.0) / 15.0);
    return fade_out(0.09, 0.22, abs(expected - level));
}

// The first plane stores visible light. The second stores the sum of its
// directions and the weight that solid blocks intercepted. The other
// planes hold the nearest emitter, reflected lamp light with flame
// variation in alpha, absorbed lamp RGB with open-cell weight in alpha,
// direct sky absorption, diffuse light from stained glass, reflected
// daylight with partial redstone torch occlusion, and moving lights.
fn light_pair(a: vec2<f32>, b: vec2<f32>, blend: f32) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(local_light));
    return mix(textureSampleLevel(local_light, noise_sampler, a / size, 0.0),
        textureSampleLevel(local_light, noise_sampler, b / size, 0.0), blend);
}

fn local_sample(at: vec3<f32>, row: f32) -> vec4<f32> {
    let y = floor(at.y);
    let uv = at.xz + vec2<f32>(0.5, 0.5 + row);
    let a = uv + 40.0 * vec2<f32>(y % 8.0, floor(y / 8.0));
    let b = uv + 40.0 * vec2<f32>((y + 1.0) % 8.0, floor((y + 1.0) / 8.0));
    return light_pair(a, b, fract(at.y));
}

fn local_probe(position: vec3<f32>, normal: vec3<f32>) -> vec4<f32> {
    let offset = position + normal * 0.5;
    let at = offset + (frame.camera_position - local_corner()) - 0.5;
    // The grid jumps eight blocks at a time. Fade inside the region
    // shared by both grids, leaving half a cell for interpolation.
    let extent = abs(offset);
    let fade = fade_out(10.5, 15.5, max(extent.x, max(extent.y, extent.z)));
    return vec4<f32>(at, fade);
}

fn moving_lamps(probe: vec4<f32>) -> vec3<f32> {
    if frame.dynamic_light_count == 0u || probe.w <= 0.0 { return BLACK; }
    let sample = local_sample(probe.xyz, f32(DYNAMIC_ROW));
    return FLAME * sample.rgb * (probe.w * lamp_strength(0.0));
}

// A held or dropped lamp reaches Horizon's vertex light and its separate
// coloured light channel. Keep the latter as a tint near a moving source.
// Several dropped stacks can saturate all three channels at once.
fn visual_residual(color: vec3<f32>, radial: f32) -> vec3<f32> {
    let dye = color - min(color.r, min(color.g, color.b));
    let tint = dye * (0.12 * lamp_falloff(radial / 15.0, 0.0));
    return mix(color, tint, smoothstep(0.0, 1.5, radial));
}

// Compress intense pools in linear light before multiplying by the
// albedo, so details of skin and stone survive the film curve.
fn lamp_highlights(light: vec3<f32>) -> vec3<f32> {
    let peak = max(light.r, max(light.g, light.b));
    if peak <= 0.72 { return light; }
    let excess = peak - 0.72;
    return light * ((0.72 + excess / (1.0 + excess / 0.68)) / peak);
}

// The level of the lamps in sight, from the squared shares of full light and the directions they come from. A single lamp
// pulls 15 / reach of its share, so this tells a weak one. Lichen and small mushrooms are measured against a level of 12.6,
// see lamps_visible.wgsl.
fn tracked_level(light: vec4<f32>, pull: vec4<f32>) -> f32 {
    let full = light.a / max(length(pull.xyz), max(light.a, 0.0001));
    return sqrt(light.a) * mix(0.84, full, smoothstep(0.55, 0.64, full));
}

// Horizon has already mixed the unshadowed dynamic level into each
// vertex (max with block light) and added its colour to the visual lights.
// Filter both inputs before they can leak through a wall or enter the
// room history. Keep a stronger block level and locally visible lamps.
fn filter_moving(position: vec3<f32>, face: vec3<f32>, level: f32, color: vec3<f32>) -> vec4<f32> {
    if frame.dynamic_light_count == 0u { return vec4<f32>(color, level); }
    let probe = local_probe(position, face);
    var sample = vec4<f32>(0.0);
    if probe.w > 0.0 { sample = local_sample(probe.xyz, f32(DYNAMIC_ROW)); }
    let blocked = any(sample.rgb < vec3<f32>(sample.a));
    if !blocked && all(color == BLACK) { return vec4<f32>(color, level); }
    var radial = 0.0;
    for (var i = 0u; i < frame.dynamic_light_count; i++) {
        let source = frame.dynamic_lights[i];
        radial = max(radial, source.w - distance(source.xyz, position));
    }
    let visual = visual_residual(color, radial);
    if !blocked { return vec4<f32>(visual, level); }
    let through = mix(WHITE, sample.rgb / sample.a, probe.w);
    // Interpolated vertex levels can straddle the edge of a light pool.
    let overlap = fade_out(0.0, 1.0, level * 15.0 - radial);
    var visible = tracked_level(local_sample(probe.xyz, 0.0), local_sample(probe.xyz, 200.0));
    // Redstone torches have separate visibility bits. Reconstruct their
    // block level along the grid axes for the distance check in source_of.
    if visible == 0.0 {
        let local = local_emitters(position + face * 0.05);
        var open = select(0u, u32(local.y), local.w < 0.0);
        while open != 0u {
            let torch = torch_center(u32(local.x), firstTrailingBit(open));
            let steps = dot(abs(torch - position - face * 0.5), vec3<f32>(1.0));
            visible = max(visible, (local_reach(M_RED_TORCH) - steps) / 15.0);
            open &= open - 1u;
        }
    }
    let loss = 1.0 - min(through.r, min(through.g, through.b));
    return vec4<f32>(visual * through, mix(level, min(level, visible), overlap * loss));
}

// The compact room map handles daylight and moving lights. Static light
// and its bounce use the same world coordinates in the wider field.
fn lamp_probe(position: vec3<f32>, normal: vec3<f32>) -> vec4<f32> {
    let offset = position + normal * 0.5;
    let extent = abs(offset);
    let share = fade_out(30.0, 39.5, max(extent.x, max(extent.y, extent.z)));
    return vec4<f32>(offset + (frame.camera_position - local_corner()) + 23.5, share);
}

fn lamp_value(index: u32) -> vec4<f32> {
    return vec4<f32>(unpack2x16float(lamp_field[index]), unpack2x16float(lamp_field[index + 1u]));
}

fn lamp_slice(index: u32, f: vec2<f32>) -> vec4<f32> {
    let next = index + 88u * 4u;
    return mix(mix(lamp_value(index), lamp_value(index + 4u), f.x),
        mix(lamp_value(next), lamp_value(next + 4u), f.x), f.y);
}

fn direct_sample(at: vec3<f32>, row: i32) -> vec4<f32> {
    if row == BOUNCE_ROW {
        let y = i32(floor(at.y));
        let uv = at.xz + 0.5;
        let a = uv + vec2<f32>(bounce_texel(vec3<i32>(0, y, 0)));
        let b = uv + vec2<f32>(bounce_texel(vec3<i32>(0, y + 1, 0)));
        return light_pair(a, b, fract(at.y));
    }
    // At arm's length the same values already occupy the filtered atlas.
    let room = at - 24.0;
    if all(room >= BLACK) && all(room < vec3<f32>(39.0)) {
        return local_sample(room, f32(row * 100));
    }
    let base = lamp_index(vec3<i32>(floor(at))) + u32(row);
    let f = fract(at);
    return mix(lamp_slice(base, f.xz), lamp_slice(base + 88u * 88u * 4u, f.xz), f.y);
}

// The world field determines the light budget. The finer field can
// distinguish lamps on opposite sides of a wall. It refines visibility
// without reinterpreting a sum of squared weights as a block level.
fn lamp_shape(slope: f32, soft: f32) -> f32 {
    return saturate((slope + 0.1 * (1.0 - saturate(slope)) + 0.4 + soft) / (1.4 + soft));
}

fn screened(position: vec3<f32>, normal: vec3<f32>, soft: f32, base: Source) -> Source {
    let probe = lamp_probe(position, normal);
    if probe.w <= 0.0 { return base; }
    let dir = direct_sample(probe.xyz, DIRECTION_ROW);
    let light = direct_sample(probe.xyz, LIGHT_ROW);
    let total = light.a + dir.w;
    // Leave stronger untracked light (e.g. lava) alone.
    let explained = fade_out(0.12, 0.35, base.level - sqrt(total));
    let tracked = smoothstep(0.0, 0.04, total) * explained;
    let take = probe.w * tracked;
    // A wall of emitters behind a partition must not dilute one visible
    // lamp. Compare visible power to the level at this face, independently
    // of how many other beams the partition stopped.
    let shadow = smoothstep(0.0, 0.02, dir.w);
    let visible = smoothstep(0.0, max(0.04, base.level - 0.08), sqrt(light.a));
    let weight = max(light.a, 0.0001);
    let hue = horizon_decode(light.rgb / weight);
    let turned = lamp_shape(dot(normal, dir.xyz) / weight, soft);
    // The world list also knows the emitters this map leaves out, such as an
    // enchanting table. Drop their colour only once lamps are mostly hidden.
    let hidden = smoothstep(0.0, 0.5, dir.w / max(total, 0.0001));
    let refine = take * max(1.0 - base.share, hidden) * smoothstep(0.0, 0.25, visible);
    return Source(mix(base.color, hue, refine), base.level,
        mix(base.turned, turned, refine), max(base.share, take), tracked * shadow * (1.0 - visible), take,
        level_in_sight(probe, base.level, light, dir, tracked));
}

fn emitter_at(texel: vec2<i32>) -> vec4<f32> {
    return textureLoad(local_light, texel, 0);
}

// A positive w identifies one regular lamp. A negative w holds
// the mask of nearby redstone torches, with the open subset in y.
fn local_emitters(position: vec3<f32>) -> vec4<f32> {
    let pos = vec3<i32>(floor(position + (frame.camera_position - local_corner())));
    if any(pos < vec3<i32>(0)) || any(pos >= vec3<i32>(40)) { return vec4<f32>(0.0); }
    return emitter_at(local_texel(pos) + vec2<i32>(0, 400));
}

fn torch_center(bin: u32, slot: u32) -> vec3<f32> {
    return emitter_at(torch_texel(bin, slot)).xyz + (local_corner() - frame.camera_position);
}

const TILES: vec3<i32> = vec3<i32>(48, 32, 48);
const TILE_BITS: vec3<u32> = vec3<u32>(0u, 9u, 18u);

// The camera-relative position of a face is independent of which mesh
// drew it. Look up the actual lights even when Horizon's near sections
// stop short of the source. Never light an unlit wall from a cached lamp.
fn tile_source(position: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32) -> Source {
    if level <= 0.0 || far_lamps[3u] == 0u { return no_source(); }
    let origin = vec3<f32>(bitcast<vec3<i32>>(vec3<u32>(far_lamps[0], far_lamps[1], far_lamps[2])));
    let probe = (frame.camera_position - origin) + position + normal * 0.5;
    let bin = vec3<i32>(floor(probe / 8.0));
    if any(bin < vec3<i32>(0)) || any(bin >= TILES) { return no_source(); }
    let list = far_lamps[4u + u32(bin.x + 48 * (bin.y + 32 * bin.z))];
    var rgb = BLACK;
    var total = 0.0;
    var slope = 0.0;
    var weak = 0.0;
    var peak = 0.0;
    for (var i = 0u; i < (list & 15u); i++) {
        let slot = (list >> 4u) + i * 2u;
        let item = far_lamps[slot];
        let at = (vec3<u32>(item) >> TILE_BITS) & vec3<u32>(511u);
        let way = vec3<f32>(at) + 0.5 - probe;
        let reach = f32(item >> 27u);
        let d = length(way);
        if d >= reach { continue; }
        // Match the near visibility field's curve for small emitters.
        let radial = (reach - d) / max(reach, 15.0 * 0.84);
        // Block light is the maximum across sources. A stronger neighbour
        // does not imply this lamp was obstructed.
        let steps = dot(abs(way), vec3<f32>(1.0));
        let blocked = smoothstep(1.5, 3.5, reach - steps - level * 15.0);
        let weight = radial * radial * (1.0 - blocked);
        peak = max(peak, weight);
        rgb += unpack4x8unorm(far_lamps[slot + 1u]).rgb * weight;
        slope += dot(normal, way) * (weight * 15.0 / (reach * max(d, 1.0)));
        total += weight;
        if reach <= 9.0 { weak += weight; }
    }
    if total < 0.00001 { return no_source(); }
    let angle = slope / total;
    // Smooth weak emitters along diagonals. Limit the correction to two
    // block levels. The block level already integrates a luminous sheet.
    let radial = 0.84 * (sqrt(total) - 0.0333 * saturate(angle));
    let small = weak / total;
    let strength = mix(level, clamp(radial, level, min(level * 2.0, level + 2.0 / 15.0)), small);
    return Source(without_lava(horizon_decode(rgb / total)), strength,
        mix(0.55, lamp_shape(angle, soft), smoothstep(0.18, 0.5, peak / total)), smoothstep(0.0, 0.008, total), 0.0, 0.0, strength);
}

fn source_of(position: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32) -> Source {
    var base = tile_source(position, normal, level, soft);
    if base.share == 0.0 {
        // Standalone pack, outside the world list or still streaming.
        // Horizon's alpha measures tint coverage, never brightness.
        let tint = lamp_color(position);
        base = Source(tint.rgb, level, 0.55, tint.a, 0.0, 0.0, level);
    }
    if !lamp_relief { return base; }
    let source = screened(position, normal, soft, base);

    // Redstone torches have separate per-cell visibility bits. Refine
    // the tint and incidence of visible ones without adding another pool.
    let local = local_emitters(position + normal * 0.05);
    var group = select(0u, u32(local.y), local.w < 0.0);
    if group == 0u { return source; }
    let probe = local_probe(position, normal);
    if probe.w <= 0.0 { return source; }
    let passing = 1.0 - 0.8 * saturate(local_sample(probe.xyz, 1400.0).w);
    var weight = 0.0;
    var angle = 0.0;
    var best = 0.0;
    while group != 0u {
        let way = torch_center(u32(local.x), firstTrailingBit(group)) - position;
        group &= group - 1u;
        let d = length(way);
        let fit = reaches(level, way, local_reach(M_RED_TORCH) / 15.0);
        let w = fit * max(0.0, local_reach(M_RED_TORCH) - d);
        angle += w * dot(normal, way) / max(d, 0.1);
        weight += w;
        best = max(best, w);
    }
    let torch = torch_in_sight(source, level, best, passing, probe.w);
    let take = torch.x;
    return Source(mix(source.color, horizon_decode(local_tint(M_RED_TORCH)), take),
        mix(source.level, level * sqrt(passing), take),
        mix(source.turned, lamp_shape(angle / max(weight, 0.001), soft), take), max(source.share, take),
        source.shadow * (1.0 - take), source.known * (1.0 - take), torch.y);
}

// What rays say about the lamps around a place (lamp_rays.wgsl).
struct Traced {
    // The light that comes straight from the lamps the place can see.
    direct: vec3<f32>,
    // The colour of all lamps around, seen or not: what light bounces off the walls into the shadows.
    around: vec3<f32>,
    // How much of the lamplight here the rays account for, 0-1.
    share: f32,
    // How much the ray budget may have missed, from zero to one.
    missed: f32,
    // Combined visible light level after distance falloff.
    radial: f32,
}

fn no_rays() -> Traced { return Traced(BLACK, WHITE, 0.0, 0.0, 0.0); }

// The colour a lamp's light has here, `share` is how sure it is. Under the open sky flames look redder, next to all that
// blue. Strings of coloured bulbs add up to a pale pink there, so only a colour that is clearly one colour counts.
fn lamp_hue(color: vec3<f32>, share: f32) -> vec3<f32> {
    // The skylight at the camera must not turn a cool lamp orange.
    return mix(FLAME, color, share * colored_lamps);
}

// A stationary lamp uses the same response on either side of a cave
// entrance. Daylight competes at the receiving face in lit_relief.
fn lamp_pool(level: f32) -> f32 {
    return smoothstep(0.0, 0.5, level) * lamp_falloff(level, 0.0);
}

fn lamp_strength(flicker: f32) -> f32 {
    return select(0.96 + 0.04 * flicker, 1.0, reduced_flashing) * 1.5;
}

fn lamp_light(position: vec3<f32>, level: f32) -> vec3<f32> {
    var fixed = BLACK;
    if level > 0.0 {
        let source = source_of(position, BLACK, level, 0.0);
        let probe = lamp_probe(position, BLACK);
        fixed = lamps_seen(lamp_light_of(level, source), source, probe.w) * lamp_strength(0.0);
    }
    return lamp_highlights(max(fixed, moving_lamps(local_probe(position, BLACK))));
}

fn lamp_light_of(block_level: f32, source: Source) -> vec3<f32> {
    return lamp_hue(source.color, source.share) * lamp_pool(mix(block_level, source.level, source.share));
}

// The light of the lamps on a surface: with rays the lamps it sees and a rest that comes round the corner from the walls,
// without them a guess from the side the lamp must be on.
const LAMP_REST: f32 = 0.34;
// How many times brighter than the reflected light in the map the light behind a corner may be.
const AROUND_CORNER: f32 = 4.0;

fn lamps_on(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, block_level: f32, soft: f32, shade: f32, screen: vec2<f32>, probe: vec4<f32>, absorbed: vec3<f32>) -> vec3<f32> {
    var level = block_level;
    var bounce = BLACK;
    var glass = WHITE;
    var flicker = 0.0;
    let fixed = lamp_probe(position, face);
    if lamp_relief && fixed.w > 0.0 {
        // Fill steps in the vertex light on diagonals around small emitters.
        // The visibility atlas fades out before the camera moves its grid.
        if probe.w > 0.0 {
            // Solid neighbours already darken the corner through ambient occlusion.
            let sample = local_sample(probe.xyz, f32(SMALL_LIGHT_ROW));
            let visible = sample.r / max(sample.g, 0.5);
            level = mix(block_level, max(block_level, visible), probe.w);
        }
        if probe.w > 0.0 && any(absorbed > BLACK) {
            let energy = local_sample(probe.xyz, 0.0).rgb;
            glass -= probe.w * colored_lamps * saturate(absorbed / max(energy, vec3<f32>(0.002)));
        }
        let reflected = direct_sample(fixed.xyz, BOUNCE_ROW);
        let illumination = reflected.rgb;
        flicker = reflected.a * fixed.w;
        let power = max(illumination.r, max(illumination.g, illumination.b));
        bounce = mix(FLAME * power, illumination, colored_lamps);
    }
    // Rays know how far a lamp really shines. The levels of the game end sooner, along a diamond with steps in it, so
    // there the map of lamps around the camera has to say whether one is in sight.
    var backed = 1.0;
    if level < 0.07 {
        var power = 0.0;
        if lamp_relief && fixed.w > 0.0 {
            // Redstone torches have a list of their own.
            power = max(direct_sample(fixed.xyz, LIGHT_ROW).a, step(local_emitters(position + face * 0.05).w, -0.5));
        }
        // The map ends 40 blocks away. Rays decide alone past it, or a pillar would light up at once on the way in.
        backed = max(smoothstep(0.0, 0.07, level), mix(pool_traced(position), smoothstep(0.0, 0.02, power), fixed.w));
        if backed <= 0.0 { return bounce * (fixed.w * fixed.w * 1.5); }
    }
    let rays = traced_lamps(position, face, normal, level, soft, screen);
    // What the rays have seen, and a guess of the rest from block light.
    var seen = BLACK;
    var light = BLACK;
    var shadow = 0.0;
    var near = BLACK;
    var traced = rays.share;
    var known = 0.0;
    var indirect = lamp_hue(rays.around, 1.0) * lamp_pool(mix(level, rays.radial, 0.92));
    // What a hidden lamp sends round the corner fades out as another one comes into view. Dropping it at the first glimpse
    // of a weak lamp draws the edge of that lamp's light on a pale wall, darker inside than outside.
    let bright = max(rays.direct.r, max(rays.direct.g, rays.direct.b));
    let faint = fade_out(0.0, 0.15, bright);
    if traced < 1.0 || rays.missed > 0.0 || faint > 0.0 {
        // A face turned to the lamp gets more of its light than one it only brushes.
        let source = source_of(position, normal, level, soft);
        // A hidden panel can fill both the ray budget and Horizon's 24 slots
        // per cell. Recover a visible torch only where its light level fits.
        traced *= 1.0 - max(source.share, smoothstep(0.04, 0.18, level)) * rays.missed;
        // The floor beside a torch still receives the diffuse bounce when
        // the block underneath it hides the flame.
        let local = lamp_hue(source.color, 1.0) * lamp_pool(source.level);
        let fill = smoothstep(0.10, 0.34, source.level) * fade_out(0.45, 0.75, source.level);
        indirect = mix(indirect, local * (1.0 + 0.75 * fill), source.share * faint);
        shadow = source.shadow * (1.0 - traced);
        known = source.known * faint;
        let relief = select(0.0, source.share, lamp_relief);
        let leaning = mix(mix(shade, 1.0, 0.5), 0.55 + 0.80 * source.turned * source.turned, relief);
        light = lamp_light_of(level, source) * leaning;
        near = light_in_sight(source, leaning);
    }
    if traced > 0.0 {
        // Block light passes through slabs, fences and gates as if they were air. The map of reflected light knows better:
        // round a corner no more can arrive than it allows.
        var rest = indirect * LAMP_REST * mix(shade, 1.0, 0.5);
        // The smaller of the two counts, with a soft turn from one to the other. A hard limit draws a ring on a plain wall.
        let allowed = bounce * AROUND_CORNER;
        rest = mix(rest, rest * allowed * inverseSqrt(rest * rest + allowed * allowed + 1e-9), known);
        // Where it is bright already, what the walls add hardly shows.
        seen = rays.direct * (traced * backed);
        light = mix(light, rest * ((1.0 - 0.6 * bright) * backed), traced);
    }
    let strength = lamp_strength(flicker) * glass;
    let direct = (light + seen) * strength;
    if !lamp_relief { return direct; }
    // Evaluate both endpoints before blending. Applying visibility
    // before the nonlinear falloff causes a dark band at the transition.
    let broad = direct * 1.25;
    if fixed.w <= 0.0 { return broad; }
    let visible = (lamps_near(light, shadow, near) + seen) * strength;
    let local = visible + lamp_returns(visible, mix(visible, seen * strength, traced), bounce * 1.5);
    if fixed.w >= 1.0 { return local; }
    // A linear fade to a bright unoccluded estimate washes out deep
    // shadows early. Interpolate perceived brightness in the overlap.
    let perceptual = mix(sqrt(broad), sqrt(local), fixed.w);
    return perceptual * perceptual;
}

// 1 in the light, 0 in the shadow. The edge is sharp where a thing touches its shadow and gets wider with the distance
// between them (after Fernando's percentage-closer soft shadows, 2005), but only as wide as a low sun in thin mist would
// make it. Samples lie on a sunflower spiral, turned by a different angle in every pixel. Each one slides along the surface
// that is being lit, so a wide edge never makes a flat field shade itself.
const SUN_SPREAD: f32 = 0.060;
const WIDEST: f32 = 1.1;

// Light that glass has scattered, so its edges and colours run together sooner than the shadow of the frame.
const GLASS_SPREAD: f32 = 0.085;

// The blocker search and penumbra filter sample the same spiral, on the surface around `start`.
struct SunDisc { start: vec3<f32>, right: vec3<f32>, up: vec3<f32>, turn: f32 }

fn sun_tap(disc: SunDisc, i: u32, count: u32, radius: f32) -> vec3<f32> {
    let angle = f32(i) * 2.39996 + disc.turn;
    return shadow_position(disc.start + (disc.right * cos(angle) + disc.up * sin(angle)) * (sqrt((f32(i) + 0.5) / f32(count)) * radius));
}

// How many blocks behind the nearest solid thing a point of the shadow map lies.
fn behind_solid(p: vec3<f32>, blocks: f32) -> f32 {
    return (p.z - textureLoad(shadow_map, shadow_texel(p), 0)) * blocks;
}

// What the samples of a disc find in the map of glass: the colours of those that the light gets through to and their number,
// then how far away the panes are in total and how many samples met one.
struct Panes { dyed: vec4<f32>, depth: vec2<f32> }

fn panes_in(disc: SunDisc, count: u32, radius: f32, blocks: f32) -> Panes {
    var seen: Panes;
    for (var i = 0u; i < count; i += 1u) {
        let pane = through_glass(sun_tap(disc, i, count, radius), blocks);
        if pane.w > 0.0 { seen.depth += vec2<f32>(pane.w, 1.0); }
        if pane.w >= 0.0 { seen.dyed += vec4<f32>(pane.rgb, 1.0); }
    }
    return seen;
}

// Whether the sun reaches a place, from a single look. Enough for the glow in a pane of glass.
fn sun_reaches(position: vec3<f32>, sky_level: f32) -> f32 {
    let p = shadow_position(position);
    let known = climate[C_LIGHT].w * f32(shadows && all(abs(p - 0.5) < vec3<f32>(0.46)));
    return mix(smoothstep(0.72, 1.0, sky_level), step(behind_solid(p, shadow_blocks()), 0.15), known);
}

// How many blocks toward the sun the shadow map knows what stands there. Only full chunks are drawn into it. Distant land
// is missing, so the map calls a far slope sunlit even inside its square, and there the height fields have to answer.
// They also take over well before the map fades out at its rim.
fn map_reach(position: vec3<f32>, sun_x: f32, edge: f32) -> f32 {
    let whole = frame.shadow_distance * saturate(1.0 - 3.0 * edge);
    let full = (abs(frame.mods[7].z) - 64012.0) * 16.0;
    if full <= 0.0 { return whole; }
    let inside = saturate((full - max(abs(position.x), abs(position.z))) / 24.0);
    return min(whole, full - sign(sun_x) * position.x) * inside;
}

// The first three numbers are the colour that stained glass gives the light, the last one is how much of it gets here.
fn sun_shadow(position: vec3<f32>, normal: vec3<f32>, sky_level: f32, screen: vec2<f32>) -> vec4<f32> {
    let gate = smoothstep(0.72, 1.0, sky_level);
    let agree = climate[C_LIGHT].w;
    if !shadows || agree <= 0.0 || sky_level <= 0.02 { return vec4<f32>(WHITE, gate); }
    // The map jumps along with the camera, eight blocks at a time. Measured from the camera itself, its rim stays put.
    let across = shadow_distort((frame.shadow_view_proj * vec4<f32>(position, 0.0)).xy);
    let edge = smoothstep(0.84, 0.985, max(max(abs(across.x), abs(across.y)), abs(shadow_position(position).z * 2.0 - 1.0)));
    let sunward = frame.light_direction;
    let blocks = shadow_blocks();
    let beyond = terrain_sun(position, sunward, map_reach(position, sunward.x, edge));
    if edge >= 1.0 { return vec4<f32>(WHITE, gate * mix(1.0, beyond, agree)); }
    let facing = dot(normal, sunward);
    // Texels get larger away from the camera, most of all along the line from it.
    let k = frame.shadow_distortion;
    let off = (frame.shadow_view_proj * vec4<f32>(position, 1.0)).xy;
    let wider = 1.0 + length(off) * k / max(1.0 - k, 0.02);
    let texel = frame.shadow_center_texel * wider * wider;
    // The lower the light stands over the face, the longer a texel's step along it.
    let start = position + normal * texel * (2.6 - 1.6 * saturate(facing)) + sunward * texel;

    let right = light_side(sunward);
    let up = cross(right, sunward);
    let slide = -normal / max(facing, 0.12) * step(0.02, facing);
    let dice = moving_noise(screen * frame.resolution);
    let disc = SunDisc(start, right + sunward * dot(slide, right), up + sunward * dot(slide, up), dice * 2.0 * PI);
    // Hard shadows take a single sample at every stage.
    let hard = shadow_softness == 0u;
    let widest = select(WIDEST, 0.0, hard);
    let least = texel * select(1.3, 0.0, hard);

    // How far away is what stands in the light?
    let looks = select(select(4u, 6u, shadow_softness > 1u), 1u, hard);
    var gap = 0.0;
    var hits = 0.0;
    var seen: Panes;
    for (var i = 0u; i < looks; i += 1u) {
        let p = sun_tap(disc, i, looks, widest);
        let there = behind_solid(p, blocks);
        if there > 0.15 {
            gap += there;
            hits += 1.0;
        }
    }
    // Most of a room lies in full shade, where the glass needs no search.
    if hits < f32(looks) { seen = panes_in(disc, looks, widest, blocks); }
    let panes = seen.depth.y;
    let most = max(widest, least);
    let radius = clamp(gap / max(hits, 1.0) * SUN_SPREAD, least, most);
    let samples = select(select(6u, 12u, shadow_softness > 1u || panes > 0.0), 1u, hard);
    var lit = 0.0;
    for (var i = 0u; i < samples; i += 1u) {
        let p = sun_tap(disc, i, samples, radius);
        lit += textureSampleCompareLevel(shadow_map, shadow_sampler, p.xy, p.z);
    }
    lit /= f32(samples);
    // At the corner of a window the search can miss the glass and find only the frame. Full shade needs no colour.
    let all = panes + hits;
    var color = WHITE;
    if all * lit > 0.0 && (panes > 0.0 || local_sources[ANY_GLASS] != 0u) {
        // The frame decides how much light there is and only the panes what colour it has, or a pale rim would run
        // along every bar.
        let wide = clamp((seen.depth.x + gap) / all * GLASS_SPREAD, least, most);
        // High windows blur as far as the search has looked, so it knows their colour.
        if wide < widest * select(0.75, 2.0, panes == 0.0) {
            // Under a fine grating every one of these can end on a bar. The colour from the first search still holds then.
            let closer = panes_in(disc, 8u, wide, blocks);
            if closer.dyed.w > 0.0 { seen = closer; }
        }
        // The last trace of light around a patch, where no sample met the glass, would draw a pale line there.
        if seen.dyed.w > 0.0 { color = seen.dyed.rgb / seen.dyed.w; } else if !hard { lit *= smoothstep(0.1, 0.35, lit); }
        if seen.depth.y > 0.0 && local_sources[ANY_STACK] != 0u {
            color *= other_sheets(start, sunward, right, seen.depth.x / seen.depth.y, dice);
        }
    }
    // Light doesn't reach where the sky doesn't, even past the edge of the map.
    lit *= smoothstep(0.0, 0.25, sky_level);
    return vec4<f32>(mix(color, WHITE, edge), mix(gate, mix(lit, gate, edge) * beyond, agree));
}

struct CloudLight {
    // Direct transmission along the solar ray and diffuse sky colour.
    sun: f32,
    sky: vec3<f32>,
}

fn cloud_light(position: vec3<f32>, level: f32) -> CloudLight {
    let sky = climate[C_SKY_LIGHT].rgb;
    let strength = climate[C_CLOUD_DRIFT].z;
    if strength <= 0.0 || level <= 0.0 { return CloudLight(1.0, sky); }
    let world_at = frame.camera_position + position;
    let over = world_at.y - climate[C_CLOUDS].x;
    if over > climate[C_CLOUDS].y { return CloudLight(1.0, sky); }
    let sun = cloud_shade(position);
    let field = textureSampleLevel(cloud_skylight, noise_sampler, world_at.xz / FAR_SHADOW_SPAN, 0.0);
    // The map wraps around the camera. Fade its outer rim before reaching
    // the opposite side, and let peaks rise out of the low cloud layer.
    let far = max(abs(position.x), abs(position.z)) / FAR_SHADOW_SPAN;
    let nearby = fade_out(0.39, 0.48, far);
    let under = fade_out(0.0, max(2.0 * field.w, 1.0), over);
    let tint = mix(WHITE, field.rgb, strength * nearby * under);
    return CloudLight(sun, sky * tint);
}

struct Lit {
    // Everything that lights the surface, and the part that came straight from the sun or moon.
    total: vec3<f32>,
    lamps: vec3<f32>,
    direct: vec3<f32>,
    // The share of the sun or moon that gets past walls and clouds, whichever way the surface faces.
    reach: f32,
    clouds: CloudLight,
}

// `soft` lets light creep around the edge, as it does in snow and leaves. `occlusion` is ambient occlusion.
fn lit_surface(position: vec3<f32>, normal: vec3<f32>, levels: vec2<f32>, occlusion: f32, soft: f32, screen: vec2<f32>) -> Lit {
    return lit_relief(position, normal, normal, levels, occlusion, soft, screen, 0.0, false);
}

// The same for a face with a relief: light falls on `normal`, shadows on the flat `face`.
fn lit_relief(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, levels: vec2<f32>, vertex_ao: f32, soft: f32, screen: vec2<f32>, sun_offset: f32, block_face: bool) -> Lit {
    let shade = soft_shade(normal);
    let cell = local_probe(position, face);
    var absorption = vec4<f32>(0.0);
    var occlusion = vertex_ao;
    if cell.w > 0.0 && (block_face || (colored_lamps > 0.0 && (lamp_relief || levels.y > 0.0))) {
        absorption = local_sample(cell.xyz, 800.0);
        // Opposite faces of a narrow passage can disagree on vertex AO.
        // A full face probes the centre plane of the adjacent cell. Its
        // open fraction varies continuously at corners and across quads.
        if block_face {
            // Thin litter lies just above the grass. Let both receive
            // the same shade, fading back to vertex AO on raised faces.
            let lift = abs(dot(cell.xyz - round(cell.xyz), face));
            let contact = fade_out(0.02, 0.15, lift);
            occlusion = mix(vertex_ao, mix(0.16, 1.0, absorption.a), cell.w * contact);
        }
    }
    let fixed = lamps_on(position, face, normal, levels.x, soft, shade, screen, cell, absorption.rgb);
    let lamps = max(fixed, moving_lamps(cell)) * mix(occlusion, 1.0, 0.35);
    // Daylight drowns lamps in the street, not in a room or under a deep roof.
    let daylight_at_face = smoothstep(0.12, 0.8, levels.y);
    let daylight_gain = mix(1.0, 0.75 / 1.78, climate[C_SUN_COLOR].w);
    let gain = mix(1.0, daylight_gain, daylight_at_face);
    var total = lamp_highlights(lamps * gain);
    var open_sky = 1.0;
    var stacked = WHITE;
    var stain = BLACK;
    var bounce = BLACK;
    let near = saturate(cell.w * 2.0);
    // Past the probes the map of roofs still tells a room from a street, or a long hall would be brighter at its far end.
    // How much of the sky is seen from there follows from the skylight: a glass roof lets most of it through.
    let roofs = fade_out(36.0, 48.0, length(position.xz)) * (1.0 - pow(levels.y, 3.0));
    if near < 1.0 && roofs * levels.y > 0.0 { open_sky -= roofs * indoors_at(frame.camera_position + position + face * 1.5); }
    if cell.w > 0.0 && levels.y > 0.0 {
        let above_cell = local_sample(cell.xyz, 1000.0);
        open_sky = mix(open_sky, above_cell.a, near);
        if colored_lamps > 0.0 {
            let glass = local_sample(cell.xyz, 1200.0);
            // Solid neighbours have no light sample. Counting their
            // zero absorption as clear light draws a pale rim at a wall.
            let open = max(absorption.a, 0.001);
            let weight = cell.w * colored_lamps / open;
            stain = glass.rgb * weight;
            if any(stain > BLACK) {
                // Blocked rays carry no colour, so the penumbra keeps the hue of the open part.
                if !shadows { stacked = 1.0 - above_cell.rgb * (cell.w * colored_lamps / max(glass.a, 0.001)); }
                // Keep a sunlit surface from receiving its own reflection.
                let visible = saturate(glass.a / open);
                let facing = saturate(dot(face, frame.light_direction));
                bounce = local_sample(cell.xyz, 1400.0).rgb * (weight * mix(1.0, 0.32 * (1.0 - visible), facing));
            }
        }
    }
    // Light scattered from the floor can reach a corner that sees
    // little of the sky. Keep some contact shade at the join.
    // At the last skylight vertex, fade the fill before the probe switches off.
    let daylight = smoothstep(0.0, 0.4, levels.y);
    let clouds = cloud_light(position, levels.y);
    let sunlight = climate[C_LIGHT].rgb;
    let fill = 0.26 * (1.0 - open_sky) * levels.y;
    let contact = mix(occlusion, 1.0, fill) * terrain_sky(position, face);
    total += climate[C_AMBIENT].rgb * contact * shade;
    // Under the open sky the side towards the sun is warmer than the other one, and lit snow throws some light back up.
    let side = dot(normal.xz, climate[C_SUN].xz);
    var above = clouds.sky * (1.0 - 0.18 * side) + climate[C_GLOW].rgb * (0.10 + 0.20 * max(side, 0.0));
    let openness = open_sky * (1.45 - 0.45 * open_sky);
    let diffuse = mix(0.35, 1.0, openness);
    above *= diffuse;
    let reflected = mix(0.12, 1.0, openness);
    // On a clear day open land throws back little of it, so that its shade stays deep (climate.wgsl). Under a roof most of
    // the light has met a floor or a wall first. It comes back in full there.
    let ground = climate[C_BOUNCE].rgb * mix(0.22, 1.0, clouds.sun) * (1.0 + 0.71 * climate[C_HORIZON].w * (1.0 - openness));
    above += ground * (0.5 - 0.5 * normal.y) * levels.y * reflected;
    // Most daylight in a room has already met its walls, so the windows only lean it towards their colour.
    above *= 1.0 - stain * 0.45;
    // Let weak lateral daylight reach a ceiling. Only a sealed path
    // should lose the last of the diffuse sky term.
    let skylight = smoothstep(0.0, 0.035, open_sky);
    total += above * pow(levels.y, 1.4) * contact * shade * skylight;

    // Reflected sunlight arrives from the room and already accounts for
    // blocked faces. Fade it out when the last opening closes.
    total += sunlight * bounce * 0.5 * daylight * clouds.sun;

    var direct = BLACK;
    var reach = 0.0;
    let from_light = dot(normal, climate[C_LIGHT_FROM].xyz);
    let facing = saturate((from_light + soft) / (1.0 + soft));
    if facing > 0.0 && any(sunlight > BLACK) {
        // Light goes through a block of leaves, so it is what stands in front of that block that shades it.
        let thin = soft > 0.6;
        let probe = position + frame.light_direction * select(sun_offset, 0.9, thin);
        let sun = sun_shadow(probe, select(face, frame.light_direction, thin), levels.y, screen);
        reach = sun.w * clouds.sun;
        direct = sunlight * sun.rgb * stacked * facing * reach;
    }
    // No shadow map follows the lamps in the ceiling.
    let ceiling = saturate(dot(normal, CEILING_FROM) + soft * 0.3);
    direct += climate[C_CEILING].rgb * ceiling * occlusion;
    total += direct + flash_light(position, normal, levels.y) * occlusion;
    return Lit(total, lamps, direct, reach, clouds);
}
