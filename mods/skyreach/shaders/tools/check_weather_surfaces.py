#!/usr/bin/env python3
"""Check the sheltered tunnel and snow layer join in Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageOps, ImageStat


def read(path):
    with Image.open(path) as image:
        if image.size != (960, 620):
            raise SystemExit(f"{path} must be 960 by 620 pixels")
        return image.convert("L")


def check_tunnel(image):
    # Both patches are under stone. Rain used to produce a bright band
    # across the farther patch despite its lower skylight level.
    near = ImageStat.Stat(image.crop((405, 110, 500, 140))).mean[0]
    far = ImageStat.Stat(image.crop((405, 155, 500, 165))).mean[0]
    wall = ImageStat.Stat(image.crop((280, 220, 340, 315))).mean[0]
    print(f"Ceiling near {near:.1f}, far {far:.1f}, side wall {wall:.1f}")
    if wall < 10 or far > near + 6:
        raise SystemExit("Check the open shaft and rain reflections under the roof")


def check_granite(image):
    # The upper passage gets strong sideways light (levels 12 through 14).
    # A wet reflection makes the far ceiling and right wall brighter than
    # the better lit left wall, even though all three are the same granite.
    ceiling, right, left = (
        ImageStat.Stat(image.crop(box)).mean[0]
        for box in [(425, 211, 545, 252), (555, 270, 599, 401), (370, 270, 405, 401)]
    )
    print(f"Granite ceiling {ceiling:.1f}, right {right:.1f}, left {left:.1f}")
    if left < 15 or ceiling > left * 0.85 or right > left * 1.15:
        raise SystemExit("Check rain reflections below the granite roof")


def check_concrete(image):
    # Identical walls under diffuse light. Compare mirrored pixels so a
    # bright strip on one wall cannot cancel a dark strip on the same wall.
    left = image.crop((190, 200, 395, 370))
    right = ImageOps.mirror(image.crop((565, 200, 770, 370)))
    difference = ImageStat.Stat(ImageChops.difference(left, right)).mean[0]
    wall = ImageStat.Stat(left).mean[0]
    corner = ImageStat.Stat(image.crop((397, 270, 410, 350))).mean[0]
    print(f"Wall difference {difference:.2f}/255, flat wall {wall:.1f}, corner {corner:.1f}")
    if difference > 3 or wall < 15 or corner > wall * 0.9:
        raise SystemExit("Check ambient occlusion on the matching tunnel walls")


def check_snow(image):
    # Compare neighbouring strips directly across x = -10, above the player shadow.
    bank = image.crop((476, 80, 480, 380))
    layer = image.crop((480, 80, 484, 380))
    step = ImageStat.Stat(ImageChops.difference(bank, layer)).mean[0]
    print(f"Mean change across the snow join {step:.2f}/255")
    if ImageStat.Stat(layer).mean[0] < 100 or step > 2.5:
        raise SystemExit("Check the transition from the snow bank to the flat layers")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder
    check_tunnel(read(folder / "tunnel.png"))
    check_granite(read(folder / "granite.png"))
    check_snow(read(folder / "snow.png"))
    check_concrete(read(folder / "concrete.png"))
