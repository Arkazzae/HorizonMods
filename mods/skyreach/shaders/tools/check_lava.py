#!/usr/bin/env python3
"""Track the descending crust in the front-view lava test in Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import median

from PIL import Image, ImageChops, ImageStat


def sheet(folder, index):
    frame = folder / f"frame_{index:06}.png"
    with Image.open(frame) as image:
        if image.size != (1280, 720):
            raise SystemExit(f"{frame} must be 1280 by 720 pixels")
        return image.crop((501, 202, 777, 425)).convert("L")


def displacement(first, second):
    # Shift the second frame until the same strands line up. Keep the crop
    # inside the wall so the static rock behind the stream cannot win.
    def strip(image, offset):
        return image.crop((0, 40 + offset, image.width, image.height - 40 + offset))

    reference = strip(first, 0)
    errors = {}
    for dy in range(-39, 40):
        delta = ImageChops.difference(reference, strip(second, dy))
        errors[dy] = ImageStat.Stat(delta).mean[0]
    best = min(errors, key=errors.get)
    if errors[best] >= 0.85 * errors[0]:
        raise SystemExit("No coherent movement. Check the camera and shader settings")
    return best


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    folder = parser.parse_args().export
    speeds = [displacement(sheet(folder, i), sheet(folder, i + 30)) for i in range(12, 83, 10)]
    print(f"Median downward speed: {median(speeds):g} px/s")
    # At 20 blocks and the default field of view, 0.48 blocks/s projects to about 12 px/s.
    if not all(6 <= speed <= 18 for speed in speeds):
        raise SystemExit(f"Unexpected lava flow in pixels per second: {speeds}")


if __name__ == "__main__":
    main()
