#!/usr/bin/env python3
"""Validate the default, preset, extreme and ray-traced shader variants."""
import os, re, shutil, struct, subprocess, sys, tempfile, tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from fnmatch import fnmatchcase

sys.dont_write_bytecode = True
from variants import rays_files, write_lava_pack, write_rays_pack

HERE = Path(__file__).resolve().parent.parent
PACK = HERE / "pack"
PRESETS = sorted((HERE / "presets").glob("*.txt"))


def preset_values(path):
    return dict(line.split("=", 1) for line in path.read_text().split())


def with_defaults(text, values):
    """The manifest with other defaults. The format has no presets, so a preset is checked as a pack of its own."""
    options = {o["id"]: o for o in tomllib.loads(text)["options"]}
    for key, value in values.items():
        option = options.get(key) or sys.exit(f"presets: there is no option {key}")
        if option["type"] == "bool":
            new = "true" if value == "1" else "false"
        elif option["type"] == "choice":
            new = '"%s"' % option["values"][int(value)]
        else:
            new = str(float(value))
        text, n = re.subn(r'(\[\[options\]\]\nid = "%s"\n(?:(?!\[\[).*\n)*?default = ).*' % key, lambda m: m[1] + new, text)
        assert n == 1, key
    return text


def copy_pack(preset, folder):
    shutil.copytree(PACK, folder, dirs_exist_ok=True)
    manifest = Path(folder) / "horizon-shaders.toml"
    manifest.write_text(with_defaults(manifest.read_text(), preset_values(HERE / "presets" / f"{preset}.txt")))


