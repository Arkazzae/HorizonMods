#!/usr/bin/env python3
"""Check both sides of the lamp midpoint in the Skyreach test room."""
from argparse import ArgumentParser
from itertools import pairwise
from pathlib import Path

from PIL import Image, ImageStat


def wall(path):
    with Image.open(path) as image:
        if image.width * 9 != image.height * 16:
            raise SystemExit(f"{path.name} requires a 16:9 view")
        scale = image.width / 640
        samples = []
        # Stay above the flames. Opposite jumps can cancel in a whole-frame average.
        for left, right in ((200, 265), (265, 375), (375, 440)):
            box = tuple(round(v * scale) for v in (left, 106, right, 165))
            red, _, blue = ImageStat.Stat(image.crop(box).convert("RGB")).mean
            samples.append(red - blue)
        return samples


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--skip", type=int, default=0, help="discard warm-up frames")
    args = parser.parse_args()
    frames = sorted(args.folder.glob("frame_*.png"))[args.skip:]
    if len(frames) < 3:
        raise SystemExit("Capture both sides of the midpoint and the return trip")
    samples = [wall(frame) for frame in frames]
    jump, index = max((max(abs(x - y) for x, y in zip(a, b)), i)
                      for i, (a, b) in enumerate(pairwise(samples), 1))
    print(f"Peak wall change (red minus blue) {jump:.2f} at {frames[index].name}")
    if jump > 6:
        raise SystemExit("Lamp colour jumped at the midpoint")
    if any(left > -10 or right < 10 for left, _, right in samples):
        raise SystemExit("Expected cool light on the left and warm light on the right")


if __name__ == "__main__":
    main()
