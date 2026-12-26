#!/usr/bin/env python3
"""Check the Skyreach dimension route with automatic LOD in a local world."""
from argparse import ArgumentParser
import json
from pathlib import Path

from PIL import ImageStat

from check_lamps import patch


def check(folder):
    route = {
        "end": "minecraft:the_end",
        "nether": "minecraft:the_nether",
        "islands": "minecraft:the_end",
        "plain": "skytest:plain",
        "void": "skytest:the_end",
        "roof": "skytest:the_nether",
        "back": "minecraft:overworld",
    }
    for scene, dimension in route.items():
        status = json.loads((folder / f"{scene}-lod.json").read_text())
        lod = status["lod"]
        if status["dimension"] != dimension or lod["source"] != "integrated":
            raise SystemExit(f"{scene}: expected local terrain in {dimension}")
        if lod["distance"] != 0 or lod["effective_distance"] != 96:
            raise SystemExit(f"{scene}: expected an automatic range of 96 chunks")
        if min(lod["active_tiles"], lod["resident_quads"]) <= 0:
            raise SystemExit(f"{scene}: no distant geometry")
        print(f"{scene}: {lod['active_tiles']} tiles, {lod['resident_quads']} quads")

    # The source stays out of view. A blue ceiling requires reflected light.
    for scene in ("end", "nether", "plain"):
        for surface, box in (("ceiling", (705, 34, 847, 75)), ("wall", (750, 340, 890, 440))):
            dark, sealed, turn = [
                ImageStat.Stat(patch(folder / f"{scene}-{tag}.png", box, "RGB")).mean[2]
                for tag in ("dark", "sealed", "turn")
            ]
            print(f"{scene} {surface}: sealed change {sealed - dark:.1f}, open gain {turn - dark:.1f}")
            if abs(sealed - dark) > 6 or turn - dark < 12:
                raise SystemExit(f"{scene}: check soul lantern shading on the {surface}")

    sky = (50, 30, 1640, 190)
    ground = (700, 690, 1000, 790)
    for scene in ("plain", "back", "void", "roof"):
        def levels(box):
            return [ImageStat.Stat(patch(folder / f"{scene}-{time}.png", box)).mean[0]
                    for time in ("day", "night")]

        day, night = levels(sky)
        print(f"{scene}: sky {day:.1f} at noon, {night:.1f} at midnight")
        if scene in ("plain", "back"):
            if day - night < 35 or night < 25:
                raise SystemExit(f"{scene}: check the daylight cycle and night sky")
        else:
            noon, midnight = levels(ground)
            if max(day, night) > 30 or abs(noon - midnight) > 8:
                raise SystemExit(f"{scene}: check for sunlight or clouds")
            if scene == "void" and not 80 < noon < 180:
                raise SystemExit("Check diffuse skylight on the End-type platform")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
