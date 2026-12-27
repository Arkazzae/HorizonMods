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
    files.remove("lamp_rays.wgsl");
    files.remove("sky_dome.wgsl");
    files.get_mut("post/mist.wgsl").unwrap().push(b' ');
    let original = files.clone();
    assert_eq!(run(&mut files), 3);
    for name in [
        "light.wgsl",
        "weather_map.wgsl",
        "cloud_shade.wgsl",
        "post/mist.wgsl",
        "horizon-shaders.toml",
    ] {
        assert!(files[name] == original[name], "{name}");
    }
}

#[test]
fn specialize_once_with_identical_filter_order_and_animation_limits() {
    let mut files = skyreach();
    let original = files.clone();
    assert_eq!(
        run(&mut files),
        if cfg!(target_os = "macos") { 8 } else { 6 }
    );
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
    for (part, gate) in [(water, "away > 120.0"), (foliage, "away > 90.0")] {
        assert!(part.find(gate).unwrap() < part.find("let h = heavens();").unwrap());
    }
    let mist = text("post/mist.wgsl");
    assert!(mist.contains("let steps = select(7u, 14u, mist_quality > 1u);"));
    assert!(mist.contains("if !dense { drift = drifting(p, wind); }"));
    let mirror = text("post/mirror.wgsl");
    assert!(mirror.find("far >= 70.0").unwrap() < mirror.find("surface_at(").unwrap());
    assert!(mirror.contains("smoothstep(70.0, 40.0, far)"));
    if cfg!(target_os = "macos") {
        for name in ["light.wgsl", "lamp_rays.wgsl"] {
            assert!(!text(name).contains("NO_RAYS"));
            assert!(!text(name).contains("NO_SOURCE"));
        }
    }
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
        "let dense = height > 0.0 && low.w > 0.0;",
        "thickness +=",
        "if !sunlit && direction.y >= 0.0 && !dense { break; }",
        "if sunlit {",
        "let lit = textureSampleCompareLevel(",
        "if lit == 0.0 { continue; }",
        "if in_sea {",
        "light += sun_light * lit * sea_beams",
        "light += sun_light * lit * phase",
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
