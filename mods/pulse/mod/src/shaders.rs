//! Specialize only known shader revisions, once, on Horizon's pack worker.
//! The far terrain uses the same pack as near terrain. No changes to mesh
//! coverage, sampling locations, precision, frame history or pack options.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

pub static ENABLED: AtomicBool = AtomicBool::new(true);
type Files = BTreeMap<String, Vec<u8>>;

pub fn prepare(
    id: &str,
    version: &str,
    files: &mut Files,
    weather_group: Option<[u32; 3]>,
) -> usize {
    specialize(
        id,
        version,
        files,
        weather_group,
        ENABLED.load(Ordering::Relaxed),
        cfg!(target_os = "macos"),
    )
}

// FNV-1a is a revision marker, not a trust check. In addition to the file
// revision, require every anchor exactly once before committing the change.
fn revision(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf29ce484222325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

fn source<'a>(files: &'a Files, path: &str, expected: u64) -> Option<&'a str> {
    let data = files.get(path)?;
    if revision(data) != expected {
        return None;
    }
    std::str::from_utf8(data).ok()
}

fn once(text: &str, old: &str, new: &str) -> Option<String> {
    let (a, b) = text.split_once(old)?;
    if b.contains(old) {
        return None;
    }
    Some(format!("{a}{new}{b}"))
}

fn edit(files: &mut Files, path: &str, expected: u64, apply: fn(&str) -> Option<String>) -> usize {
    let Some(text) = source(files, path, expected).and_then(apply) else {
        return 0;
    };
    files.insert(path.into(), text.into_bytes());
    1
}

const SKYREACH_MIST: u64 = 0x8fded8ed5c2f6de0;
const SKYREACH_STORM_MIST: u64 = 0x8397720e3d4d0b6e;
const SKYREACH_TERRAIN_MIST: u64 = 0x93c16fe2509c522e;
const SKYREACH_WATER_MIST: u64 = 0xffb8b7ff54f859a0;
const SKYREACH_OPTIONAL_SPRAY: u64 = 0x724c9e06d987b958;
const SKYREACH_SEA_MIST: u64 = 0xa72002f1eff29db8;
const SKYREACH_ROOM_MIST: u64 = 0xfdcf075fa497f573;
// The weather of warm lands follows the march.
const SKYREACH_WARM_MIST: u64 = 0x8b97736ed1c6d185;
// Clouds in front of the land come through the taps of the mist.
const SKYREACH_VEILED_AIR: u64 = 0xe5fac72e9ccafaf9;
// Without the mist the wall of a sandstorm is drawn at the end.
const SKYREACH_BARE_SAND: u64 = 0xb77f5909e3966b1b;

