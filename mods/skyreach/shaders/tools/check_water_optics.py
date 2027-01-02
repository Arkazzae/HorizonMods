#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["wgpu==0.33.0", "pillow"]
# ///
"""Check the waterline, wave refraction and light on the bed of a pool."""
from math import asin, atan, hypot, isfinite, sin, tan
from statistics import fmean, pstdev

from wgpu.utils.compute import compute_with_buffers

from check_fluid_flow import PACK, functions
from variants import with_constants


# A level camera 1.75 blocks above the surface. The opaque buffer contains
# either a horizontal bed, a vertical post, a foreground silhouette or sky.
FIXTURE = """
struct Frame { view: mat4x4f, projection: mat4x4f, jitter: vec2f, camera_position: vec3f, resolution: vec2f }
struct MaterialInput { position: vec3f, screen: vec2f }
var<private> frame: Frame;
var<private> scene: u32;
var<private> surface: vec2f;
var<private> post: f32;
const PI = 3.14159265;
fn scene_depth(uv: vec2f) -> f32 {
    if scene == 1u { return post; }
    if scene == 2u && uv.y > surface.y + 0.0001 { return 0.4; }
    if scene == 3u && uv.y > surface.y + 0.0001 { return 100000.0; }
    return 2.75 / (2.0 * uv.y - 1.0 + frame.jitter.y);
}
fn behind_at(uv: vec2f) -> Behind {
    let z = scene_depth(uv);
    let xy = (uv - 0.5) * vec2f(2,-2) - frame.jitter;
    return Behind(vec3f(uv, 0), vec3f(xy, -1) * z, z > 10000.0);
}

// A regular wave train in each frequency band, with unit RMS slope.
fn band_at(q: vec2f, i: u32, turn: mat2x2f, size: f32) -> vec4f {
    let axis = turn[0];
    let slope = sqrt(2.0) * cos(dot(q, axis) * 2.0 * PI * 15.0 / size);
    return vec4f(slope * axis, 0, 0);
}

@group(0) @binding(0) var<storage, read_write> samples: array<vec4f>;
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3u) {
    let n = id.x;
    let u = f32(n % 64u) / 63.0;
    frame.view = mat4x4f(vec4f(1,0,0,0), vec4f(0,1,0,0), vec4f(0,0,1,0), vec4f(0,0,0,1));
    frame.projection = mat4x4f(vec4f(1,0,0,0), vec4f(0,1,0,0), vec4f(0,0,0,-1), vec4f(0,0,0.1,0));
    frame.jitter = vec2f(0.0007,-0.0009);
    frame.camera_position = vec3f(2, 3, 0);
    frame.resolution = vec2f(1920,1080);
    let z = 5.0 + 7.0 * u;
    post = z + 0.9;
    let start = vec3f(0,-1.75,-z);
    surface = screen_uv(frame.projection * vec4f(start, 1));
    let input = MaterialInput(start, surface);
    let view = -normalize(start);
    for (scene = 0u; scene < 5u; scene++) {
        let slope = select(0.0, 0.14, scene >= 2u);
        let hit = refracted_bed(input, view, vec2f(0, slope), behind_at(surface));
        samples[n * 7u + scene] = vec4f(hit.position, hit.color.y);
    }
    let edge = vec3f(0,-1.75,-1.76 - u);
    let uv = screen_uv(frame.projection * vec4f(edge, 1));
    let tilt = select(0.0, 0.35, n >= 64u);
    let near = refracted_bed(MaterialInput(edge, uv), -normalize(edge), vec2f(0, tilt), behind_at(uv));
    samples[n * 7u + 5u] = vec4f(near.color.y, uv.y, water_fresnel(u, WATER_INDEX),
        water_fresnel(u, 1.0 / WATER_INDEX));
    let p = vec3f(u, 0, f32(n / 64u) / 63.0) * 4.0;
    let sun = vec3f(0,1,0);
    let sea = Sea(0.115, 0.56, 0.3);
    let near_light = vec3f(caustics(p, 1.6, sun, sea),
        caustics(p, 1.6, normalize(vec3f(1,0.6,0)), sea),
        caustics(p, 1.6, sun, Sea(select(0.0, 0.0001, n % 2u == 1u), 0.0, 0.0)));
    frame.camera_position.z = -100.0;
    samples[n * 7u + 6u] = vec4f(near_light, caustics(p, 1.6, sun, sea));
}
"""


