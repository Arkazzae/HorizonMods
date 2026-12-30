// How a surface is lit. Used by the terrain and by entities, so a mob standing in the snow matches the snow.
// The sum is the one of art/vibe/engine.js: lamps * 1.5 + ambient + sky + sun, times the colour of the surface.

override shadows: bool = true;
override shadow_softness: u32 = 1u;
override lamp_relief: bool = true;

// The previous frame stores the volume as a tile per height slice.
fn room_light(position: vec3<f32>) -> vec4<f32> {
    let at = (position + frame.camera_position) / GRID_CELL - climate[C_GRID_BEFORE].xyz - 0.5;
    if any(at < vec3<f32>(0.0)) || any(at > vec3<f32>(f32(GRID) - 1.001)) { return vec4<f32>(0.0); }
    let slice = floor(at.y);
    let size = vec2<f32>(f32(GRID) * 8.0, f32(GRID) * 4.0);
    let below = vec2<f32>(slice % 8.0, floor(slice / 8.0)) * f32(GRID) + at.xz + 0.5;
    let above = vec2<f32>((slice + 1.0) % 8.0, floor((slice + 1.0) / 8.0)) * f32(GRID) + at.xz + 0.5;
    return mix(textureSampleLevel(lamp_tint_previous, noise_sampler, below / size, 0.0),
        textureSampleLevel(lamp_tint_previous, noise_sampler, above / size, 0.0), at.y - slice);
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
}

// Metal cannot initialize these structure values with a global constructor.
fn no_source() -> Source { return Source(vec3<f32>(1.0), 0.0, 0.0, 0.0); }

// How well the block light at a place agrees with a lamp of level `lamp` so far away. It spreads in steps along the axes,
// so behind a wall or round a corner there is less of it than the distance promises.
fn reaches(level: f32, way: vec3<f32>, lamp: f32) -> f32 {
    let steps = dot(abs(way), vec3<f32>(1.0));
    let expected = max(0.0, lamp - max(steps - 0.5, 0.0) / 15.0);
    return 1.0 - smoothstep(0.09, 0.22, abs(expected - level));
}

// Weak flames lose their last few levels quickly. Let their light spread
// across a diagonal before it fades, even where block light is quantized.
fn radial_level(lamp: f32, distance: f32) -> f32 {
    let slope = mix(0.86, 1.0, smoothstep(7.0, 14.0, lamp * 15.0));
    return max(0.0, lamp - distance * slope / 15.0);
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
    let fade = 1.0 - smoothstep(10.5, 15.5, max(extent.x, max(extent.y, extent.z)));
    return vec4<f32>(at, fade);
}

fn moving_lamps(probe: vec4<f32>) -> vec3<f32> {
    if frame.dynamic_light_count == 0u || probe.w <= 0.0 { return vec3<f32>(0.0); }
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
    if !blocked && all(color == vec3<f32>(0.0)) { return vec4<f32>(color, level); }
    var radial = 0.0;
    for (var i = 0u; i < frame.dynamic_light_count; i++) {
        let source = frame.dynamic_lights[i];
        radial = max(radial, source.w - distance(source.xyz, position));
    }
    let visual = visual_residual(color, radial);
    if !blocked { return vec4<f32>(visual, level); }
    let through = mix(vec3<f32>(1.0), sample.rgb / sample.a, probe.w);
    // Interpolated vertex levels can straddle the edge of a light pool.
    let overlap = 1.0 - smoothstep(0.0, 1.0, level * 15.0 - radial);
    var visible = 0.84 * sqrt(local_sample(probe.xyz, 0.0).a);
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
    let share = 1.0 - smoothstep(30.0, 39.5, max(extent.x, max(extent.y, extent.z)));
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
    if all(room >= vec3<f32>(0.0)) && all(room < vec3<f32>(39.0)) {
        return local_sample(room, f32(row * 100));
    }
    let base = lamp_index(vec3<i32>(floor(at))) + u32(row);
    let f = fract(at);
    return mix(lamp_slice(base, f.xz), lamp_slice(base + 88u * 88u * 4u, f.xz), f.y);
}

// Apply the same angular response and radial falloff to both light fields.
fn lamp_shape(slope: f32, soft: f32, power: f32) -> vec2<f32> {
    let incidence = saturate((slope + 0.1 * (1.0 - saturate(slope)) + 0.4 + soft) / (1.4 + soft));
    let energy = max(0.0, sqrt(min(power, 1.0)) - 0.0333 * saturate(slope)) * 0.84;
    return vec2<f32>(incidence, energy);
}

