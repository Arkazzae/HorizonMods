use std::{collections::BTreeMap, fs, path::Path};

#[path = "../mod/src/shaders.rs"]
mod shaders;

type Files = BTreeMap<String, Vec<u8>>;

fn skyreach() -> Files {
    let path = Path::new("../../skyreach/shaders/pack");
    [
        "common.wgsl",
        "vertex.wgsl",
        "weather_map.wgsl",
        "light.wgsl",
        "lamp_rays.wgsl",
        "sky_dome.wgsl",
        "cloud_shade.wgsl",
        "post/mist.wgsl",
        "post/compose.wgsl",
        "post/mirror.wgsl",
        "post/steady.wgsl",
        "horizon-shaders.toml",
    ]
    .map(|name| (name.into(), fs::read(path.join(name)).unwrap()))
    .into()
}

fn run(files: &mut Files) -> usize {
    shaders::prepare("skyreach", "0.1.0", files, Some([8, 8, 1]))
}

#[test]
fn rejects_other_packs_revisions_and_changed_shared_code() {
    let mut files = skyreach();
    let original = files.clone();
    assert_eq!(shaders::prepare("custom", "0.1.0", &mut files, None), 0);
    assert_eq!(shaders::prepare("skyreach", "0.1.1", &mut files, None), 0);
    assert_eq!(
        shaders::prepare("merry_christmas_craft", "0.1.0", &mut files, None),
        0
    );
    assert!(files == original);
    files.get_mut("common.wgsl").unwrap().push(b' ');
    assert_eq!(run(&mut files), 0);
}

#[test]
fn preserve_local_edits_and_both_sides_of_an_incomplete_metal_pair() {
    let mut files = skyreach();
    files.get_mut("weather_map.wgsl").unwrap().push(b' ');
    files.get_mut("post/steady.wgsl").unwrap().push(b' ');
    files.remove("lamp_rays.wgsl");
    files.remove("sky_dome.wgsl");
    files.get_mut("post/mist.wgsl").unwrap().push(b' ');
    let original = files.clone();
    assert_eq!(run(&mut files), 3);
    for name in [
        "light.wgsl",
        "post/steady.wgsl",
        "weather_map.wgsl",
        "cloud_shade.wgsl",
        "post/mist.wgsl",
        "horizon-shaders.toml",
    ] {
        assert!(files[name] == original[name], "{name}");
    }
}

#[test]
fn current_skyreach_keeps_native_lighting_helpers_on_metal() {
    let original = skyreach();
    let mut files = original.clone();
    for (enabled, expected) in [(false, 0), (true, 7)] {
        assert_eq!(
            shaders::specialize(
                "skyreach",
                "0.1.0",
                &mut files,
                Some([8, 8, 1]),
                enabled,
                true
            ),
            expected
        );
        if !enabled {
            assert!(files == original);
        }
        for name in ["light.wgsl", "lamp_rays.wgsl"] {
            assert!(files[name] == original[name], "{name}");
            let text = std::str::from_utf8(&files[name]).unwrap();
            assert!(text.contains("no_rays()"));
            assert!(!text.contains("NO_RAYS"));
            assert!(!text.contains("NO_SOURCE"));
        }
    }
}

#[test]
fn specialize_once_with_identical_filter_order_and_animation_limits() {
    let mut files = skyreach();
    let original = files.clone();
    assert_eq!(run(&mut files), 7);
    assert_eq!(run(&mut files), 0);
    assert!(files["horizon-shaders.toml"] == original["horizon-shaders.toml"]);
    let text = |file: &str| std::str::from_utf8(&files[file]).unwrap();
    let compose = text("post/compose.wgsl");
    let taps: Vec<_> = compose
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("pulse_air_tap("))
        .collect();
    assert_eq!(taps.len(), 16);
    for (i, tap) in taps.iter().enumerate() {
        let i = i as i32;
        assert!(tap.starts_with(&format!(
            "pulse_air_tap({}.0, {}.0,",
            (i & 3) - 1,
            (i >> 2) - 1
        )));
    }
    assert!(compose.contains("if nooks && depth > 0.0"));
    let v = text("vertex.wgsl");
    // Lowered snow-bank corners must not depend on wind animation.
    assert!(v.contains("snow_bank(input.shaded_tint.rgb)"));
    let snow = std::str::from_utf8(&original["vertex.wgsl"])
        .unwrap()
        .split_once("if !waving")
        .unwrap()
        .0;
    assert!(v.starts_with(snow));
    let (water, foliage) = v.split_once("    let id = input.material;").unwrap();
    let (afloat, foliage) = foliage.split_once("    let rooted =").unwrap();
    for part in [water, afloat] {
        assert!(
            part.find("let h = gales();").unwrap() < part.find("let rise = water_rise(").unwrap()
        );
    }
    for (part, gate) in [
        (water, "away > 120.0"),
        (afloat, "away > 120.0"),
        (foliage, "away > 132.0"),
    ] {
        assert!(part.find(gate).unwrap() < part.find("let h = gales();").unwrap());
    }
    let mist = text("post/mist.wgsl");
    assert!(mist.contains("let beams = in_sea && sunlit;"));
    assert!(mist.contains("let steps = select(select(7u, 14u, mist_quality > 1u), 30u, beams);"));
    assert!(mist.contains("let t = mix(start, end, select(dither, 0.5, beams));"));
    assert!(mist.contains("if !dense { drift = drifting(p, wind); }"));
    let mirror = text("post/mirror.wgsl");
    assert!(mirror.find("far >= 70.0").unwrap() < mirror.find("surface_at(").unwrap());
    assert!(mirror.contains("smoothstep(70.0, 40.0, far)"));
}