def check_materials():
    for text in ((PACK / "horizon-shaders.toml").read_text(), rays_files()["horizon-shaders.toml"]):
        manifest = tomllib.loads(text)
        rules = manifest["materials"]
        for sprite, expected in (("echo_ice", 50), ("echo_ice_deep", 50), ("echo_ice_ring", 50), ("ice_crystal_lamp", 2),
                                 ("ice_crystal_lamp_core", 51), ("ice_fern", 8),
                                 ("frost_moss", 8), ("frost_flower", 8)):
            assert next(r["id"] for r in rules if "deepwild:block/" + sprite in r["sprites"]) == expected

        # Test the first matching rule, just as Horizon resolves each name.
        def first(rules, patterns, name, key="id"):
            return next((r[key] for r in rules if any(
                fnmatchcase(name, pattern) for pattern in r.get(patterns, []))), 0)

        for tile in ("echo_blossom", "echo_root", "cryococoon", "ice_fan",
                     "frost_mimosa", "winter_heart", "rime"):
            assert first(rules, "sprites", "deepwild:block/" + tile) == 19, tile

        # Horizon gives white light to a block without a colour here.
        def glow(name):
            name = name if ":" in name else "minecraft:" + name
            return next((l["color"] for l in manifest["lights"] if any(
                fnmatchcase(name, p if ":" in p else "minecraft:" + p) for p in l["blocks"])), None)

        decor, food = "furnitureanddecor:", "foodandfestivities:"
        for fire in (food + "stove", decor + "brick_fireplace", decor + "brick_hearth", decor + "advent_candles",
                     decor + "candelabra", decor + "wall_sconce"):
            assert glow(fire) == glow("campfire"), fire
        for lamp in ("spruce_floor_lamp", "tree_small", "tree_medium", "tree_large", "strand_lantern",
                     "strand_house", "strand_globe", "strand_star", "strand_bulbs", "strand_stocking",
                     "bauble_small_gold", "bauble_large_gold"):
            assert glow(decor + lamp) == glow("lantern"), lamp
        for cold in ("deepwild:ice_crystal_lamp", "deepwild:winter_heart", "deepwild:cryococoon",
                     decor + "strand_icicles"):
            assert glow(cold) == glow("sea_lantern"), cold
        assert glow("deepwild:lamp_plant") == glow("cave_vines")
        # The hotter a spring, the bluer it shines. Its plants are warm.
        for spring, like in (("azure_film", "sea_lantern"), ("snowmelt_lily", "sea_lantern"), ("algae_film", "glow_lichen"),
                             ("rust_film", "shroomlight"), ("geyser", "lava")):
            assert glow("deepwild:" + spring) == glow(like) is not None, spring
        assert glow("deepwild:embercup") == glow("deepwild:ochre_film") is not None
        tints = [glow(f"{decor}bauble_{size}_{dye}") for dye in ("red", "blue", "green", "purple", "silver")
                 for size in ("small", "large")]
        assert None not in tints and len(set(map(tuple, tints))) == 5
        # The vines of Fern Gardens shine turquoise. Glowcaps grow by the hundred in Mushroom Halls, small and giant ones
        # side by side, so they have one light, which leaves the colours of the hall alone.
        assert glow("deepwild:glowing_vines") == [0.62, 1.0, 0.97]
        assert glow("deepwild:glowcaps") == glow("deepwild:glowcap_block") == glow("deepwild:glowcap_gills")
        assert min(glow("deepwild:glowcaps")) > 0.85
        assert glow("deepwild:chanterelle") == glow("deepwild:chanterelle_block") is not None
        # All that glows in a brood nest shines like acid.
        for wet in ("acid", "acid_gland", "brood_flesh_vein", "brood_eggs", "brood_feelers"):
            assert glow("deepwild:" + wet) == [0.94, 1.0, 0.72], wet
        # The Crystal Caves: blocks of crystal colour the light, and each colour has a light of its own.
        colours = [glow(f"deepwild:{hue}_crystal") for hue in ("violet", "rose", "honey")]
        assert None not in colours and len(set(map(tuple, colours))) == 3
        assert glow("deepwild:rose_crystal_drops") == glow("deepwild:rose_crystal")
        for id, hue in enumerate(("violet", "rose", "honey"), start=75):
            for sprite, expected in (("crystal", id), ("crystal_flash", id), ("prism", 80), ("log", 79), ("log_top", 79),
                                     ("druse_bud", 80), ("druse_cluster", 80)):
                assert first(rules, "sprites", f"deepwild:block/{hue}_{sprite}") == expected, f"{hue}_{sprite}"
            for sprite, expected in (("pale_%s_crystal", id), ("deep_%s_crystal_fault", id), ("pointed_%s_crystal_tip", 80)):
                assert first(rules, "sprites", "deepwild:block/" + sprite % hue) == expected, sprite % hue
            for block in ("pale_%s_crystal", "deep_%s_crystal", "pointed_%s_crystal", "%s_druse"):
                assert glow("deepwild:" + block % hue) == glow(f"deepwild:{hue}_crystal"), block % hue
        # Black crystal takes light away and has none.
        for name in ("black_crystal", "pointed_black_crystal", "black_druse", "milky_crystal"):
            assert glow("deepwild:" + name) is None, name
        assert first(rules, "sprites", "deepwild:block/sun_prism") == 78
        assert first(manifest["biomes"], "biomes", "deepwild:crystal_caves", "key") == 4
        assert glow("stone") is None

        for name in ("jungle", "bamboo_jungle"):
            assert first(manifest["biomes"], "biomes", "minecraft:" + name, "key") == 6
        assert first(manifest["biomes"], "biomes", "minecraft:sparse_jungle", "key") == 7
        assert first(manifest["biomes"], "biomes", "minecraft:ice_caves", "key") == 1
        assert first(manifest["biomes"], "biomes", "deepwild:mushroom_halls", "key") == 2
        assert first(manifest["biomes"], "biomes", "deepwild:brood_warrens", "key") == 3
        assert first(manifest["biomes"], "biomes", "deepwild:underground_ocean", "key") == 31
        assert first(manifest["biomes"], "biomes", "deepwild:flooded_caves", "key") == 32
        assert first(manifest["biomes"], "biomes", "minecraft:frozen_ocean", "key") not in (1, 2, 3)

        def material(name):
            return first(rules, "sprites", "block/" + name)

        assert material("sea_lantern") == 25
        assert material("water_flow") == material("water_overlay") == 86
        assert material("water_still") == 0
        assert material("short_grass") == material("tall_grass_bottom") == 84
        assert material("tall_grass_top") == 85
        assert material("large_fern_top") == material("tall_seagrass_top") == 18
        assert [tag["id"] for tag in manifest["tags"]] == [
            "warm_flame", "soul_flame", "red_flame", "powder", "meadow", "earth", "pale", "white",
        ]
        # Red sand is no brighter than earth and keeps all of its sunlight.
        pale = manifest["tags"][6]["sprites"]
        for tile, listed in (
            ("block/sand", True), ("block/suspicious_sand_0", True), ("block/clay", True), ("block/sandstone_top", True), ("block/sandstone", True), ("block/red_sand", False), ("block/red_sandstone", False),
            # The walls of Deepwild's hot springs, and the glass in sandstone. Water spilling over the terraces is no rock.
            ("deepwild:block/travertine", True), ("deepwild:block/travertine_side", True), ("deepwild:block/sinter", True),
            ("deepwild:block/vein_crack_sand_1", True), ("deepwild:block/vein_crack_slate_1", False), ("deepwild:block/travertine_spill", False),
        ):
            assert any(fnmatchcase(tile, pattern) for pattern in pale) == listed, tile
        # White blocks keep their sunlight, so none of them may be pale as well. Glowing blocks and ores are left alone.
        white = manifest["tags"][7]["sprites"]
        for tile, listed in (
            ("block/bone_block_side", True), ("block/calcite", True), ("block/quartz_bricks", True), ("block/quartz_block_side", True),
            ("block/end_stone_bricks", True), ("block/white_wool", True), ("block/nether_quartz_ore", False), ("block/sea_lantern", False), ("block/snow", False),
        ):
            assert any(fnmatchcase(tile, pattern) for pattern in white) == listed, tile
            assert not any(fnmatchcase(tile, pattern) for pattern in pale) or not listed, tile
        # A small mushroom or a layer of litter must leave the cell
        # above the floor open to light. Giant mushroom blocks stay solid.
        assert material("leaf_litter") == 81
        # The trees of Fern Gardens sway as one with what hangs from them. Ferns of several blocks stay in one piece.
        for tile, tag in (("willow_leaves", 15), ("willow_fronds", 15), ("blooming_azalea_leaves_2", 15), ("tree_fern_leaves", 15),
                          ("tree_fern_fronds", 15), ("river_fern", 19), ("small_ferns", 19), ("tree_fern_log", 0)):
            assert first(rules, "sprites", "deepwild:block/" + tile) == tag, tile
        for tile in ("inkcap", "coral_fungus", "red_mushroom", "brown_mushroom", "crimson_fungus", "warped_fungus"):
            assert first(rules, "sprites", "deepwild:block/" + tile) == 81, tile
        local = (PACK / "local_lamps.wgsl").read_text()
        common = (PACK / "common.wgsl").read_text()
        for block, symbol in (("glow_lichen", "M_GLOW_STILL"), ("deepwild:glowcaps", "M_GLOWCAP"),
                              ("deepwild:chanterelle", "M_CHANTERELLE")):
            sprite = "block/" + block if ":" not in block else block.replace(":", ":block/")
            tag = int(re.search(rf"const {symbol}: u32 = (\d+)u", common)[1])
            assert first(rules, "sprites", sprite) == tag
            key = re.search(rf"case {symbol}: .*?return (\w+);", local)[1]
            rgba = re.search(rf"const {key} = vec4<f32>\((.*?)\)", local)[1]
            assert list(map(float, rgba.split(",")[:3])) == glow(block), f"local and distant light disagree on {block}"
        assert first(rules, "sprites", "deepwild:block/chanterelle_side") == 0
        assert first(rules, "sprites", "deepwild:block/glowcap_block") == 0
        assert material("calcite") == 52
        assert material("sand") == material("red_sand") == 55
        for solid in ("sandstone", "red_sandstone", "soul_sand", "suspicious_sand"):
            assert material(solid) != 55
        for part in ("base", "frustum", "middle", "side", "tip", "tip_merge", "top"):
            assert material("icicle_" + part) == 53, part
        assert material("ice_crystal") == 54
        assert first(rules, "sprites", "deepwild:block/travertine_spill") == 56
        for afloat in ("rust_film", "ochre_film", "algae_film", "azure_film", "snowmelt_lily"):
            assert first(rules, "sprites", "deepwild:block/" + afloat) == 57, afloat
        # Mold on a wall has a film as well, and it must not ride the waves.
        for mold in ("mold_film", "mold_film_2", "mold_film_3", "mold_fuzz", "mold_mat_0"):
            assert first(rules, "sprites", "deepwild:block/" + mold) == 0, mold
        assert first(rules, "sprites", "deepwild:block/mold_head") == 58
        assert first(rules, "sprites", "deepwild:block/glowcap_gills") == 59
        # The shaft and the plants of a date palm let reflected light pass.
        for sky in ("day", "night", "flash"):
            assert first(rules, "sprites", "deepwild:block/shaft_" + sky) == (65 if sky == "flash" else 64)
        for tile in ("frond", "fruit"):
            assert first(rules, "sprites", food + "block/" + tile) == 81, tile
        for index, nest in ((68, "brood_flesh brood_bumps gizzard_stone slime"), (69, "brood_sinew"), (70, "brood_flesh_vein"),
                            (71, "acid_still acid_flow"), (72, "acid_gland"), (73, "brood_egg brood_fringe feelers cocoon"),
                            (74, "chitin chitin_bricks chitin_rib chitin_rib_top")):
            for tile in nest.split():
                assert first(rules, "sprites", "deepwild:block/" + tile) == index, tile
        assert material("amethyst_cluster") == material("amethyst_block") == 3
        for ice in ("ice", "packed_ice", "blue_ice"):
            assert material(ice) == 2

        dyes = ("white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
                "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black")
        for index, dye in enumerate(dyes, start=33):
            for suffix in ("_stained_glass", "_stained_glass_pane_top"):
                assert material(dye + suffix) == index, f"wrong glass filter on {dye + suffix}"
        assert material("glass") == material("glass_pane_top") == 22
        assert material("tinted_glass") == 21

        for door in ("spruce", "dark_oak", "iron", "weathered_copper"):
            for half in ("bottom", "top"):
                name = f"{door}_door_{half}"
                assert material(name) not in (7, 8, 15, 16, 18, 84, 85), f"wind moves {name}"
        for plant in ("large_fern", "tall_seagrass", "sunflower", "peony", "lilac", "rose_bush", "small_dripleaf_stem"):
            assert material(plant + "_bottom") == 8, f"missing wind on {plant}"
        for plant in ("short_grass", "tall_grass_bottom", "fern", "red_tulip", "poppy", "dandelion"):
            assert material(plant) == 84, f"missing meadow fade on {plant}"
        vertex = (PACK / "vertex.wgsl").read_text()
        assert "let rooted = grass ||" in vertex and "height * growth" in vertex
        assert "let top = input.material == M_PLANT_TOP || input.material == M_GRASS_TOP" in vertex


