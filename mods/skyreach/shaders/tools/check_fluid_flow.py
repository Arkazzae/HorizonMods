#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["wgpu==0.33.0", "pillow"]
# ///
"""Exercise Skyreach's WGSL on synthetic water and lava grids."""
from array import array
from math import isfinite
from pathlib import Path
import re
import tomllib

from PIL import Image
import wgpu
from wgpu.utils import get_default_device
from wgpu.utils.compute import compute_with_buffers

from variants import with_constants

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
    view: mat4x4<f32>, projection: mat4x4<f32>, frame_index: u32, resolution: vec2<f32>,
}
struct GridBlock { material: u32, fluid: u32, fluid_level: u32, filled: bool }
var<private> frame: Frame;
var<private> fluid: u32;
var<private> scene: u32;
var<private> experimental_water: bool;
const water_quality = 3u;
// Stale simulation data must never move a block-shaped stream.
fn wet_clock(cell: vec3<i32>, bank: u32) -> u32 { return 64u; }
fn current_at(q: vec3<i32>, bank: u32) -> vec4<f32> { return vec4<f32>(1.0); }
const block_grid = vec4<f32>(0.0, 0.0, 0.0, 1.0);
const BLOCK_FLUID_NONE = 0u;
const BLOCK_FLUID_WATER = 1u;
const BLOCK_FLUID_LAVA = 2u;
fn lamp_entry(index: u32) -> u32 {
    let tag = select(0u, 2u, fluid == BLOCK_FLUID_LAVA);
    if index == TURN_Z {
        if scene == 12u { return (32832u << 2u) | tag | TURN_CAP; }
        return (32832u << 2u) | tag | TURN_CAP | select(TURN_JOIN_X, TURN_JOIN_Z, scene == 11u);
    }
    if index == TURN_Z + FALL_AREA { return (32767u << 2u) | tag; }
    return 0u;
}
fn block_cell(pos: vec3<f32>) -> vec3<i32> {
    return vec3<i32>(floor(pos + frame.camera_position));
}
fn block_at(p: vec3<i32>) -> GridBlock {
    if scene == 15u || scene == 16u {
        // A curtain ends on rock at y=0. In scene 16 a shallow pool
        // also abuts the front and sets the visible waterline.
        if p.x <= 0 && p.z == 0 && p.y >= 0 { return GridBlock(0u, 1u, 8u, true); }
        if scene == 16u && p.z == -1 && p.y == 0 { return GridBlock(0u, 1u, 6u, true); }
        return GridBlock(0u, 0u, 0u, p.y < 0);
    }
    if scene == 14u {
        // The last lane of a tall sheet fed from the south. The east
        // and north faces are in air and the west face joins the sheet.
        if p.y <= 0 && p.x <= 0 && p.z >= 0 { return GridBlock(0u, 1u, 7u, true); }
        return GridBlock();
    }
    if scene == 13u || scene == 17u {
        // Two steps down +Z, then a pool with a side outlet in +X.
        // In the wide version the -X side joins another wet lane.
        let lane = p.x == 0 || (scene == 17u && p.x < 0);
        if lane && abs(p.z) <= 1 && p.y >= -p.z && p.y <= 1 - p.z {
            return GridBlock(0u, 1u, 7u, true);
        }
        if all(p == vec3<i32>(1, 0, 0)) { return GridBlock(0u, 1u, 7u, true); }
        return GridBlock(0u, 0u, 0u, p.y < 0);
    }
    if scene == 10u || scene == 18u {
        // Same bank next to a thin tread and a full lake.
        if p.y != 0 || p.z == 1 { return GridBlock(0u, 0u, 0u, p.y <= 0); }
        return GridBlock(0u, 1u, select(2u, 8u, scene == 18u), true);
    }
    if scene == 9u || scene == 19u {
        // The second one has water where the fall lands.
        if scene == 19u && all(p == vec3<i32>(0)) { return GridBlock(0u, 1u, 4u, true); }
        if p.x == -1 && p.z == 0 && p.y >= 0 && p.y <= 9 { return GridBlock(0u, 1u, 8u, true); }
        return GridBlock(0u, 0u, 0u, p.y < 0 || p.z == 1);
    }
    if scene == 8u {
        let level = 8 - abs(p.x) - abs(p.z);
        if p.y == 0 && level > 0 { return GridBlock(0u, 1u, u32(level), true); }
        return GridBlock(0u, 0u, 0u, p.y < 0);
    }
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
    if b.fluid == 0u { return select(0u, 0x80000u, b.filled); }
    let high = liquid_grade(pos, b) << 20u;
    if b.fluid == BLOCK_FLUID_WATER { return high | water_bed(pos, b.fluid_level); }
    return high;
}
// Every tread has the same neighbours. Collect the packed sample once
// and reuse it across the slope, as we do in the surface buffer.
var<private> tread_data: u32;
fn stair_sample(at: vec3<f32>) -> u32 {
    return select(0u, tread_data, scene == 7u && at.y == -at.x);
}
@group(0) @binding(0) var<storage, read_write> results: array<vec4<f32>>;
@group(0) @binding(1) var basalt: texture_2d<f32>;
@group(0) @binding(2) var noise_sampler: sampler;
"""

TEST = """
fn depth(at: vec2<f32>) -> f32 {
    let cell = vec3<f32>(floor(at.x), 0.0, floor(at.y));
    return wet_depth(cell, fract(at));
}

