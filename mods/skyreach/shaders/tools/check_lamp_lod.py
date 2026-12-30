#!/usr/bin/env python3
"""Compare two lichen patches and a lava pool in the seed 24 cave at RD 2 and RD 12."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageStat


def samples(path):
    with Image.open(path) as image:
        if image.size != (1705, 835):
            raise SystemExit(f"{path.name} requires a 1705 × 835 view")
        for box in ((694, 380, 745, 415), (776, 235, 816, 282), (976, 514, 1017, 589)):
            yield ImageStat.Stat(image.crop(box).convert("RGB")).mean


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("rd2", type=Path)
    parser.add_argument("rd12", type=Path)
    args = parser.parse_args()
    for i, (far, near) in enumerate(zip(samples(args.rd2), samples(args.rd12), strict=True)):
        name = ("lower lichen", "upper lichen", "lava")[i]
        error = max(abs(a - b) for a, b in zip(far, near))
        print(f"{name} maximum mean channel difference {error:.2f}")
        for red, green, blue in (far, near):
            if i < 2 and green - max(red, blue) < 1:
                raise SystemExit(f"{name} lost its green light")
            if i == 2 and red - green < 20:
                raise SystemExit("Expected warm light from the lava")
        if error > 3:
            raise SystemExit(f"{name} changed with render distance")


if __name__ == "__main__":
    main()