#[test]
fn mist_skips_only_empty_steps_and_keeps_lamps_and_spray() {
    let mut files = skyreach();
    let original = files["post/mist.wgsl"].clone();
    run(&mut files);
    let mist = std::str::from_utf8(&files["post/mist.wgsl"]).unwrap();
    let before = std::str::from_utf8(&original).unwrap();
    let (march, finish) = mist.split_once("    light += lamp_air(").unwrap();
    assert_eq!(
        finish,
        before.split_once("    light += lamp_air(").unwrap().1
    );
    let mut rest = march;
    for anchor in [
        "let needed = sunlit || low.w > 0.0;",
        "needed && i < steps",
        "start = end;",
        "let shape = mist_layer(direction * t, layer, clear_air);",
        "let dense = height > 0.0 && low.w > 0.0;",
        "thickness +=",
        "if !sunlit && direction.y >= 0.0 && !dense && clear_air <= 0.0 { break; }",
        "if sunlit {",
        "let lit = textureSampleCompareLevel(",
        "if lit == 0.0 { continue; }",
        "if in_sea {",
        "light += sun_light * lit * sea_beams",
        "light += sun_light * color * lit * phase",
    ] {
        rest = rest
            .split_once(anchor)
            .unwrap_or_else(|| panic!("missing or out of order: {anchor}"))
            .1;
    }
}

#[test]
fn keep_skyreach_fluid_motion_spray_and_daylight_shading() {
    let mut files = skyreach();
    let original = files.clone();
    run(&mut files);
    for (name, start, end) in [
        ("vertex.wgsl", "if input.fluid == 2u", "\n    }"),
        ("post/mist.wgsl", "fn splash(", "fn post("),
        (
            "post/compose.wgsl",
            "fn post(",
            "if mist_quality > 0u { color",
        ),
    ] {
        let before = std::str::from_utf8(&original[name]).unwrap();
        let after = std::str::from_utf8(&files[name]).unwrap();
        let (_, tail) = before.split_once(start).unwrap();
        let (body, _) = tail.split_once(end).unwrap();
        assert!(after.contains(&format!("{start}{body}{end}")), "{name}");
    }
}

#[test]
fn weather_tile_covers_all_spline_taps_across_wraps() {
    let mut files = skyreach();
    let original = files["weather_map.wgsl"].clone();
    for size in [None, Some([16, 4, 1]), Some([8, 8, 2])] {
        shaders::prepare("skyreach", "0.1.0", &mut files, size);
        assert_eq!(files["weather_map.wgsl"], original);
    }
    assert_eq!(run(&mut files), 1);
    let text = std::str::from_utf8(&files["weather_map.wgsl"]).unwrap();
    assert!(text.find("workgroupBarrier();").unwrap() < text.find("if !input.in_bounds").unwrap());
    assert!(text.contains("pulse_cells[delta.x + 7 * delta.y] * x[o.x] * y[o.y]"));
    // Shared tile reads must leave history and the global shower flag intact.
    let history = "let old_uv =";
    let tail = std::str::from_utf8(&original)
        .unwrap()
        .split_once(history)
        .unwrap()
        .1;
    assert!(tail.contains("atomicStore(&showers[0], 1u)"));
    assert_eq!(text.split_once(history).unwrap().1, tail);
    let low = |i: i32| (((i as f32 + 0.5) / 192.0) * 64.0 - 0.5).floor() as i32;
    for texel in 0..192 {
        let anchor = low(texel / 8 * 8);
        for tap in 0..4 {
            let slot = low(texel) - anchor + tap;
            assert!((0..7).contains(&slot));
            assert_eq!(
                (anchor + slot - 1).rem_euclid(64),
                (low(texel) + tap - 1).rem_euclid(64)
            );
        }
    }
}

#[test]
fn temporal_history_decodes_only_the_extremes_and_keeps_age_separate() {
    let mut files = skyreach();
    let original = files["post/steady.wgsl"].clone();
    run(&mut files);
    let before = std::str::from_utf8(&original).unwrap();
    let after = std::str::from_utf8(&files["post/steady.wgsl"]).unwrap();
    let (taps, finish) = after.split_once("    if far_then <").unwrap();
    assert_eq!(finish, before.split_once("    if far_then <").unwrap().1);
    assert!(taps.contains("let bounds = kept_away(vec2<f32>("));
    assert_eq!(taps.matches("textureGather(").count(), 4);
    for corner in [
        "old_uv - step_uv",
        "old_uv + vec2<f32>(step_uv.x, -step_uv.y)",
        "old_uv + vec2<f32>(-step_uv.x, step_uv.y)",
        "old_uv + step_uv",
    ] {
        assert!(taps.contains(&format!(
            "textureGather(3, steady_previous, linear_sampler, {corner})"
        )));
    }
    assert!(taps.contains("let low = min(min(a, b), min(c, d));"));
    assert!(taps.contains("let high = max(max(a, b), max(c, d));"));
    assert!(taps.contains("let near_then = min(SKY_AWAY, bounds.x);"));
    assert!(taps.contains("let far_then = max(0.0, bounds.y);"));

    // Include all ages on both sides of each distance boundary and
    // values where the near limit saturates at the sky distance.
    let distance = |v: i32| ((((v + 2048) / 8) as f32 + 0.5) / 34.0).exp2() - 1.0;
    for start in -2048..=2047 {
        let packed = std::array::from_fn::<_, 16, _>(|i| (start + (i * 7 % 16) as i32).min(2047));
        let near = packed.map(distance).into_iter().fold(30000.0, f32::min);
        let far = packed.map(distance).into_iter().fold(0.0, f32::max);
        assert_eq!(near, distance(*packed.iter().min().unwrap()).min(30000.0));
        assert_eq!(far, distance(*packed.iter().max().unwrap()));
    }
}
