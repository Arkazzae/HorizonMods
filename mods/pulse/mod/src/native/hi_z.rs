// Loaded as a support module of the launcher's patch crate. Use the same
// wgpu handles as the running renderer, never a second device or queue.
use std::cell::RefCell;
use wgpu::{ComputePipeline, Device};

struct Slot {
    original: ComputePipeline,
    refined: Option<ComputePipeline>,
}

thread_local! {
    static SLOTS: RefCell<[Option<Slot>; 2]> = const { RefCell::new([None, None]) };
}

// Compile once per pipeline instance. Keep the original on validation,
// driver and allocation errors. Pop all three scopes even after a failure.
fn build(device: &Device, current: &ComputePipeline, index: usize) -> Option<ComputePipeline> {
    let (entry, code) = if index == 0 {
        ("cs_box_test", SECTIONS)
    } else {
        ("test_boxes", GPU)
    };
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let memory = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let label = Some("Pulse Hi-Z");
    let bindings = current.get_bind_group_layout(0);
    let depth = current.get_bind_group_layout(1);
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label,
        bind_group_layouts: &[Some(&bindings), Some(&depth)],
        ..Default::default()
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label,
        source: wgpu::ShaderSource::Wgsl([DEPTH, code].concat().into()),
    });
    let replacement = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label,
        layout: Some(&layout),
        module: &module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    });
    let errors = [
        pollster::block_on(memory.pop()),
        pollster::block_on(internal.pop()),
        pollster::block_on(validation.pop()),
    ];
    if let Some(error) = errors.into_iter().flatten().next() {
        log::warn!("Pulse: keeping Horizon {entry} after GPU error: {error}");
        return None;
    }
    Some(replacement)
}

/// Called on the render thread before encoding. The two paths are optional
/// and Horizon may replace their pipelines on a reload or device reset.
pub fn sync(device: &Device, pipelines: [Option<&mut ComputePipeline>; 2], enabled: bool) -> bool {
    SLOTS.with_borrow_mut(|slots| {
        let mut active = false;
        for (i, (slot, live)) in slots.iter_mut().zip(pipelines).enumerate() {
            let Some(live) = live else {
                *slot = None;
                continue;
            };
            if let Some(saved) = slot {
                if saved.refined.as_ref() == Some(&*live) {
                    if enabled {
                        active = true;
                    } else {
                        *live = saved.original.clone();
                        *slot = None;
                    }
                    continue;
                }
                // Failed installation. Do not retry every frame.
                if enabled && saved.original == *live {
                    continue;
                }
                *slot = None;
            }
            if enabled {
                let refined = build(device, live, i);
                let original = live.clone();
                if let Some(p) = &refined {
                    *live = p.clone();
                    active = true;
                }
                *slot = Some(Slot { original, refined });
            }
        }
        active
    })
}
// Compute-only code adapted from Horizon 0342a42, gfx/{cull.rs,cull.wgsl,
// gpu_culling.wgsl,gpu_occlusion.wgsl}, LGPL-3.0-or-later. Match the stock
// layouts, dispatch sizes and writes. Both paths use the same depth test.
const DEPTH: &str = r#"
@group(1) @binding(0) var hiz_depth: texture_2d<f32>;

