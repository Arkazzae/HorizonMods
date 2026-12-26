#!/usr/bin/env python3
"""Compare the five fixed-camera shots in the enclosed pool regression."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops, ImageStat


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder

    def load(name):
        with Image.open(folder / f"{name}.png") as image:
            return image.convert("L")

    above, below = load("sealed"), load("under")
    night, dark = load("night"), load("nightunder")
    opened = load("dayunder")
    if len({im.size for im in (above, below, night, dark, opened)}) != 1:
        raise SystemExit("Capture all views at the same resolution")

    def mean(image):
        return ImageStat.Stat(image).mean[0]

    for view, day, midnight in [("pool", above, night), ("underwater", below, dark)]:
        change = mean(ImageChops.difference(day, midnight))
        print(f"{view} mean absolute change: {change:.2f}/255")
        if change > 5:
            raise SystemExit(f"Time of day is visible in the sealed {view} view")
    if mean(opened) - mean(below) < 25:
        raise SystemExit("Removing the roof did not light the pool")


if __name__ == "__main__":
    main()
