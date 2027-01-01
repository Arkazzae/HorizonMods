#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["wgpu==0.33.0"]
# ///
"""Exercise Skyreach's lighting functions on the GPU with synthetic block and light samples."""
import re
import struct
from array import array
from pathlib import Path

from wgpu.utils.compute import compute_with_buffers

from variants import with_constants

ROOT = Path(__file__).resolve().parents[1]


def source(name):
    return (ROOT / f"{name}.wgsl").read_text()


def functions(module, names):
    return "\n".join(re.search(rf"^fn {name}\(.*?^}}", module, re.M | re.S)[0]
                     for name in names.split())


def shader(pack):
    common = source("pack/common")
    light = source("pack/light")
    rays = source("rays/lamp_rays")
    lamps = source(f"{pack}/lamp_rays")
    return with_constants("\n".join([
        common[:common.index("fn mod_is_live")],
        functions(common, "luma saturated daylight_foliage lamp_falloff fog_amount fade_out"), functions(source("pack/helpers"), "film"),
        source("pack/local_lamps"), source("pack/lamp_grid"), source("pack/palette"),
        source("pack/climate_layout"), source("pack/sky_visibility"),
        source("pack/dome"), functions(source("pack/sky_dome"), "dome_direction"),
        functions(source("pack/snowfall"), "forward"),
        functions(source("pack/cloud_view"), "sunbeams"),
        functions(source("pack/bins"), "lets_light_through"), source("pack/lamps_visible").split("fn sky_open")[0],
        light[light.index("const NEST_LIGHT"):light.index("fn light_pair")],
        light[light.index("fn local_probe"):light.index("fn lamp_value")],
        light[light.index("fn lamp_shape"):light.index("fn emitter_at")],
        light[light.index("fn local_emitters"):light.index("// 1 in the light, 0 in the shadow")],
        functions(rays, "beam_weight missing_light"),
        functions(light, "radial_level"),
        lamps[lamps.index("fn level_in_sight"):lamps.index("fn lamp_returns")],
        functions(lamps, "lamp_returns"),
        FIXTURE,
    ]))