def check_water_styles():
    """Run the vertex stage on a lake and on inset stream corners."""
    common = (PACK / "common.wgsl").read_text()
    shader = "\n".join([
        *(line for line in common.splitlines() if line.startswith((
            "const PI:", "const SEA_LEVEL:", "const M_", "const PREVAILING", "const CROSSWIND",
            "override experimental_"))),
        functions("climate", "sea_steepness", "sea_swell"), functions("common", "Heavens", "snow_bank", "snow_drop", "meadow_sprite"),
        """
        struct Frame { camera_position: vec3f, time: f32, game_time: f32, rain: f32, thunder: f32, dimension: i32, render_distance: f32, mods: array<vec4f, 8> }
        struct VertexInput {
            position: vec3f, material: u32, face: u32, fluid: u32,
            uv: vec2f, light: vec2f, shaded_tint: vec4f,
        }
        var<private> frame: Frame;
        var<private> weather: Heavens;
        fn gales() -> Heavens { return weather; }
        fn detail_blend(position: vec3f) -> f32 { return 0.0; }
        """,
        (PACK / "waves.wgsl").read_text(), (PACK / "vertex.wgsl").read_text(),
        """
        @group(0) @binding(0) var<storage, read_write> heights: array<array<vec4f, 2>>;
        @compute @workgroup_size(1)
        fn main(@builtin(global_invocation_id) id: vec3u) {
            frame.time = f32(id.x) * 0.125;
            frame.game_time = f32(id.x) * 2.5 / 24000.0;
            frame.render_distance = 256.0;
            frame.camera_position = vec3f(918.25, 65, -391.5);
            var input: VertexInput;
            input.fluid = 1u;
            input.face = 1u;
            input.position = vec3f(-0.25, -2.112, -6.5);
            let fair = vertex(input).y;
            weather.storm = 1.0;
            frame.rain = 1.0;
            frame.thunder = 1.0;
            let storm = vertex(input).y;
            // Hydroflow reports a storm. This tint hides 63 in its lowest bits, the next one 0, and the third is far out.
            frame.mods[7].y = 2.0;
            input.shaded_tint = vec4f(pow(vec3f(63, 119, 227) / 255.0, vec3f(2.2)), 1);
            let high = vertex(input).y;
            input.shaded_tint = vec4f(pow(vec3f(60, 116, 224) / 255.0, vec3f(2.2)), 1);
            let shore = vertex(input).y;
            input.shaded_tint = vec4f(pow(vec3f(63, 119, 227) / 255.0, vec3f(2.2)), 1);
            input.position = vec3f(-250.25, -2.112, -6.5);
            let far = vertex(input).y;
            frame.mods[7].y = 0.0;
            input.position = vec3f(-0.25, -2.112, -6.5);
            // A moving top as high as its still neighbour, and a side hanging from it. The mesh insets the side by 0.001.
            let still = vertex(input);
            input.material = M_WATER_FLOW;
            let top = distance(vertex(input), still);
            input.face = 2u + id.x % 4u;
            input.position.x = -0.249;
            let wall = distance(vertex(input), still);
            heights[id.x] = array<vec4f, 2>(vec4f(fair, storm, top, wall), vec4f(high, shore, far, 0));
        }
        """,
    ])

    def heights(**settings):
        rows = compute_with_buffers({}, {0: (256, 2, 4, "f")}, shader, constants=settings, n=256)[0].tolist()
        return [near + known[:3] for near, known in rows]

    default = heights()
    rounded = heights(experimental_water=True)
    assert all(a[:2] == b[:2] for a, b in zip(default, rounded)), "rounded streams changed open water"
    for rows in (default, rounded):
        assert all(row[2] == 0 and row[3] < 1e-5 for row in rows), "a stream came apart from the still water beside it"
    assert default == heights(experimental_lava=True)
    assert rounded == heights(experimental_water=True, experimental_lava=True)
    calm, storm = map(pstdev, list(zip(*default))[:2])
    assert 0.0 < calm < storm
    high, shore, far = list(zip(*default))[4:]
    assert pstdev(high) > 0.6 and max(high) - min(high) > 2.5, "no storm waves with Hydroflow"
    assert pstdev(shore) < 0.03, "waves of the high sea at the shore"
    assert max(far) - min(far) < 1e-4, "the sea still moves where the distant land begins"
    print(f"Sea level variation for all four settings: calm {calm:.3f}, storm {storm:.3f} blocks, "
          f"with Hydroflow {pstdev(high):.3f}")