def check_showers():
    """Only skip distant showers when even filtered, fading precipitation is below the visibility threshold."""
    manifest = tomllib.loads((PACK / "horizon-shaders.toml").read_text())
    passes = manifest["before_world"]
    stages = {p["file"]: i for i, p in enumerate(passes)}
    assert stages["climate.wgsl"] < stages["weather_map.wgsl"] < stages["cloud_view.wgsl"]
    writers = [p["file"] for p in passes if "showers" in p.get("writes", [])]
    assert writers == ["climate.wgsl", "weather_map.wgsl"]
    assert "atomicStore(&showers[0], 0u)" in (PACK / "climate.wgsl").read_text()
    weather = (PACK / "weather_map.wgsl").read_text()
    snow = (PACK / "snowfall.wgsl").read_text()
    assert weather.index("mix(old, wanted, k)") < weather.index("atomicStore(&showers[0], 1u)")
    threshold = float(re.search(r"if next.z > ([0-9.]+)", weather)[1])
    visible = float(re.search(r"if weather.z > ([0-9.]+)", snow)[1])
    # Bilinear sampling cannot exceed the largest rounded RGBA16F texel.
    rounded = struct.unpack("e", struct.pack("e", threshold))[0]
    assert 0 < rounded < visible, "fading showers can disappear too early"