fn screened(position: vec3<f32>, normal: vec3<f32>, soft: f32, level: f32, base: Source) -> Source {
    let probe = lamp_probe(position, normal);
    if probe.w <= 0.0 { return base; }
    let dir = direct_sample(probe.xyz, DIRECTION_ROW);
    let light = direct_sample(probe.xyz, LIGHT_ROW);
    let weight = max(light.a, 0.0001);
    let hue = horizon_decode(light.rgb / weight);
    // Estimate incidence on the face half a block back from the sample.
    let slope = dot(normal, dir.xyz) / weight;
    let shape = lamp_shape(slope, soft, light.a);
    // A fully blocked cell has zero visible weight. Falling back to the
    // unoccluded grid there draws a staircase around every corner.
    // Keep block light stronger than all tracked sources, e.g. nearby lava.
    let explained = 1.0 - smoothstep(0.12, 0.35, level - sqrt(light.a + dir.w));
    // Include visible emitters even in an open room. Lichen and small
    // fungi have a known level and hue before the first screen sample.
    let take = probe.w * smoothstep(0.0, 0.04, light.a + dir.w) * explained;
    return Source(mix(base.color, hue, take), mix(base.level, shape.y, take),
        mix(base.turned, shape.x, take), max(base.share, take));
}

// Horizon stores the sum of squared radial falloffs in the alpha channel.
// Its slope along the normal estimates the light facing the surface, even
// when the emitter is behind the camera.
fn grid_light(position: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, field: vec4<f32>) -> Source {
    let toward = sqrt(block_light_color(position + normal * 1.5).a);
    let behind = sqrt(block_light_color(position - normal * 1.5).a);
    let slope = (toward - behind) * 5.0;
    let turned = saturate((slope + 0.4 + soft) / (1.4 + soft));
    let radial = sqrt(field.a) * 0.84;
    // The tint volume crosses partitions and gives a weak plant the
    // same peak as a lantern. Bound the extension by this face's light.
    // History can soften the last step, never light a dark room by itself.
    let nearby = room_light(position + normal * 0.5).g;
    let support = level + min(nearby * 0.75, level);
    // A diagonal can have less than one block-light step of support.
    // Cutting into that range draws a seam between overlapping lamps.
    let room = smoothstep(0.002, 0.04, support);
    let blocked = smoothstep(0.06, 0.32, radial - level);
    let pool = mix(level, radial, room * (1.0 - blocked));
    let peak = max(max(field.r, field.g), max(field.b, 0.04));
    let tint = field.rgb / peak;
    // Warm and soul lanterns share a strong green channel. Normalising it
    // to the peak turns their overlap green.
    let color = vec3<f32>(tint.r, mix(field.g, tint.g, 0.3), tint.b);
    return Source(without_lava(color), pool, turned, smoothstep(0.0, 0.01, field.a));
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

// The camera-relative position of a face is independent of which mesh
// drew it. Look up the actual lights even when Horizon's near sections
// stop short of the source. Never light an unlit wall from a cached lamp.
fn tile_source(position: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32) -> Source {
    if level <= 0.0 || far_lamps[3u] == 0u { return no_source(); }
    let origin = vec3<f32>(bitcast<vec3<i32>>(vec3<u32>(far_lamps[0], far_lamps[1], far_lamps[2])));
    let probe = (frame.camera_position - origin) + position + normal * 0.5;
    let bin = vec3<i32>(floor(probe / 8.0));
    if any(bin < vec3<i32>(0)) || any(bin >= vec3<i32>(48, 32, 48)) { return no_source(); }
    let list = far_lamps[4u + u32(bin.x + 48 * (bin.y + 32 * bin.z))];
    var rgb = vec3<f32>(0.0);
    var total = 0.0;
    var slope = 0.0;
    var weak = 0.0;
    for (var i = 0u; i < (list & 15u); i++) {
        let slot = (list >> 4u) + i * 2u;
        let item = far_lamps[slot];
        let at = (vec3<u32>(item) >> vec3<u32>(0u, 9u, 18u)) & vec3<u32>(511u);
        let way = vec3<f32>(at) + 0.5 - probe;
        let reach = f32(item >> 27u);
        let d = length(way);
        if d >= reach { continue; }
        // Match the near visibility field's curve for small emitters.
        let radial = (reach - d) / max(reach, 15.0 * 0.84);
        let weight = radial * radial * reaches(level, way, reach / 15.0);
        rgb += unpack4x8unorm(far_lamps[slot + 1u]).rgb * weight;
        slope += dot(normal, way) * (weight * 15.0 / (reach * max(d, 1.0)));
        total += weight;
        if reach <= 9.0 { weak += weight; }
    }
    if total < 0.00001 { return no_source(); }
    let shape = lamp_shape(slope / total, soft, total);
    let small = weak / total;
    // The block level already integrates a luminous sheet. Do not
    // count every lava cell again or introduce per-bin steps in its pool.
    let strength = mix(level, min(shape.y * 0.87, level * 1.35), small);
    let extent = max(abs(position.x), max(abs(position.y), abs(position.z)));
    let take = smoothstep(12.0, 24.0, extent) * smoothstep(0.0, 0.008, total);
    return Source(without_lava(horizon_decode(rgb / total)), strength, mix(0.55, shape.x, small), take);
}

fn source_of(position: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32) -> Source {
    let field = block_light_color(position);
    let mapped = field.a > 0.0;
    var tile = no_source();
    if !mapped { tile = tile_source(position, normal, level, soft); }
    if !lamp_relief { return Source(tile.color, level, 0.0, tile.share); }
    if tile.share > 0.0 {
        return screened(position, normal, soft, level, tile);
    }
    var sum = Source(vec3<f32>(0.0), 0.0, 0.0, 0.0);
    var weights = 0.0;
    let local = local_emitters(position + normal * 0.05);
    var group = select(0u, u32(local.y), local.w < 0.0);
    let known = countOneBits(group);
    var passing = 1.0;
    if known > 0u {
        // The visibility mask says which torches reach this face.
        // Rails and bars pass only part of each beam. Keep the diffuse
        // share even at the edge of a narrow opening.
        let probe = local_probe(position, normal);
        if probe.w > 0.0 {
            let loss = local_sample(probe.xyz, 1400.0).w * probe.w;
            passing = sqrt(1.0 - 0.8 * saturate(loss));
        }
    }
    for (var i = 0u; i < LAMPS + known; i += 1u) {
        var lamp: vec4<f32>;
        var color: vec4<f32>;
        var way: vec3<f32>;
        if i < known {
            let slot = firstTrailingBit(group);
            group &= group - 1u;
            way = torch_center(u32(local.x), slot) - position;
            lamp.w = local_reach(M_RED_TORCH) / 15.0;
            color = vec4<f32>(horizon_decode(local_tint(M_RED_TORCH)), 1.0);
        } else {
            // Screen samples mix all weak lights in a four-block cell.
            // Where the world grid has a colour, keep that stable source.
            if mapped { break; }
            lamp = climate[C_LAMPS + (i - known) * 2u];
            if lamp.w <= 0.0 { break; }
            color = climate[C_LAMPS + (i - known) * 2u + 1u];
            if local.w < 0.0 && abs(lamp.w - 7.0 / 15.0) < 0.01 && color.r > 1.4 * color.g { continue; }
            way = lamp.xyz - frame.camera_position - position;
        }
        let far2 = dot(way, way);
        if far2 > 225.0 { continue; }
        let far = sqrt(far2);
        let radial = radial_level(lamp.w, far);
        if radial <= 0.0 { continue; }
        let share = color.w * reaches(level, way, lamp.w);
        if share <= 0.0 { continue; }
        // Where two lamps explain the light equally well it comes from both, and the nearer one soon wins.
        let weight = share * exp(-far * 0.7) * radial;
        sum.color += color.rgb * weight;
        sum.level += radial * weight * select(1.0, passing, i < known);
        sum.turned += saturate((dot(normal, way) / max(far, 0.1) + 0.4 + soft) / (1.4 + soft)) * weight;
        sum.share = max(sum.share, share);
        weights += weight;
    }
    if !mapped {
        var seen = no_source();
        if weights > 0.0 {
            seen = Source(sum.color / weights, saturate(sum.level / weights), sum.turned / weights, sum.share);
        }
        return screened(position, normal, soft, level, seen);
    }
    let base = screened(position, normal, soft, level, grid_light(position, normal, level, soft, field));
    if weights <= 0.0 { return base; }
    // A weak torch can match vanilla block light while brighter lamps
    // reach the same surface diagonally. Only count light that passed
    // the local visibility test. A panel behind a wall must not win.
    let probe = local_probe(position, normal);
    var visible = 0.0;
    if probe.w > 0.0 {
        visible = 0.84 * probe.w * sqrt(local_sample(probe.xyz, 0.0).a);
    }
    let radial = sum.level / weights;
    let take = sum.share * smoothstep(0.5 * visible, max(visible, 0.08), radial);
    return Source(mix(base.color, sum.color / weights, take), mix(base.level, radial, take),
        mix(base.turned, sum.turned / weights, take), max(base.share, sum.share));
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

fn no_rays() -> Traced { return Traced(vec3<f32>(0.0), vec3<f32>(1.0), 0.0, 0.0, 0.0); }

// The colour a lamp's light has here, `share` is how sure it is. Under the open sky flames look redder, next to all that
// blue. Strings of coloured bulbs add up to a pale pink there, so only a colour that is clearly one colour counts.
fn lamp_hue(color: vec3<f32>, share: f32) -> vec3<f32> {
    // The skylight at the camera must not turn a cool lamp orange.
    return mix(FLAME, color, share * colored_lamps);
}

// Pools of light around the lamps, not one wash over the whole village.
fn lamp_pool(level: f32) -> f32 {
    // In dark rooms the last few levels otherwise draw the outline of
    // individual shadow cells on a floor or ceiling.
    let low = smoothstep(0.0, 0.5, level);
    // Separate the pools of light from neighbouring clusters. A torch
    // close to the camera still reaches full strength on the surface.
    let pool = mix(low, pow(level, 0.9), climate[C_SURFACE].x) * lamp_falloff(level, climate[C_SURFACE].y);
    // A small loss at the dim end keeps ice slightly cooler between
    // lamps without extinguishing level-seven plants across the room.
    return pool * mix(1.0, smoothstep(0.0, 0.65, level), 0.20 * climate[C_SURFACE].z);
}

// Keep the mean intensity of the old pulse for steady light sources.
fn lamp_strength(flicker: f32) -> f32 {
    return select(0.96 + 0.04 * flicker, 1.0, reduced_flashing) * climate[C_SURFACE].w;
}

fn lamp_light(position: vec3<f32>, level: f32) -> vec3<f32> {
    let fixed = lamp_light_of(position, level, no_source()) * lamp_strength(0.0);
    return lamp_highlights(max(fixed, moving_lamps(local_probe(position, vec3<f32>(0.0)))));
}

fn lamp_light_of(position: vec3<f32>, block_level: f32, source: Source) -> vec3<f32> {
    let level = mix(block_level, source.level, source.share);
    if level <= 0.0 { return vec3<f32>(0.0); }
    // The brightest channel is 1, so a colour changes the hue of the light and not how far it reaches.
    let around = lamp_color(position);
    // The engine colour grid crosses walls. Prefer a visible emitter whose
    // distance fits the local light level, even beside a brighter hidden one.
    let hue = mix(around.rgb, source.color, source.share);
    return lamp_hue(hue, max(around.a, source.share)) * lamp_pool(level);
}

// The light of the lamps on a surface: with rays the lamps it sees and a rest that comes round the corner from the walls,
// without them a guess from the side the lamp must be on.
const LAMP_REST: f32 = 0.34;

fn lamps_on(position: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, level: f32, soft: f32, shade: f32, screen: vec2<f32>, probe: vec4<f32>, absorbed: vec3<f32>) -> vec3<f32> {
    var bounce = vec3<f32>(0.0);
    var glass = vec3<f32>(1.0);
    var flicker = 0.0;
    var power_in_range = level > 0.0 || block_light_color(position).a > 0.0;
    let fixed = lamp_probe(position, face);
    if lamp_relief && fixed.w > 0.0 {
        if !power_in_range {
            power_in_range = direct_sample(fixed.xyz, LIGHT_ROW).a > 0.0;
        }
        if probe.w > 0.0 && any(absorbed > vec3<f32>(0.0)) {
            let energy = local_sample(probe.xyz, 0.0).rgb;
            glass -= probe.w * colored_lamps * saturate(absorbed / max(energy, vec3<f32>(0.002)));
        }
        let reflected = direct_sample(fixed.xyz, BOUNCE_ROW);
        let illumination = reflected.rgb;
        flicker = reflected.a * fixed.w;
        let power = max(illumination.r, max(illumination.g, illumination.b));
        bounce = mix(FLAME * power, illumination, colored_lamps) * fixed.w * climate[C_SURFACE].w;
    }
    // A cached lamp can outlive the emitting block. The colour volume
    // provides a coarse range check even beyond the vanilla light diamond.
    if !power_in_range {
        return bounce;
    }
    let rays = traced_lamps(position, face, normal, level, soft, screen);
    var light = vec3<f32>(0.0);
    var traced = rays.share;
    var indirect = lamp_hue(rays.around, 1.0) * lamp_pool(mix(level, rays.radial, 0.92));
    // What a hidden lamp sends round the corner fades out as another one comes into view. Dropping it at the first glimpse
    // of a weak lamp draws the edge of that lamp's light on a pale wall, darker inside than outside.
    let faint = 1.0 - smoothstep(0.0, 0.15, max(rays.direct.r, max(rays.direct.g, rays.direct.b)));
    if traced < 1.0 || rays.missed > 0.0 || faint > 0.0 {
        // A face turned to the lamp gets more of its light than one it only brushes.
        let source = source_of(position, normal, level, soft);
        // A hidden panel can fill both the ray budget and Horizon's 24 slots
        // per cell. Recover a visible torch only where its light level fits.
        traced *= 1.0 - max(source.share, smoothstep(0.04, 0.18, level)) * rays.missed;
        // The floor beside a torch still receives the diffuse bounce when
        // the block underneath it hides the flame.
        let local = lamp_hue(source.color, 1.0) * lamp_pool(source.level);
        let fill = smoothstep(0.10, 0.34, source.level) * (1.0 - smoothstep(0.45, 0.75, source.level));
        indirect = mix(indirect, local * (1.0 + 0.75 * fill), source.share * faint);
        let relief = select(0.0, source.share, lamp_relief);
        light = lamp_light_of(position, level, source) * mix(mix(shade, 1.0, 0.5), 0.55 + 0.80 * source.turned * source.turned, relief);
    }
    if traced > 0.0 {
        let rest = indirect * LAMP_REST * mix(shade, 1.0, 0.5);
        // Where it is bright already, what the walls add hardly shows.
        let bright = max(rays.direct.r, max(rays.direct.g, rays.direct.b));
        light = mix(light, rays.direct + rest * (1.0 - 0.6 * bright), traced);
    }
    return light * lamp_strength(flicker) * glass + bounce;
}

// 1 in the light, 0 in the shadow. The edge is sharp where a thing touches its shadow and gets wider with the distance
// between them (after Fernando's percentage-closer soft shadows, 2005), but only as wide as a low sun in thin mist would
// make it. Samples lie on a sunflower spiral, turned by a different angle in every pixel. Each one slides along the surface
// that is being lit, so a wide edge never makes a flat field shade itself.
const SUN_SPREAD: f32 = 0.060;
const WIDEST: f32 = 1.1;

// The blocker search and penumbra filter sample the same spiral.
fn sun_tap(i: u32, count: u32, turn: f32, radius: f32, right: vec3<f32>, up: vec3<f32>) -> vec3<f32> {
    let angle = f32(i) * 2.39996 + turn;
    return (right * cos(angle) + up * sin(angle)) * sqrt((f32(i) + 0.5) / f32(count)) * radius;
}

fn sun_shadow(position: vec3<f32>, normal: vec3<f32>, sky_level: f32, screen: vec2<f32>, scatter: f32) -> f32 {
    let gate = smoothstep(0.72, 1.0, sky_level);
    let agree = climate[C_LIGHT].w;
    if !shadows || agree <= 0.0 || sky_level <= 0.02 { return gate; }
    let here = shadow_position(position);
    let extent = abs(here * 2.0 - 1.0);
    let edge = smoothstep(0.84, 0.985, max(extent.x, max(extent.y, extent.z)));
    var beyond = gate;
    if edge > 0.0 { beyond *= terrain_sun(position, frame.light_direction); }
    if edge >= 1.0 { return mix(gate, beyond, agree); }
    let sunward = frame.light_direction;
    let facing = dot(normal, sunward);
    // Texels get larger away from the camera, most of all along the line from it.
    let k = frame.shadow_distortion;
    let off = (frame.shadow_view_proj * vec4<f32>(position, 1.0)).xy;
    let wider = 1.0 + length(off) * k / max(1.0 - k, 0.02);
    let texel = frame.shadow_center_texel * wider * wider;
    // The lower the light stands over the face, the longer a texel's step along it.
    let start = position + normal * texel * (2.6 - 1.6 * saturate(facing)) + sunward * texel;

    var lit = 0.0;
    if shadow_softness == 0u {
        let p = shadow_position(start);
        lit = textureSampleCompareLevel(shadow_map, shadow_sampler, p.xy, p.z);
    } else {
        // Noon and midnight can put the light exactly on the vertical axis.
        let axis = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(sunward.z) > 0.95);
        let right = normalize(cross(sunward, axis));
        let up = cross(right, sunward);
        let slide = -normal / max(facing, 0.12) * step(0.02, facing);
        let turn = moving_noise(screen * frame.resolution) * 2.0 * PI;

        // How far away is what stands in the light?
        let rows = frame.shadow_view_proj;
        let blocks = 1.0 / max(length(vec3<f32>(rows[0].z, rows[1].z, rows[2].z)), 1e-6);
        let looks = select(4u, 6u, shadow_softness > 1u);
        var gap = 0.0;
        var hits = 0.0;
        for (var i = 0u; i < looks; i += 1u) {
            let o = sun_tap(i, looks, turn, WIDEST, right, up);
            let p = shadow_position(start + o + sunward * dot(slide, o));
            let there = textureLoad(shadow_map, clamp(vec2<i32>(p.xy * frame.shadow_resolution), vec2<i32>(0), vec2<i32>(i32(frame.shadow_resolution) - 1)), 0);
            if there < p.z - 0.15 / blocks {
                gap += (p.z - there) * blocks;
                hits += 1.0;
            }
        }
        let least = texel * 1.3;
        // Diffusion in coloured glass broadens the penumbra with distance.
        let spread = SUN_SPREAD + 0.085 * scatter;
        let radius = clamp(gap / max(hits, 1.0) * spread, least, max(WIDEST, least));
        let samples = select(6u, 12u, shadow_softness > 1u || scatter > 0.2);
        for (var i = 0u; i < samples; i += 1u) {
            let o = sun_tap(i, samples, turn, radius, right, up);
            let p = shadow_position(start + o + sunward * dot(slide, o));
            lit += textureSampleCompareLevel(shadow_map, shadow_sampler, p.xy, p.z);
        }
        lit /= f32(samples);
    }
    // Light doesn't reach where the sky doesn't, even past the edge of the map.
    lit *= smoothstep(0.0, 0.25, sky_level);
    return mix(gate, mix(lit, beyond, edge), agree);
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
    let nearby = 1.0 - smoothstep(0.39, 0.48, far);
    let under = 1.0 - smoothstep(0.0, max(2.0 * field.w, 1.0), over);
    let tint = mix(vec3<f32>(1.0), field.rgb, strength * nearby * under);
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
    let shade = vibe_shade(normal);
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
            let contact = 1.0 - smoothstep(0.02, 0.15, lift);
            occlusion = mix(vertex_ao, mix(0.16, 1.0, absorption.a), cell.w * contact);
        }
    }
    let fixed = lamps_on(position, face, normal, levels.x, soft, shade, screen, cell, absorption.rgb);
    let lamps = max(fixed, moving_lamps(cell)) * mix(occlusion, 1.0, 0.35);
    // Daylight drowns lamps in the street, not in a room or under a deep roof.
    let daylight_at_face = smoothstep(0.12, 0.8, levels.y);
    let daylight_gain = mix(1.0, 0.75 / 1.78, climate[C_SUN_COLOR].w);
    let gain = mix(1.0, daylight_gain, daylight_at_face * climate[C_SURFACE].x);
    var total = lamp_highlights(lamps * gain);
    var sky = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    var scattered = vec3<f32>(0.0);
    var bounce = vec3<f32>(0.0);
    var beam = vec3<f32>(1.0);
    var power = 0.0;
    if cell.w > 0.0 && levels.y > 0.0 {
        sky = mix(sky, local_sample(cell.xyz, 1000.0), cell.w);
        if colored_lamps > 0.0 {
            let glass = local_sample(cell.xyz, 1200.0);
            // Solid neighbours have no light sample. Counting their
            // zero absorption as clear light draws a pale rim at a wall.
            let open = max(absorption.a, 0.001);
            let weight = cell.w * colored_lamps / open;
            scattered = glass.rgb * weight;
            power = max(scattered.r, max(scattered.g, scattered.b));
            if power > 0.0 {
                sky.a = mix(sky.a, saturate(sky.a / open), smoothstep(0.0, 0.3, power));
                // Keep a sunlit surface from receiving its own reflection.
                let visible = saturate(glass.a / open);
                let facing = saturate(dot(face, frame.light_direction));
                let receive = mix(1.0, 0.32 * (1.0 - visible), facing);
                bounce = local_sample(cell.xyz, 1400.0).rgb * (weight * receive);
            }
            // Blocked rays carry no colour. Normalise by the open
            // fraction to keep a white rim out of the penumbra.
            let loss = sky.rgb * colored_lamps / max(glass.a, 0.001);
            beam -= mix(scattered, loss, 0.27 * smoothstep(0.0, 0.6, glass.a / open));
        }
    }
    // Light scattered from the floor can reach a corner that sees
    // little of the sky. Keep some contact shade at the join.
    // At the last skylight vertex, fade the fill before the probe switches off.
    let daylight = smoothstep(0.0, 0.4, levels.y);
    let clouds = cloud_light(position, levels.y);
    let fill = mix(0.26 * (1.0 - sky.a) * levels.y, 0.82, daylight * smoothstep(0.0, 0.65, power));
    let contact = mix(occlusion, 1.0, fill) * terrain_sky(position, face);
    total += climate[C_AMBIENT].rgb * contact * shade;
    // Under the open sky the side towards the sun is warmer than the other one, and lit snow throws some light back up.
    let side = dot(normal.xz, climate[C_SUN].xz);
    var above = clouds.sky * (1.0 - 0.18 * side) + climate[C_GLOW].rgb * (0.10 + 0.20 * max(side, 0.0)) * clouds.sun;
    let openness = sky.a * (1.45 - 0.45 * sky.a);
    let diffuse = mix(0.35, 1.0, openness);
    above *= diffuse;
    let reflected = mix(0.12, 1.0, openness);
    let ground = climate[C_BOUNCE].rgb * mix(0.22, 1.0, clouds.sun);
    above += ground * (0.5 - 0.5 * normal.y) * levels.y * reflected;
    above *= 1.0 - scattered * 0.94;
    above += ground * (power - scattered) * mix(0.18, 0.31, saturate(normal.y));
    // Let weak lateral daylight reach a ceiling. Only a sealed path
    // should lose the last of the diffuse sky term.
    let skylight = smoothstep(0.0, 0.035, sky.a);
    total += above * pow(levels.y, 1.4) * contact * shade * skylight;

    // Reflected sunlight arrives from the room and already accounts for
    // blocked faces. Fade it out when the last opening closes.
    total += climate[C_LIGHT].rgb * bounce * 1.5 * daylight * clouds.sun;

    var direct = vec3<f32>(0.0);
    var reach = 0.0;
    let from_light = dot(normal, climate[C_LIGHT_FROM].xyz);
    let facing = saturate((from_light + soft) / (1.0 + soft));
    if facing > 0.0 && any(climate[C_LIGHT].rgb > vec3<f32>(0.0)) {
        // Light goes through a block of leaves, so it is what stands in front of that block that shades it.
        let thin = soft > 0.6;
        let probe = position + frame.light_direction * select(sun_offset, 0.9, thin);
        reach = sun_shadow(probe, select(face, frame.light_direction, thin), levels.y, screen, power);
        reach *= clouds.sun;
        direct = climate[C_LIGHT].rgb * facing * reach;
        direct *= saturate(beam);
    }
    // The lamps in the ceiling of the Inner Earth stand in for a sun. No shadow map follows them.
    let ceiling = saturate(dot(normal, vec3<f32>(0.520, 0.720, 0.460)) + soft * 0.3);
    direct += climate[C_CEILING].rgb * ceiling * occlusion;
    total += direct + flash_light(position, normal, levels.y) * occlusion;
    return Lit(total, lamps, direct, reach, clouds);
}
