#!/usr/bin/env python3
"""Measure hand lighting and the distant shaft across a local light grid shift."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def check(folder):
    def level(name, box):
        with Image.open(folder / f"{name}.png") as image:
            if image.size != (960, 540):
                raise SystemExit("Capture at 960 × 540 and FOV 70")
            return ImageStat.Stat(image.convert("L").crop(box)).mean[0]

    # The copper in the floor is clear of the hand, crosshair and hotbar.
    floor = (430, 325, 510, 418)
    dark = [level(name, floor) for name in ("disabled", "empty", "removed")]
    lit = [level(name, floor) for name in ("held", "offhand")]
    print("Floor without light", [round(x, 1) for x in dark], "with light", [round(x, 1) for x in lit])
    if max(dark) - min(dark) > 5 or min(lit) < max(dark) + 35 or abs(lit[0] - lit[1]) > 5:
        raise SystemExit("Check both hands, the Dynamic lights switch and lingering light")

    # The wall beside the shaft leaves the local grid as the camera crosses X=16.
    wall = (458, 220, 476, 260)
    near, far = (level(name, wall) for name in ("15.99", "16.01"))
    print(f"Shaft wall across X=16 {near:.2f} to {far:.2f}")
    if min(near, far) < 15 or abs(near - far) > 4:
        raise SystemExit("The shaft went dark or changed brightness at the grid boundary")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
