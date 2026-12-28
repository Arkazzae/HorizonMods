#!/usr/bin/env python3
"""Measure flashes in the stationary side view described in Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import median

from PIL import Image, ImageStat


def brightness(frame):
    with Image.open(frame) as image:
        if image.size != (1280, 720):
            raise SystemExit(f"{frame} must be 1280 by 720 pixels")
        return ImageStat.Stat(image.crop((460, 332, 800, 416)).convert("L")).mean[0]


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    folder = parser.parse_args().export
    # Ignore the first 0.4 seconds while the renderer warms up.
    levels = [brightness(folder / f"frame_{i:06}.png") for i in range(12, 150)]
    if not 110 < median(levels) < 245:
        raise SystemExit("Check the camera position, lighting and shader settings")
    jumps = [abs(b - a) for a, b in zip(levels, levels[1:])]
    print(f"Peak change in mean spray brightness: {max(jumps):.2f} / 255")
    # The original flicker peaked at 9.3 levels in one frame at 30 fps.
    if max(jumps) > 4.0:
        raise SystemExit(f"Flash at frame {13 + jumps.index(max(jumps))}")


if __name__ == "__main__":
    main()