def check_stream_ends():
    """Follow the side of a fall from the water above to the pool below it, and the same side next to dry ground."""
    shader = "\n".join([
        "const UP = vec3f(0, 1, 0);", functions("common", "fade_out"), functions("water", "stream_ends"),
        """
        var<private> wet: bool;
        // A river at y = 4 ends at x = 0 above a pool at y = 0.
        fn surface_data(cell: vec3f) -> u32 {
            let river = cell.y == 4.0 && cell.x < 0.0;
            let pool = cell.y == 0.0 && cell.x >= 0.0;
            return select(0u, 1u << 30u, wet && (river || pool));
        }
        @group(0) @binding(0) var<storage, read_write> samples: array<vec4f>;
        @compute @workgroup_size(1)
        fn main(@builtin(global_invocation_id) id: vec3u) {
            let p = vec3f(0.0, 1.0 + f32(id.x) * 3.888 / 255.0, 0.5);
            let face = vec3f(1, 0, 0);
            wet = true;
            let near = stream_ends(p, face, 5.0);
            let far = stream_ends(p, face, 30.0);
            wet = false;
            samples[id.x] = vec4f(near, max(far.x, far.y), length(stream_ends(p, face, 5.0)));
        }
        """,
    ])
    rows = compute_with_buffers({}, {0: (256, 4, "f")}, shader, n=256)[0].tolist()
    lip, foot, far, dry = zip(*rows)
    assert lip[-1] > 0.99 and foot[0] > 0.99, "the fall ends in a hard edge"
    assert lip[0] == foot[-1] == 0 and not any(a * b for a, b in zip(lip, foot)), "the two ends of a fall overlap"
    for end in (lip, foot):
        assert max(abs(a - b) for a, b in zip(end, end[1:])) < 0.06, "a seam across the fall"
    assert max(far) == max(dry) == 0, "a joint without water"
    print("Both ends of a fall passed at 256 heights")


def check_stream_marks():
    """The water leaves its light and its kind for the pass that draws cascades. Nothing may be lost on the way."""
    water, cascade = (PACK / "water.wgsl").read_text(), (PACK / "post/cascade.wgsl").read_text()
    leave = water[water.index("            let kind = floor("):]
    shader = "\n".join([
        """
        struct SurfaceData { present: bool, normal: vec3f, smoothness: f32, data: f32 }
        struct Frame { eye_light_smooth: vec4f }
        var<private> frame: Frame;
        var<private> left: SurfaceData;
        fn set_surface(normal: vec3f, smoothness: f32, data: f32) { left = SurfaceData(true, normal, smoothness, data); }
        fn translucent_surface_at(texel: vec2i) -> SurfaceData { return left; }
        """,
        *(line for line in cascade.splitlines() if line.startswith("var<private> stream_")),
        functions("post/cascade", "light_stream"),
        """
        @group(0) @binding(0) var<storage, read_write> samples: array<vec4f>;
        @compute @workgroup_size(1)
        fn main(@builtin(global_invocation_id) id: vec3u) {
            let levels = vec2f(f32(id.x % 16u), f32((id.x / 16u) % 16u)) / 15.0;
            let open_sky = levels.y;
            let face = vec3f(0, 1, 0);
            let lying = (id.x & 1u) == 0u;
            let peat = select(0.0, 1.0, id.x / 256u == 1u);
            let garden = select(0.0, 1.0, id.x / 256u == 2u);
        """ + leave[:leave.index("\n        }")] + """
            light_stream();
            samples[id.x] = vec4f(stream_levels - levels, stream_kind, peat - garden);
        }
        """,
    ])
    for block, sky, kind, meant in compute_with_buffers({}, {0: (768, 4, "f")}, shader, n=768)[0].tolist():
        assert abs(block) < 0.002 and abs(sky) < 0.002, "a stream loses the light at its water"
        assert abs(kind - meant) < 0.08, "a stream has the colour of other water"
    print("Light and kind of water reached the cascades for 768 surfaces")