def check_cloud_lighting():
    """Keep both lighting fields aligned and available to blocks and entities."""
    dome = (PACK / "sky_dome.wgsl").read_text()
    cells = int(re.search(r"const SHADOW_CELLS: f32 = (\d+)\.0;", dome)[1])
    fields = {"cloud_shadow", "cloud_skylight"}
    for text in ((PACK / "horizon-shaders.toml").read_text(), rays_files()["horizon-shaders.toml"]):
        manifest = tomllib.loads(text)
        lighting = next(o for o in manifest["options"] if o["id"] == "cloud_lighting")
        assert lighting["min"] == 0 and lighting["default"] == lighting["max"] == 1
        extra = next(o for o in manifest["options"] if o["id"] == "experimental_clouds")
        assert extra["type"] == "bool" and extra["default"] is False
        pages = {p["id"]: p["items"] for p in manifest["pages"]}
        assert "page:experimental" in pages["main"]
        assert {"experimental_clouds", "cloud_form"}.issubset(pages["experimental"])
        assert "cloud_form" not in pages["sky"] and "cloud_lighting" in pages["sky"]
        resources = {r["name"]: r for r in manifest["resource"]}
        assert resources["far_relief"]["buffer"] == 4 * 2 * (4 + 2 * 512 * 512)
        assert resources["far_relief"]["keep"] == "world"
        assert resources["far_lamps"]["buffer"] == 4 * (4 + 48 * 32 * 48 * (1 + 15 * 2))
        assert resources["far_lamps"]["keep"] == "world"
        for field in fields:
            assert resources[field]["size"] == [cells, cells]
            assert resources[field]["format"] == "rgba16float"
        passes = {p["file"]: p for p in manifest["before_world"]}
        assert list(passes).index("weather_map.wgsl") < list(passes).index("sky_dome.wgsl")
        sky = passes["sky_dome.wgsl"]
        assert min(sky["dispatch"][:2]) >= cells and fields.issubset(sky["writes"])
        for receiver in ("material", "entity"):
            assert fields.issubset(manifest[receiver]["reads"]), receiver
            assert "far_relief" in manifest[receiver]["reads"]
            assert "far_lamps" in manifest[receiver]["reads"]
            assert "relief.wgsl" in manifest[receiver]["files"]