pub(crate) fn specialize(
    id: &str,
    version: &str,
    files: &mut Files,
    weather_group: Option<[u32; 3]>,
    enabled: bool,
    metal: bool,
) -> usize {
    if version != "0.1.0" {
        return 0;
    }
    let Some(shared) = files.get("common.wgsl") else {
        return 0;
    };
    let (vertex, mist, light, composition) = match (id, revision(shared)) {
        // The sea of Hydroflow. Its waves know the weather on their own.
        ("skyreach", 0xf24711d980d3d71b | 0x39af8d920b8f8bb3) => (
            0x0c89d45bfc142543,
            SKYREACH_ROOM_MIST,
            None,
            0x3c09a4545caca6ec,
        ),
        // The vertex stage reads only the wind. Beams take the colour of glass.
        ("skyreach", 0x2daa556101179c9a | 0xe8058f7d65e16153) => (
            0x44fedcacf8639753,
            SKYREACH_ROOM_MIST,
            None,
            0x3c09a4545caca6ec,
        ),
        // Native stream vertices and open-water swell use different sprites.
        ("skyreach", 0x432393a57a0a0676) => (
            0x0941d5797a662aef,
            SKYREACH_SEA_MIST,
            None,
            0x3c09a4545caca6ec,
        ),
        // Independent switches for the water and lava simulations.
        ("skyreach", 0xcfb1ebf27fc79423 | 0xe3b789e413f160e4) => (
            0x756145d9aae14a86,
            SKYREACH_OPTIONAL_SPRAY,
            None,
            0x3c09a4545caca6ec,
        ),
        // The water and lava revisions share the meadow pack's common code.
        ("skyreach", 0xac58008c76ddcbd5) => {
            let vertex = files.get("vertex.wgsl").map(|data| revision(data));
            match vertex {
                Some(rev @ (0x2cd5a66071b4dcd2 | 0xd80780c488b5a6a2)) => {
                    (rev, SKYREACH_WATER_MIST, None, 0x3c09a4545caca6ec)
                }
                _ => (
                    0x8abdeedbae4aecd7,
                    SKYREACH_STORM_MIST,
                    None,
                    0x5efb5f70b4e78cfe,
                ),
            }
        }
        // The near radius now controls contact shade and history as well.
        ("skyreach", 0x711d28f5eeb1615b | 0x5d30e06650f34bb4) => (
            0x503bb590afcdb9de,
            SKYREACH_STORM_MIST,
            None,
            0x5efb5f70b4e78cfe,
        ),
        // Grass height follows the native near radius before the wind pass.
        ("skyreach", 0x2e57c8d0515f850f) => (
            0x4b54afc4d251dee3,
            SKYREACH_STORM_MIST,
            None,
            0x5efb5f70b4e78cfe,
        ),
        // Moving precipitation runs after the temporal pass. Only the
        // existing fog taps in Compose are eligible for unrolling.
        ("skyreach", 0x875f8204ca6619da) => (
            0x38d143ba2a0fe20c,
            SKYREACH_STORM_MIST,
            None,
            0x5efb5f70b4e78cfe,
        ),
        // Keep the vertex revision paired with its weather and snow helpers.
        // Skyreach now uses no_source() and no_rays() on all backends.
        // Smoothed fluid joins and local light sources.
        ("skyreach", 0x4c577558b323f7f6) => (
            0xd64c55b0a96a229f,
            SKYREACH_STORM_MIST,
            None,
            0xa39d124a34fed51e,
        ),
        // Surface weather.
        ("skyreach", 0x29a7cc6866c3a25e) => {
            (0xc52085aef1b0de93, SKYREACH_MIST, None, 0xa39d124a34fed51e)
        }
        ("skyreach", 0xec783a7152efe746) => {
            (0xcc47805808970032, SKYREACH_MIST, None, 0x43655ae2bf3c436a)
        }
        ("skyreach", 0x349a876f8b5951b9) => {
            (0x0e11856e5298e931, SKYREACH_MIST, None, 0x43655ae2bf3c436a)
        }
        ("skyreach", 0xb2fe167607caa763) => (
            0x0e11856e5298e931,
            SKYREACH_MIST,
            Some(0x3ce7e3e59b9dde69),
            0x43655ae2bf3c436a,
        ),
        ("skyreach", 0x19d7d50215fc927b) => (
            0x048e911db8509523,
            0x6360680e01e1c32b,
            Some(0xd9c05064f4e9b61f),
            0x7a2585be5026d7c0,
        ),
        ("skyreach", 0xb69e93bcc19b8b65) => (
            0x92554cb5ecad7c9d,
            0x6360680e01e1c32b,
            Some(0xd9c05064f4e9b61f),
            0x7a2585be5026d7c0,
        ),
        ("merry_christmas_craft", 0x0e759b54704c47c3) => (
            0x1dc8e5daadcf4388,
            0x729f72c48f0f97f8,
            Some(0xadf0a0a38b89c2b8),
            0x7a2585be5026d7c0,
        ),
        _ => return 0,
    };
    let mut count = 0;
    // Keep Metal compatibility independent of the optional optimizations.
    if metal
        && light
            .and_then(|rev| inline_initializers(files, rev))
            .is_some()
    {
        count += 2;
    }
    if enabled {
        if id == "skyreach" && weather_group == Some([8, 8, 1]) {
            for rev in [
                0xd9af866b587a56a5,
                0xf02cfa2579d27071,
                0x93c99dd0d6d15d23,
                0x65485b47e16ceda9,
                0x5199cca95d7ebe7c,
            ] {
                if edit(files, "weather_map.wgsl", rev, weather_map) == 1 {
                    count += 1;
                    break;
                }
            }
        }
        if id == "skyreach" {
            for rev in [
                0x41b902a34a0c16a0,
                0xc2a492736e726c34,
                0x275acb1c9d0e9973,
                0xc86e8e32c6a8688e,
                0x4798ba6339eb7dbf,
            ] {
                if edit(files, "post/steady.wgsl", rev, history) == 1 {
                    count += 1;
                    break;
                }
            }
        }
        count += edit(files, "vertex.wgsl", vertex, weather);
        let fog = if matches!(
            mist,
            SKYREACH_MIST
                | SKYREACH_STORM_MIST
                | SKYREACH_WATER_MIST
                | SKYREACH_OPTIONAL_SPRAY
                | SKYREACH_SEA_MIST
                | SKYREACH_ROOM_MIST
        ) {
            mist_steps
        } else {
            mist_samples
        };
        // Canopy scattering and terrain-following mist each share a
        // vertex revision with an older pack. Check the mist file too.
        let alternate = match (id, mist) {
            ("skyreach", SKYREACH_STORM_MIST) => Some(0x5f93eb59ffbad38c),
            ("skyreach", SKYREACH_WATER_MIST) => Some(SKYREACH_TERRAIN_MIST),
            ("skyreach", SKYREACH_SEA_MIST) => Some(SKYREACH_OPTIONAL_SPRAY),
            ("skyreach", SKYREACH_ROOM_MIST) => Some(SKYREACH_WARM_MIST),
            _ => None,
        };
        let mist_revision = alternate
            .filter(|&rev| source(files, "post/mist.wgsl", rev).is_some())
            .unwrap_or(mist);
        count += edit(files, "post/mist.wgsl", mist_revision, fog);
        count += edit(files, "post/mirror.wgsl", 0x6c33f61c00362c4a, mirror);
        let composition = [SKYREACH_VEILED_AIR, SKYREACH_BARE_SAND]
            .into_iter()
            .find(|revision| source(files, "post/compose.wgsl", *revision).is_some())
            .unwrap_or(composition);
        count += edit(files, "post/compose.wgsl", composition, compose);
        for (dome, shade) in [
            (0xda44d4a9ab2e056, 0xf96ec3df4f0baa93),
            (0x73f7ec53d6b8d56f, 0xf96ec3df4f0baa93),
            (0xe4e8485470807841, 0xf96ec3df4f0baa93),
            (0xfa8aa31889ff34d0, 0xf96ec3df4f0baa93),
            (0xe47850cb1b12c4a4, 0xdc0d670287200884),
            (0xbf4ebeea94afea87, 0xdc0d670287200884),
        ] {
            if source(files, "sky_dome.wgsl", dome).is_some() {
                count += edit(files, "cloud_shade.wgsl", shade, cloud_shade);
                break;
            }
        }
    }
    count
}