# Only the engine inputs, scene geometry and texture lookups are simulated.
FIXTURE = """
struct Frame {
    mods: array<vec4f, 8>,
    dimension: i32,
    eye_in: u32,
    luminance: vec3f,
    fog_render: vec2f,
    camera_position: vec3f,
    dynamic_light_count: u32,
    dynamic_lights: array<vec4f, 16>,
}
var<private> frame: Frame;
var<private> climate: array<vec4f, 1160>;
const mist_quality = 2u;
var<private> gap: vec3f;
fn dome_transmission(uv: vec2f) -> f32 {
    return 1.0 - smoothstep(0.030, 0.045, distance(dome_direction(uv), gap));
}
const lamp_relief = true;
const BLOCK_FLUID_NONE = 0u;
struct GridBlock { material: u32, fluid: u32, fluid_level: u32, filled: bool }
var<private> obstruction: GridBlock;
var<private> moving: vec4f;
var<private> stationary: vec4f;
var<private> small_light: vec4f;
var<private> intercepted: f32;
var<private> around_corner: vec3f;
var<private> ray: f32;
var<private> field: vec4f;
var<private> far_lamps: array<u32, 7>;
fn block_at(cell: vec3i) -> GridBlock {
    if cell.x == 1 { return obstruction; }
    return GridBlock();
}
fn block_corner(cell: vec3i) -> vec3f { return vec3f(cell); }
fn horizon_decode(color: vec3f) -> vec3f { return pow(color, vec3f(2.2)); }
fn local_sample(at: vec3f, row: f32) -> vec4f {
    if row == f32(DYNAMIC_ROW) { return moving; }
    if row == f32(SMALL_LIGHT_ROW) { return small_light; }
    if row == 0.0 { return stationary; }
    return vec4f(0.0);
}
fn direct_sample(at: vec3f, row: i32) -> vec4f {
    if row == DIRECTION_ROW { return vec4f(0.0, 0.0, 0.0, intercepted); }
    if row == BOUNCE_ROW { return vec4f(around_corner, 0.0); }
    return select(vec4f(0.0), stationary, row == LIGHT_ROW);
}
fn emitter_at(at: vec2i) -> vec4f { return vec4f(0.0); }
fn traced_lamps(p: vec3f, face: vec3f, normal: vec3f, level: f32, soft: f32, screen: vec2f) -> Traced {
    if ray < 0.0 { return no_rays(); }
    return Traced(vec3f(ray), vec3f(1.0), 1.0, 0.0, 0.0);
}
fn pool_traced(p: vec3f) -> f32 { return select(1.0, 0.0, ray < 0.0); }
fn block_light_color(p: vec3f) -> vec4f { return field; }

@group(0) @binding(0) var<storage, read_write> results: array<vec4f>;
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3u) {
    let n = id.x;
    let t = f32(n) / 32.0;
    let start = 14u * n;
    ray = -1.0;
    frame.luminance = vec3f(0.2126, 0.7152, 0.0722);
    frame.fog_render = vec2f(180.0, 256.0);
    climate[C_SURFACE] = vec4f(0.0, 0.0, 0.0, 1.5);

    // One torch to sixteen separate drops on a lit shelf. Horizon's
    // extra colour saturates even though its block light stays the same.
    let p = vec3f(0.5);
    let count = min(n + 1u, 16u);
    frame.dynamic_light_count = count;
    for (var i = 0u; i < count; i++) {
        frame.dynamic_lights[i] = vec4f(p + vec3f(3.0, 0.0, 0.0), 14.0);
    }
    let dye = saturate(vec3f(0.70, 0.33, 0.08) * f32(count));
    moving = moving_light(vec3i(0), GridBlock(), false);
    let filtered = filter_moving(p, vec3f(0.0), 11.0 / 15.0, dye);
    let lamps = max(vec3f(0.75, 0.42, 0.20), moving_lamps(local_probe(p, vec3f(0.0))));
    let lit = lamp_highlights(lamps) + filtered.rgb * 1.2;
    results[start] = vec4f(film(lit), lamp_highlights(vec3f(5.0 * t)).r);

    // A solid wall, thin ground cover, a plant and the side of a pack.
    var wall: vec4f;
    for (var k = 0u; k < 4u; k++) {
        let material = array(0u, M_SLIGHT, M_CHANTERELLE, 0x8088u)[k];
        obstruction = GridBlock(material, 0u, 0u, true);
        moving = moving_light(vec3i(0), GridBlock(), false);
        let sample = filter_moving(p, vec3f(0.0), 11.0 / 15.0, dye);
        wall[k] = sample.a;
    }
    results[start + 1u] = wall;

    // Approach a fixed patch of lichen across a bin boundary, with an
    // empty history and then a remembered warm source on the same cell.
    frame.camera_position = vec3f(20.0 - 16.0 * t, 0.0, 0.0);
    let level = local_reach(M_GLOW_STILL) / 15.0;
    let hue = local_tint(M_GLOW_STILL);
    field = vec4f(horizon_decode(hue), 0.70);
    stationary = vec4f(hue, 1.0) * (level * level / (0.84 * 0.84));
    let pos = -frame.camera_position;
    let normal = vec3f(0.0, 1.0, 0.0);
    let first = source_of(pos, normal, level, 0.0);
    climate[C_LAMPS] = vec4f(0.0, 0.5, 0.0, level);
    climate[C_LAMPS + 1u] = vec4f(1.0, 0.4, 0.2, 1.0);
    let later = source_of(pos, normal, level, 0.0);
    results[start + 2u] = vec4f(first.color.g - first.color.r, first.level,
        distance(first.color, later.color), abs(first.level - later.level));

    // A real tile source beyond both colour volumes must beat an old
    // warm screen sample. Moving the camera must keep the same world tint.
    field = vec4f(0.0);
    stationary = vec4f(0.0);
    frame.camera_position = vec3f(-48.0 - 32.0 * t, 0.0, 0.0);
    let far = vec3f(0.5, 0.0, 0.5) - frame.camera_position;
    far_lamps[3] = 1u;
    far_lamps[4] = (5u << 4u) | 1u;
    far_lamps[5] = 7u << 27u;
    far_lamps[6] = 0xa8ffb8u;
    let known = source_of(far, normal, level, 0.0);
    let dark = tile_source(far, normal, 0.0, 0.0);

    // Approach the same wall through a tint-grid step, the lamp volume
    // and its inner atlas. The camera moves from sky to cave. The local
    // field sees the same hue but more than one overlapping emitter.
    frame.camera_position = vec3f(-75.0 + 72.0 * t, 0.0, 0.0);
    let at = vec3f(0.5, 0.0, 0.5) - frame.camera_position;
    field = select(vec4f(0.0), vec4f(1.0, 0.4, 0.2, 0.7), at.x < 56.0);
    stationary = vec4f(hue, 1.0) * 0.68;
    climate[C_SURFACE] = vec4f(t, 0.0, 0.0, 1.5 - t * 0.6);
    let resolved = source_of(at, normal, level, 0.0);
    let incident = lamps_on(at, normal, normal, level, 0.0, 1.0, vec2f(0.0),
        local_probe(at, normal), vec3f(0.0));
    results[start + 8u] = vec4f(resolved.level, incident);
    climate[C_SURFACE] = vec4f(0.0, 0.0, 0.0, 1.5);

    // Behind a partition, only visible light counts. A cluster of hidden
    // lamps must neither dim a visible one nor leak through a sealed wall.
    frame.camera_position = vec3f(0.0);
    let receiver = vec3f(0.5, 0.0, 0.5);
    intercepted = 12.0 * t;
    let behind = source_of(receiver, normal, level, 0.0);
    stationary = vec4f(0.0);
    intercepted = 1.0;
    let sealed = source_of(receiver, normal, level, 0.0);
    results[start + 9u] = vec4f(lamps_seen(lamp_light_of(level, behind), behind, 1.0),
        length(lamps_seen(lamp_light_of(level, sealed), sealed, 1.0)));
    far_lamps[3] = 0u;
    let cleared = tile_source(far, normal, level, 0.0);
    results[start + 7u] = vec4f(known.color.g - known.color.r, known.level, dark.share, cleared.share);

    // At a shared edge both faces see the same lichen. Vary the mesh
    // light and the fraction of the interpolation footprint inside rock.
    let probe = local_probe(receiver, normal);
    field = vec4f(horizon_decode(hue), 1.0);
    intercepted = 0.0;
    let covered = length(lamps_on(receiver, normal, normal, 0.0, 0.0, 1.0, vec2f(0.0), probe, vec3f(0.0)));
    let open = 0.5 + 0.5 * t;
    small_light = vec4f(4.0 / 15.0, 1.0, 0.0, 0.0) * open;
    stationary = vec4f(hue, 1.0) * 0.09;
    let stepped = floor(t * 3.0) / 15.0;
    let face = lamps_on(receiver, normal, normal, stepped, 0.0, 1.0, vec2f(0.0), probe, vec3f(0.0));
    results[start + 10u] = vec4f(face, covered);

    // A traced lamp in a pale room with plenty of light from the walls. Walk out of the diamond of block light, then
    // from the dark into the beam.
    small_light = vec4f(0.0);
    stationary = vec4f(1.0, 1.0, 1.0, 1.0) * 0.05;
    around_corner = vec3f(0.10);
    ray = 0.12;
    let across = lamps_on(receiver, normal, normal, max(0.0, 0.1 - 0.2 * t), 0.0, 1.0, vec2f(0.0), probe, vec3f(0.0)).r;
    ray = 0.5 * t * t;
    let into_beam = lamps_on(receiver, normal, normal, 0.1, 0.0, 1.0, vec2f(0.0), probe, vec3f(0.0)).r;
    let outside = lamps_on(receiver, normal, normal, 0.0, 0.0, 1.0, vec2f(0.0), probe, vec3f(0.0)).r;
    // The map of lamps around the camera ends. Beyond it only block light counts.
    stationary = vec4f(0.0);
    let unknown = lamps_on(receiver, normal, normal, 0.0, 0.0, 1.0, vec2f(0.0), probe, vec3f(0.0)).r;
    results[start + 11u] = vec4f(across, into_beam, outside, unknown);
    // Rays see the same lamp on a wall that crosses the edge of that map, 40 blocks away. No block light gets there.
    around_corner = vec3f(0.0);
    stationary = vec4f(0.05);
    ray = 0.5;
    let away = vec3f(30.0 + 14.0 * t, 0.0, 0.5);
    let edge = lamps_on(away, normal, normal, 0.0, 0.0, 1.0, vec2f(0.0), local_probe(away, normal), vec3f(0.0)).r;
    results[start + 13u] = vec4f(edge, 0.0, 0.0, 0.0);
    stationary = vec4f(0.0);
    ray = -1.0;

    // One lantern eight blocks away, from straight ahead round to a diagonal. Block light counts the steps along the axes.
    stationary = vec4f(1.0) * (49.0 / 225.0);
    let turn = t * 0.7853982;
    let steps = 8.0 * (cos(turn) + sin(turn));
    let round = lamps_on(receiver, normal, normal, 1.0 - steps / 15.0, 0.0, 1.0, vec2f(0.0), probe, vec3f(0.0));
    results[start + 12u] = vec4f(round, t + lamp_returns(vec3f(t), vec3f(t), vec3f(0.3)).x);

    let cave = lamp_pool(level);
    climate[C_SURFACE].z = t;
    results[start + 3u] = vec4f(lamp_pool(level) / cave, beam_weight(t * 0.1, 0.0),
        missing_light(1.0, 1.0 - t, 0.0, 0.01, 0.0, 17u),
        missing_light(1.0, 1.0, 1.0, 0.01, 0.2, 24u));

    var sky: Heavens;
    sky.altitude = 50.0;
    sky.daylight = 1.0;
    sky.sun = normalize(vec3f(1.0, 1.0, 0.0));
    let day = palette(sky);
    let leaf = vec3f(0.12 + t * 0.08, 0.6, 0.03);
    let green = daylight_foliage(leaf, 1.0);
    results[start + 4u] = vec4f(green, luma(green) - luma(leaf));
    results[start + 5u] = vec4f(fog_amount(256.0 * t, day.density),
        luma(day.light) / luma(day.ambient + day.sky_light),
        distance(leaf, daylight_foliage(leaf, 0.0)), beam_weight(-t, 0.0));

    // A gap at x/z = (0, 0) above the camera. Turn the sun around it.
    // Only the ray on the far side of the gap should catch the light.
    let axis = vec3f(cos(t * 6.2831853), 0.0, sin(t * 6.2831853));
    gap = vec3f(0.0, 1.0, 0.0);
    climate[C_CLOUDS].x = 192.0;
    climate[C_SUN] = vec4f(normalize(gap + 0.3 * axis), 0.0);
    climate[C_GLOW].w = 1.0;
    climate[C_CLOUD_DRIFT].z = 1.0;
    climate[C_LIGHT] = vec4f(1.0);
    let along = normalize(gap - 0.3 * axis);
    let aside = normalize(gap + 0.3 * cross(axis, gap));
    let shaft = sunbeams(along, 1.0, 0.5).x;
    let off_axis = sunbeams(aside, 1.0, 0.5).x;
    let opaque = sunbeams(along, 0.0, 0.5).x;
    climate[C_SUN].y *= -1.0;
    results[start + 6u] = vec4f(shaft, off_axis, opaque, sunbeams(along, 1.0, 0.5).x);
}
"""


