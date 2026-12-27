#!/usr/bin/env python3
"""Check the three lava contacts in the Skyreach test scene."""
from argparse import ArgumentParser
from pathlib import Path

from PIL import Image, ImageChops


def warmth(path):
    with Image.open(path) as image:
        if image.size != (1728, 972):
            raise SystemExit(f"{path} must be 1728 by 972 pixels")
        red, _, blue = image.convert("RGB").split()
    return ImageChops.subtract(red, blue)


def fraction(image, box, threshold):
    region = image.crop(box)
    return sum(region.histogram()[threshold:]) / (region.width * region.height)


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("pool", type=Path)
    parser.add_argument("ground", type=Path)
    parser.add_argument("overhead", type=Path)
    args = parser.parse_args()
    # Bright orange folds should reach the first strip of pool below the jet.
    hot = fraction(warmth(args.pool), (670, 536, 1050, 638), 120)
    print(f"Hot surface below jet {hot:.1%}")
    if hot < 0.90:
        raise SystemExit("Cold crust interrupts the landing")
    ground = warmth(args.ground)
    # The four square tips used to extend below row 758. Keep enough of
    # the two central lobes to distinguish rounding from cutting them off.
    for x in (296, 601, 1008, 1303):
        if fraction(ground, (x, 758, x + 120, 808), 60) > 0.10:
            raise SystemExit(f"Square lava tip near x={x}")
    for x in (601, 1008):
        if fraction(ground, (x, 688, x + 120, 735), 60) < 0.32:
            raise SystemExit(f"Missing flow near x={x}")
    # Looking down, clipping the jet too close to the floor exposes stone.
    covered = fraction(warmth(args.overhead), (765, 379, 963, 492), 48)
    print(f"Coverage at the foot from above {covered:.2%}")
    if covered < 0.99:
        raise SystemExit("Check for holes through the foot of the jet")


if __name__ == "__main__":
    main()
