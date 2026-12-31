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
    let sea = Sea(0.115, 0.56);
    let near_light = vec3f(caustics(p, 1.6, sun, sea),
        caustics(p, 1.6, normalize(vec3f(1,0.6,0)), sea),
        caustics(p, 1.6, sun, Sea(select(0.0, 0.0001, n % 2u == 1u),0.0)));
    frame.camera_position.z = -100.0;
    samples[n * 7u + 6u] = vec4f(near_light, caustics(p, 1.6, sun, sea));
}
"""


def main():
    water = (PACK / "water.wgsl").read_text()
    shader = "\n".join([
        next(line for line in water.splitlines() if line.startswith("const WATER_INDEX")),
        next(line for line in water.splitlines() if line.startswith("struct Behind ")),
        functions("reflect", "screen_uv"), functions("water", "refracted_bed", "water_fresnel"),
        (PACK / "waves.wgsl").read_text().split("struct Swell")[0], (PACK / "wave_bands.wgsl").read_text(),
        functions("ripples", "band_slope", "caustics"), FIXTURE,
    ])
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