def check_jungle():
    code = "const SEA_LEVEL = 63.0;\n" + functions(source("pack/climate"), "jungle_profile") + """
@group(0) @binding(0) var<storage, read_write> profiles: array<vec4f>;
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3u) {
    let i = id.x;
    let biome = array<u32,8>(6, 6, 7, 0, 6, 6, 6, 0)[i];
    profiles[i] = jungle_profile(biome, vec2f(1), vec2f(select(1.0, 0.1, i==7u)),
        select(1.0, 0.0, i==6u), select(1.0, 0.0, i==4u),
        select(73.0, 140.0, i==5u), select(0.42, 1.0, i==1u));
}
"""
    samples = compute_with_buffers({}, {0: (8, 4, "f")}, code, n=8)[0].tolist()
    shade, clearing, sparse, plains, submerged, high, night, exit_band = samples
    assert 0 < clearing[3] < sparse[3] < shade[3] <= 1
    assert night[2] == 0 and night[3] < shade[3]
    assert 0.8 < exit_band[0] < shade[0], "jungle tint snapped at the river"
    assert all(sample[2:] == [0, 0] for sample in (plains, submerged, high))


def check_relief():
    # A ridge east of a meadow, seen from another chunk. The same
    # world coordinates must have the same shade after the camera moves.
    code = """
const SEA_LEVEL = 63.0;
struct Frame { dimension: i32, camera_position: vec3f }
var<private> frame: Frame;
@group(0) @binding(0) var<storage, read> far_relief: array<u32>;
@group(0) @binding(1) var<storage, read_write> samples: array<vec4f>;
""" + functions(source("pack/common"), "fade_out") + source("pack/relief") + """
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3u) {
    frame.camera_position = vec3f(-32.0*f32(id.x), 64.0+64.0*f32(id.x), -128);
    let eye = frame.camera_position;
    let p = vec3f(0,64,0) - eye;
    let east = normalize(vec3f(1,0.12,0));
    let west = normalize(vec3f(-1,0.12,0));
    let up = vec3f(0,1,0);
    samples[id.x] = vec4f(terrain_sun(p, east, 0.0), terrain_sun(p, west, 0.0),
        terrain_sky(p+vec3f(5,0,0), up), terrain_sun(p+vec3f(-2200,0,0), east, 0.0));
    let local = vec4f(frame.camera_position.y - 1.5, 6, 0.5, 0.1);
    samples[2u + id.x] = vec4f(mist_layer(p, local, 1.0).x,
        mist_layer(p+vec3f(9,0,0), local, 1.0).x,
        mist_layer(p+vec3f(-600,0,0), local, 1.0).x,
        mist_layer(p, local, 0.0).x);
    // A tower ten blocks wide stands further north. Walk away from its wall. No gap may let the sun through.
    var lit = 0.0;
    for (var i = 0u; i < 800u; i++) {
        lit = max(lit, terrain_sun(vec3f(47.9 - f32(i) * 0.25, 64, -67) - eye, east, 0.0));
    }
    // Its wall and roof stay in the light, and so does the ground beside it and far behind it.
    // The wall stands inside its cell, as most of them do.
    let wall = min(terrain_sun(vec3f(56.6, 90, -67) - eye, east, 0.0), terrain_sun(vec3f(53, 124, -67) - eye, east, 0.0));
    let beside = min(terrain_sun(vec3f(0, 64, -55) - eye, east, 0.0), terrain_sun(vec3f(-500, 64, -67) - eye, east, 0.0));
    // The shadow map covers what is near, and a little later in the morning the shade is shorter by just as much.
    let covered = terrain_sun(vec3f(0, 64, -67) - eye, east, 400.0);
    samples[4u + id.x] = vec4f(lit, wall, beside, covered);
    let later = normalize(vec3f(1,0.15,0));
    samples[6u + id.x] = vec4f(terrain_sun(vec3f(-320, 64, -67) - eye, later, 0.0), terrain_sun(vec3f(-320, 64, -67) - eye, east, 0.0),
        terrain_sun(vec3f(-900, 64, 800) - eye, east, 0.0), terrain_sun(vec3f(-900, 64, 800) - eye, west, 0.0));
}
"""
    side, grid = 512, 4 + 512 * 512
    slope = struct.unpack("I", struct.pack("f", 0.12))[0]
    fine = array("I", [2**32 - 512, 2**32 - 512, side, slope]) + array("I", [32769 + 64]) * (side * side)
    for z in range(236, 276):
        for x in range(260, 263):
            fine[4 + z * side + x] += 9
    for z in range(220, 225):
        for x in range(280, 285):
            fine[4 + z * side + x] += 60
    # Further out a mountain stands on a plain that only the wide grid holds.
    wide = array("I", [2**32 - 2048, 2**32 - 2048, side, slope]) + array("I", [32769 + 64]) * (side * side)
    for z in range(340, 370):
        for x in range(170, 180):
            wide[4 + z * side + x] += 150

    def shade(words, cell):
        """What the mod notes for light from the east (src/relief.rs)."""
        out = array("I", [0]) * (side * side)
        for z in range(side):
            high, run = -2000.0, 0
            for x in reversed(range(side)):
                at = z * side + x
                low = high - 0.12 * cell
                out[at] = int((low + 1024) * 16) | (run + cell) << 16 if low > -1024 else 0
                top = words[4 + at] - 32769
                if top > high:
                    high, run = top, 0
                high -= 0.12 * cell
                run += cell
        return out

    shades = shade(fine, 2) + shade(wide, 8)
    assert len(fine) == len(wide) == grid

    def run():
        return compute_with_buffers({0: fine + wide + shades}, {1: (8, 4, "f")}, code, n=2)[1].tolist()
    before, after, ground, flight, tower, tower_after, far, far_after = run()
    lit, wall, beside, covered = tower
    assert lit < 0.25, "the shadow of a tower starts away from its wall or breaks into pieces"
    assert wall == 1 and beside > 0.99, "a tower shades its own wall or the ground beside it"
    assert covered == 1, "the height field shades what the shadow map covers"
    later, earlier, valley, sunny = far
    assert later > earlier + 0.1, "the shade did not follow the sun"
    assert valley < 0.25 and sunny == 1, "a distant mountain casts no shade"
    assert all(abs(a - b) < 0.001 for a, b in zip(tower + far, tower_after + far_after)), "shade moved with the camera"
    assert ground[:3] == flight[:3] == [64, 73, 69], "sunlit mist moved with the camera"
    assert [ground[3], flight[3]] == [62.5, 126.5], "local weather lost its original height"
    east, west, sky, missing = before
    assert max(abs(a - b) for a, b in zip(before, after)) < 0.001, "a fixed point changed shade with the camera"
    assert east < 0.4 and west == missing == 1 and 0.5 < sky < 1
    fine[4 + 256 * side + 256] = 0
    assert run()[2][:3] == [69, 73, 69], "missing tile supplied a mist height"
    # The mod clears both headers.
    fine[:4] = wide[:4] = array("I", [0] * 4)
    standalone = run()
    assert standalone[:2] == [[1.0] * 4] * 2, "stale terrain shaded the standalone pack"
    assert standalone[2][:3] == standalone[3][:3] == [69] * 3, "standalone mist followed the camera"


