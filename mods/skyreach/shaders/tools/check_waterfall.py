#!/usr/bin/env python3
"""Track two bands of falling water in the front view from Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import median

from PIL import Image, ImageChops, ImageStat


def read(path):
    with Image.open(path) as image:
        if image.size != (1280, 720):
            raise SystemExit(f"{path} must be 1280 by 720 pixels")
        return image.convert("L")


def displacement(first, second, y):
    patch = first.crop((540, y, 740, y + 62))

    def error(offset):
        candidate = second.crop((540, y + offset, 740, y + offset + 62))
        return ImageStat.Stat(ImageChops.difference(patch, candidate)).mean[0]

    # Include stationary and upward motion so a frozen or reversed sheet fails.
    return min(range(-24, 25), key=lambda dy: (error(dy), abs(dy)))


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    folder = parser.parse_args().export
    upper, lower = [], []
    previous = read(folder / "frame_000012.png")
    last_change = None
    for index in range(13, 48):
        current = read(folder / f"frame_{index:06}.png")
        # A transparent sheet shows the fixed rock and sky behind it.
        # Removing the static image keeps those edges from winning at zero.
        change = ImageChops.subtract(current, previous, 1, 128)
        if last_change is not None:
            upper.append(displacement(last_change, change, 210))
            lower.append(displacement(last_change, change, 385))
        last_change = change
        previous = current
    top, bottom = median(upper), median(lower)
    print(f"Median descent in pixels per frame, upper {top}, lower {bottom}")
    if top <= 0 or bottom < top + 2:
        raise SystemExit("Expected the strands to fall faster near the pool")


if __name__ == "__main__":
    main()
