#!/usr/bin/env python3
"""Check the shoreline, slope joins and camera translation in TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageStat


def check(folder):
    def read(name):
        with Image.open(folder / f"{name}.png") as image:
            if image.size != (1280, 720):
                raise SystemExit("Capture at 1280 × 720 and FOV 70")
            return image.convert("L")

    def mean(image):
        return ImageStat.Stat(image).mean[0]

    shore = read("shore")
    dry = mean(shore.crop((670, 180, 730, 490)))
    edge = mean(shore.crop((813, 180, 827, 490)))
    print(f"Dry sand {dry:.1f}, waterline {edge:.1f}")
    if dry - edge < 12 or edge < 60:
        raise SystemExit("Check the wet margin at the waterline")

    # Four blocks above the surface, moving 0.25 blocks shifts it 32.13 pixels.
    moved = read("offset")
    for left, right in ((505, 690), (760, 828)):
        original = shore.crop((left, 110, right, 500))
        aligned = moved.crop((left + 32, 110, right + 32, 500))
        change = mean(ImageChops.difference(original, aligned))
        print(f"Mean change across columns {left} to {right} after translation {change:.2f}")
        if change > 4:
            raise SystemExit("Check the anchoring of grain and moisture to the terrain")

    # The exposed side of the near mound used to split at its corner.
    # This applies only with SAND_BANKS on in snow.rs.
    step = read("step").crop((690, 300, 1160, 580))
    dark = sum(step.histogram()[:65])
    print(f"Dark pixels on the sunlit bank {dark}")
    if dark > 50:
        raise SystemExit("Inspect the joins where the mound meets the shore")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