def check_distant_swell():
    """The crests of the long waves cross each other. Seen from high up they would draw a lattice on the sea."""
    ripples = (PACK / "ripples.wgsl").read_text()
    shader = "\n".join([
        """
        struct Frame { time: f32, resolution: vec2f, game_time: f32, rain: f32, thunder: f32, dimension: i32, render_distance: f32, mods: array<vec4f, 8> }
        var<private> frame: Frame;
        const PI = 3.14159265;
        const BANDS = 0u;
        fn noise_at(q: vec2f) -> vec4f { return vec4f(0.5); }
        fn band_size(i: u32) -> f32 { return 1.0; }
        fn band_turn(i: u32) -> mat2x2f { return mat2x2f(1, 0, 0, 1); }
        fn band_at(q: vec2f, i: u32, turn: mat2x2f, size: f32) -> vec4f { return vec4f(0); }
        """,
        (PACK / "waves.wgsl").read_text(),
        ripples[ripples.index("struct Waves {"):ripples.index("fn band_at")],
        ripples[ripples.index("fn band_slope"):ripples.index("// Light that waves gather")],
        """
        @group(0) @binding(0) var<storage, read_write> samples: array<vec4f>;
        @compute @workgroup_size(1)
        fn main(@builtin(global_invocation_id) id: vec3u) {
            let view = id.x / 256u;
            // The sides of a pixel near the shore, from 400 blocks away, and from there in 4K.
            let lines = select(720.0, 2160.0, view == 2u);
            let side = select(1000.0, 60.0, view == 0u) / lines;
            frame.resolution = vec2f(lines * 16.0 / 9.0, lines);
            frame.rain = 1.0;
            let at = vec2f(f32(id.x % 256u) * 1.7, f32(id.x % 256u) * 0.9);
            let seen = waves(at, Sea(0.1, 0.5, 0.5), vec2f(side, 0), vec2f(0, side), true);
            samples[id.x] = vec4f(seen.height, seen.slope, seen.lost);
        }
        """,
    ])
    rows = compute_with_buffers({}, {0: (768, 4, "f")}, shader, n=768)[0].tolist()
    near, far, sharp = rows[:256], rows[256:512], rows[512:]
    assert max(r[0] for r in near) - min(r[0] for r in near) > 0.2, "the swell is gone near the shore"
    for view in (far, sharp):
        assert all(r[0] == r[1] == r[2] == 0 for r in view), "distant swell draws a lattice"
        assert min(r[3] for r in view) > max(r[3] for r in near), "distant swell leaves the sea too smooth"


