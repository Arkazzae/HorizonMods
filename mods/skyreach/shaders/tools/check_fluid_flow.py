#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["wgpu==0.33.0"]
# ///
"""Exercise Skyreach's WGSL on synthetic water and lava grids."""
from math import isfinite
from pathlib import Path
import re

from wgpu.utils.compute import compute_with_buffers

PACK = Path(__file__).resolve().parents[1] / "pack"


def functions(file, *names):
    source = (PACK / f"{file}.wgsl").read_text()
    return "\n".join(re.search(rf"^(?:fn|struct) {name}\b.*?^}}", source, re.M | re.S)[0]
                     for name in names)


# Use the same heights on both sides of a triangle and the same camera
# for both sides of a section. Only the grid reads and uniforms are mocked.
FIXTURE = """
struct Frame {
    camera_position: vec3<f32>, time: f32, eye_in: u32, in_water: f32,
    view: mat4x4<f32>, projection: mat4x4<f32>,
}
struct GridBlock { material: u32, fluid: u32, fluid_level: u32, filled: bool }
var<private> frame: Frame;
var<private> fluid: u32;
var<private> scene: u32;
const block_grid = vec4<f32>(0.0, 0.0, 0.0, 1.0);
const BLOCK_FLUID_NONE = 0u;
const BLOCK_FLUID_LAVA = 2u;
fn lamp_entry(index: u32) -> u32 {
    let tag = select(0u, 2u, fluid == BLOCK_FLUID_LAVA);
    if index == TURN_Z { return (32832u << 2u) | tag | TURN_CAP | TURN_JOIN_X; }
    if index == TURN_Z + FALL_AREA { return (32767u << 2u) | tag; }
    return 0u;
}
fn block_cell(pos: vec3<f32>) -> vec3<i32> {
    return vec3<i32>(floor(pos + frame.camera_position));
}
fn block_at(p: vec3<i32>) -> GridBlock {
    if scene == 7u {
        if p.y == -p.x { return GridBlock(0u, fluid, 7u, true); }
        return GridBlock(0u, 0u, 0u, p.y < -p.x);
    }
    if scene == 6u {
        if p.y == -1 && p.x == 1 { return GridBlock(0u, BLOCK_FLUID_LAVA, 3u, true); }
        return GridBlock(0u, 0u, 0u, p.y < 0);
    }
    if scene == 5u {
        if p.y != 0 { return GridBlock(); }
        let level = u32(clamp(7 - p.x * p.x - p.z, 1, 8));
        return GridBlock(0u, fluid, level, true);
    }
    if p.x == 0 && p.z == 0 && (scene != 4u || p.y != 2) {
        return GridBlock(0u, fluid, 8u, true);
    }
    if p.z == 1 && (scene == 1u || (scene == 2u && p.y == 1)) {
        return GridBlock(0u, 0u, 0u, true);
    }
    if scene == 3u && p.y == 5 && p.x == -1 { return GridBlock(0u, fluid, 8u, true); }
    return GridBlock();
}
fn surface_data(at: vec3<f32>) -> u32 {
    let pos = vec3<i32>(at);
    let b = block_at(pos);
    if b.fluid == 0u { return 0u; }
    return (liquid_grade(pos, b) << 20u) | stepped(pos, b.fluid);
}
@group(0) @binding(0) var<storage, read_write> results: array<vec4<f32>>;
"""