fn pool(p: vec3<f32>, distance: f32) -> vec3<f32> {
    let s = fluid_slope(p, fluid, distance);
    let grade = normalize(vec3<f32>(s.x, 1.0, s.y));
    return lava_skin(p, grade, vec3<f32>(0.0, 0.8, 0.6), distance, 0.0, false).color;
}

@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    fluid = 1u + i % 2u;
    experimental_water = true;
    frame.camera_position = vec3<f32>(-3.75, 4.5, 6.125);
    let joint = vec3<f32>(-16.0, 32.0, 0.0) - frame.camera_position;
    let wall = fluid_corner(joint + vec3<f32>(0.001, 0.0, 0.0));
    let top = fluid_corner(joint - vec3<f32>(0.0, 0.001, 0.001));
    var errors = select(0u, 1u, any(wall != top) || any(wall != joint));
    for (scene = 0u; scene < 5u; scene++) {
        let cap = stream_cap(vec2<u32>(0u), 32832u, 32768u, fluid);
        var expected = select(0u, TURN_CAP, scene == 0u);
        if fluid == BLOCK_FLUID_WATER {
            // A single support at row 1 leaves six free rows above it.
            // A widening at row 5 keeps the bottom five free.
            if scene == 2u { expected = TURN_CAP | (2u << 23u); }
            if scene == 3u { expected = TURN_CAP | (3u << 28u); }
        }
        if cap != expected { errors |= 2u << scene; }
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
    frame.resolution = vec2<f32>(1280.0, 720.0);
    frame.projection[1].y = 1.43;
    // View the connected half of the sheet at grazing angles. Both
    // sides have to stay sealed even at the narrowest part of the jet.
    let angle = f32(i % 97u + 1u) * 0.032;
    let edge = vec3<f32>(0.999, 4.0, 0.0);
    frame.camera_position = edge + 9.0 * vec3<f32>(cos(angle), -0.5, -sin(angle));
    let turn = liquid_turn(edge, vec3<f32>(0., 0., -1.), 10.0, fluid == BLOCK_FLUID_LAVA);
    if turn.cut || turn.height != 8.0 { errors |= 256u; }
    scene = 11u;
    frame.camera_position = edge + vec3<f32>(0.0, 0.0, -9.0);
    let end = liquid_turn(edge, vec3<f32>(0., 0., -1.), 9.0, fluid == BLOCK_FLUID_LAVA);
    if end.cut || end.height != 8.0 { errors |= 524288u; }
    // A single column must keep its round neck right down to the
    // impact. Check both shoulders as the falling water oscillates.
    if fluid == BLOCK_FLUID_WATER {
        scene = 12u;
        frame.camera_position = vec3<f32>(0.50, 0.44, -6.0);
        let front = vec3<f32>(0.0, 0.0, -1.0);
        let x = select(0.96, 0.04, (i & 2u) != 0u);
        let outside = liquid_turn(vec3<f32>(x, 0.44, 0.0), front, 6.0, false);
        let core = liquid_turn(vec3<f32>(0.54, 0.44, 0.0), front, 6.0, false);
        if !outside.cut || core.cut || core.jet < 0.99 { errors |= 1048576u; }
        // Looking down the diagonal, the ray at the extreme right
        // exits the column almost immediately, above the waterline.
        frame.camera_position = vec3<f32>(-5.0, 2.4, -5.0);
        let corner = liquid_turn(vec3<f32>(0.97, 0.20, 0.0), front, 8.0, false);
        if !corner.cut { errors |= 2097152u; }
        scene = 13u;
        let a = vec3<f32>(0.0, 1.0, 0.0);
        let b = vec3<f32>(0.0, 0.0, 1.0);
        let c = vec3<f32>(1.0, 0.0, 0.0);
        let upper = rapid_at(a, surface_data(a));
        let pool_step = rapid_at(b, surface_data(b));
        let side = rapid_at(c, surface_data(c));
        let hit = vec3<f32>(0.5, 1.0, 1.08);
        if !upper.upper || upper.through || pool_step.upper || !side.sideways
            || length(jump_offset(hit, a, upper)) > 0.001
            || length(jump_offset(hit, b, pool_step)) > 0.001 { errors |= 4194304u; }
        // A ray starting on either triangle must find the same point
        // on the rounded inlet, including both ends of the parabola.
        let s = -0.5 + 1.75 * f32((i / 2u) % 1025u) / 1024.0;
        let u = clamp(s + 0.25, 0.0, 1.16);
        let height = -0.03 - u * u / 2.32 - max(0.0, s - 0.91);
        let t = select(-0.26, 0.33, (i & 2u) != 0u);
        let ray = vec2<f32>(0.8, 0.6);
        let q = vec2<f32>(s, height) - t * ray;
        let shift = crest_offset(q.x, q.y, ray.x, ray.y);
        if !(abs(shift - t) < 0.0001) { errors |= 268435456u; }
        scene = 17u;
        // The extra discharge to the east must not create another
        // curved edge on the west, in the middle of unbroken water.
        let lip = (surface_data(a) >> 8u) & 15u;
        let inside = (surface_data(a - vec3<f32>(1, 0, 0)) >> 8u) & 15u;
        if lip != 9u || inside != 8u { errors |= 134217728u; }
        scene = 14u;
        let tip = water_bed(vec3<i32>(0), 7u);
        let middle = water_bed(vec3<i32>(-1, 0, 0), 7u);
        if tip != 0x9007u || middle != 0x8007u
            || !free_lip(tip | 0x40000000u) || free_lip(middle | 0x40000000u) {
            errors |= 8388608u;
        }
        // Move the lowest visible sample over a whole row boundary.
        // A change of projection must not switch which rows are cut.
        scene = 15u;
        let scan = 32768u + (i / 2u) % 16u;
        let anchor = shelf_foot(vec2<u32>(0), scan);
        let attached = stream_cap(vec2<u32>(0), 32832u, anchor, fluid);
        if anchor != 32768u || attached != (TURN_CAP | TURN_JOIN_X | TURN_WEST) {
            errors |= 16777216u;
        }
        scene = 16u;
        if shelf_foot(vec2<u32>(0), scan) != scan { errors |= 33554432u; }
        // The middle of a broad fall must retain both shoulders.
        scene = 0u;
        frame.camera_position = vec3<f32>(0.50, 4.0, -6.0);
        let shoulder = liquid_turn(vec3<f32>(0.16, 4.0, 0.0), front, 6.0, false);
        let rim = liquid_turn(vec3<f32>(0.004, 4.0, 0.0), front, 6.0, false);
        if shoulder.cut || !rim.cut { errors |= 67108864u; }
    }
    scene = 5u;
    let d = vec3<f32>(0.00001, 0.0, 0.0);
    let spatial = abs(pool(p + d, distance) - pool(p - d, distance));
    frame.time = f32(i % 3u) * 0.5 / 0.13 - 0.00001;
    let before = pool(p, distance);
    frame.time += 0.00002;
    let temporal = abs(pool(p, distance) - before);
    scene = 6u;
    let rim = lava_surface(vec3<i32>(0), 3u);
    if (rim & 16u) != 0u || (rim & 32u) == 0u { errors |= 512u; }
    let ledge = vec3<f32>(1.0, 0.4, 0.5);
    let forward = vec3<f32>(1.0, 0.0, 0.0);
    if fluid == BLOCK_FLUID_LAVA {
        // A grazing side has no scan of its own. It must still be
        // clipped by the cap from the perpendicular face.
        scene = 12u;
        frame.camera_position = vec3<f32>(0.50, 4.0, -6.0);
        let side = liquid_turn(vec3<f32>(1.0, 4.0, 0.1), forward, 6.0, true);
        if !side.cut || side.height != 8.0 { errors |= 1073741824u; }
        scene = 7u;
        let origin = vec3<i32>(0);
        tread_data = (liquid_grade(origin, block_at(origin)) << 20u) | stepped(origin, fluid);
        let eye = vec3<f32>(0.8, 0.6, 0.0);
        let start = cascade(ledge, forward, fluid, 5.0, eye);
        let next = cascade(ledge + vec3<f32>(1.0, -1.0, 0.0), forward, fluid, 5.0, eye);
        if any(start.xy != vec2<f32>(1.0, ledge.z))
            || cascade(ledge, -forward, fluid, 5.0, eye).x != 1.0
            || cascade(ledge - forward * 0.1, vec3<f32>(0.0, 1.0, 0.0), fluid, 5.0, eye).x != 1.0
            || cascade(ledge, forward, 3u - fluid, 5.0, eye).x != 0.0 { errors |= 1024u; }
        // One step carries a fold sqrt(2) blocks along the projected slope.
        if any(start.xy != next.xy) || abs(start.z - next.z - sqrt(2.0)) > 0.001 { errors |= 536870912u; }
        scene = 5u;
        if stepped(origin, fluid) != 0u || cascade(ledge, forward, fluid, 5.0, eye).x != 0.0 { errors |= 2048u; }
    } else {
        scene = 7u;
        let tread = water_bed(vec3<i32>(0), 7u);
        if (tread & 0xfff00u) != 0x12200u { errors |= 4096u; }
        scene = 8u;
        // The fluid contour crosses the sample centreline and diagonal
        // at similar distances even though the game fills a diamond.
        let angle = f32(i) * 0.031;
        let radial = vec2<f32>(cos(angle), sin(angle));
        if depth(0.5 + radial * 4.45) < 1.3 || depth(0.5 + radial * 5.55) > 0.88 { errors |= 8192u; }
        let edge = vec2<f32>(5.0, f32(i % 499u) / 499.0);
        if abs(depth(edge - d.xz) - depth(edge + d.xz)) > 0.001 { errors |= 16384u; }
        scene = 9u;
        // A nine-block fall to the west, a stone bank to the south
        // and open ground on the two remaining sides.
        if water_bed(vec3<i32>(0), 4u) != 0x92944u { errors |= 32768u; }
        // Between a bank and three wet cells no face sees dry land.
        // The contour can still cross the common corner of these cells.
        scene = 10u;
        let coast = water_bed(vec3<i32>(0), 2u);
        if (coast & 0xfffu) != 0x4au { errors |= 65536u; }
        // All four sides of a free source may round over. A single
        // stone support must keep the rim sealed against that block.
        scene = 0u;
        if water_bed(vec3<i32>(0), 8u) != 0xf008u { errors |= 131072u; }
        scene = 1u;
        if water_bed(vec3<i32>(0), 8u) != 0x48u { errors |= 262144u; }
        // The block style keeps the same banks and the sides where a fall lands,
        // but never records a rounded lip, a tapering film or a simulated drop.
        experimental_water = false;
        if water_bed(vec3<i32>(0), 8u) != 0x48u { errors |= 262144u; }
        scene = 0u;
        if water_bed(vec3<i32>(0), 8u) != 8u { errors |= 131072u; }
        scene = 9u;
        if water_bed(vec3<i32>(0), 4u) != 0x2044u { errors |= 32768u; }
        scene = 10u;
        if water_bed(vec3<i32>(0), 2u) != 0x42u { errors |= 65536u; }
        let full = (i & 2u) != 0u;
        if full { scene = 18u; }
        let sample = vec3<f32>(0.5, select(0.22, 0.81, full), 0.99);
        let flow = water_runoff(sample, vec3<f32>(0.0, 1.0, 0.0), 5.0);
        if flow.bank < 0.98 || flow.foam != 0.0
            || flow.edge != 1.0 || flow.film != 0.0 || flow.lift != 0.0
            || any(flow.velocity != 5.2 * flow.slope) { errors |= 2147483648u; }
        // The pool churns at the side where the nine-block fall lands, and only there.
        scene = 19u;
        let landing = water_runoff(vec3<f32>(0.02, 0.4, 0.4), vec3<f32>(0.0, 1.0, 0.0), 5.0);
        let calm = water_runoff(vec3<f32>(0.98, 0.4, 0.4), vec3<f32>(0.0, 1.0, 0.0), 5.0);
        if landing.foam < 0.4 || calm.foam != 0.0 { errors |= 2147483648u; }
    }
    results[i] = vec4<f32>(max(spatial, temporal), f32(errors));
}
"""


# A workgroup covers a pool and a stone divider. Run the actual packed
# update, including camera rebasing and clearing dry cells, at two rates.
CURRENT_TEST = """
struct Frame {
    camera_position: vec3<f32>, camera_motion: vec3<f32>, frame_index: u32, delta_time: f32, time: f32,
}
var<private> frame: Frame;
var<private> surface_cells: array<u32, 1>;
fn surface_index(cell: vec3<i32>) -> u32 { return 0u; }
var<private> river: vec2<f32>;
fn river_current(p: vec3<f32>) -> vec3<f32> { return vec3<f32>(river, 1.0); }
@group(0) @binding(0) var<storage, read_write> samples: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> currents: array<u32>;

