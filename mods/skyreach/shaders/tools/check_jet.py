#!/usr/bin/env python3
"""Measure the silhouette of the isolated lava stream in Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import median

from PIL import Image


def widths(path):
    with Image.open(path) as frame:
        if frame.size != (1280, 720):
            raise SystemExit(f"{path} must be 1280 by 720 pixels")
        # Sky and distant mountains behind the stream have no orange pixels.
        samples = frame.crop((530, 145, 730, 266)).convert("RGB")
    pixels = samples.load()
    return [sum(pixels[x, y][0] - pixels[x, y][2] > 80 for x in range(samples.width))
            for y in range(0, samples.height, 12)]


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    folder = parser.parse_args().export
    rows = [widths(folder / f"frame_{i:06}.png") for i in range(12, 90)]
    typical = [median(row) for row in rows]
    jump = max(abs(a - b) for a, b in zip(typical, typical[1:]))
    print(f"Median width {median(typical):g} px, largest frame change {jump:g} px")
    # At this angle the untrimmed block projects to about 110 pixels.
    if min(typical) < 40 or max(typical) > 85 or jump > 6:
        raise SystemExit("Check for holes, square sides or an unstable contour")
    if median(max(row) - min(row) for row in rows) < 4:
        raise SystemExit("The sides of the stream are straight")


if __name__ == "__main__":
    main()