TEST = """
fn pool(p: vec3<f32>, distance: f32) -> vec3<f32> {
    let s = fluid_slope(p, fluid, distance);
    let grade = normalize(vec3<f32>(s.x, 1.0, s.y));
    return lava_skin(p, grade, vec3<f32>(0.0, 0.8, 0.6), distance, 0.0, false).color;
}

@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    fluid = 1u + i % 2u;
    frame.camera_position = vec3<f32>(-3.75, 4.5, 6.125);
    let joint = vec3<f32>(-16.0, 32.0, 0.0) - frame.camera_position;
    let wall = fluid_corner(joint + vec3<f32>(0.001, 0.0, 0.0));
    let top = fluid_corner(joint - vec3<f32>(0.0, 0.001, 0.001));
    var errors = select(0u, 1u, any(wall != top) || any(wall != joint));
    for (scene = 0u; scene < 5u; scene++) {
        let cap = stream_cap(vec2<u32>(0u), 32832u, 32768u, fluid);
        if (cap != 0u) != (scene == 0u) { errors |= 2u << scene; }
    }
    frame.eye_in = i % 2u;
    frame.in_water = 1.0 - f32(frame.eye_in);
    WET
    if wet != f32(frame.eye_in) { errors |= 64u; }

    let p = vec3<f32>(1.0, 0.55, f32(i % 37u) / 37.0);
    let grade = fluid_slope(p, fluid, 5.0);
    if grade.x <= 0.0 || grade.y <= 0.0 || any(fluid_slope(p, 3u - fluid, 5.0) != vec2<f32>(0.0)) {
        errors |= 128u;
    }
    let distance = 16.0 + f32(i % 151u) * 0.1;
    frame.time = f32(i % 257u) / (256.0 * 0.13);
    // View the connected half of the sheet at grazing angles. Both
    // sides have to stay sealed even at the narrowest part of the jet.
    let angle = f32(i % 97u + 1u) * 0.032;
    let edge = vec3<f32>(0.999, 4.0, 0.0);
    frame.camera_position = edge + 9.0 * vec3<f32>(cos(angle), -0.5, -sin(angle));
    let turn = liquid_turn(edge, vec3<f32>(0., 0., -1.), 10.0, fluid == BLOCK_FLUID_LAVA);
    if turn.cut || turn.height != 8.0 { errors |= 256u; }
    let d = vec3<f32>(0.00001, 0.0, 0.0);
    let spatial = abs(pool(p + d, distance) - pool(p - d, distance));
    frame.time = f32(i % 3u) * 0.5 / 0.13 - 0.00001;
    let before = pool(p, distance);
    frame.time += 0.00002;
    let temporal = abs(pool(p, distance) - before);
    scene = 6u;
    let rim = lava_surface(vec3<i32>(0), 3u);
    if (rim & 16u) != 0u || (rim & 32u) == 0u { errors |= 512u; }
    scene = 7u;
    let ledge = vec3<f32>(1.0, 0.4, 0.5);
    let forward = vec3<f32>(1.0, 0.0, 0.0);
    if any(cascade(ledge, forward, fluid, 5.0) != vec2<f32>(1.0, ledge.z))
        || cascade(ledge, -forward, fluid, 5.0).x != 1.0
        || cascade(ledge - forward * 0.1, vec3<f32>(0.0, 1.0, 0.0), fluid, 5.0).x != 1.0
        || cascade(ledge, forward, 3u - fluid, 5.0).x != 0.0 { errors |= 1024u; }
    scene = 5u;
    if cascade(ledge, forward, fluid, 5.0).x != 0.0 { errors |= 2048u; }
    results[i] = vec4<f32>(max(spatial, temporal), f32(errors));
}
"""


def main():
    climate = (PACK / "climate.wgsl").read_text()
    turns = (PACK / "fall_field.wgsl").read_text()
    shader = "\n".join([
        FIXTURE, (PACK / "fall_grid.wgsl").read_text(),
        functions("common", "hash33"), functions("vertex", "fluid_corner"),
        functions("lamps_collect", "liquid_height", "stepped", "liquid_grade", "lava_surface"),
        re.sub(r"lamp_seen\[([^\]]+)\]", r"lamp_entry(\1)", turns),
        functions("post/lamp_spread", "column_offset", "row_cap", "stream_cap"),
        functions("material", "fluid_slope", "cascade", "lava_noise", "lava_ridge", "Lava", "lava_skin"),
        TEST.replace("WET", re.search(r"let wet = [^;]+;", climate)[0]),
    ])
    n = 4096
    values = list(compute_with_buffers({}, {0: (4 * n, "f")}, shader, n=n)[0])
    assert all(map(isfinite, values)), "non-finite current or skin colour"
    assert not any(values[3::4]), f"joint, cap, medium or slope failed with flags {set(values[3::4])}"
    jump = max(values)
    print(f"{n} fluid samples, largest change across a join or phase wrap {jump:.6f}")
    assert jump < 0.01, "discontinuity on a sloped lava pool"


if __name__ == "__main__":
    main()