@compute @workgroup_size(8, 8)
fn main(@builtin(local_invocation_id) id: vec3<u32>) {
    let i = id.x + 8u * id.y;
    let rate = RATEu;
    let flat = ((1u << 10u | 9u << 5u | 9u) << 20u) | 8u;
    // Feed the pool on the west, stop the jet with a long north-south
    // wall and leave still water behind it on the east.
    let cell = vec3<i32>(i32(id.x) + 24, 24, i32(id.y) + 24);
    let at = cell * vec3<i32>(2, 1, 2);
    frame.delta_time = 1.0 / f32(rate);
    frame.camera_position = vec3<f32>(7.99, 0.0, 0.0);
    for (var k = 0u; k < 3u * rate; k++) {
        frame.frame_index = k;
        frame.time = f32(k) * frame.delta_time;
        surface_cells[0] = flat;
        if id.x == 0u { surface_cells[0] |= 2u << 12u | 15u << 16u; }
        if id.x == 3u { surface_cells[0] |= 16u; }
        if id.x == 4u { surface_cells[0] = 0u; }
        if id.x == 5u { surface_cells[0] |= 32u; }
        advance_water(cell);
        storageBarrier();
    }
    let before = current_at(at, frame.frame_index & 1u);
    samples[i] = before;
    frame.camera_position.x += 0.02;
    frame.camera_motion.x = 0.02;
    frame.frame_index++;
    frame.delta_time = 0.0;
    let moved = cell - vec3<i32>(8, 0, 0);
    advance_water(moved);
    storageBarrier();
    let q = at - vec3<i32>(16, 0, 0);
    samples[i + 64u] = abs(current_at(q, frame.frame_index & 1u) - before);
    surface_cells[0] = 0u;
    frame.frame_index++;
    advance_water(moved);
    storageBarrier();
    samples[i + 128u] = current_at(q, frame.frame_index & 1u);

    // Let a source fill a ring every other step. Pause at ring six so
    // the three-cell forecast reaches its limit on bare ground. A stone
    // column at x=4 separates an unconnected stream from the source.
    let shore = cell + vec3<i32>(0, 3, 0);
    frame.camera_motion = vec3<f32>(0.0);
    for (var k = 0u; k < 17u; k++) {
        let next = k & 1u;
        var word = 0u;
        if id.x < 4u && id.x + id.y <= min(6u, k / 2u) { word = (flat & ~15u) | 7u; }
        if i == 0u { word = flat | 0xf00u; }
        if id.x == 5u { word = (flat & ~15u) | 5u; }
        let clock = flood_clock(word, shore, 1u - next, 0.03125, word == 0u && id.x < 4u);
        currents[wet_index(shore, next)] = clock;
        storageBarrier();
    }
    let clock = wet_clock(shore, 0u);
    samples[i + 192u] = vec4<f32>(vec2<f32>(source_delta(clock)), f32(clock & 65535u),
                                  f32((clock >> 24u) + flood_clock(0u, shore, 0u, 0.0, false)));
}
"""


def check_currents():
    manifest = tomllib.loads((PACK / "horizon-shaders.toml").read_text())
    size = next(r["buffer"] for r in manifest["resource"] if r["name"] == "currents")
    shader = "\n".join([(PACK / f"{name}.wgsl").read_text() for name in ("current_grid", "currents")])
    rates = []
    for rate in (30, 120):
        kernel = shader + CURRENT_TEST.replace("RATEu", f"{rate}u")
        result = compute_with_buffers({}, {0: (4 * 64 * 4, "f"), 1: size}, kernel, n=1)
        data = list(result[0])
        assert all(map(isfinite, data)), "non-finite current"
        assert not any(data[256:768]), "history shifted on a grid crossing or survived in a dry cell"
        clocks = data[768:]
        for i in range(64):
            x, z = i % 8, i // 8
            dx, dz, age, dry = clocks[4 * i:4 * i + 4]
            if x < 4 and x + z <= 9:
                assert (dx, dz, age) == (-x, -z, 17 * 128), "source jumped across a moving front"
                assert dry == max(0, x + z - 6), "wrong distance to the water"
            else:
                assert age == int(x == 5) and dry == 0, "clock leaked across a wall or past the forecast"
        row = data[128:160]
        assert row[0] > 0.5 and row[3] > 0.45, "no momentum or foam below the inlet"
        assert row[4] > 0.05 and 0.01 < row[7] < row[3], "foam should travel and disperse"
        assert not any(row[16:]), "a wall leaked into the still pool"
        rates.append(row)
    error = max(abs(a - b) for a, b in zip(*rates))
    print(f"Maximum difference in currents at 30 and 120 fps {error:.5f}")
    assert error < 0.09, "excessive frame rate dependence"


# A stream of Hydroflow two blocks per second fast, a stone in it and the map it comes from. The map lies west and north of
# the origin, and a second stream ten blocks higher must not move this one.
RIVER_TEST = """
struct Frame {
    camera_position: vec3<f32>, camera_motion: vec3<f32>, frame_index: u32, delta_time: f32, time: f32,
}
var<private> frame: Frame;
var<private> surface_cells: array<u32, 1>;
fn surface_index(cell: vec3<i32>) -> u32 { return 0u; }
@group(0) @binding(0) var<storage, read_write> samples: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> currents: array<u32>;
@group(0) @binding(2) var<storage, read> river_flow: array<u32>;