def check_precipitation():
    """Keep the moving grids in bounds and draw them outside temporal history."""
    layout = (PACK / "precipitation.wgsl").read_text()
    lens = (PACK / "post/precipitation.wgsl").read_text()
    climate = (PACK / "climate_layout.wgsl").read_text()
    # particle_motion looks up the displacement by adding the layer to C_FINE.
    slots = dict(re.findall(r"const (C_\w+): u32 = (\d+)u", climate))
    layers = ("DROPS", "HEAVY", "SPRAY")
    for index, (layer, slot) in enumerate(zip(layers, ("C_FINE", "C_COARSE", "C_SPRAY"))):
        assert f"const {layer} = {index}u;" in layout
        assert int(slots[slot]) == int(slots["C_FINE"]) + index
    side = int(re.search(r"const WEATHER_SIDE = (\d+)u", layout)[1])
    reach = float(re.search(r"let far = min\(reach, ([0-9.]+) \* scale\)", lens)[1])
    steps = int(re.search(r"for \(var i = 0; i < (\d+);", lens)[1])
    # Starting anywhere inside a cell costs up to three extra intersections.
    # A unit ray moves at most sqrt(3) cells along all three axes combined.
    assert reach + 1 <= side / 2 and steps >= 3 + 3**0.5 * reach
    # The impact grid has half-block tiles. A fractional camera offset
    # can move its origin two tiles away from the centre of the grid.
    impacts = lens.split("fn splashes(", 1)[1]
    span = 2 * float(re.search(r"let far = min\(reach, ([0-9.]+)\)", impacts)[1])
    crossings = int(re.search(r"for \(var i = 0; i < (\d+);", impacts)[1])
    assert span + 2 <= side / 2 and crossings >= 2 + 2**0.5 * span
    for text in ((PACK / "horizon-shaders.toml").read_text(), rays_files()["horizon-shaders.toml"]):
        manifest = tomllib.loads(text)
        buffers = {r["name"]: r.get("buffer") for r in manifest["resource"]}
        assert buffers["rain_height"] == side**2 * 4
        moving = len(layers) * side**3 * 2
        contacts = side**2 * 4
        assert buffers["particles"] == (moving + contacts) * 16
        passes = {p["file"]: p for p in manifest["before_world"]}
        stages = list(passes)
        assert stages.index("climate.wgsl") < stages.index("lamps_collect.wgsl") < stages.index("lamps_visible.wgsl")
        scan, seed = passes["lamps_collect.wgsl"], passes["lamps_visible.wgsl"]
        assert min(scan["dispatch"][:2]) >= side and min(seed["dispatch"]) >= side
        assert "rain_height" in scan["writes"] and "rain_height" in seed["reads"]
        assert "rain_height" in manifest["material"]["reads"] and "particles" in seed["writes"]
        post = {p["file"]: p for p in manifest["post"]}
        assert list(post).index("post/steady.wgsl") < list(post).index("post/lens.wgsl")
        assert {"rain_height", "particles", "climate"} <= set(post["post/lens.wgsl"]["reads"])


