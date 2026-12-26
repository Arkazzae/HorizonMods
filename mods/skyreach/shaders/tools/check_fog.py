#!/usr/bin/env python3
"""Measure a fixed wall while a custom dimension switches between cool and warm fog."""
import argparse
from itertools import pairwise
from pathlib import Path

from PIL import Image, ImageStat


def warmth(frame, box):
    with Image.open(frame) as image:
        left, top, right, bottom = box
        if not (0 <= left < right <= image.width and 0 <= top < bottom <= image.height):
            raise SystemExit(f"Select a patch inside {image.size}")
        red, _, blue = ImageStat.Stat(image.crop(box).convert("RGB")).mean
        return red - blue


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--box", type=int, nargs=4, required=True, metavar=("X0", "Y0", "X1", "Y1"))
    args = parser.parse_args()
    frames = sorted(args.folder.glob("frame_*.png"))
    if len(frames) != 80:
        raise SystemExit("Expected 80 frames at 30 fps")
    samples = [warmth(frame, args.box) for frame in frames]
    peak, index = max((abs(a - b), i) for i, (a, b) in enumerate(pairwise(samples[12:]), 13))
    print(f"Peak wall change (red minus blue) {peak:.2f} at {frames[index].name}")
    # A constant wall also passes a jump check. Verify the sustained change
    # reaches it and starts receding once the cool palette returns.
    if samples[64] - samples[12] < 4 or samples[64] - samples[-1] < 2:
        raise SystemExit("Expected the wall to warm up and start cooling again")
    if peak > 2:
        raise SystemExit("Fog changed the wall colour in a single step")


if __name__ == "__main__":
    main()