def check_overcast():
    """Under grey clouds most light comes from overhead, so a rainy noon must not look like night."""
    common = source("pack/common")
    code = common[common.index("struct Heavens {"):common.index("// Weatherfront v1")] + functions(common, "luma") + """
struct Frame { fog_render: vec2f, luminance: vec3f }
var<private> frame: Frame;
""" + source("pack/palette") + """
@group(0) @binding(0) var<storage, read_write> skies: array<vec4f>;
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3u) {
    frame.fog_render = vec2f(200.0, 256.0);
    frame.luminance = vec3f(0.2126, 0.7152, 0.0722);
    var sky: Heavens;
    sky.daylight = select(1.0, 0.0, id.x == 4u);
    sky.altitude = select(50.0, -50.0, id.x == 4u);
    sky.sun = vec3f(0.0, sign(sky.altitude), 0.0);
    sky.moon = -sky.sun;
    sky.clouds = select(1.0, 0.0, id.x == 0u);
    sky.storm = select(0.0, 1.0, id.x == 2u);
    sky.snow = select(0.0, 1.0, id.x == 3u);
    let p = palette(sky);
    skies[id.x] = vec4f(luma(p.sky_light + p.ambient), luma(p.horizon), luma(p.light), p.exposure);
}
"""
    clear, rain, storm, snow, night = compute_with_buffers({}, {0: (5, 4, "f")}, code, n=5)[0].tolist()
    assert 2.2 < rain[0] / rain[1] < 3.0, "overcast light does not fit the grey of the sky"
    assert rain[0] + rain[2] < 0.5 * (clear[0] + clear[2]), "a rainy day is as bright as a clear one"
    assert rain[0] > 3.0 * night[0], "a rainy noon is as dark as night"
    assert night[0] < storm[0] < 0.75 * rain[0], "a thunderstorm should be darker than rain"
    assert 1.5 < snow[0] / snow[1] < 2.1, "snow under clouds outshines the sky"
    assert 1.2 * clear[3] < rain[3] < 1.5 * clear[3], "the eye does not adapt to rain"
    assert storm[3] == clear[3], "a thunderstorm was brightened"


