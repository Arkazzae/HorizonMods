use super::*;
use mod_api::serde_json::{self, Value};

fn json(data: &str) -> Value {
    serde_json::from_str(data).unwrap()
}

#[test]
fn preset_is_optional_and_only_changes_the_overworld() {
    let tag = json(include_str!(
        "../data/minecraft/tags/worldgen/world_preset/normal.json"
    ));
    assert_eq!(tag["replace"], false);
    assert_eq!(tag["values"][0], "undersky:undersky");
    let preset = json(include_str!(
        "../data/undersky/worldgen/world_preset/undersky.json"
    ));
    let levels = &preset["dimensions"];
    let overworld = &levels["minecraft:overworld"];
    assert_eq!(overworld["type"], TYPE);
    assert_eq!(overworld["generator"]["type"], "minecraft:noise");
    assert_eq!(overworld["generator"]["settings"], "undersky:overworld");
    assert_eq!(
        overworld["generator"]["biome_source"]["preset"],
        "minecraft:overworld"
    );
    for (level, settings) in [
        ("minecraft:the_nether", "minecraft:nether"),
        ("minecraft:the_end", "minecraft:end"),
    ] {
        assert_eq!(levels[level]["type"], level);
        assert_eq!(levels[level]["generator"]["settings"], settings);
    }
    for lang in [
        include_str!("../assets/undersky/lang/en_us.json"),
        include_str!("../assets/undersky/lang/pl_pl.json"),
    ] {
        assert_eq!(json(lang)["generator.undersky.undersky"], "Undersky");
    }
}

#[test]
fn client_build_limits_and_terrain_cover_the_same_sections() {
    let shape = json(include_str!(
        "../data/undersky/dimension_type/overworld.json"
    ));
    let settings = json(include_str!(
        "../data/undersky/worldgen/noise_settings/overworld.json"
    ));
    for bounds in [&shape, &settings["noise"]] {
        assert_eq!(bounds["min_y"], MIN_Y);
        assert_eq!(bounds["height"], HEIGHT);
    }
    assert_eq!(MIN_Y / 16, -32);
    assert_eq!(MIN_Y + HEIGHT - 1, 511);
    assert_eq!(shape["logical_height"], HEIGHT);
    // The server can load a partial type that the client's registry decoder rejects.
    assert!(shape["ambient_light"].is_number());
    assert_eq!(shape["has_skylight"], true);
    assert_eq!(shape["has_ceiling"], false);
    assert_eq!(settings["sea_level"], SEA_LEVEL);
    assert_eq!(
        settings["noise_router"]["final_density"],
        "undersky:final_density"
    );
    assert_eq!(settings["material_rule"], "minecraft:overworld");
}

#[test]
fn density_routes_each_block_to_rock_vanilla_or_sky() {
    let density = json(include_str!(
        "../data/undersky/worldgen/density_function/final_density.json"
    ));
    for y in MIN_Y..MIN_Y + HEIGHT {
        let mut node = &density;
        while node.is_object() {
            assert_eq!(node["type"], "minecraft:range_choice");
            assert_eq!(node["input"], "minecraft:y");
            let range =
                node["min_inclusive"].as_i64().unwrap()..node["max_exclusive"].as_i64().unwrap();
            node = if range.contains(&i64::from(y)) {
                &node["when_in_range"]
            } else {
                &node["when_out_of_range"]
            };
        }
        match y {
            ..=-65 => assert!(node.as_f64().unwrap() > 0.0),
            -64..=319 => assert_eq!(node, "minecraft:overworld/final_density"),
            320.. => assert!(node.as_f64().unwrap() < 0.0),
        }
    }
}