@compute @workgroup_size(16, 8)
fn main(@builtin(local_invocation_id) id: vec3<u32>) {
    let i = id.x + 16u * id.y;
    let flat = ((1u << 10u | 9u << 5u | 9u) << 20u) | 8u;
    // The grid begins at 32, so this is the block at 62.
    let cell = vec3<i32>(i32(id.x) + 20, 30, i32(id.y) + 24);
    frame.delta_time = 1.0 / 60.0;
    frame.camera_position = vec3<f32>(-100.0, 62.5, -100.0);
    let stone = vec2<u32>(7u, 3u);
    for (var k = 0u; k < 300u; k++) {
        frame.frame_index = k;
        frame.time = f32(k) * frame.delta_time;
        surface_cells[0] = flat;
        if all(id.xy == stone) { surface_cells[0] = 0u; }
        if all(id.xy == stone - vec2<u32>(1u, 0u)) { surface_cells[0] |= 1u << 4u; }
        if all(id.xy == stone + vec2<u32>(1u, 0u)) { surface_cells[0] |= 2u << 4u; }
        if all(id.xy == stone - vec2<u32>(0u, 1u)) { surface_cells[0] |= 4u << 4u; }
        if all(id.xy == stone + vec2<u32>(0u, 1u)) { surface_cells[0] |= 8u << 4u; }
        advance_water(cell);
        storageBarrier();
    }
    samples[i] = current_at(cell * vec3<i32>(2, 1, 2), frame.frame_index & 1u);
    let at = vec3<f32>(f32(id.x) - 130.0, 62.89, f32(id.y) - 130.0);
    samples[i + 128u] = vec4<f32>(river_current(at), river_current(at + vec3<f32>(0.0, 10.0, 0.0)).y);
}
"""


def check_rivers():
    manifest = tomllib.loads((PACK / "horizon-shaders.toml").read_text())
    sizes = {r["name"]: r.get("buffer") for r in manifest["resource"]}
    side = 256
    assert sizes["river_flow"] == 4 * (4 + side**2), "the map must fit its buffer"
    grid = (PACK / "river_grid.wgsl").read_text()
    pace = float(re.search(r"const RIVER_PACE = ([\d.]+)", grid)[1])
    shader = "\n".join([(PACK / "current_grid.wgsl").read_text(), grid, (PACK / "currents.wgsl").read_text(), RIVER_TEST])
    # Speed 2 to the east, 4 blocks to the bank, at level 62.
    word = round(2.0 / 2.5 * 127) | 32 << 16
    still = array("I", [0] * (4 + side**2))
    stream = array("I", [2**32 - 228, 2**32 - 228, side, 0] + [word] * side**2)
    runs = []
    for field in (still, stream):
        result = compute_with_buffers({2: field}, {0: (4 * 256 * 4, "f"), 1: sizes["currents"]}, shader, n=1)
        runs.append([tuple(result[0][4 * i:4 * i + 4]) for i in range(256)])
    assert not any(any(sample) for sample in runs[0]), "water moves without a stream"
    water, seen = runs[1][:128], runs[1][128:]
    speed = 2.0 * pace
    assert all(abs(x - speed) < 0.03 and z == 0 and bank == 4 and high == 0 for x, z, bank, high in seen), seen[0]
    at = lambda x, z: water[x + 16 * z]
    assert abs(at(3, 5)[0] - speed) < 0.2 * speed, f"the stream runs at {at(3, 5)[0]:.2f} instead of {speed:.2f}"
    assert at(8, 3)[0] < 0.75 * at(3, 5)[0], "no lee behind a stone"
    assert at(6, 3)[3] > at(3, 5)[3] + 0.05, "no foam where the stream meets a stone"
    print(f"A stream runs at {at(3, 5)[0]:.2f} blocks per second, {at(8, 3)[0]:.2f} behind a stone")


def check_cascades():
    """Rebuild the packed field, then sample it from a separate pass as in Compose."""
    manifest = tomllib.loads((PACK / "horizon-shaders.toml").read_text())
    size = next(r["buffer"] for r in manifest["resource"] if r["name"] == "surface_cells")
    words = array("I", [0]) * (size // 4)

    def put(x, y, z, word):
        words[x + 8 + 72 * (y + 8 + 72 * (z + 8))] = word

    # One feed over rock, then a left or right turn below the fall.
    # Cover all rotations and both handednesses, with drops of 2–5 blocks.
    water, covered, rock = 0x40000007, 0x40000, 0x80000
    bends = []
    for i, x in enumerate(range(6, 54, 6)):
        dx, dz = [(1, 0), (0, 1), (-1, 0), (0, -1)][i % 4]
        sx, sz = (-dz, dx) if i < 4 else (dz, -dx)
        height = 2 + i % 4
        bends.append((x, height, dx, dz, sx, sz))
        put(x - dx, 20 + height, 12 - dz, water)
        put(x - dx, 19 + height, 12 - dz, rock)
        put(x, 20 + height, 12, water)
        for y in range(20, 20 + height):
            put(x, y, 12, covered)
        put(x, 19, 12, rock)
        put(x + sx, 20, 12 + sz, water | (height << 16))
    # A one-block drop with a shallow wake.
    put(6, 19, 5, water)
    put(6, 18, 5, rock)
    put(6, 19, 6, water | 0x18000)
    put(6, 18, 6, covered)
    put(6, 17, 6, rock)
    put(6, 18, 7, water | 0x18000)
    # A two-cell shelf between falls and a split at a blocked outlet.
    put(7, 21, 19, water)
    put(7, 20, 19, covered)
    put(8, 20, 19, water | 0x12000)
    put(9, 20, 19, water)
    put(10, 20, 19, water)
    put(10, 19, 19, covered)
    for x in range(18, 21):
        put(x, 20, 19, water | (0x18000 if x == 19 else 0x18800))
        put(x, 19, 20, rock if x == 19 else water)
    # A pool, three parallel treads, a free jet and a high waterfall.
    for x in range(10, 13):
        put(x, 20, 24, water)
        put(x, 20, 30, water | 0x18800)
        put(x, 19, 31, water)
    for x, height in ((18, 3), (24, 8)):
        put(x, 20 + height, 24, water)
        for y in range(20, 20 + height):
            put(x, y, 24, covered)
    put(24, 28, 23, water)

    # Look almost parallel to the upper rim. The mesh begins at z=40
    # but the rounded surface can be many blocks farther along the ray.
    for x in range(5, 42):
        put(x, 34, 41, water)
        put(x, 33, 41, rock)
        if x not in (15, 16):
            put(x, 34, 40, water)
            put(x, 33, 40, covered)
            put(x, 32, 40, covered)

    local = (PACK / "local_lamps.wgsl").read_text()
    common = local.split("const SMALL_LIGHT_ROW")[0] + functions("local_lamps", "surface_index")
    common += (PACK / "cascade_grid.wgsl").read_text()
    collect = common + (PACK / "cascade_flow.wgsl").read_text() + """
    const water_quality = 2u;
    @group(0) @binding(0) var<storage, read_write> surface_cells: array<u32>;
    @compute @workgroup_size(8, 4, 4)
    fn main(@builtin(global_invocation_id) id: vec3<u32>) {
        collect_cascade(vec3<i32>(id), vec3<f32>(-24.0), 2.75);
    }
    """
    grid = compute_with_buffers({0: words}, {0: (len(words), "I")}, collect, n=(7, 14, 14))[0]
    samples = grid[-56**3:].cast("B").cast("b")

    def sample(x, y, z):
        start = 4 * (x + 56 * (y + 56 * z))
        return samples[start:start + 4]

    for x, height, dx, dz, sx, sz in bends:
        _, ax, az, head = sample(x, 20 + height, 12)
        _, bx, bz, foot = sample(x, 20, 12)
        assert ax * dx + az * dz > 90 and bx * sx + bz * sz > 90, "turn lost its inlet or outlet"
        assert -foot > head > 0, "missing acceleration or landing"
    assert 0 < sample(6, 18, 7)[3] < sample(6, 18, 6)[3], "single step needs a slower wake, without a foam bar"
    assert all(sample(x, 20, 19)[1] > 0 for x in (8, 9)), "flow ended on an intermediate shelf"
    assert all(sample(x, 20, 19)[2] > 0 for x in (18, 20)), "fork mistaken for parallel treads"
    assert sample(19, 20, 19)[3] == 0, "blocked outlet gained a current"
    inactive = [(x, 20, z) for x in range(10, 13) for z in (24, 30, 31)]
    inactive += [(x, y, 24) for x, top in ((18, 23), (24, 28)) for y in range(20, top + 1)]
    assert not any(sample(*p)[3] for p in inactive), "pool, regular treads or isolated fall became a bend"

    field = common + functions("post/cascade", "Stream", "stream_weights", "stream_derivative",
                               "stream_at", "stream_tangent", "StreamHit", "stream_trace") + """
    @group(0) @binding(0) var<storage, read> surface_cells: array<u32>;
    @group(0) @binding(1) var<storage, read_write> result: array<vec4<f32>>;
    """
    probes = field + """
    @compute @workgroup_size(64)
    fn main(@builtin(global_invocation_id) id: vec3<u32>) {
        let i = id.x / 512u;
        let h = f32(2u + i % 4u);
        let p = vec3<f32>(6.5 + 6.0 * f32(i), 20.5 + h * f32(id.x % 512u) / 511.0, 12.5);
        let angle = f32(id.x) * 2.4;
        let r = vec3<f32>(cos(angle), 0.0, sin(angle));
        let skin = stream_at(p + 0.45 * r);
        let n = normalize(skin.field.xyz);
        let v = stream_tangent(n, skin.motion.xy / max(0.12, length(skin.motion.xy)));
        let seam = vec3<f32>(p.x, clamp(round(p.y), 21.0, 20.0 + h), p.z) + 0.45 * r;
        let d = vec3<f32>(0.0, 0.0001, 0.0);
        let jump = length(stream_at(seam + d).field - stream_at(seam - d).field);
        result[id.x] = vec4<f32>(stream_at(p).field.w, jump, v.y, abs(dot(n, v)));
    }
    """
    data = list(compute_with_buffers({0: grid}, {1: (4096 * 4, "f")}, probes, n=64)[1])
    assert all(map(isfinite, data)) and min(data[::4]) > 0, "gap in a cascade"
    assert max(data[1::4]) < 0.001, "discontinuous surface or normal at a step"
    assert max(data[2::4]) < 1e-5 and min(data[2::4]) < -0.95, "uphill or stalled flow"
    assert max(data[3::4]) < 1e-5, "foam left the surface"
    print(f"{len(bends)} bends, 4096 samples, largest change across a seam {max(data[1::4]):.6f}")

    grazing = field + """
    @compute @workgroup_size(64)
    fn main(@builtin(global_invocation_id) id: vec3<u32>) {
        let side = select(-1.0, 1.0, id.x >= 128u);
        let eye = normalize(vec3<f32>(side, 0.0, -0.018 - f32(id.x % 128u) * 0.0004));
        let p = vec3<f32>(22.0 + side * 13.0, 34.6, 40.0);
        let start = stream_at(p);
        let hit = stream_trace(p, eye, start, 20.0);
        let blocked = stream_trace(p, eye, start, 0.95);
        result[id.x] = vec4<f32>(-hit.offset, hit.peak, hit.sample.field.w, blocked.peak);
    }
    """
    rays = list(compute_with_buffers({0: grid}, {1: (256 * 4, "f")}, grazing, n=4)[1])
    assert all(map(isfinite, rays)), "non-finite grazing intersection"
    assert min(rays[::4]) > 0.95 and 8.0 < max(rays[::4]) <= 20.0, "missing distant crest"
    assert min(rays[1::4]) >= -0.003 and max(map(abs, rays[2::4])) < 0.01, "gap along a grazing ray"
    assert max(rays[3::4]) < -0.043, "cascade drawn through foreground rock"
    print(f"256 grazing rays with and without rock, farthest crossing {max(rays[::4]):.2f} blocks")


def check_far_lava():
    """Streams in a lava fall beyond the detailed range. They cross steps in the wall and end where they get too narrow."""
    shader = with_constants("\n".join([functions("common", "hash33", "fade_out"),
        functions("material", "lava_noise", "lava_ridge", "Lava", "lava_skin"), """
        struct Frame { time: f32, resolution: vec2f, projection: mat4x4f }
        var<private> frame: Frame;
        fn lava_plate(q: vec2f) -> vec4f { return vec4f(0.5); }
        @group(0) @binding(0) var<storage, read_write> red: array<vec4f>;
        @compute @workgroup_size(1)
        fn main(@builtin(global_invocation_id) id: vec3u) {
            frame.resolution = vec2f(1280.0, 720.0);
            frame.projection[1].y = 1.43;
            let p = vec3f(f32(id.x % 32u) * 0.4, f32(id.x / 32u) * 1.1, 5.0);
            let front = vec3f(0.0, 0.0, 1.0);
            red[id.x] = vec4f(lava_skin(p, front, front, 90.0, 0.0, true).color.r,
                lava_skin(p + vec3f(0.0, 0.0, 1.0), front, front, 90.0, 0.0, true).color.r,
                lava_skin(p, front, front, 2500.0, 0.0, true).color.r, 0.0);
        }"""]))
    near, stepped, far, _ = zip(*compute_with_buffers({}, {0: (1024, 4, "f")}, shader, n=1024)[0].tolist())
    assert max(near) > 2 * min(near), "a lava fall 90 blocks away is one flat colour"
    assert max(abs(a - b) for a, b in zip(near, stepped)) < 0.001, "streams break at a step in the wall"
    assert max(far) - min(far) < 0.001, "streams narrower than a pixel would flicker"
    assert abs(sum(near) / len(near) - far[0]) < 0.06, "lava changes its brightness with distance"
    print(f"Distant lava from {min(near):.2f} to {max(near):.2f}, {far[0]:.2f} beyond the reach of its streams")


def sample_fluids(shader, n):
    # Exercise the actual repeating fracture map at the phase and cell seams.
    device = get_default_device()
    with Image.open(PACK / "basalt.png") as image:
        assert image.mode == "RGBA"
        size = (*image.size, 1)
        texture = device.create_texture(size=size, format="rgba8unorm",
                                        usage=wgpu.TextureUsage.COPY_DST | wgpu.TextureUsage.TEXTURE_BINDING)
        device.queue.write_texture({"texture": texture}, image.tobytes(), {"bytes_per_row": image.width * 4}, size)
    sampler = device.create_sampler(address_mode_u="repeat", address_mode_v="repeat",
                                    min_filter="linear", mag_filter="linear")
    results = device.create_buffer(size=16 * n, usage=wgpu.BufferUsage.STORAGE | wgpu.BufferUsage.COPY_SRC)
    module = device.create_shader_module(code=shader)
    pipeline = device.create_compute_pipeline(layout="auto", compute={"module": module, "entry_point": "main"})
    bindings = device.create_bind_group(layout=pipeline.get_bind_group_layout(0), entries=[
        {"binding": 0, "resource": {"buffer": results}},
        {"binding": 1, "resource": texture.create_view()},
        {"binding": 2, "resource": sampler},
    ])
    encoder = device.create_command_encoder()
    compute = encoder.begin_compute_pass()
    compute.set_pipeline(pipeline)
    compute.set_bind_group(0, bindings)
    compute.dispatch_workgroups(n)
    compute.end()
    device.queue.submit([encoder.finish()])
    return device.queue.read_buffer(results).cast("f")


def main():
    check_currents()
    check_rivers()
    check_cascades()
    check_far_lava()
    climate = (PACK / "climate.wgsl").read_text()
    turns = (PACK / "fall_field.wgsl").read_text()
    shader = with_constants("\n".join([
        FIXTURE, (PACK / "fall_grid.wgsl").read_text(),
        functions("common", "hash33", "fade_out"), functions("vertex", "fluid_corner"),
        functions("lamps_collect", "liquid_height", "stepped", "liquid_grade", "lava_surface",
                  "stream_reach", "water_bed"),
        functions("surface_grid", "Rapid", "rapid_at"), functions("post/rapids", "jump_offset", "crest_offset"),
        functions("current_grid", "current_origin", "water_faces", "source_delta"),
        functions("water_flow", "Runoff", "bed_weights", "wet_depth", "bank_contact", "free_lip"),
        functions("water", "noise_at").replace("(noise,", "(basalt,"), functions("water_flow", "water_runoff"),
        re.sub(r"lamp_seen\[([^\]]+)\]", r"lamp_entry(\1)", turns),
        functions("post/lamp_spread", "column_offset", "row_cap", "shelf_foot", "stream_cap"),
        functions("material", "cascade").replace("surface_data(", "stair_sample("),
        functions("material", "fluid_slope", "lava_noise", "lava_ridge", "Lava", "lava_plate", "lava_skin"),
        TEST.replace("WET", re.search(r"let wet = [^;]+;", climate)[0]),
    ]))
    n = 4096
    values = list(sample_fluids(shader, n))
    assert all(map(isfinite, values)), "non-finite current or skin colour"
    assert not any(values[3::4]), f"joint, cap, medium or slope failed with flags {set(values[3::4])}"
    jump = max(values)
    print(f"{n} fluid samples, largest change across a join or phase wrap {jump:.6f}")
    assert jump < 0.01, "discontinuity on a sloped lava pool"


if __name__ == "__main__":
    main()