fn covered_box(lo: vec2<f32>, hi: vec2<f32>, max_z: f32) -> bool {
    if hi.x < -1.0 || lo.x > 1.0 || hi.y < -1.0 || lo.y > 1.0 || max_z < 0.0 {
        return true;
    }

    let ndc_lo = max(lo, vec2(-1.0));
    let ndc_hi = min(hi, vec2(1.0));
    let uv_min = vec2(ndc_lo.x * 0.5 + 0.5, 0.5 - ndc_hi.y * 0.5);
    let uv_max = vec2(ndc_hi.x * 0.5 + 0.5, 0.5 - ndc_lo.y * 0.5);

    let max_mip = i32(textureNumLevels(hiz_depth)) - 1;
    let hiz_base = textureDimensions(hiz_depth, 0);
    let hiz_size = vec2<f32>(hiz_base);
    let rect = max((uv_max - uv_min) * hiz_size, vec2(0.0));
    let max_extent = max(rect.x, rect.y);
    var mip = clamp(i32(ceil(log2(max(max_extent, 1.0)))), 0, max_mip);

    // Derive mip dimensions from mip 0 by integer shift rather than dynamic
    // textureDimensions(hiz_depth, mip) to avoid extra descriptor queries and
    // non-uniform OpImageQuerySizeLod lane miscompiles on Mesa llvmpipe.
    if mip > 0 {
        let fine = mip - 1;
        let fine_size = vec2<i32>(max(hiz_base >> vec2<u32>(u32(fine)), vec2<u32>(1u)));
        let f_lo = clamp(vec2<i32>(floor(uv_min * vec2<f32>(fine_size))), vec2(0), fine_size - vec2(1));
        let f_hi = clamp(vec2<i32>(floor(uv_max * vec2<f32>(fine_size))), vec2(0), fine_size - vec2(1));
        if (f_hi.x - f_lo.x <= 1) && (f_hi.y - f_lo.y <= 1) {
            mip = fine;
        }
    }

    var mip_size = vec2<i32>(max(hiz_base >> vec2<u32>(u32(mip)), vec2<u32>(1u)));
    var lo_px = clamp(vec2<i32>(floor(uv_min * vec2<f32>(mip_size))), vec2(0), mip_size - vec2(1));
    var hi_px = clamp(vec2<i32>(floor(uv_max * vec2<f32>(mip_size))), vec2(0), mip_size - vec2(1));
    if ((hi_px.x - lo_px.x > 1) || (hi_px.y - lo_px.y > 1)) && mip < max_mip {
        mip += 1;
        mip_size = vec2<i32>(max(hiz_base >> vec2<u32>(u32(mip)), vec2<u32>(1u)));
        lo_px = clamp(vec2<i32>(floor(uv_min * vec2<f32>(mip_size))), vec2(0), mip_size - vec2(1));
        hi_px = clamp(vec2<i32>(floor(uv_max * vec2<f32>(mip_size))), vec2(0), mip_size - vec2(1));
    }

    let d00 = textureLoad(hiz_depth, vec2<i32>(lo_px.x, lo_px.y), mip).r;
    let d10 = textureLoad(hiz_depth, vec2<i32>(hi_px.x, lo_px.y), mip).r;
    let d01 = textureLoad(hiz_depth, vec2<i32>(lo_px.x, hi_px.y), mip).r;
    let d11 = textureLoad(hiz_depth, vec2<i32>(hi_px.x, hi_px.y), mip).r;
    let occluder_min_z = min(min(d00, d10), min(d01, d11));

    if !(max_z < occluder_min_z) {
        // The coarse rectangle may include sky just outside the projected
        // box. Only refine a mixed result. Cover every finer texel, including
        // the edges, and keep the box on a tie, a hole or a large footprint.
        let nearest = max(max(d00, d10), max(d01, d11));
        let guard_z = max_z + 0.00001;
        if mip > 0 && guard_z < nearest {
            let level = mip - 1;
            let size = vec2<i32>(max(hiz_base >> vec2<u32>(u32(level)), vec2<u32>(1u)));
            let scale = vec2<f32>(size);
            let edge = vec2<f32>(0.001);
            let first = clamp(vec2<i32>(floor(uv_min * scale - edge)), vec2(0), size - vec2(1));
            let last = clamp(vec2<i32>(floor(uv_max * scale + edge)), vec2(0), size - vec2(1));
            let extent = last - first + vec2(1);
            if all(extent > vec2(0)) && extent.x * extent.y <= 12 {
                var covered = true;
                for (var y = first.y; y <= last.y && covered; y++) {
                    for (var x = first.x; x <= last.x; x++) {
                        if !(guard_z < textureLoad(hiz_depth, vec2(x,y), level).r) {
                            covered = false;
                            break;
                        }
                    }
                }
                if covered { return true; }
            }
        }
        return false;
    }
    return true;
}
"#;

