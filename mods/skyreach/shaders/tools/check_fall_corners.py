#!/usr/bin/env python3
"""Measure a thick waterfall against the red walls in Skyreach's TESTING.md."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import median, quantiles

from PIL import Image


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("screenshot", type=Path)
    parser.add_argument("bank", type=Path)
    args = parser.parse_args()
    with Image.open(args.screenshot) as image:
        if image.size != (1728, 972):
            raise SystemExit("Expected a 1728 by 972 screenshot")
        frame = image.convert("RGB")
    pixels = frame.load()

    def edge(xs, y):
        for x in xs:
            red, _, blue = pixels[x, y]
            if red - blue < 27:
                return x
        raise SystemExit("No waterfall found against the red concrete")

    # The unrounded block faces project to x=679 and x=1026 at this pose.
    # Measure each side separately so a solid back face cannot mask one cut.
    rows = range(220, 620, 3)
    left = [edge(range(540, 815), y) - 679 for y in rows]
    right = [1026 - edge(range(1130, 950, -1), y) for y in rows]
    for name, inset in (("left", left), ("right", right)):
        deciles = quantiles(inset, n=10)
        span = deciles[-1] - deciles[0]
        print(f"{name} inset {median(inset):g} px, variation {span:g} px")
        if not 6 < deciles[0] <= deciles[-1] < 34 or span < 3:
            raise SystemExit(f"Check the {name} corner for straight edges or holes")

    # The stone wall covers the right corner. A cut into that joint
    # reveals the red backdrop along the projected waterline at x=1026.
    with Image.open(args.bank) as image:
        if image.size != frame.size:
            raise SystemExit("Both screenshots must have the same size")
        joint = image.crop((1005, 220, 1055, 620)).convert("RGB")
    red, _, blue = joint.split()
    leaks = sum(r - b > 45 for r, b in zip(red.tobytes(), blue.tobytes()))
    print(f"Red pixels at the stone bank {leaks}")
    if leaks > 20:
        raise SystemExit("Check for a gap along the stone bank")


if __name__ == "__main__":
    main()