def check_cloud_shade():
    """The shade of a white cloud gets its light from the cloud. Rain and night take light away instead."""
    code = source("pack/climate_layout") + """
struct Heap { height: f32, base: f32, slant: f32, storm: f32, anvil: f32, cap: f32 }
const ANVIL = 254.0;
const ANVIL_THICK = 38.0;
const cloud_quality = 2u;
var<private> climate: array<vec4f, 1160>;
var<private> cover: f32;
var<private> tower: f32;
fn weather_over(at: vec2f) -> vec4f { return vec4f(0.0); }
fn heap_over(at: vec2f, weather: vec4f) -> Heap { return Heap(300.0 * cover, 0.0, 1.0, tower, -1.0, 0.0); }
""" + functions(source("pack/sky_dome"), "sky_over") + """
@group(0) @binding(0) var<storage, read_write> lights: array<vec4f>;
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3u) {
    cover = select(1.0, 0.0, id.x == 0u);
    tower = select(0.0, 1.0, id.x == 2u);
    climate[C_CLOUDS].w = select(1.0, 0.8, id.x == 3u);
    climate[C_SUN_COLOR].w = select(1.0, 0.0, id.x == 4u);
    lights[id.x] = sky_over(vec2f(0.0));
}
"""
    clear, cloud, tower, rain, night = compute_with_buffers({}, {0: (5, 4, "f")}, code, n=5)[0].tolist()
    assert clear[:3] == [1, 1, 1]
    assert 2.7 < cloud[1] < 3.2 and cloud[0] > cloud[1] > cloud[2] > 1, "the shade of a cloud is too dark or too blue"
    assert all(a < b for a, b in zip(tower[:3], cloud)), "a thundercloud lets more light through than a white one"
    assert all(0.5 < value < 1 for value in rain[:3] + night[:3])


