#!/usr/bin/env python3
"""Measure daylight in the underground stone passage in the Skyreach test guide."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def check(folder):
    def level(scene, box):
        with Image.open(folder / f"{scene}.png") as image:
            region = image.convert("L").resize((1280, 720)).crop(box)
        return ImageStat.Stat(region).mean[0]

    # The ceiling close to the camera should receive less reflected light
    # than the lip of the shaft. Check both midday and an oblique sun.
    ceiling = (590, 108, 690, 152)
    lip = (590, 218, 690, 262)
    for scene in ("single", "slant"):
        near, far = level(scene, ceiling), level(scene, lip)
        print(f"{scene} ceiling {near:.1f}, shaft lip {far:.1f}")
        if not 10 < near < 0.62 * far:
            raise SystemExit(f"Check reflected light along the ceiling in {scene}")
    if level("wide", lip) < level("single", lip) + 10:
        raise SystemExit("A wider opening should light more of the ceiling")

    floor = (600, 383, 680, 413)
    dark = level("dark", floor)
    for scene in ("close", "reopened"):
        if level(scene, floor) < dark + 50:
            raise SystemExit(f"Missing sunlight on the floor in {scene}")
    if max(dark, level("sealed", floor)) > 32:
        raise SystemExit("Sunlight crosses a sealed shaft")

    # Look beyond the former pool of light for lingering blue haze.
    wall = (590, 218, 690, 262)
    residual = level("plug", wall) - level("dark", wall)
    print(f"Residual brightness after plugging the shaft {residual:.1f}/255")
    if abs(residual) > 6:
        raise SystemExit("Sky fog remains after the skylight has gone")

    side = (220, 378, 320, 422)
    blocked, opened = level("blocked", side), level("behind", side)
    print(f"Beyond the partition, closed {blocked:.1f}, open {opened:.1f}")
    if blocked > 24 or opened < blocked + 9:
        raise SystemExit("Check light through the stone partition")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