const SECTIONS: &str = r#"
struct Params {
    // This frame's test: a test that sees its box stores the number.
    stamp: u32,
    // Boxes covering more than this share of the screen count as seen (raster fallback).
    big: f32,
    // Number of boxes to test this frame (compute Hi-Z pass).
    count: u32,
    pad: u32,
}
// The leading member of terrain.wgsl's Globals.
struct Globals {
    view_proj: mat4x4<f32>,
}

// One test per section or far tile: its visible index (which names its
// origin), then its draws in `phase2` for each solid pass (gfx/cull.rs's
// `place`): the first pass's first draw, both passes' draw counts (the
// second's in the high 16 bits), the second pass's first draw. No draws:
// phase 1 drew it, and the test only tells whether it is still in sight.
// Then its box's lowest and highest corner around the origin: a section's
// padded mesh bounds, or -1 and 17 (`SECTION_BOX`) without mesh bounds.
struct Test {
    data: vec4<u32>,
    low: vec4<f32>,
    high: vec4<f32>,
}
@group(0) @binding(0) var<storage, read> tests: array<Test>;
// Per test: the stamp of the frame whose test saw the box.
@group(0) @binding(1) var<storage, read_write> results: array<u32>;
// Phase 2's draws, 5 words each, with instance counts of 0 until seen.
@group(0) @binding(2) var<storage, read_write> phase2: array<u32>;
// Camera-relative origin of each visible section.
@group(0) @binding(3) var<storage, read> origins: array<vec4<f32>>;
@group(0) @binding(4) var<uniform> globals: Globals;
@group(0) @binding(5) var<uniform> params: Params;

fn corner(origin: vec3<f32>, low: vec3<f32>, high: vec3<f32>, c: u32) -> vec3<f32> {
    return origin + vec3(
        select(low.x, high.x, (c & 1u) != 0u),
        select(low.y, high.y, (c & 2u) != 0u),
        select(low.z, high.z, (c & 4u) != 0u),
    );
}

fn mark_seen(t: u32) {
    results[t] = params.stamp;
    let test = tests[t].data;
    for (var k = 0u; k < (test.z & 0xffffu); k++) {
        phase2[(test.y + k) * 5u + 1u] = 1u;
    }
    for (var k = 0u; k < (test.z >> 16u); k++) {
        phase2[(test.w + k) * 5u + 1u] = 1u;
    }
}

@compute @workgroup_size(64)
fn cs_box_test(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) lane: u32,
) {
    let t = (group.y * 65535u + group.x) * 64u + lane;
    if t >= params.count {
        return;
    }
    let test = tests[t];
    let origin = origins[test.data.x].xyz;
    let low = test.low.xyz;
    let high = test.high.xyz;

    // Camera inside (or within a block of) the box: conservatively visible.
    if all(origin < vec3(1.0) - low) && all(origin > vec3(-1.0) - high) {
        mark_seen(t);
        return;
    }

    var lo = vec2(1e30);
    var hi = vec2(-1e30);
    var max_z = -1e30;
    for (var c = 0u; c < 8u; c++) {
        let p = globals.view_proj * vec4(corner(origin, low, high, c), 1.0);
        // Any corner behind the camera, on/past the near plane (reversed-Z: z/w >= 1),
        // or NaN cannot be bounded by projecting the 8 corners: conservatively visible.
        if !(p.w > 1e-6 && p.z < p.w) {
            mark_seen(t);
            return;
        }
        let inv_w = 1.0 / p.w;
        let ndc = p.xy * inv_w;
        let z = p.z * inv_w;
        lo = min(lo, ndc);
        hi = max(hi, ndc);
        max_z = max(max_z, z);
    }

    if !covered_box(lo, hi, max_z) { mark_seen(t); }
}
"#;