def check_traced(lamp_edge, far_wall):
    across, into_beam, outside, unknown = zip(*lamp_edge)
    assert max(across) - min(across) < 0.02 * max(across), "block light draws the edge of a traced lamp"
    assert all(b >= a - 1e-5 for lane in (into_beam, outside) for a, b in zip(lane, lane[1:])), "a wall gets darker in more light"
    assert into_beam[-1] > 2 * into_beam[0] > 0 and len(set(unknown)) == 1
    assert min(far_wall) > 0.1, "a far wall loses a lamp that the rays see"
    assert all(abs(a - b) < 0.1 * max(far_wall) for a, b in zip(far_wall, far_wall[1:])), "a wall lights up at the edge of the lamp map"


def check_pack(pack):
    captures = compute_with_buffers({}, {0: (33, 14, 4, "f")}, shader(pack), n=33)[0].tolist()
    drops, walls, lichen, cave, leaves, day, beams, distant, approach, partition, edge_light, lamp_edge, circle, map_edge = zip(*captures)
    if pack == "pack":
        around = [row[0] for row in circle]
        assert max(around) - min(around) < 0.02 * max(around), "without rays a lantern lights a diamond instead of a circle"
        totals = [row[3] for row in circle]
        assert all(y > x for x, y in zip(totals, totals[1:])), "a wall gets darker in more light"
    else:
        check_traced(lamp_edge, [row[0] for row in map_edge])
    for red, green, blue, covered in edge_light:
        assert green > max(red, blue, 0.001) and covered == 0
        assert abs(green - edge_light[0][1]) < 0.0001, "lichen exposed a block-light step"
    for green, level, dark, cleared in distant:
        assert green > 0.45 and abs(level - 7 / 15) < 0.001, "missing or overbright far lichen"
        assert dark == cleared == 0, "a stale emitter lit a dark face"
    assert len(set(map(tuple, distant))) == 1, "distant light changed across a camera cell"
    for level, red, green, blue in approach:
        assert abs(level - 7 / 15) < 0.001 and green > 1.7 * max(red, blue)
    for channel in list(zip(*approach))[1:]:
        assert min(channel) > 0.9 * max(channel), "camera changed the energy of a fixed lamp"
    # The visible lichen keeps most of its own tint beside the hidden lamps.
    tint = re.search(r"const LICHEN = vec4<f32>\(([^)]*)\)", source("pack/local_lamps"))[1].split(",")
    red, green, blue = (((float(v) + 0.055) / 1.055) ** 2.4 for v in tint[:3])
    own = 0.8 * green / max(red, blue)
    for red, green, blue, leak in partition:
        assert green > own * max(red, blue) and leak < 0.001
        assert abs(green - partition[0][1]) < 0.001, "hidden lights dimmed a visible source"
    for channel in list(zip(*drops))[:3]:
        assert max(channel) - min(channel) < 0.05, "dropped stacks change the exposure"
        assert max(channel) < 0.90, "lost highlights"
    highlights = [row[3] for row in drops]
    assert highlights == sorted(highlights) and highlights[-1] < 1.5
    for solid, litter, mushroom, pack in walls:
        assert solid < 0.001 and solid < pack < litter
        assert litter > 0.70 and abs(litter - mushroom) < 0.001
    for green, level, hue_change, power_change in lichen:
        assert green > 0.2 and level > 0.3
        assert max(hue_change, power_change) < 0.001, "lamp history displaced the lichen"
    levels = [row[1] for row in lichen]
    assert max(levels) - min(levels) < 0.07, "lichen brightens like a lantern outside the local grid"
    assert max(abs(a - b) for a, b in zip(levels, levels[1:])) < 0.025
    ice, edge, missing, visible = zip(*cave)
    assert min(ice) > 0.90 and max(ice) <= 1.0
    assert edge[0] == 0 and max(b - a for a, b in zip(edge, edge[1:])) < 0.02
    assert missing[0] == 0 and missing[-1] > 0.95 and max(visible) == 0
    assert all(0.25 < g - r < 0.43 and abs(error) < 0.001 for r, g, _, error in leaves)
    assert leaves[-1][0] > leaves[0][0] + 0.04, "biome tints collapsed"
    fog, contrast, night, unlit = zip(*day)
    assert list(fog) == sorted(fog) and 0.15 < fog[-1] < 0.27
    assert min(contrast) > 5 and max(night) == max(unlit) == 0
    for shaft, off_axis, opaque, sunset in beams:
        assert shaft > 0.001 and off_axis == opaque == sunset == 0, "sunbeam missed the cloud gap"


def main():
    check_jungle()
    check_overcast()
    check_cloud_shade()
    check_relief()
    for pack in ("rays", "pack"):
        check_pack(pack)
    print("Skyreach lighting passed with lamps, obstacles, lichen, ice, ray budgets, daylight, sunbeams, jungle shade and distant terrain")


if __name__ == "__main__":
    main()