def check_fluid_options():
    common = (PACK / "common.wgsl").read_text()
    switches = {"experimental_water", "experimental_lava"}
    for key in switches:
        assert f"override {key}: bool = false;" in common
        for preset in PRESETS:
            assert preset_values(preset).get(key, "0") == "0", preset
    for text in ((PACK / "horizon-shaders.toml").read_text(), rays_files()["horizon-shaders.toml"]):
        manifest = tomllib.loads(text)
        pages = {p["id"]: p["items"] for p in manifest["pages"]}
        assert switches.issubset(pages["experimental"])
        assert {"water_quality", "wave_height", "water_mirror", "water_foam"}.issubset(pages["lighting"])
        for key in switches:
            option = next(o for o in manifest["options"] if o["id"] == key)
            assert option["type"] == "bool" and option["default"] is False
            assert option["resets"] == "world", "discard flow history when changing styles"


def check_fall_grid():
    """A valid pack can still lose the spray if the GPU buffer is short or the scan runs before the clear."""
    manifest = tomllib.loads((PACK / "horizon-shaders.toml").read_text())
    buffer = next(r["buffer"] for r in manifest["resource"] if r["name"] == "lamp_seen")
    grid = (PACK / "fall_grid.wgsl").read_text()
    lamps = (PACK / "lamp_grid.wgsl").read_text() + (PACK / "lamp_bins.wgsl").read_text()
    start = int(re.search(r"FALL_GRID: u32 = (\d+)u", grid)[1])
    area = int(re.search(r"FALL_AREA: u32 = (\d+)u", grid)[1])
    nearest = int(re.search(r"NEAREST: u32 = (\d+)u", lamps)[1])
    cells = int(re.search(r"GRID: i32 = (\d+)", lamps)[1]) ** 3
    source = next(r for r in manifest["resource"] if r["name"] == "lamp_source")
    assert nearest == cells * 19, "each cell needs one dark count and two nine-word sources"
    assert source["size"] == [256, 512], "each light layer needs two 256x128 planes"
    layout = (PACK / "climate_layout.wgsl").read_text()
    limit = int(re.search(r"const LAMPS: u32 = (\d+)u", layout)[1])
    assert start >= nearest + limit + 1, "waterfalls overlap the lamp cutoff"
    assert buffer >= (start + 10 * area + 6) * 4, "no room for waterfall history and spray bounds"
    scan = next(p for p in manifest["before_world"] if p["file"] == "lamps_collect.wgsl")
    surfaces = next(r for r in manifest["resource"] if r["name"] == "surface_cells")
    local = (PACK / "local_lamps.wgsl").read_text()
    pools = int(re.search(r"const POOLS: u32 = (\d+)u", local)[1])
    pool_cells = int(re.search(r"const POOL_CELLS: u32 = (\d+)u", local)[1])
    assert pool_cells == 72**3, "the central surface map retains its 72-block side"
    assert "lamp_seen" in scan["writes"], "world emitters must reach the halo pass"
    side = int(re.search(r"const POOL_SIDE: u32 = (\d+)u", local)[1])
    cascade = (PACK / "cascade_grid.wgsl").read_text()
    cascade_width = int(re.search(r"const CASCADE_SIDE: i32 = (\d+)", cascade)[1])
    assert surfaces["buffer"] == 4 * (pool_cells + pools + pools * side**2 + cascade_width**3), (
        "the pools, direction maps and cascade samples follow the scanned cells")
    drawn = next(p for p in manifest["before_world"] if p["file"] == "lamps_visible.wgsl")
    width = 88
    assert drawn["dispatch"] == [width] * 3 and pools * side**2 <= 40**3
    assert scan["dispatch"] == [width + 32] * 3, "the lamp scan needs a 16-block border"
    light = next(r for r in manifest["resource"] if r["name"] == "local_light")
    assert light["size"] == [4 * width, 1808 + (width // 4) * width], "bounce slices follow room and torch slots"
    field = next(r for r in manifest["resource"] if r["name"] == "lamp_field")
    assert field["buffer"] == width**3 * 16, "each cell holds light and direction as four pairs of half floats"
    sources = next(r for r in manifest["resource"] if r["name"] == "local_sources")
    clear = next(p for p in manifest["before_world"] if p["file"] == "lamps_clear.wgsl")
    nest = int(re.search(r"const NEST_CELL: u32 = GLASS_FLAG \+ (\d+)u", local)[1])
    assert nest == 1 + pools, "the sinew lies right behind the pools"
    flag = int(re.search(r"const FULGURITE_FLAG: u32 = GLASS_FLAG \+ (\d+)u", local)[1])
    assert flag == nest + 1, "the flag of fulgurite comes last"
    words = (width // 8) ** 3 * (32 + 8) + flag + 1
    cover = (PACK / "cover.wgsl").read_text()
    side = int(re.search(r"const COVER_SIDE: i32 = (\d+)", cover)[1])
    assert int(re.search(r"const COVER: u32 = (\d+)u", cover)[1]) == words, "the roofs lie right behind the flags"
    assert scan["dispatch"] == [side] * 3, "the lamp scan fills every column of the roofs"
    words += side**2
    stack = (PACK / "glass_stack.wgsl").read_text()
    side = int(re.search(r"const STACK_SIDE: i32 = (\d+)", stack)[1])
    assert int(re.search(r"const STACK: u32 = (\d+)u", stack)[1]) == words, "the map of stained glass lies behind the roofs"
    words += side**2
    assert sources["buffer"] == 4 * words and clear["dispatch"] == [words, 1, 1], "every collected word is cleared"
    flow = (PACK / "current_grid.wgsl").read_text()
    width = int(re.search(r"const FLOW_SIDE: i32 = (\d+)", flow)[1])
    assert cascade_width == width and manifest["post_opaque"], "cascades need the current grid and opaque bed"
    assert "surface_cells" in drawn["writes"] and "cascade_flow.wgsl" in drawn["files"]
    assert manifest["before_world"].index(scan) < manifest["before_world"].index(drawn)
    currents = next(r for r in manifest["resource"] if r["name"] == "currents")
    assert currents["buffer"] == width**3 * (4 * 8 + 4) * 2, "water grids and arrival clocks must fit"
    assert currents["keep"] == "world" and min(drawn["dispatch"]) >= width
    assert "currents" in drawn["writes"] and "currents" in manifest["material"]["reads"]
    assert "surface_cells" in scan["writes"] and "surface_cells" in manifest["material"]["reads"]
    stages = {p["file"]: i for i, p in enumerate(manifest["post"])}
    compose = manifest["post"][stages["post/compose.wgsl"]]
    assert "surface_cells" in compose["reads"] and {"post/rapids.wgsl", "post/cascade.wgsl"} <= set(compose["files"])
    clear = stages["post/fall_clear.wgsl"]
    assert clear < stages["post/lamp_seen.wgsl"] < stages["post/lamp_spread.wgsl"] < stages["post/mist.wgsl"]
    x, y, z = manifest["post"][clear]["dispatch"]
    assert x == y == 128 and x * y == area and z == 1, "clear must cover the whole grid once"


def check_bloom():
    for text in ((PACK / "horizon-shaders.toml").read_text(), rays_files()["horizon-shaders.toml"]):
        manifest = tomllib.loads(text)
        resources = {r["name"]: r for r in manifest["resource"]}
        chain = ["glow_16", "glow_32", "bloom_16", "bloom_8", "bloom_quarter"]
        stages = {p["file"]: (i, p) for i, p in enumerate(manifest["post"])}
        for source, target in zip(chain, chain[1:]):
            index, stage = stages[f"post/{target}.wgsl"]
            assert stages[f"post/{source}.wgsl"][0] < index and source in stage["reads"]
            assert stage["option"] == "bloom"
            if target == "bloom_quarter":
                continue
            assert stage["compute"] and stage["writes"] == [target]
            assert resources[target]["option"] == "bloom"
            assert stage["dispatch"] == [*resources[target]["size"], 1], target
            assert "input.in_bounds" in (PACK / stage["file"]).read_text(), target


def with_pulse(tmp, jobs):
    """The same packs as Pulse hands them to the game. It adds a few lines, and a stage may hold 24,000 expressions after that."""
    tool = Path(tmp) / "specialize"
    source = HERE.parent.parent / "pulse/tests/specialize.rs"
    subprocess.run(["rustc", "-O", "--edition", "2024", source, "-o", tool], check=True)
    for name, pack in jobs:
        folder = Path(tmp) / f"pulse-{name.replace(' ', '-')}"
        shutil.copytree(pack, folder)
        changed = subprocess.run([tool, folder], check=True, capture_output=True, text=True).stdout.strip()
        assert changed == "7", f"Pulse changed {changed} files of {name} and not 7"
        yield f"{name} with Pulse", folder


def main():
    check_materials()
    check_fluid_options()
    check_fall_grid()
    check_showers()
    check_cloud_lighting()
    check_precipitation()
    check_bloom()
    if sys.argv[1:2] == ["--copy"]:
        return copy_pack(sys.argv[2], sys.argv[3])
    checker = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("HORIZON_SHADER", "horizon-shader")
    with tempfile.TemporaryDirectory() as tmp:
        jobs = [("defaults", PACK)]
        for preset in PRESETS:
            copy_pack(preset.stem, Path(tmp) / preset.stem)
            jobs.append((preset.stem, Path(tmp) / preset.stem))
        options = tomllib.loads((PACK / "horizon-shaders.toml").read_text())["options"]
        # The choice indices are also the weights selected in formation().
        forms = next(o for o in options if o["id"] == "cloud_form")
        assert forms["default"] == "Auto"
        assert forms["values"] == ["Auto", "Stratus", "Stratocumulus", "Cumulus",
                                   "Altocumulus", "Lenticularis", "Cumulonimbus"]
        for index, name in enumerate(forms["values"]):
            folder = Path(tmp) / name
            shutil.copytree(PACK, folder)
            manifest = folder / "horizon-shaders.toml"
            manifest.write_text(with_defaults(manifest.read_text(), {"experimental_clouds": "1", "cloud_form": index}))
            jobs.append((f"experimental {name}", folder))
        # The extremes: everything that can be off is off, then everything is at its most expensive.
        lowest = {o["id"]: {"bool": "0", "choice": "0"}.get(o["type"], str(o.get("min"))) for o in options}
        highest = {o["id"]: {"bool": "1", "choice": str(len(o.get("values", "1")) - 1)}.get(o["type"], str(o.get("max"))) for o in options}
        for name, values in (("rounded streams", {"experimental_water": "1"}),
                             ("experimental lava", {"experimental_lava": "1"}),
                             ("cloud lighting off", {"cloud_lighting": 0}),
                             ("everything off", lowest), ("everything on", highest)):
            folder = Path(tmp) / name.replace(" ", "-")
            shutil.copytree(PACK, folder)
            (folder / "horizon-shaders.toml").write_text(with_defaults((PACK / "horizon-shaders.toml").read_text(), values))
            if values.get("experimental_lava") == "1":
                write_lava_pack(folder)
            jobs.append((name, folder))
        # The version with ray tracing, as it comes, with none of its effects and with their best.
        for value in ("On", "Off", "High"):
            folder = Path(tmp) / f"rays-{value}"
            write_rays_pack(folder)
            manifest = folder / "horizon-shaders.toml"
            values = next(o["values"] for o in tomllib.loads(manifest.read_text())["options"] if o["id"] == "lamp_shadows")
            settings = {"lamp_shadows": values.index(value), "traced_mirrors": str(int(value != "Off"))}
            if value == "High":
                settings.update(experimental_water="1", experimental_lava="1")
            manifest.write_text(with_defaults(manifest.read_text(), settings))
            if value == "High":
                write_lava_pack(folder)
            jobs.append((f"ray tracing {value.lower()}", folder))
        jobs += list(with_pulse(tmp, [job for job in jobs if job[0] in ("defaults", "everything on") or job[0].startswith("ray tracing")]))
        # Three at a time: each takes seconds of one core.
        with ThreadPoolExecutor(3) as pool:
            results = list(pool.map(lambda job: subprocess.run([checker, "check", job[1]], capture_output=True, text=True), jobs))
        for (name, _), done in zip(jobs, results):
            print(f"{name}: {(done.stdout + done.stderr).strip().splitlines()[0] if done.returncode == 0 else done.stdout + done.stderr}")
            if done.returncode:
                sys.exit(1)


main()