const GPU: &str = r#"
struct Params {
    // Ids to test, records `apply` writes, the arena pages the counts and
    // regions cover, and where the regions start in `tables`.
    ids: u32,
    updates: u32,
    pages: u32,
    regions: u32,
    // Bits 3j, 3j + 1 and 3j + 2: frustum plane j's x, y and z are at least 0.
    signs: u32,
    // The render distance in columns, and the camera's column.
    near: i32,
    cam_x: i32,
    cam_z: i32,
    // The tables' first column: x, 0, z, 0.
    first: vec4<i32>,
    // Their entries along x, y and z, and 0.
    cells: vec4<u32>,
    // Each frustum plane's w term, its margin in, then 0, 0.
    w: array<vec4<i32>, 2>,
    // Cave culling's graph (occlusion.rs `Reach`): from x, from z, radius, lowest
    // section y; its height in sections and the level's; REACH, SKY, EYE,
    // OCCLUDE and PROBE; where the eye's keys start in `tables`.
    reach: vec4<i32>,
    reach_height: i32,
    reach_sections: i32,
    flags: u32,
    eyes: u32,
    // Occlusion (OCCLUDE): this frame's stamp (never 0), where the boxes to
    // test start in `counts`, 0, 0.
    occl: vec4<u32>,
    // The world pass's view projection, TAA's jitter included (gfx.rs
    // `globals.view_proj`).
    view_proj: mat4x4<f32>,
}

// gpu_culling.rs `Record`.
struct Section {
    // Section x, y (from the level's bottom), z, and its arena page (-1: a
    // free id).
    key: vec4<i32>,
    // The first vertex of its solid quads, its solid quads (where its last
    // bucket by facing side ends), its box (gpu_culling.rs `rounded_box`), then
    // its flags (`FADING`).
    a: vec4<u32>,
    // Where its first six buckets end (mesher/sides.rs `BUCKETS`): +X, +Z, the
    // other bucket, +Y, -Z, -X.
    ends: array<u32, 6>,
    // What its buckets facing +X, +Z, +Y, -Z, -X and -Y compare the eye's keys
    // with (gpu_culling.rs `Record::facing`).
    keys: array<u32, 6>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(9) var<storage, read> box_list: array<u32>;
@group(0) @binding(10) var<storage, read> box_origins: array<vec4<u32>>;
@group(0) @binding(11) var<storage, read_write> box_runs: array<u32>;
@group(0) @binding(12) var<storage, read> box_sections: array<Section>;
const ROW: u32 = 65535u;
const BLOCK: u32 = 64u;
const BOX: u32 = 4u;
const RUN_WORDS: u32 = 11u;
const SEEN_WORD: u32 = 9u;
const CODE_OFFSET: i32 = 8i;
const EPS: f32 = 0.015625;
fn box_corner(o: vec3<f32>, b: u32, c: u32) -> vec3<f32> {
    let low = vec3<i32>(vec3<u32>(b, b >> 5u, b >> 10u) & vec3(31u)) - vec3(CODE_OFFSET);
    let high = vec3<i32>(vec3<u32>(b >> 15u, b >> 20u, b >> 25u) & vec3(31u)) - vec3(CODE_OFFSET);
    let lo = min(vec3<f32>(low), vec3(-1.0)) - vec3(EPS);
    let hi = max(vec3<f32>(high), vec3(17.0)) + vec3(EPS);
    return o + select(lo, hi, (vec3(c) & vec3(1u, 2u, 4u)) != vec3(0u));
}

@compute @workgroup_size(64)
fn test_boxes(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) lane: u32,
) {
    let t = (group.y * ROW + group.x) * BLOCK + lane;
    let n = box_list[BOX + 1u];
    if t >= n {
        return;
    }
    let id = box_list[params.occl.y + t];
    let o = bitcast<vec3<f32>>(box_origins[id].xyz);
    let b = box_sections[id].a.z;

    var lo = vec2(1e30);
    var hi = vec2(-1e30);
    var max_z = -1e30;
    for (var c = 0u; c < 8u; c++) {
        let p = params.view_proj * vec4(box_corner(o, b, c), 1.0);
        if !(p.w > 1e-6 && p.z < p.w) {
            box_runs[id * RUN_WORDS + SEEN_WORD] = params.occl.x;
            return;
        }
        let inv_w = 1.0 / p.w;
        let ndc = p.xy * inv_w;
        let z = p.z * inv_w;
        lo = min(lo, ndc);
        hi = max(hi, ndc);
        max_z = max(max_z, z);
    }

    if !covered_box(lo, hi, max_z) { box_runs[id * RUN_WORDS + SEEN_WORD] = params.occl.x; }
}
"#;