def check_peat():
    """Only swamps have brown water. Tints as in the biome files, Deepwild's included."""
    tints = {
        "swamp": "617b64", "mangrove swamp": "3a7a6a", "ocean": "3f76e4", "cold": "3d57d6", "frozen": "3938c9", "lukewarm": "45adf2",
        "warm": "43d5ee", "pale garden": "76889d", "meadow": "0e4ecf", "cherry grove": "5db7ef", "hot springs": "6ceee6",
        "fern gardens": "2ba39d", "mushroom halls": "4a6f8f", "brood warrens": "56618f", "crystal caves": "4a4a9c",
    }
    linear = [((c / 255 + 0.055) / 1.055) ** 2.4 for h in tints.values() for c in bytes.fromhex(h)]
    rows = ", ".join(f"vec3f({linear[i]:.5f}, {linear[i + 1]:.5f}, {linear[i + 2]:.5f})" for i in range(0, len(linear), 3))
    shader = functions("common", "fade_out") + functions("water", "peat_in") + f"""
        @group(0) @binding(0) var<storage, read_write> peat: array<f32>;
        @compute @workgroup_size(1)
        fn main(@builtin(global_invocation_id) id: vec3u) {{
            var tints = array<vec3f, {len(tints)}>({rows});
            peat[id.x] = peat_in(tints[id.x]);
        }}
    """
    found = dict(zip(tints, compute_with_buffers({}, {0: (len(tints), "f")}, shader, n=len(tints))[0].tolist()))
    assert found.pop("swamp") > 0.95 and found.pop("mangrove swamp") > 0.5, "a swamp with clear water"
    assert max(found.values()) < 0.01, f"peat in the wrong water: {max(found, key=found.get)}"


def main():
    check_water_styles()
    check_peat()
    check_distant_swell()
    check_stream_ends()
    check_stream_marks()
    water = (PACK / "water.wgsl").read_text()
    shader = with_constants("\n".join([
        next(line for line in water.splitlines() if line.startswith("struct Behind ")),
        functions("common", "fade_out"), functions("reflect", "screen_uv"), functions("water", "refracted_bed", "water_fresnel"),
        (PACK / "waves.wgsl").read_text().split("struct Swell")[0], (PACK / "wave_bands.wgsl").read_text(),
        functions("ripples", "band_slope", "caustics"), FIXTURE,
    ]))
    count = 64 * 64
    samples = compute_with_buffers({}, {0: (count, 7, 4, "f")}, shader, n=count)[0].tolist()
    assert all(isfinite(x) for row in samples for sample in row for x in sample)
    last = 1.0
    for i, (bed, post, front, sky, wave, edge, _) in enumerate(samples[:64]):
        z = 5 + 7 * i / 63
        # A flat surface must leave both the bottom and the post in place.
        distance = z * 2.75 / 1.75
        assert abs(bed[2] + distance) < 0.001 and abs(post[1] + 1.75 * (z + 0.9) / z) < 0.001
        assert abs(edge[0] - edge[1]) < 1e-6, "still water curled the bottom of the picture"
        # Snell's law gives the change in reach at a depth of one block.
        angle, tilt = atan(z / 1.75), atan(0.14)
        flat = tan(asin(sin(angle) / 1.333))
        tilted = tan(asin(sin(angle + tilt) / 1.333) - tilt)
        shift = 1.375 * (1 / (distance + tilted - flat) - 1 / distance)
        assert abs(wave[3] - bed[3] - shift * 0.02 / hypot(shift, 0.02)) < 1e-5
        for sample in (front, sky):
            assert abs(sample[3] - bed[3]) < 1e-6, "foreground or sky projected into the water"
        moved, original = samples[i + 64][5][:2]
        assert original < moved < last, "wave reached the last row or folded over"
        last = moved
        if i < 40:
            assert edge[3] == 1.0, "missing total internal reflection"
    assert 0.020 < samples[63][5][2] < 0.021
    overhead, oblique, calm, far = zip(*(row[6] for row in samples))
    assert all(x == 1 for x in calm[::2]) and max(abs(x - 1) for x in calm) < 0.01
    assert pstdev(far) < 0.05 < pstdev(overhead) < pstdev(oblique)
    for light in (overhead, oblique):
        assert min(light) > 0 and max(light) < 5
        assert 0.9 < fmean(light) < 1.1, "caustics changed the average light on the bed"
    print(f"64 views of the bed and post, {count} light samples per surface passed")


if __name__ == "__main__":
    main()