// Apple Metal rejects global constructors for these two aggregate literals.
// Take the exact constructors from this revision (Traced differs by pack).
// Change both consumers together or leave both alone.
fn inline_initializers(files: &mut Files, expected: u64) -> Option<()> {
    let mut light = source(files, "light.wgsl", expected)?.to_owned();
    let mut rays = source(files, "lamp_rays.wgsl", 0x0308ca7179445ba4)?.to_owned();
    for (name, ty) in [("NO_SOURCE", "Source"), ("NO_RAYS", "Traced")] {
        let prefix = format!("const {name}: {ty} = ");
        let line = light.lines().find(|line| line.starts_with(&prefix))?;
        let literal = line.strip_prefix(&prefix)?.strip_suffix(';')?;
        rays = rays.replace(name, literal);
        light = once(&light, line, "")?.replace(name, literal);
    }
    files.insert("light.wgsl".into(), light.into_bytes());
    files.insert("lamp_rays.wgsl".into(), rays.into_bytes());
    Some(())
}

// Eight texels cover at most four cell origins per axis at 3:1. Their
// overlapping 4x4 splines need only 7x7 cells. Keep the original tap order.
fn weather_map(text: &str) -> Option<String> {
    let body = once(
        text,
        "fn compute(input: ComputeInput) {",
        "var<workgroup> pulse_cells: array<vec4<f32>, 49>;
fn compute(input: ComputeInput) {
    let group = input.cell.xy / 8u * 8u;
    let lane = (input.cell.x & 7u) + 8u * (input.cell.y & 7u);
    let anchor = vec2<i32>(floor((vec2<f32>(group) + 0.5) / MAP * f32(CELLS) - 0.5));
    if lane < 49u && climate[C_CLOUD_FROM].w > 0.5 {
        let o = vec2<i32>(i32(lane % 7u), i32(lane / 7u));
        pulse_cells[lane] = cell_at(anchor + o - 1);
    }
    workgroupBarrier();",
    )?;
    let target = if body.contains("let tap = cell_at(") {
        "let tap ="
    } else {
        "sum +="
    };
    once(
        &body,
        &format!("{target} cell_at(low + o - 1) *"),
        &format!(
            "let delta = low - anchor + o;\n            {target} pulse_cells[delta.x + 7 * delta.y] *"
        ),
    )
}

// A static vertex, including far tiles and shadow casters, needs no weather.
// Water and foliage retain the original displacement and distance tests.
fn weather(text: &str) -> Option<String> {
    // Older revisions worked out the whole sky here, newer ones only the wind.
    let gales = "    let h = gales();\n";
    let call = if text.contains(gales) { gales } else { "    let h = heavens();\n" };
    let body = once(text, call, "")?;
    // Water and floating plants now call the same helper after different distance checks.
    let rise = "        let rise = water_rise(";
    let body = if body.contains(rise) {
        if body.matches(rise).count() != 2 {
            return None;
        }
        body.replace(rise, &format!("    {call}{rise}"))
    } else {
        once(
            &body,
            "        let high = swell(",
            &format!("    {call}        let high = swell("),
        )?
    };
    once(
        &body,
        "    let outside = smoothstep(",
        &format!("{call}    let outside = smoothstep("),
    )
}

// At or beyond the endpoint of the existing reflection fade, share is
// exactly zero. Reject before fetching the surface and unpacking its normal.
fn mirror(text: &str) -> Option<String> {
    let body = once(
        text,
        "    let position = view_position(uv, depth);\n    let far = length(position);\n",
        "",
    )?;
    once(
        &body,
        "    let surface = surface_at(",
        "    let position = view_position(uv, depth);\n    let far = length(position);\n    if far >= 70.0 { return vec4<f32>(0.0); }\n    let surface = surface_at(",
    )
}

// sky_dome stores a weighted mean of non-negative heights up to layer.y.
// Even after half-float storage and filtering,
// 2.1 * layer.y comfortably bounds twice the mean. Above that bound
// pow(max(seen.x, 1e-3), 0) is one for both shadow maps.
fn cloud_shade(text: &str) -> Option<String> {
    let line = "    let over = position.y + frame.camera_position.y - climate[C_CLOUDS].x;";
    let body = once(text, line, "")?;
    let gate = "    if strength <= 0.0 { return 1.0; }";
    once(
        &body,
        gate,
        &format!(
            "{gate}\n{line}\n    if over > max(2.1 * climate[C_CLOUDS].y, 2.0) {{ return 1.0; }}"
        ),
    )
}

fn mist_samples(text: &str) -> Option<String> {
    let body = once(
        text,
        "        if height > 0.0 && low.w > 0.0 {\n            thickness += 0.07 * height * height * drifting(p, wind) * length_here;",
        "        let dense = height > 0.0 && low.w > 0.0;\n        var drift = 0.0;\n        if dense {\n            drift = drifting(p, wind);\n            thickness += 0.07 * height * height * drift * length_here;",
    )?;
    // The hoarfrost contribution is multiplied by lowland. Retain the
    // background scatter (0.4) even where the frost is zero.
    once(
        &body,
        "                    let hoar = exp(-abs(p.y - shape.x) * 0.055) * lowland * drifting(p, wind);",
        "                    var hoar = 0.0;\n                    if lowland > 0.0 {\n                        if !dense { drift = drifting(p, wind); }\n                        hoar = exp(-abs(p.y - shape.x) * 0.055) * lowland * drift;\n                    }",
    )
}

// An ascending ray can re-enter mist over higher terrain. Only end
// the march early in a flat layer. Lamps and spray follow the march.
fn mist_steps(text: &str) -> Option<String> {
    let body = mist_samples(text)?;
    let body = once(
        &body,
        "    for (var i = 0u; i < steps; i += 1u) {",
        "    let needed = sunlit || low.w > 0.0;\n    for (var i = 0u; needed && i < steps; i += 1u) {",
    )?;
    let stop = if text.contains("let shape = mist_layer(") {
        "        if !sunlit && direction.y >= 0.0 && !dense && clear_air <= 0.0 { break; }\n        if sunlit {"
    } else {
        "        if !sunlit && direction.y >= 0.0 && !dense { break; }\n        if sunlit {"
    };
    let body = once(&body, "        if sunlit {", stop)?;
    // Only the direct light term vanishes in full shadow. The current
    // step has already accumulated its local mist and advanced start.
    once(
        &body,
        "                if in_sea {",
        "                if lit == 0.0 { continue; }\n                if in_sea {",
    )
}

// Expose the 16 independent depth, mist and AO reads to the GPU compiler.
// Retain the original row-major sum, including the epsilon at each tap.
// The sky never consumes nook shade. Mist still contributes there.
fn compose(text: &str) -> Option<String> {
    let start = "    for (var i = 0; i < 16; i += 1) {\n        let o = vec2<f32>(f32(i & 3), f32(i >> 2u)) - 1.0;\n";
    let (before, tail) = text.split_once(start)?;
    let (tap, after) = tail.split_once("    }\n    return Air(")?;
    unroll(before, tap, after)
}

fn unroll(before: &str, tap: &str, after: &str) -> Option<String> {
    use std::fmt::Write;
    let tap = once(tap, "if nooks {", "if nooks && depth > 0.0 {")?;
    // Keep the tap in a function so that Naga's override pass never
    // introduces folded vector constants into nested blocks twice.
    let tap = once(&tap, "sum +=", "*sum +=")?;
    let tap = once(&tap, "nook +=", "*nook +=")?;
    let tap = once(&tap, "weights +=", "*weights +=")?;
    // Later revisions gather the clouds in front of the land as well.
    let (gather, pass) = if tap.contains("over +=") {
        (", veiled: bool, over: ptr<function, vec4<f32>>", ", veiled, &over")
    } else {
        ("", "")
    };
    let tap = tap.replace("over +=", "*over +=");
    let (header, air) = before.split_once("fn air_at(")?;
    let mut result = format!(
        "{header}fn pulse_air_tap(
    x: f32, y: f32, corner: vec2<f32>, f: vec2<f32>, here: f32, size: vec2<f32>, depth: f32,
    sum: ptr<function, vec4<f32>>, nook: ptr<function, f32>, weights: ptr<function, f32>{gather}
) {{
        let o = vec2<f32>(x, y);
{tap}}}

fn air_at({air}"
    );
    for y in -1..=2 {
        for x in -1..=2 {
            writeln!(
                result,
                "    pulse_air_tap({x}.0, {y}.0, corner, f, here, size, depth, &sum, &nook, &weights{pass});"
            ).ok()?;
        }
    }
    result.push_str("    return Air(");
    result.push_str(after);
    Some(result)
}

// Distance occupies the high nine bits and age the low three. Decoding
// is monotone, so only the two ends of the packed range need exp2.
fn history(text: &str) -> Option<String> {
    let body = once(
        text,
        "fn kept_away(kept: vec4<f32>) -> vec4<f32>",
        "fn kept_away(kept: vec2<f32>) -> vec2<f32>",
    )?;
    let (_, tail) = body.split_once("    var near_then = SKY_AWAY;")?;
    let (loop_body, _) = tail.split_once("    if far_then <")?;
    once(
        &body,
        &format!("    var near_then = SKY_AWAY;{loop_body}"),
        "    let step_uv = vec2<f32>(1.0) / frame.resolution;
    let a = textureGather(3, steady_previous, linear_sampler, old_uv - step_uv);
    let b = textureGather(3, steady_previous, linear_sampler, old_uv + vec2<f32>(step_uv.x, -step_uv.y));
    let c = textureGather(3, steady_previous, linear_sampler, old_uv + vec2<f32>(-step_uv.x, step_uv.y));
    let d = textureGather(3, steady_previous, linear_sampler, old_uv + step_uv);
    let low = min(min(a, b), min(c, d));
    let high = max(max(a, b), max(c, d));
    let bounds = kept_away(vec2<f32>(
        min(min(low.x, low.y), min(low.z, low.w)),
        max(max(high.x, high.y), max(high.z, high.w))));
    let near_then = min(SKY_AWAY, bounds.x);
    let far_then = max(0.0, bounds.y);
",
    )
}
